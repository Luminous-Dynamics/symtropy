# CR-010 — Published baseline source audit

**Primary paper:** Marián Boguñá and Dmitri Krioukov, “Local d'Alembertian for causal sets,” Physical Review D 113, 024046 (2026), DOI 10.1103/np89-qzjp; arXiv:2506.18745.

The paper develops intrinsic timelike and spacelike distance estimates and a local causal-set d'Alembertian, with convergence to the continuum d'Alembertian for fields on Minkowski spacetime. It is the strongest near-term field-dynamics baseline for this programme.

## Source-version caution

The accessible arXiv v1 contains author notes/corrections in the numerical discussion. The APS publication record identifies 2027-01-22 as the accepted-manuscript availability date, which is later than this package date (2026-12-17). Therefore this tranche does not freeze implementation coefficients from the preprint and does not claim to reproduce the final published equations.

## Audit decision

- Treat the final journal version as authoritative.
- Wait to freeze the equation/coefficients table until its accepted manuscript is accessible and has been independently transcribed.
- Preserve the arXiv v1 equation extraction as a comparison artifact, not as an unreviewed implementation specification.
- Keep intrinsic timelike estimation, causal-overlap spacelike estimation and the local operator as separately testable modules.
- Keep continuum coordinates out of the algorithmic input path; they are allowed only for simulation generation and final scoring.

## Claim boundary

No d'Alembertian code, continuum-convergence reproduction, curved-spacetime result, GR derivation or quantum-gravity result is claimed by CR-010 or SSRB v0.6.
