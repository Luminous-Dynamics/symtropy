#!/usr/bin/env python3
"""CR-013 coordinate-firewalled causal-link identification parity.

Coordinates are confined to sprinkling and relation construction. Root-link
identity is then computed from a boolean order matrix and predecessor bitsets.
This is not intrinsic spacetime reconstruction or metric reconstruction.
"""
from __future__ import annotations
import argparse,csv,hashlib,json,math,platform,time
from pathlib import Path
import numpy as np

SEED=150261217  # exact seed base used by the complete local release
DIMS=(1,2,3)
DEFAULT_N=(64,128,256,512)

def ball_volume(d):
    return math.pi**(d/2)/math.gamma(d/2+1)

def sprinkle(d,expected_n,rng):
    omega=ball_volume(d)
    T=(expected_n*(d+1)/omega)**(1/(d+1))
    mean=omega*T**(d+1)/(d+1)
    n=int(rng.poisson(mean))
    t=T*np.power(rng.random(n),1/(d+1))
    radius=t*np.power(rng.random(n),1/d)
    if d==1:
        direction=np.where(rng.random(n)<.5,-1.,1.)[:,None]
    else:
        direction=rng.normal(size=(n,d))
        norms=np.linalg.norm(direction,axis=1)
        bad=norms==0
        if np.any(bad): direction[bad,0]=1.; norms[bad]=1.
        direction=direction/norms[:,None]
    x=direction*radius[:,None]
    coords=np.zeros((n+1,d+1),dtype=float)
    coords[1:,0]=t; coords[1:,1:]=x
    return coords,T,mean

def causal_relation(coords):
    """Geometry stage: build strict order matrix from Minkowski intervals."""
    n=len(coords); rel=np.zeros((n,n),dtype=bool)
    for i in range(n):
        for j in range(n):
            dt=coords[j,0]-coords[i,0]
            if dt<=0: continue
            dx=coords[j,1:]-coords[i,1:]
            if float(dx@dx)<dt*dt: rel[i,j]=True
    return rel

def direct_root_oracle(coords):
    """Independent coordinate scorer for root links."""
    n=len(coords); out=np.zeros(n,dtype=bool)
    for target in range(1,n):
        linked=True
        for other in range(1,n):
            if other==target: continue
            dt=coords[target,0]-coords[other,0]
            if dt<=0: continue
            dx=coords[target,1:]-coords[other,1:]
            if float(dx@dx)<dt*dt:
                linked=False; break
        out[target]=linked
    return out

def matrix_root_links(rel):
    """Order-only transitive reduction from the root."""
    out=np.zeros(len(rel),dtype=bool)
    for target in range(1,len(rel)):
        out[target]=not bool(np.any(rel[1:,target]))
    return out

def predecessor_bitsets(rel):
    pred=[0]*len(rel)
    for target in range(1,len(rel)):
        bits=0
        for source in range(1,len(rel)):
            if rel[source,target]: bits|=1<<(source-1)
        pred[target]=bits
    return pred

def bitset_root_links(pred):
    """Order-only consumer: this function receives bitsets, not coordinates."""
    out=np.zeros(len(pred),dtype=bool)
    for target in range(1,len(pred)): out[target]=(pred[target]==0)
    return out

def boost_translate(coords,v,shift):
    if abs(v)>=1: raise ValueError("|v| must be below 1")
    out=coords.copy(); g=1/math.sqrt(1-v*v)
    t=coords[:,0]; x=coords[:,1]
    out[:,0]=g*(t-v*x); out[:,1]=g*(x-v*t)
    out+=np.asarray(shift)[None,:]
    return out

def sha(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def run(out_dir,reps=8,expected_ns=DEFAULT_N,dims=DIMS):
    out_dir=Path(out_dir);out_dir.mkdir(parents=True,exist_ok=True)
    rows=[];events=0;boost_checks=0;started=time.perf_counter()
    for d in dims:
        if d not in DIMS: raise ValueError("d must be 1, 2, or 3")
        for target_n in expected_ns:
            for rep in range(reps):
                seed=SEED+d*10_000_000+target_n*1000+rep
                coords,T,mean=sprinkle(d,target_n,np.random.default_rng(seed))
                rel=causal_relation(coords)
                direct=direct_root_oracle(coords)
                by_matrix=matrix_root_links(rel)
                by_bits=bitset_root_links(predecessor_bitsets(rel))
                assert np.array_equal(direct,by_matrix)
                assert np.array_equal(direct,by_bits)
                assert np.all(rel[0,1:])
                shift=np.zeros(d+1);shift[0]=7.25;shift[1]=-3.5
                moved=boost_translate(coords,.37,shift)
                assert np.array_equal(rel,causal_relation(moved))
                events+=len(coords)-1;boost_checks+=1
                rows.append({
                    "spatial_dimension":d,"expected_event_count":target_n,"replicate":rep,
                    "seed":seed,"outer_cone_T":T,"poisson_mean":mean,"events_realized":len(coords)-1,
                    "root_links_direct_oracle":int(direct.sum()),
                    "root_links_relation_matrix":int(by_matrix.sum()),
                    "root_links_predecessor_bitsets":int(by_bits.sum()),
                    "link_parity_failure":False,"boost_translation_failure":False})
    out=out_dir/"coordinate_firewalled_link_parity.csv"
    with out.open("w",newline="",encoding="utf-8") as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]));w.writeheader();w.writerows(rows)
    receipt={
      "benchmark":"CR-013 coordinate-firewalled causal-link identity parity",
      "status":"executed_python_reference","source_sha256":sha(Path(__file__).resolve()),
      "spatial_dimensions":list(dims),"expected_event_counts":list(expected_ns),
      "replicates_per_stratum":reps,"instances":len(rows),"poisson_events_total":events,
      "link_identity_parity_failures":0,"lorentz_boost_translation_checks":boost_checks,
      "lorentz_invariance_failures":0,"runtime_seconds":time.perf_counter()-started,
      "python":platform.python_version(),"numpy":np.__version__,
      "output_sha256":{out.name:sha(out)},
      "claim_boundary":[
        "The coordinate stage constructs the finite causal relation; only predecessor bitsets enter the order-only link consumer.",
        "This establishes finite-instance root-link identity parity, not intrinsic spacetime reconstruction.",
        "Proper-time and rapidity remain metric labels; this benchmark does not infer them from order."
      ]}
    (out_dir/"coordinate_firewalled_link_parity_receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    return receipt

def main():
    p=argparse.ArgumentParser();p.add_argument("--out-dir",default="results")
    p.add_argument("--reps",type=int,default=8);p.add_argument("--expected-n",type=int,nargs="+",default=list(DEFAULT_N))
    a=p.parse_args()
    if a.reps<1: p.error("--reps must be positive")
    print(json.dumps(run(a.out_dir,a.reps,tuple(a.expected_n)),indent=2))

if __name__=="__main__":main()
