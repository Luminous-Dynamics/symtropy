# AURORA Mission Profiles and Requirements Crosswalk v0.1

## Mission profiles

| Profile | Crew | Duration | Primary decision | Evidence ceiling at definition |
|---|---:|---:|---|---|
| M0 | 0 | Test campaign | Can we instrument capture, service, inspection and release on a guarded terrestrial bench? | Ground hardware only after physical test; this registry alone is concept/integration |
| M1 | 0 | Mission-defined | Can an uncrewed harbor perform a bounded orbital service task? | No orbital claim before flight demonstration |
| M2 | 6–12 | Mission-defined | Can a small crewed precursor sustain safe habitation and maintenance? | No crew readiness from subsystem simulation |
| M3 | 100 | 180 days | Primary 100-person mission resource and maintainability sizing | Design study; no trajectory or feasibility claim |
| M4 | 100 | 900 days | Long-duration stress test for resources, spares, health and autonomy | Stress case only; no Mars trajectory or closed-life-support claim |

The machine-readable registry pins M2 to an illustrative 8-person, 90-day study case and M1 to a placeholder 180-day uncrewed horizon. These values are planning assumptions, not approved requirements.

## Mission-level requirement set

| ID | Requirement | Applies | Verification method | Owner |
|---|---|---|---|---|
| AUR-MSN-001 | Every mission profile declares crew, duration, location, resupply, return/refuge and environmental assumptions. | M0–M4 | Schema + configuration review | AURORA #8188 |
| AUR-SVC-001 | Each designated service operation preserves command, observation, authorization, action and independent acceptance as distinct states. | M0–M4 | State-machine adversarial tests + M0 instrumented test | Symtropy #1625/#6256 |
| AUR-SVC-002 | Unknown, stale, conflicted or out-of-domain evidence cannot authorize a safety-critical service transition. | M0–M4 | Negative-control corpus + independent review | Symtropy #1625; Mycelix authority |
| AUR-INT-001 | Applicable crew docking uses the applicable IDSS baseline; cargo/utility adapters must not redefine crew docking semantics. | M1–M4 | Interface conformance review | AURORA #8188 + domain interface owners |
| AUR-INT-002 | Fluid transfer reports accepted receiver mass, composition, pressure, temperature and phase; gross transferred mass alone is insufficient. | M0–M4 | Instrumented mass/quality balance | Symtropy #6178/#6187 |
| AUR-ECL-001 | Crew-critical atmosphere, water and oxygen services have a physicochemical baseline with independent isolation and degraded modes. | M2–M4 | Fault campaign and time-resolved service analysis | Symtropy #4298 |
| AUR-ECL-002 | Biological/electrochemical/experimental trains do not receive crew-safety credit until qualified in the declared operating envelope. | M2–M4 | Fault injection, contamination controls, product quality and authority review | Symtropy #4298/#3952 |
| AUR-ECL-003 | ECLSS reports stream-specific recovery, accepted product quality, energy, heat rejection, maintenance and residuals. | M2–M4 | Elemental and energy balance + supportability analysis | Symtropy #4298/#3957/#1803/#1840 |
| AUR-HAB-001 | Human-facing spaces bind occupancy, access, accessibility, environmental controls, privacy, recreation and egress requirements. | M2–M4 | BIM requirements trace + human factors review | NASA-STD-3001 Vol 2 Rev F; AURORA #8188 |
| AUR-HAB-002 | Artificial-gravity options remain unselected until structural dynamics, human tolerance, medical evidence and maintainability are assessed. | M2–M4 | Trade study + human research gate | Human-factors authority |
| AUR-MNT-001 | Safety-critical replaceable units have a documented isolation, removal, repair/replacement and post-maintenance requalification path. | M0–M4 | Maintenance task analysis + physical demonstration | Symtropy #1625/#1773/#4298 |
| AUR-MFG-001 | Local manufacture receives service credit only after feedstock, machine/process/recipe, part inspection and system requalification evidence pass. | M1–M4 | Qualified route admission + independent post-repair test | Symtropy #8172/#1803; Symthaea #5686 |
| AUR-MDL-001 | Every decision-supporting model binds configuration, context of use, assumptions, V&V, uncertainty, calibration and exclusions. | M0–M4 | Model credibility review | Symtropy model qualification owners |
| AUR-PRP-001 | Spark and Exodus receive zero mission propulsion credit until independently validated performance and scaling evidence is admitted. | M1–M4 | Independent experimental review | Spark research / Exodus test evidence; AURORA gate |

## Non-compensatory mission acceptance

A mission cannot pass by averaging away a critical shortfall. Required domains include crew safety, accepted life-support product quality, power and thermal margins, structural integrity, logistics, emergency response, communications/navigation, maintenance and return/refuge. Each domain needs its own threshold, evidence authority and failure response.