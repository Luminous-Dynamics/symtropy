import math
import numpy as np
from scipy.integrate import quad
from benchmarks import finite_window_link_bias_1plus1_v06 as b

def test_d1_invariant_and_product_profiles_normalize():
    assert math.isclose(quad(b.p_invariant,0,np.inf)[0],1.0,rel_tol=1e-10)
    assert math.isclose(quad(b.p_product,0,b.S_C)[0],1.0,rel_tol=1e-10)

def test_finite_cone_profile_normalizes_and_slowly_approaches_d1_limit():
    tvs=[]
    edges=np.arange(0,6.125,.25)
    q=b.bins(edges,b.p_invariant)
    for T in (3.,5.,8.,10.):
        z=b.finite_z(T)
        p=b.bins(edges,lambda s,T=T,z=z:b.p_finite(s,T,z))
        tvs.append(b.tv(p,q))
    assert all(tvs[i+1]<tvs[i] for i in range(len(tvs)-1))

def test_exact_link_kernel_matches_python_oracle():
    t=np.array([.5,1.,1.5,2.]);x=np.array([0.,0.,1.4,0.])
    c=np.arange(4,dtype=np.int64)
    assert np.array_equal(b.link_numba(t,x,c),b.link_python(t,x,c))
