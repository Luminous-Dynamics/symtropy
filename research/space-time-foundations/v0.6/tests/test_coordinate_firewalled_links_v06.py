import numpy as np
from benchmarks.coordinate_firewalled_links_v06 import (
    causal_relation,direct_root_oracle,matrix_root_links,predecessor_bitsets,
    bitset_root_links,boost_translate
)

def test_root_link_identity_from_order_only_predecessors():
    coords=np.array([[0.,0.],[1.,0.],[2.,0.],[1.5,1.4]])
    rel=causal_relation(coords)
    direct=direct_root_oracle(coords)
    assert np.array_equal(direct,matrix_root_links(rel))
    assert np.array_equal(direct,bitset_root_links(predecessor_bitsets(rel)))
    assert np.flatnonzero(direct).tolist()==[1,3]

def test_bitset_consumer_has_only_order_input():
    pred=[0,0,1,0,5]
    assert np.flatnonzero(bitset_root_links(pred)).tolist()==[1,3]

def test_lorentz_boost_translation_metamorphic_invariance():
    c=np.array([[0.,0.,0.],[1.,0.,0.],[2.,.2,.1],[2.5,1.8,0.]])
    moved=boost_translate(c,.31,np.array([4.,-2.,7.]))
    assert np.array_equal(causal_relation(c),causal_relation(moved))
