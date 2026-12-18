# Preservation Semantic Recovery — v0.1

**Programme:** PRESERVATION-SEMANTIC-RECOVERY-001  
**Tracking:** Symtropy #7707  
**Implementation:** research/preservation-semantic-recovery-001

## 1. Research question

After independently recovering an object, can an independent team demonstrate that it remains interpretable and retains the essential properties declared for its Designated Community?

Bit equality is necessary for exact recovery, but it is not sufficient for continued understanding. Format conformance is also necessary for many profiles, but it does not establish that an object's particular content, structure, units, relationships, visual layout or meaning survived a migration or runtime change.

The v0.1 increment establishes a narrow machine-checkable contract for document profiles. It is not a universal semantic-fidelity metric.

## 2. Paradigm shift: from file validity to preservation objectives

Preservation qualification should distinguish at least these separate claims:

1. **Bitstream integrity:** recovered bytes match an independently held expected digest.
2. **Authenticity and provenance:** origin, custody, rights and preservation events are substantiated by external trust and provenance processes.
3. **Format conformance:** the object conforms to a named format/profile as assessed by a suitable specialist validator.
4. **Interpretability:** a qualified toolchain can parse or render the object in a declared environment.
5. **Essential-property preservation:** the properties declared necessary for the Designated Community agree with the frozen reference under declared comparators.
6. **Operational closure:** the interpretation path executes under the declared offline boundary with no undeclared dependency.

These are independent dispositions. A semantic PASS cannot repair or override bitstream, authenticity, format-conformance or offline-closure failure. A bit-perfect PDF can still be semantically incomplete; two renderers can agree while both share the same defect; a valid format instance can still omit the content that matters to its user.

## 3. v0.1 scope

Start with a document cohort. The initial profile should name:

- Stable profile ID and SHA-256 digest.
- Format identifier and version, including a registry reference where available (for example, PRONOM PUID).
- Designated Community profile and the decision/use context.
- Explicit list of essential properties, each linked to a Designated Community requirement, significance rationale, verification method ID, risk-if-lost statement, units, comparator, expected value and tolerance policy.
- Reader implementation IDs, build digests and declared transitive dependency IDs.
- An independent common-cause assessment receipt describing the dependencies shared by reader pairs.
- Per-reader receipt IDs/digests and per-property observation IDs/digests, with exact profile/object binding.
- A deterministic semantic receipt that repeats profile/object digests, the independence-assessment reference, reader/build/dependency identities, each declared property's significance metadata/comparator/reference value, and the reader-specific observation reference and returned value.

The receipt references evidence; it does not authenticate it. The evaluator validates identifier/digest shape and binds the references into its output, but external verifiers must authenticate the referenced bytes, signatures, issuers and source claims.

The Rust reference supports exact text, exact integer, exact boolean, SHA-256 values and fixed-scale integer absolute tolerance. This intentionally avoids introducing floating-point comparison, a generic image similarity score or an unqualified perceptual metric in v0.1.

The initial synthetic document example declares page count, normalized-text digest and a fixed-scale layout-difference measure. Each property now carries a requirement ID, rationale, method ID and risk-if-lost statement. Those values are illustrative profile metadata; they do not prove that the selected properties are sufficient for a real collection. The fixture demonstrates the contract only; it is not a PDF parser, PDF/A validator, or evidence of real document preservation.

## 3.1 Significant-property selection: purpose before measurement

A property is not significant merely because a parser can measure it. Significance depends on the object's function, the Designated Community, the intended decision/use and the consequences of losing a property. Different communities may reasonably preserve different properties of the same file.

The InSPECT project provides a useful methodology: use a Function–Behaviour–Structure perspective to reason from an object's function and stakeholder use to the properties that need to survive. Its framework explicitly treats significance as contextual and recommends recording acceptable quantitative or qualitative thresholds. The profile must therefore preserve the *reason* for each property, not just its machine comparator.

For every property, v0.1 records:
- the stable community requirement ID that needs it;
- the rationale linking the property to an intended use or function;
- the versioned verification method;
- the risk or consequence if the property is lost;
- the expected value, units and allowed tolerance.

A validator can supply a measurement, but cannot decide unilaterally that the measured property is meaningful, sufficient or acceptable to the Designated Community. Property selection and human-only judgements remain explicit governance inputs. A property that cannot be measured automatically must use an identified human review path; it must not be silently omitted or marked machine-PASS.

