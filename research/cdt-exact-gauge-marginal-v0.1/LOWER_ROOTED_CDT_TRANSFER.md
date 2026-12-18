# Standard rooted and symmetric-unmarked 2D CDT transfer conventions

The unrestricted E/N interleaving count C(n+m,n) is a both-boundaries-marked control. Standard one-boundary-rooted 2D CDT counts instead

u(n,m) = C(n+m-1,n-1) g^(n+m),

and the symmetric transfer with both boundaries unmarked is

u_tilde(n,m) = u(n,m)/n.

Reference: Hernandez, Suhov, Yambartsev and Zohren, arXiv:1301.1483 (2013), Sections 2–3, Eqs. (2.3), (3.2), (3.4), (3.5): https://arxiv.org/abs/1301.1483.

The executable companion reference keeps three conventions distinct:
1. both-boundaries-marked: all E/N words, C(n+m,n);
2. lower-boundary-marked: first step E, C(n+m-1,n-1);
3. both-boundaries-unmarked: lower-rooted representatives with 1/n_lower transfer factor.

## Validated controls

For T=2 and slice sizes {3,4}, the lower-rooted convention has 80 directed strip states and 1,925 rooted-labelled triangulations. All 1,925 pass the full simplicial torus audit. U(1)/SU(2) transfer and direct sums agree.

For T=2 and sizes {3,4,5}, the lower-rooted convention has 388 states and 27,111 representatives. An independent direct character sum agrees with transfer; the full simplicial manifold validator was not run on every wide-range representative.

For the symmetric unmarked convention at beta=0, T=3, sizes {3,4}, an independent pure-CDT sum gives log Z = -7.801418146661804. U(1) and SU(2) transfer each differ by 1.776e-15.

This corrects a real measure ambiguity: different rooting conventions can alter variable-volume statistical weights even when fixed-profile normalized observables agree.

## Limits

This is a bounded 2D strip reference. It does not yet reproduce the full Candido et al. (2021) gauge-coupled Markov proposal kernel, all (2,2)/(2,4)/(4,2) proposal probabilities, or every symmetry/automorphism convention.
