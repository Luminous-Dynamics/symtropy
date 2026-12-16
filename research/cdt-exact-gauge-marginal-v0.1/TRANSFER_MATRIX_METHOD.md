# Exact strip-transfer reduction

For fixed profile, let a strip be a rooted E/N word of length 2N with N steps of each type. There are M=binomial(2N,N) strip states. The coordination of slice vertex k between incoming strip a and outgoing strip b is

n_k(a,b) = arrivals_k(a) + departures_k(b).

For one compact-gauge character sector lambda, let w_lambda(n) be the normalized-Haar character coefficient at coordination n. Construct

K_lambda(a,b) = product over k of w_lambda(n_k(a,b)).

Because time is periodic, the sum over all rooted-labelled strip tuples factorizes exactly:

Z_lambda(T,N) = Tr(K_lambda^T).

The U(1) result includes integer sectors with positive/negative multiplicities; SU(2) sums representation dimensions. The implementation uses log-domain character coefficients and rescales matrix powers.

For an additive slice observable g(a,b), define K_g(a,b)=K(a,b)g(a,b). Then

d/dtheta Tr[(K elementwise-multiplied by exp(theta*g))^T] at theta=0
= T Tr(K_g K^(T-1)).

This yields exact finite-ensemble additive expectations, currently including mean coordination variance.

## Independent checks

The strip-pair coordination formula is compared against the full simplicial geometry audit. Transfer outputs are compared with explicit geometry enumeration for U(1) and SU(2) at (T,N)=(2,3),(3,3),(2,4). A beta-zero test checks that only the trivial character survives and the partition equals M^T.

## Scope and claims

This is an exact compression for this restricted rooted-labelled fixed-profile 2D causal-strip ensemble. It is not a general new transfer-matrix formalism. The model retains a discrete causal foliation; it does not derive time, causal structure, or spacetime from a pre-geometric substrate. It excludes (2,4)/(4,2) moves and variable spatial profiles, 4D CDT, SU(3), dynamical fermions, and continuum extrapolation.
