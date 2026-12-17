# Service-cassette spatial tolerance-chain reference

This tool composes the Embodied Reality spatial-observation preflight from PR #8161 with the above-ground service-cassette profile from PR #4183 / issue #4181.

It evaluates a bounded chain:

1. host as-built datum;
2. module factory interface;
3. installation contribution;
4. independent final installed-interface measurement.

The complete observation batch is first checked with the parent validate_batch function, including duplicate per-source sample-sequence detection. Every consumed observation must then be MEASURED, admitted as METRIC_OBSERVATION_CANDIDATE, share the declared parent frame/epoch/convention/scale, remain TRACKING, and use LEFT_PARENT covariance. The adapter does not silently transform frames or transport RIGHT_BODY covariance.

The method accumulates translation guards linearly and composes ordered quaternion residuals. Its guard multiplier is an engineering margin, not a probability or coverage statement. Calibration and statistical uncertainty validity remain with the metrology owner.

## Run on the stacked branch

Install jsonschema==4.26.0, then run:
- python -m unittest discover -s tools/service-cassette-spatial-tolerance-bench/tests -v
- python tools/service-cassette-spatial-tolerance-bench/benchmark.py

## Result ceiling

ACCEPT means only that the synthetic/reference geometric tolerance chain closes under the declared method. It does not establish source authentication, calibration, physical truth, statistical coverage, mechanical fit, seal/leak/electrical/data performance, commissioning, safety, code compliance, product certification, building suitability or permission to actuate. No output authorizes physical work.