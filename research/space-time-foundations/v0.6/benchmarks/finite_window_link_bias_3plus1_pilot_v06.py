#!/usr/bin/env python3
"""Exploratory 3+1D extension of the SSRB v0.6 finite-window link benchmark.

This is a separate extension run (not pooled with the 2+1D campaign).
Coordinates are used for the Poisson generator and exact Minkowski interval
oracle; this is not intrinsic reconstruction.
"""
from __future__ import annotations
import argparse, csv, hashlib, json, math, platform, time
from pathlib import Path
import numpy as np
from scipy.integrate import quad
from numba import njit

BASE_SEED = 20261217 + 30_000_000
ZETA = math.pi / 24.0
DILATION = ZETA ** 0.25
SC, CHI_C = 2.0, 1.0
S_MAX, BIN_WIDTH = 3.5, 0.175
THATS, REPLICATES, BOOTSTRAP_DRAWS = (3.0,4.0,5.0), 50, 5000


def sample_cone(that, rng):
    T = that / DILATION
    mean_n = (4.0 * math.pi / 3.0) * T**4 / 4.0
    n = int(rng.poisson(mean_n))
    t = T * np.sqrt(np.sqrt(rng.random(n)))
    r = t * np.cbrt(rng.random(n))
    dirs = rng.normal(size=(n,3))
    norms = np.linalg.norm(dirs, axis=1)
    bad = norms == 0.0
    if np.any(bad):
        dirs[bad,0] = 1.0
        norms[bad] = 1.0
    xyz = dirs / norms[:,None] * r[:,None]
    tau = np.sqrt(np.maximum(0.0,t*t-r*r))
    s = tau * DILATION
    chi = np.arctanh(np.minimum(r/t,1.0-1e-15))
    order = np.argsort(t)
    return t[order], xyz[order], s[order], chi[order], mean_n


@njit(cache=False)
def link_mask_numba(t, xyz, candidates):
    n = len(t)
    out = np.zeros(len(candidates), dtype=np.bool_)
    for k in range(len(candidates)):
        i = candidates[k]
        ti = t[i]
        x0,x1,x2 = xyz[i,0],xyz[i,1],xyz[i,2]
        linked = True
        for j in range(n):
            tj = t[j]
            if tj >= ti:
                break
            dx0=x0-xyz[j,0]; dx1=x1-xyz[j,1]; dx2=x2-xyz[j,2]
            dt=ti-tj
            if dx0*dx0+dx1*dx1+dx2*dx2 < dt*dt:
                linked=False
                break
        out[k]=linked
    return out


def link_mask_python(t, xyz, candidates):
    out = np.ones(len(candidates),dtype=bool)
    for k,i in enumerate(candidates):
        for j in range(len(t)):
            if t[j]>=t[i]:
                break
            delta=xyz[i]-xyz[j]
            if float(delta@delta)<float((t[i]-t[j])**2):
                out[k]=False
                break
    return out


def hyperbolic_ball_h3(chi):
    return math.pi*(math.sinh(2.0*chi)-2.0*chi)


def raw_finite_cone(s,that):
    if s<=0.0 or s>=that:
        return 0.0
    return s**3*math.exp(-s**4)*hyperbolic_ball_h3(math.acosh(that/s))


def norm_finite_cone(that):
    return quad(lambda s:raw_finite_cone(s,that),1e-9,that,epsabs=1e-11,epsrel=1e-10,limit=200)[0]


def p_finite_cone(s,that,z=None):
    if s<=0.0 or s>=that:
        return 0.0
    return raw_finite_cone(s,that)/(norm_finite_cone(that) if z is None else z)


def p_invariant(s):
    return 4.0*s**3*math.exp(-s**4) if s>0 else 0.0


def p_cone_limit(s):
    return 4.0/math.sqrt(math.pi)*s*math.exp(-s**4) if s>0 else 0.0


def p_product(s):
    return p_invariant(s)/(1.0-math.exp(-SC**4)) if 0<s<SC else 0.0


def bin_probs(edges,fn):
    p=np.array([quad(fn,a,b,epsabs=1e-11,epsrel=1e-9)[0] for a,b in zip(edges[:-1],edges[1:])])
    p=np.maximum(p,0.0)
    return p/p.sum()


def tv(p,q):
    return 0.5*float(np.abs(np.asarray(p)-np.asarray(q)).sum())


