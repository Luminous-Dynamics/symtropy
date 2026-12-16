# Bounded variable-profile exact transfer operator

Transfer states are rooted E/N strips connecting lower size n to upper size m. For slice t, incoming strip a and outgoing strip b must satisfy N_a^upper=N_b^lower. The shared-slice coordination is n_k(a,b)=arrivals_k(a)+departures_k(b).

For a character sector lambda and 2D cosmological coupling lambda_g, define

K_lambda(a,b) = 1[boundary sizes match] * exp[-lambda_g (N_a^lower+N_a^upper)] * product_k w_lambda(n_k(a,b)).

The gravity factor assigns the area of the incoming strip once; around a periodic trace, all strip areas sum to the total triangle count N2. Thus Z_lambda(T)=Tr(K_lambda^T). The character-sector sum gives the gauge-integrated rooted-labelled partition.

The bounded measure is uniform over rooted strip words and does not divide by automorphisms. It is explicitly a reference convention, not a claim to reproduce all symmetry and rooting factors in the full Candido et al. path integral.

## Validated T=2 case

For slice sizes in {3,4}, there are 160 directed strip states and 7,750 periodic rooted-labelled triangulations. All 7,750 pass incidence, orientation, connected-vertex-link and Euler checks. Transfer and direct enumeration agree for both U(1) and SU(2) at beta=2 and lambda_g=0.5, including log partition, expected triangle count, expected vertex count and total coordination deviation.

## T=3 bounded scaling example

The same strip state space sums 656,750 configurations. The exact values and run times are recorded in VARIABLE_PROFILE_RESPONSE_SURFACE.md and LOCAL_RESULTS.md. T=3 was a transfer run; the T=2 case is the explicit-enumeration cross-check.

This includes variable spatial-volume profiles and configurations of the type associated with volume-changing CDT moves. It does not implement the full (2,4)/(4,2) proposal kernel, its detailed-balance factors, or the complete published CDT measure.

## Limitations

Bounded slice sizes, explicit causal foliation, two-dimensional U(1)/SU(2), rooted-labelled measure, no 4D, no SU(3), no dynamical fermions, no continuum extrapolation. This does not derive spacetime or causal order from a pre-geometric substrate.
