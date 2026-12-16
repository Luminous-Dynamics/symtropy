# Bounded variable-profile transfer with explicit rooting conventions

A transfer state connects lower slice size n to upper slice size m. Consecutive strips are compatible when the upper size of one equals the lower size of the next. The shared-slice coordination is n_k(a,b)=arrivals_k(a)+departures_k(b).

For gauge-character sector lambda and area coupling lambda_g, define

K_lambda(a,b) = 1[boundary sizes match] exp[-lambda_g(n+m)] r(a) product_k w_lambda(n_k(a,b)),

where r(a)=1 for both-boundaries-marked and lower-boundary-rooted conventions, and r(a)=1/n for the symmetric both-boundaries-unmarked convention.

Three explicit measures are supported:
- both boundaries marked: C(n+m,n);
- lower boundary marked: C(n+m-1,n-1), represented by strips whose first step is E;
- both boundaries unmarked: lower-rooted representative weighted by 1/n.

The one-boundary-rooted and symmetric unmarked conventions follow Hernandez et al., arXiv:1301.1483. Their beta-zero symmetric transfer is independently checked against the pure-CDT transfer formula.

## Scope

This is a bounded rooted-labelled strip ensemble. It includes variable slice sizes and exact gauge-integrated transfer, but it does not yet reproduce the complete Candido et al. (2021) variable-volume geometry proposal kernel, every move probability, or the full symmetry quotient. See LOWER_ROOTED_CDT_TRANSFER.md.
