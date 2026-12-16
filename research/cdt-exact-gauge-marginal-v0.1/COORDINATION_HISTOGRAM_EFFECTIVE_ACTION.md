# Coordination-histogram sufficiency of the integrated 2D pure-gauge action

For the normalized-Haar character expansion on a closed orientable torus,

Z_G[T] = sum_R d_R^(2-2g) product_v a_R(n_v(T)), with g=1,

where n_v is the number of incident triangles at vertex v and a_R is the local character coefficient at coupling beta/n_v.

Consequently the gauge-induced effective geometry action

S_eff[T] = lambda_g N2(T) - log Z_G[T]

is invariant under every permutation of the coordination list. It depends on the coordination multiset, not on the spatial arrangement or adjacency of vertices, for this pure-gauge two-dimensional model.

The shared global representation sum means the induced geometry weight is generally not an additive sum of independent local vertex potentials. It is a collective functional of the coordination histogram. But it is not an adjacency-sensitive curvature interaction: two complexes with the same coordination histogram receive the same integrated gauge weight.

Regression tests verify this permutation invariance for U(1) and SU(2) to 14 decimal places.

## Wider direct check

For T=2 with slice sizes {3,4,5}, 776 strip states generate 109,278 rooted-labelled periodic strip-pair configurations. A direct enumeration groups configurations by sorted coordination multiset, then applies the direct U(1)/SU(2) character partition functions. It agrees with the transfer result at beta=2 and lambda_g=0.5 to 10 decimal places for log partition and additive geometry moments.

The direct wide-range test uses the strip-incidence coordination construction; it does not run the full simplicial manifold validator on all 109,278 configurations. The smaller {3,4} T=2 ensemble has the exhaustive manifold audit.

## Interpretation

This identifies an information bottleneck in the two-dimensional pure-gauge model. It is a useful exact reference and a controlled example of gauge-induced coordination bias, but cannot establish adjacency-sensitive curvature backreaction, four-dimensional Yang-Mills topology, dynamical-fermion effects or QCD dark energy. Those require richer physics and separate derivations.
