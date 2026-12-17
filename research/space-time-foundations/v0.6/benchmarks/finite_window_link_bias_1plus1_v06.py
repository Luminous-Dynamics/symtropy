#!/usr/bin/env python3
"""CR-012 1+1D positive control for finite-cone root-link profile bias.

A unit-density Poisson process is sprinkled into R_T = J+(0) intersect {t<T}
in 1+1 Minkowski space. A point is linked to the root iff its open interval
contains no other sprinkling point. Embedding coordinates are used for
generation and exact scoring; this is not intrinsic reconstruction.
"""
from __future__ import annotations
import argparse, csv, hashlib, json, math, platform
from pathlib import Path
import numpy as np
from scipy.integrate import quad
from numba import njit

SEED = 30261217
V1 = 0.5
S_C, CHI_C, S_MAX, BIN = 3.0, 1.0, 6.0, 0.25
THATS = (3.0, 5.0, 8.0, 10.0)

def sample(that, rng):
    T = that / math.sqrt(V1)
    mean = T*T
    n = int(rng.poisson(mean))
    t = T*np.sqrt(rng.random(n))
    x = t*(2*rng.random(n)-1)
    s = np.sqrt(np.maximum(0.0,t*t-x*x))*math.sqrt(V1)
    chi = np.abs(np.arctanh(np.clip(x/t,-1+1e-15,1-1e-15)))
    order = np.argsort(t)
    return t[order],x[order],s[order],chi[order],mean

def link_python(t,x,candidates):
    out=np.zeros(len(candidates),dtype=bool)
    for k,i in enumerate(candidates):
        linked=True
        for j in range(len(t)):
            if t[j]>=t[i]: break
            if abs(x[i]-x[j])<t[i]-t[j]:
                linked=False; break
        out[k]=linked
    return out

@njit(cache=False)
def link_numba(t,x,candidates):
    out=np.zeros(len(candidates),dtype=np.bool_)
    for k in range(len(candidates)):
        i=candidates[k]; linked=True
        for j in range(len(t)):
            if t[j]>=t[i]: break
            if abs(x[i]-x[j])<t[i]-t[j]:
                linked=False; break
        out[k]=linked
    return out

def finite_raw(s,T):
    if s<=0 or s>=T:return 0.0
    return 2*s*math.exp(-s*s)*math.acosh(T/s)

def finite_z(T):
    return quad(lambda s:finite_raw(s,T),1e-10,T,epsabs=1e-12,epsrel=1e-10,limit=200)[0]

def p_finite(s,T,z):
    return finite_raw(s,T)/z if 0<s<T else 0.0

def p_invariant(s):
    return 2*s*math.exp(-s*s) if s>0 else 0.0

def p_product(s):
    return p_invariant(s)/(1-math.exp(-S_C*S_C)) if 0<s<S_C else 0.0

def bins(edges,fn):
    a=np.array([quad(fn,x,y,epsabs=1e-12,epsrel=1e-10)[0] for x,y in zip(edges[:-1],edges[1:])])
    return a/a.sum()

def tv(a,b):return .5*float(np.abs(np.asarray(a)-np.asarray(b)).sum())

def digest(path):return hashlib.sha256(path.read_bytes()).hexdigest()

