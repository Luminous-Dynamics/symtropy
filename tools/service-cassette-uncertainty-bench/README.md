# Service-cassette uncertainty decision reference

A synthetic-first reference for aggregating three stage standard uncertainties using either:
- an explicit unknown-correlation Cauchy-Schwarz upper bound; or
- an evidence-referenced 3x3 correlation matrix.

It then returns a per-axis interval decision:
- CONFIRMED_CONFORMING;
- INDETERMINATE;
- CONFIRMED_NONCONFORMING.

The reference does not authenticate correlation evidence, establish calibration or coverage probability, prove physical conformity, or authorize work. It covers translation axes only; rotation and cross-axis covariance are not included.

The benchmark also runs a seeded Gaussian Monte Carlo cross-check against the analytic covariance formula for independent and partially correlated synthetic inputs. It is a formula-level software check, not a calibration or coverage validation.

Run:
- python -m pip install jsonschema==4.26.0
- python -m unittest discover -s tools/service-cassette-uncertainty-bench/tests -v
- python tools/service-cassette-uncertainty-bench/validate_schema.py
- python tools/service-cassette-uncertainty-bench/benchmark.py