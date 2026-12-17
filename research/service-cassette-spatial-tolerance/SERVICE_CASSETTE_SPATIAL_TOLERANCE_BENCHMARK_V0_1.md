# Service-cassette spatial tolerance benchmark v0.1

## Objective

Measure whether provenance, frame/epoch identity, declared uncertainty and final installed-interface reconciliation catch cases that a stage-only tolerance check accepts.

## Comparison arms

- **B0 nominal-only:** accepts based on nominal design declarations. It is a deliberately weak reference.
- **B1 independent stage checks:** tests each contributor against its allocated local tolerance and the final installed interface against total tolerance, but does not reconcile the predicted chain against the final interface and does not apply covariance guard bands.
- **C1 SRIE adapter:** consumes #8161's observation preflight, checks common frame/epoch/units and provenance, applies a declared engineering guard, accumulates the translation/rotation contributions and reconciles against the separate final installed-interface observation.

B1 is an algorithmic baseline, not a representation of every commercial BIM, MEP, metrology or digital-twin product.

## Frozen synthetic known-answer cases

1. **Valid chain:** B1 and C1 accept.
2. **Final measurement disagrees with stack:** every local check and the final total bound pass, but final-vs-predicted closure fails. B1 accepts; C1 rejects.
3. **Uncertainty consumes the stage budget:** nominal geometry passes, but the declared observation guard exceeds the allocation. B1 accepts; C1 rejects.
4. **Frame epoch mismatch:** C1 defers instead of assuming a current transform.

The known-answer summary is four B1 accepts, one C1 accept, one C1 defer and two C1 rejects. This is a synthetic algorithmic demonstration, not a measured industry result.

## Metrics for instrumented trials

- False acceptance of incompatible interfaces.
- False deferral and false rejection.
- Stage-wise and total tolerance budget utilization.
- Final-versus-predicted closure residual.
- Translation and angular residuals.
- Measurement uncertainty and calibration status.
- Setup and measurement time.
- Rework, adjustment and qualified buffer use.
- First-pass and final acceptance under identical functional units.

## Physical study design

Use matched mock facilities, cassette revisions, connection families, test instruments, calibration procedures, service profiles and independent receiving predicates. Randomize assembly order when practical. The independently manufactured physical article is the experimental unit; multiple measurement points on one article are nested observations. Freeze tolerances and buffer rules before measurements. Count all deferred, failed, adjusted and rejected interfaces.

Physical work requires approval from the responsible metrology, engineering and laboratory-safety owners. This software cannot authorize force fit, modification, connection, commissioning or energization.

## Promotion gate

Promote only after independent method review, traceable calibrated instruments, validated uncertainty behavior, agreement between at least two independent measurement implementations within predeclared limits, and matched physical evidence demonstrating useful detection without unacceptable false deferral or rework.

No universal 1/2/5/10 mm target is prescribed. Tolerances must come from the responsible interface and service owner.