def run(out,replicates=50,thats=THATS,bootstrap_draws=3000):
    out.mkdir(parents=True,exist_ok=True)
    edges=np.arange(0,S_MAX+BIN/2,BIN)
    reps=[]; products=[]; links=[]; summary=[]; theory=[]; total=0; omitted=[]
    for T in thats:
        z=finite_z(T); target=bins(edges,lambda s,T=T,z=z:p_finite(s,T,z))
        q=bins(edges,p_invariant); pprod=bins(edges,p_product) if T>S_C*math.cosh(CHI_C) else None
        hists=[]; phists=[]; nlinks=0; nplinks=0
        for rep in range(replicates):
            seed=SEED+int(T*1000)*100000+rep
            t,x,s,chi,mean=sample(T,np.random.default_rng(seed)); total+=len(t)
            bound=mean*math.exp(-(S_MAX*S_MAX)); omitted.append(bound)
            cand=np.flatnonzero(s<=S_MAX); li=cand[link_numba(t,x,cand)]
            ls=s[li]; lc=chi[li]
            hist,_=np.histogram(ls,bins=edges); hists.append(hist); nlinks+=len(ls)
            reps.append({'that':T,'replicate':rep,'seed':seed,'points':len(t),'candidates':len(cand),'links':len(ls),'omitted_link_upper_bound':bound})
            for a,b in zip(ls,lc):
                links.append({'that':T,'replicate':rep,'s':a,'abs_chi':b,'product_window':bool(a<S_C and b<CHI_C)})
            if pprod is not None:
                ps=ls[(ls<S_C)&(lc<CHI_C)]
                hh,_=np.histogram(ps,bins=edges);phists.append(hh);nplinks+=len(ps)
                products.append({'that':T,'replicate':rep,'seed':seed,'product_links':len(ps)})
        pooled=np.sum(hists,axis=0); empirical=pooled/pooled.sum()
        rng=np.random.default_rng(SEED+int(T*733)); boot=[]
        for _ in range(bootstrap_draws):
            b=np.sum([hists[i] for i in rng.integers(0,len(hists),len(hists))],axis=0)
            boot.append(tv(b/b.sum(),target))
        summary.append({'profile':'finite_cone','that':T,'replicates':replicates,'links_pooled':nlinks,
          'TV_observed_to_exact':tv(empirical,target),'bootstrap_TV_median':float(np.median(boot)),
          'bootstrap_TV_2_5pct':float(np.quantile(boot,.025)),'bootstrap_TV_97_5pct':float(np.quantile(boot,.975)),
          'analytic_TV_exact_to_invariant':tv(target,q)})
        if pprod is not None:
            pp=np.sum(phists,axis=0); pp=pp/pp.sum()
            summary.append({'profile':'product_window','that':T,'replicates':replicates,'links_pooled':nplinks,
             'TV_observed_to_exact':tv(pp,pprod),'analytic_TV_product_to_cone_limit':tv(pprod,q)})
        for i,(lo,hi) in enumerate(zip(edges[:-1],edges[1:])):
            theory.append({'that':T,'bin_lo':lo,'bin_hi':hi,'finite_cone_probability':target[i],
                           'invariant_intensity_probability':q[i]})
    def write(name,rows):
        p=out/name
        with p.open('w',newline='',encoding='utf-8') as f:
            if rows:
                w=csv.DictWriter(f,fieldnames=list(dict.fromkeys(k for r in rows for k in r)))
                w.writeheader();w.writerows(rows)
        return p
    outs=[write('finite_cone_1plus1_replicates.csv',reps),write('product_window_1plus1_replicates.csv',products),
          write('observed_link_samples_1plus1.csv',links),write('profile_summary_1plus1.csv',summary),
          write('analytic_bin_probabilities_1plus1.csv',theory)]
    receipt={'benchmark':'CR-012 1+1D exceptional finite-window control','status':'executed_python_reference_control',
      'script_sha256':digest(Path(__file__).resolve()),'seed_base':SEED,'replicates_per_outer_T':replicates,
      'outer_T_hat':list(thats),'points_generated_total':total,'candidate_cutoff_s':S_MAX,
      'omitted_link_expected_count_upper_bound_max':max(omitted),'python':platform.python_version(),
      'numpy':np.__version__,'output_sha256':{p.name:digest(p) for p in outs},
      'claim_boundary':'flat 1+1D Minkowski Poisson/Palm simulation; embedding coordinates used for generator and exact scorer'}
    (out/'finite_window_1plus1_receipt.json').write_text(json.dumps(receipt,indent=2,sort_keys=True)+'\n')
    return receipt

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--out-dir',type=Path,default=Path('results'))
    ap.add_argument('--replicates',type=int,default=50)
    ap.add_argument('--thats',type=float,nargs='+',default=list(THATS))
    ap.add_argument('--bootstrap-draws',type=int,default=3000)
    a=ap.parse_args()
    if a.replicates<2:ap.error('replicates must be >=2')
    print(json.dumps(run(a.out_dir,a.replicates,tuple(a.thats),a.bootstrap_draws),indent=2))

if __name__=='__main__':main()