def bootstrap_tv(hists,expected,seed,draws=BOOTSTRAP_DRAWS):
    hists=np.asarray(hists,dtype=float); rng=np.random.default_rng(seed); vals=np.empty(draws)
    for i in range(draws):
        pooled=hists[rng.integers(0,len(hists),len(hists))].sum(axis=0)
        vals[i]=tv(pooled/pooled.sum(),expected)
    return float(np.median(vals)),float(np.quantile(vals,.025)),float(np.quantile(vals,.975))


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(out_dir,replicates=REPLICATES,thats=THATS,bootstrap_draws=BOOTSTRAP_DRAWS):
    out_dir.mkdir(parents=True,exist_ok=True)
    edges=np.arange(0,S_MAX+BIN_WIDTH/2,BIN_WIDTH)
    theory=[]; finite_rows=[]; product_rows=[]; link_rows=[]; summary=[]; hist_by_t={}
    total_points=0; max_omitted=0.0; started=time.perf_counter()
    for that in thats:
        z=norm_finite_cone(that)
        pT=bin_probs(edges,lambda s,T=that,Z=z:p_finite_cone(s,T,Z))
        pinv=bin_probs(edges,p_invariant); plim=bin_probs(edges,p_cone_limit)
        product_ok=that>SC*math.cosh(CHI_C)
        pprod=bin_probs(edges,p_product) if product_ok else None
        f_h=[]; p_h=[]; nlinks=0; nplinks=0
        for rep in range(replicates):
            seed=BASE_SEED+int(that*1000)*10000+rep
            rng=np.random.default_rng(seed)
            t,xyz,s,chi,mean_n=sample_cone(that,rng)
            n=len(t); total_points+=n
            omitted=mean_n*math.exp(-(S_MAX**4)); max_omitted=max(max_omitted,omitted)
            cands=np.flatnonzero(s<=S_MAX)
            li=cands[link_mask_numba(t,xyz,cands)]
            ls=s[li]; lchi=chi[li]
            h,_=np.histogram(ls,bins=edges); f_h.append(h.astype(np.int64)); nlinks+=len(ls)
            for sval,chival in zip(ls,lchi):
                link_rows.append({'that':that,'replicate':rep,'s':sval,'chi':chival,'product_window':bool(product_ok and sval<SC and chival<CHI_C)})
            finite_rows.append({'dimension_spatial':3,'that':that,'replicate':rep,'seed':seed,'poisson_mean_points':mean_n,'points_realized':n,'candidate_count_s_le_3_5':len(cands),'links_s_le_3_5':len(ls),'omitted_link_expected_upper_bound':omitted})
            if product_ok:
                ps=ls[(ls<SC)&(lchi<CHI_C)]
                ph,_=np.histogram(ps,bins=edges); p_h.append(ph.astype(np.int64)); nplinks+=len(ps)
                product_rows.append({'dimension_spatial':3,'that_outer_cone':that,'replicate':rep,'seed':seed,'points_realized':n,'product_links':len(ps),'expected_product_links_per_root':hyperbolic_ball_h3(CHI_C)/(4*ZETA)*(1-math.exp(-SC**4))})
        fh=np.sum(f_h,axis=0); femp=fh/fh.sum()
        bm,bl,bh=bootstrap_tv(f_h,pT,BASE_SEED+int(that*101),bootstrap_draws)
        summary.append({'profile':'finite_cone','that':that,'replicates':replicates,'links_pooled':nlinks,'TV_observed_to_exact':tv(femp,pT),'bootstrap_TV_median':bm,'bootstrap_TV_2_5pct':bl,'bootstrap_TV_97_5pct':bh,'analytic_TV_exact_pT_to_invariant_intensity':tv(pT,pinv),'analytic_TV_exact_pT_to_cone_limit':tv(pT,plim)})
        if product_ok:
            ph=np.sum(p_h,axis=0); pemp=ph/ph.sum()
            pm,plo,phi=bootstrap_tv(p_h,pprod,BASE_SEED+int(that*211),bootstrap_draws)
            summary.append({'profile':'product_window','that':that,'replicates':replicates,'links_pooled':nplinks,'TV_observed_to_exact':tv(pemp,pprod),'bootstrap_TV_median':pm,'bootstrap_TV_2_5pct':plo,'bootstrap_TV_97_5pct':phi,'analytic_TV_product_to_cone_limit':tv(pprod,plim)})
            hist_by_t[that]=np.asarray(p_h,dtype=np.int64)
        for i,(a,b) in enumerate(zip(edges[:-1],edges[1:])):
            theory.append({'that':that,'bin_lo':a,'bin_hi':b,'finite_cone_probability':pT[i],'invariant_intensity_probability':pinv[i],'cone_limit_probability':plim[i]})
    cmp=[]; elig=sorted(hist_by_t)
    if len(elig)>=2:
        a,b=elig[0],elig[-1]; A=hist_by_t[a]; B=hist_by_t[b]
        pa=A.sum(axis=0)/A.sum(); pb=B.sum(axis=0)/B.sum()
        rng=np.random.default_rng(BASE_SEED+999); vals=np.empty(bootstrap_draws)
        for i in range(bootstrap_draws):
            aa=A[rng.integers(0,len(A),len(A))].sum(axis=0); bb=B[rng.integers(0,len(B),len(B))].sum(axis=0)
            vals[i]=tv(aa/aa.sum(),bb/bb.sum())
        cmp.append({'outer_T_hat_A':a,'outer_T_hat_B':b,'replicates_each':replicates,'links_A':int(A.sum()),'links_B':int(B.sum()),'empirical_TV_between_product_profiles':tv(pa,pb),'bootstrap_TV_median':float(np.median(vals)),'bootstrap_TV_2_5pct':float(np.quantile(vals,.025)),'bootstrap_TV_97_5pct':float(np.quantile(vals,.975)),'interpretation':'descriptive two-sample profile distance; not a p-value'})
    def write(name,rows):
        p=out_dir/name
        with p.open('w',newline='',encoding='utf-8') as f:
            if rows:
                w=csv.DictWriter(f,fieldnames=list(dict.fromkeys(k for r in rows for k in r)))
                w.writeheader();w.writerows(rows)
            else:p.write_text('',encoding='utf-8')
        return p
    outs=[write('finite_cone_3plus1_replicates.csv',finite_rows),write('product_window_3plus1_replicates.csv',product_rows),write('observed_link_samples_3plus1.csv',link_rows),write('profile_summary_3plus1.csv',summary),write('analytic_bin_probabilities_3plus1.csv',theory),write('product_window_outer_comparison_3plus1.csv',cmp)]
    receipt={'benchmark':'SSRB-v0.6 exploratory 3+1D finite-window link-profile extension','status':'executed_python_reference_exploratory','benchmark_code_sha256':sha256(Path(__file__).resolve()),'dimension_spatial':3,'spacetime':'3+1 Minkowski','rho':1.0,'alexandrov_volume_coefficient':ZETA,'dimensionless_scale':'s=tau*(rho*V_3)^(1/4)','outer_T_hat':list(thats),'replicates_per_outer_T':replicates,'seed_base':BASE_SEED,'poisson_points_total':total_points,'candidate_cutoff_s':S_MAX,'omitted_link_expected_count_upper_bound_max':max_omitted,'product_window':{'s_cut':SC,'chi_cut':CHI_C},'runtime_seconds':time.perf_counter()-started,'python':platform.python_version(),'numpy':np.__version__,'scipy':__import__('scipy').__version__,'accelerator':'Numba nopython, cache disabled','limitations':['Exploratory 3+1D extension with 50 independent realizations per outer window; additional dimensions and window families remain untested.','Coordinates are used for generation and exact interval scoring; this is not intrinsic reconstruction.','Only flat Minkowski Poisson sprinklings and root-link profiles are tested.','No field-operator, curved-spacetime, or quantum-gravity claim is tested.'],'output_sha256':{p.name:sha256(p) for p in outs}}
    (out_dir/'finite_window_3plus1_pilot_receipt.json').write_text(json.dumps(receipt,indent=2,sort_keys=True)+'\n')
    return receipt


def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--out-dir',type=Path,default=Path('results'))
    ap.add_argument('--replicates',type=int,default=REPLICATES)
    ap.add_argument('--thats',type=float,nargs='+',default=list(THATS))
    ap.add_argument('--bootstrap-draws',type=int,default=BOOTSTRAP_DRAWS)
    a=ap.parse_args()
    if a.replicates<2 or any(t<=0 for t in a.thats): ap.error('replicates >= 2 and positive T_hat required')
    r=run(a.out_dir,a.replicates,tuple(a.thats),a.bootstrap_draws)
    print(json.dumps(r,indent=2,sort_keys=True))


if __name__=='__main__':
    main()