References:
- InSPECT methodology and final framework: https://significantproperties.kdl.kcl.ac.uk/methodology.html
- InSPECT framework report: https://significantproperties.kdl.kcl.ac.uk/inspect-framework.html
- InSPECT data dictionary and testing reports: https://significantproperties.kdl.kcl.ac.uk/testingreports.html

## 4. Independence and comparison rules

Two executables are not automatically two independent readers. The profile must identify each implementation and build, and an external assessment must account for dependencies shared by any reader pair. The reference recomputes the pairwise shared-dependency union from the declared dependency lists and compares it with the assessed list.

The Rust evaluator does not authenticate that assessment or prove that the dependency inventory is complete. A future adapter must bind the assessment to source/build manifests, runtime observation and common-cause review. Identical implementation IDs are rejected; one reader, missing dependency evidence or an unassessed overlap cannot produce PASS.

For each declared essential property:

- Every reader must produce an observation.
- Evidence status must be PASS and a typed value must be present.
- Every value must match the frozen expected value using the profile comparator.
- Reader outputs must agree under the same declared comparator.
- A known mismatch is FAIL; missing, stale, incomplete or unrun evidence is INCOMPLETE or NOT_EVALUATED.

No average, weighted score or majority vote is allowed to hide one failed essential property.

## 5. Initial document cohort: specialist tools as adapters

Do not rebuild the format-validation ecosystem. Compose with established tools:

- **PRONOM/DROID** for format identification and registry-grounded format identity. PRONOM documents more than 2,000 formats and exposes signatures and format records. Pin the signature-set release; identification is not content validation or semantic acceptance.
- **JHOVE** for identification, validation and characterization of supported formats. The Open Preservation Foundation's published repository lists v1.34.0 (2025-07-03); pin the exact binary, module set and configuration used in each trial. Its output is an input to the profile-specific evaluation, not a universal semantic decision.
- **veraPDF** for formal PDF/A and machine-verifiable PDF/UA checks. The Open Preservation Foundation lists v1.30.4 (November 2026) as the latest release at the time of this research. PDF/UA automation covers machine-verifiable checks only; human checkpoints must remain human-reviewed.
- **PDF renderers and extractors** as separately identified reader implementations. Their outputs must be captured as evidence; shared libraries, fonts, graphics stacks and platform dependencies must be exposed.
- **PREMIS 3.0** for Objects, Events, Rights and Agents, including environment metadata and preservation-event lineage.

Do not claim that a tool's format-validity status proves a document preserved its essential properties. The profile defines which properties matter; specialist validators establish only their named conformance/characterization claims.

## 5.1 Industry/SOTA comparison: complement specialists, outperform on the combined claim

The target is not to replace PRONOM, JHOVE or veraPDF at their native tasks. Their validated format identification, format conformance and characterization outputs should be retained as named inputs.

| Baseline | Established capability | Additional preservation claim tested here |
|---|---|---|
| PRONOM / DROID | Signature-based format identification and version evidence | Whether the identified representation remains interpretable under the declared recovery profile |
| JHOVE | Format identification, validation and characterization for supported formats | Whether required object-specific properties match an independent reference across reader paths |
| veraPDF | Formal PDF/A and machine-verifiable PDF/UA conformance rules and machine-readable reports | Whether a specific record's content, structure and layout properties remain acceptable to its Designated Community |
| InSPECT | Stakeholder-oriented method for selecting significant properties and recording thresholds | Executable, evidence-bound comparison with explicit reader dependency and uncertainty dispositions |
| Preservation Semantic Recovery v0.1 | Not a replacement validator; it composes the above | Separate property-level dispositions, reader agreement, dependency-overlap checks and honest abstention |

A fair experiment should compare four arms on the same held-out corpus: (A) specialist validator only; (B) specialist validator plus one reader's characterization; (C) two readers compared without dependency assessment; and (D) the full profile-bound evaluator with independent dependency assessment. The proposed contribution is the incremental detection of semantic loss, parser differentials and common-cause blind spots—not a faster PDF/A parser.

Report false semantic acceptance, false rejection, incomplete/abstention rate, property coverage, inter-reader disagreement, dependency overlap, human adjudication agreement, end-to-end latency and resource cost separately. Use blinded, expert-adjudicated cases and hold out document families/templates—not random pages from the same source file. Do not select the property profile or tune tolerances on the held-out set.

