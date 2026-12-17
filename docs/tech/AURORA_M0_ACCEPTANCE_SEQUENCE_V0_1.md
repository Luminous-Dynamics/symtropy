# AURORA M0 Ground Service Demonstrator — Acceptance Sequence v0.1

**Parent:** Symtropy #8188  
**Physical-test owner:** Symtropy #6256  
**Scope:** uncrewed terrestrial bench; inert media only

| Stage | Action | Required independent observation | Failure disposition |
|---|---|---|---|
| 0 | Freeze article, fixture, interface and software configuration | Exact IDs/revisions/digests; calibration inventory | HOLD if mismatch or missing calibration |
| 1 | Verify client and cargo identity | Independent serial/marking or metrology record | Reject identity ambiguity |
| 2 | Validate approach corridor and interlocks | Independent pose/keep-out evidence | Safe hold/abort request; confirm physical state separately |
| 3 | Perform soft capture | Contact, pose and force/torque traces | No hard-load authorization |
| 4 | Verify hard retention | Independent latch state and load-path measurement | Isolate; no utility transfer |
| 5 | Verify utility continuity | Electrical/data continuity and leak/pressure checks within approved test plan | Isolate; reject interface |
| 6 | Transfer inert test fluid | Independent source/receiver mass, pressure, temperature and fluid-quality records | Quarantine receiver; reconcile residuals |
| 7 | Perform independent inspection | Dimensional/visual/NDE scope, as-built measurement and acceptance | No service promotion |
| 8 | Isolate, disconnect and release | Independent valve/energy isolation, mechanical release and post-release pose | Retain in safe configuration; no retry until reconciled |
| 9 | Reconcile final state | Physical inventory, digital configuration and raw data digests agree | INDETERMINATE/HOLD on mismatch |

## Required measurement record

- Campaign/run ID; article, fixture, interface and software revisions.
- Sensor serial, calibration certificate, range, uncertainty, sampling rate and clock source.
- Coordinate frame and fiducial definition.
- Approach, contact, retention and release force/torque/pose traces.
- Source and receiver mass, accepted mass, residual, leakage/catch, pressure, temperature and relevant composition/quality.
- Inspection coverage and as-built geometry.
- Operator, witness, procedure revision, fault injections, interventions and aborts.
- Raw data paths and SHA-256 digests, evidence class, independent reviewer and claim ceiling.

A file digest establishes byte integrity, not source authenticity. A sensor record does not establish calibration unless its certificate and applicability are verified. Physical pressure, stored-energy, load, guarding, relief and electrical limits are set by the responsible safety engineer for the actual selected hardware; this document provides no generic safe limit.