Relevant current tool references:
- JHOVE release information and capabilities: https://github.com/openpreserve/jhove
- veraPDF validation profiles and rule descriptions: https://docs.verapdf.org/validation/
- veraPDF release information: https://logius.verapdf.org/tools/veraPDF
- PRONOM format registry: https://pronom.nationalarchives.gov.uk/about

## 6. Standards mapping

- **OAIS / ISO 14721:2025, Edition 3:** Representation Information, Designated Community, preservation responsibilities and the Information Package model anchor the profile and interpretation context.
- **ISO 16363:2025, Edition 2:** repository audit and certification reference. A local semantic fixture pass is not ISO 16363 certification.
- **PREMIS 3.0:** preserve object, event, agent, rights and environment relationships. Keep tool/version, migration, validation and rendering event records outside this scorer.
- **NDSA Levels of Digital Preservation 2.1 (March 2026):** connect semantic preservation decisions to the updated sustainability guide rather than optimizing fidelity without lifecycle context.
- **PRONOM, JHOVE and veraPDF:** consume their identified format/validation/characterization outputs; do not duplicate their registries or validation rule sets.
- **BagIt RFC 8493 and OCFL:** continue to own package transfer/fixity and versioned object storage. Neither is replaced by this semantic evaluator.

Relevant official references:
- OAIS / ISO 14721:2025: https://www.iso.org/standard/87471.html
- ISO 16363:2025: https://www.iso.org/standard/87472.html
- PREMIS 3.0: https://www.loc.gov/standards/premis/v3/
- NDSA Levels 2.1: https://www.ndsa.org/publications/levels-of-digital-preservation/
- PRONOM: https://pronom.nationalarchives.gov.uk/about
- JHOVE: https://github.com/openpreserve/jhove
- veraPDF validation: https://docs.verapdf.org/validation/

## 7. Prospective benchmarks

These are proposed acceptance targets, not achieved results.

| Qualification dimension | Initial target |
|---|---|
| Bitstream gate | 100% exact known-answer bytes; zero false acceptance in frozen negative controls |
| Essential properties | 100% agreement with the frozen oracle for every declared machine-checkable property |
| Semantic false acceptance | Zero false PASS across missing-font, wrong-unit, wrong-version, truncated-content and reader-differential negatives |
| Evidence completeness | 100% explicit property/read-path denominator; missing never treated as zero or pass |
| Reader diversity | Two distinct implementations, build identities and independently assessed dependency overlap |
| Offline closure | Zero undeclared runtime dependencies and zero successful network fallbacks in cold-start qualification |
| Reproducibility | Repeated deterministic results on clean environments for fixed input/profile/tool versions |
| Human review | Every non-machine-checkable essential property has an identified reviewer, method and disposition; no auto-pass |
| Migration | Source retained until destination bitstream, provenance and semantic acceptance all pass independently |
| Lifecycle | Report measured energy/cost per independently accepted, semantically qualified object; no synthetic values promoted to measurements |

### Statistical and anti-gaming protocol

The 17-case fixture is a semantic contract corpus, not a statistical benchmark. The next benchmark corpus should use a development set, a calibration set and a sealed challenge set split by document family/template, originating application, creator/source collection and relevant reader/dependency family. Do not split pages from the same source PDF across training and held-out evaluation.

Prospective challenge targets after the profile and adjudication rubric are frozen:
- At least 200 independently adjudicated positive documents and 1,000 hard-negative or mutation cases per major document-profile family.
- Zero false semantic acceptance on the frozen hard-negative set. Publish the numerator/denominator and a 95% confidence interval; if trials are clustered by originating document/template, use a cluster bootstrap and do not treat mutations of one file as independent samples.
- At least 99% acceptance of adjudicated positive properties on the held-out set, with a 95% interval and every rejection/incomplete outcome retained. This is a research target, not a current result.
- 100% expected disposition agreement on the deterministic KAT and mutation corpus across the Rust evaluator and the independent oracle.
- 100% accounting for each declared property × reader pair: PASS, FAIL, INCOMPLETE or NOT_EVALUATED. Missing observations never disappear from the denominator.
- No numeric latency, CPU, memory or energy superiority claim until a matched baseline run establishes the incumbent distribution and measurement boundary.

Report confusion matrices per property and per document family, reader-pair disagreements, shared-dependency counts, profile coverage, abstention rate, human-adjudication disagreement, p50/p95/p99 runtime, peak memory, and all invalid/incomplete cases. Keep format conformance, semantic properties, accessibility checks, authenticity and offline closure as separate metrics. No weighted overall score.

### Modality expansion

After the document cohort is stable, add separate still-image and audio cohorts. Their properties must be modality-specific: dimensions, embedded color space, bit depth, geometry, sampling and technical image-quality criteria for images; duration, channels, sample rate, codec/decoder identity and declared perceptual requirements for audio. Do not use a single SSIM or perceptual score as a substitute for the properties that matter to the collection.

For image preservation, the Metamorfoze Preservation Imaging Guidelines v2.0 (April 2025) provide a concrete technical-quality reference including file format, technical metadata, color space, bit depth, visual artefacts, color accuracy, sampling and geometric distortion. For audio, the InSPECT audio testing report is a useful significant-property starting point. Video, structured data, CAD and geospatial content follow only when a defensible property profile and independent reference method exist.

References:
- Metamorfoze Preservation Imaging Guidelines v2.0 (April 2025): https://www.metamorfoze.nl/sites/default/files/documents/Preservation%20Imaging%20Guidelines%20English%202.0%2C%20April%202025.pdf
- InSPECT audio properties report: https://significantproperties.kdl.kcl.ac.uk/audio-testingreport.html
- InSPECT structured-text properties report: https://significantproperties.kdl.kcl.ac.uk/structuredtext-testingreport.html

## 8. Adversarial and mutation suite

The first frozen corpus should include:

1. Correct positive document interpreted by two distinct readers.
2. Correct bytes but altered essential page count.
3. Correct page count but changed normalized-text digest.
4. Missing font or glyph coverage causing a declared rendering property to fail or become incomplete.
5. Units changed while numeric values remain plausible.
6. One reader omits a mandatory property.
7. Two readers produce a parser differential.
8. Reader build digest or profile digest is malformed.
9. Reader paths share an undeclared library.
10. An independence assessment omits an observed shared dependency.
11. An unrun profile remains NOT_EVALUATED.
12. A missing representation-information item remains INCOMPLETE.
13. A migration destination matches bytes but loses an essential property.
14. A human-only property is unreviewed and therefore cannot pass.

The Rust kernel and an independently implemented oracle must agree on every frozen case. Synthetic fixtures qualify only the contract and evaluator logic, not the truth of any measurement.

## 9. Research extensions and likely breakthrough

The more ambitious research direction is **preservation objective coverage under uncertainty**:

- Build a graph from essential properties to representation information, readers, runtime dependencies, standards validators, expected references and human reviewers.
- Compute which preservation objectives become untestable when a dependency disappears.
- Identify minimal sets of dependencies/readers whose loss destroys a declared recovery capability.
- Use those cut sets to inform Preservation Watch alerts and robust intervention planning.
- Use Symthaea to discover candidate properties, format transformations and adversarial mutations, but never let candidate generation certify its own outputs.
- Use Mycelix for authority, provenance, external independence/cut-set assessment and immutable evidence claims.
- Use Symtropy for deterministic evaluation, runtime/environment observation and reproducible trial receipts.
- Require independent evaluators for acceptance.

This creates a direct connection between semantic recovery and intervention planning: a missing font, decoder, schema or reader is no longer a vague risk. It is a named dependency that threatens specific preservation objectives and can be tied to a measured recovery exercise or a proposed intervention.

## 10. Evidence ceiling

A semantic PASS is conditional on the exact profile, object digest, reader receipts/builds, dependency inventory, independence assessment and supplied observations. The receipt carries exact IDs and digest references back to these inputs and their property-level observations, but this crate does not authenticate the referenced bytes, signatures, issuers or truth of any measurement. It does not prove universal understandability, human meaning, accessibility, legal authenticity, physical media reliability or future availability. It does not authorize a migration, overwrite or source deletion.

A successful Rust/schema/synthetic test run qualifies only the software contract against the frozen corpus. A real preservation claim requires independently controlled readers, real objects, calibrated/recorded environments, a blind recovery challenge, human adjudication where required, and separately accepted bitstream/authenticity/offline evidence.
