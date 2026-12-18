# LAPD-001 Digital Calibration Certificate (DCC) Profile v0.1

**Status:** proposed interchange and assurance profile; not a DCC implementation, accreditation decision, or validated XML-signature verifier.  
**Owner work package:** #8256 · **Interoperability:** #8245 · **Evidence adapter:** #8238

## 1. Why this belongs in LAPD

Calibration certificates are currently often treated as attachments whose values are transcribed into configuration spreadsheets or test reports. That loses machine-readable identity, uncertainty, provenance and applicability information.

PTB's Digital Calibration Certificate (DCC) provides a standards-based XML structure for exchanging calibration information. Its high-level structure includes administrative data and measurement results as mandatory content, with comments, documents and digital signatures/seals represented as additional elements under the schema. The XSD and domain vocabularies still require measurement-community conventions.

LAPD should preserve the original certificate and use a bounded, versioned extraction profile. It must not assume that DCC XML validity proves a valid signature, a laboratory's accreditation scope, or that the calibration is applicable to a particular sensor channel and acquisition interval.

## 2. Version policy as of 18 December 2026

The official PTB DCC tag list distinguishes:

- **v3.3.0** — latest stable release shown in the tag list.
- **v3.4.0-rc.3** — latest pre-release tag shown, dated 23 September 2026. It is a release candidate for testing and feedback, not a final stable release.

PTB's DKD-E 6-1 report (June 2026) used v3.4.0-rc.2 as the version current when that report was prepared, and advises users to consult the continuously updated schema. This illustrates why LAPD must pin each validation to an exact XSD artifact and never infer the schema version from a certificate's visible text alone.

**Proposed policy**
1. Use v3.3.0 as the initial stable interoperability profile.
2. Test v3.4.0-rc.3 in a separate experimental lane.
3. Do not accept a release-candidate certificate into a production/mission claim unless the contract explicitly authorizes that profile and the exact XSD, mapping rules and review state are pinned.
4. Historical replay must use the exact schema and mapping version originally applied. Never silently upgrade old certificates to the newest XSD.
5. Record the XSD URI, release/tag, immutable Git commit, verified byte digest, namespace, declared schemaVersion and full imported XSD dependency closure. Schema version string alone is not enough. The source-lock artefacts pin PTB DCC v3.3.0 to commit `8ee2c2ba3fa6fb9a72fe76d7d4c03d385d2afa43` and v3.4.0-rc.3 to `f7674a4e60e899ed395baf7b6856ae45bb9cd8b4`; their XSD bytes are not yet materialized or hashed.

Machine-readable lock: `LAPD_001_DCC_SCHEMA_SOURCE_LOCK_V0_1.json` and its schema. The stable v3.3.0 XSD imports the SI Format schema v2.2.1 and the XMLDSig core schema; those imported resources must also be pinned locally before offline validation. Official source: https://gitlab.com/ptb/dcc/xsd-dcc/-/tags

## 3. Five separate assurance decisions

| Decision | Evidence required | What a pass does not prove |
|---|---|---|
| XML/XSD conformance | Well-formed XML, exact pinned XSD, namespace/schemaVersion, domain profile | Signer identity, accreditation, calibration accuracy or sensor applicability |
| Byte identity | Original XML bytes, byte count and SHA-256, immutable artifact reference, and an independent byte-verification receipt | Authenticity; a digest only identifies bytes |
| Signature and issuer authenticity | XMLDSig/seal validation, trusted certificate chain, key usage, validity/revocation, signed-reference coverage and trust policy | Accreditation scope or calibration performance |
| Laboratory competence | Accreditation body and certificate, schedule/version, measurand, method, range, uncertainty and validity at relevant date | Applicability to the LAPD instrument/channel |
| LAPD applicability | Physical instrument serial, channel, measurand, unit, range, method, calibration dates, environment and uncertainty propagation | Flight qualification or mission readiness |

Do not collapse these decisions into one boolean called `valid`. Keep outcomes such as VALID, INVALID, UNKNOWN, UNSUPPORTED_VERSION, UNAUTHENTICATED, OUT_OF_SCOPE, NOT_APPLICABLE and STALE distinct.

A DCC that has no signature element may still be XSD-conformant where the XSD makes that element optional. It must not therefore be reported as digitally authenticated. A valid XMLDSig signature also does not prove the signer is authorized by the relevant accreditation policy.

## 4. LAPD extraction and binding profile

The companion JSON Schema `LAPD_001_DCC_CERTIFICATE_REFERENCE_SCHEMA_V0_1.json` defines the reference metadata to attach to a calibration record once a DCC parser is implemented.

Required preserved material:
- Original signed or unsigned DCC XML bytes, unchanged, plus declared/observed byte count and SHA-256 with an explicit VERIFIED/MISMATCH/NOT_CHECKED receipt.
- Exact XSD package and digest used for validation.
- DCC version, namespace and schemaVersion.
- Certificate ID, laboratory identity, responsible person/signer metadata and calibration date.
- Instrument/item identity and any channel or sensor-specific identifiers.
- Measurand, unit, measurement results, range, uncertainty and coverage information.
- Environmental/influence conditions, method, statements and deviations when present.
- Signature verification receipt and trust-store/policy version, if signature verification is performed.
- Accreditation schedule snapshot and the exact scope decision, if accreditation is claimed.
- Mapping profile ID/version and canonical extraction receipt.

The normalized LAPD binding must explicitly match:
- article instrument serial and revision;
- sensor/channel ID;
- measurand identity and unit;
- calibration range and acquisition values;
- calibration effective/expiry interval over the entire acquisition period;
- calibration method and reference chain;
- stated uncertainty, coverage factor/probability and any covariance or correlation assumptions;
- laboratory schedule scope and signer/issuer authority.

Where DCC does not represent a required LAPD concept, preserve the original certificate and mark the LAPD field as unavailable or supplied by a separately identified source. Do not infer a missing field from a PDF rendering or a vendor name.

## 5. Semantic discipline

DCC is quantity-agnostic at the top-level schema, while measurement-result structures and refType vocabularies need domain-specific conventions. The DKD good-practice guidance explicitly warns that unrestricted schema flexibility can weaken machine interpretability.

For each LAPD measurand community, define a mapping registry:
- DCC refType or vocabulary identifier;
- exact term and version;
- canonical LAPD measurand/unit;
- allowed conversions and uncertainty propagation;
- unknown/ambiguous term disposition;
- mapping owner and review date.

Unknown units, refTypes, measurand mappings or uncertainty semantics must not be silently coerced. A mapping update is a dependency change and may require requalification.

## 6. Signature, trust and accreditation

The XML signature layer must verify the signature over the exact original bytes/canonicalized XML according to XMLDSig rules, not merely detect the presence of a Signature element. The verification result must bind the XML canonicalization method, reference URI coverage, signer certificate, trust chain, key usage, validity and revocation evidence, and verification policy.

Accreditation is a separate evidence chain. For South African providers, verify the current SANAS schedule and its exact measurand, range, method and uncertainty scope. Accreditation of a laboratory does not automatically cover every measurement service, range or subcontracted activity it offers.

A calibration certificate can be correctly signed by a person and still be outside the laboratory's accredited scope; it can be within scope yet not applicable to the particular LAPD sensor or time interval.

## 7. Benchmark additions

Build a DCC-specific corpus only after the selected instrument/measurand and a legitimate certificate profile are available.

**Positive controls**
- stable-version DCC with correct item, channel, range, dates, units and uncertainty;
- correctly signed DCC from an authorized signer;
- unsigned but XSD-conformant DCC whose status remains UNAUTHENTICATED;
- supported domain mapping with an explicit unit conversion and propagated uncertainty;
- exact historical replay with the original XSD/mapping profile.

**Negative controls**
- unknown schema version, wrong namespace or unsupported RC;
- malformed XML or XSD-invalid certificate;
- altered bytes after receipt;
- missing or invalid signature presented as authenticated;
- expired or mid-acquisition expiry;
- wrong instrument serial/channel or measurand;
- unit/refType mismatch or unknown mapping;
- calibration range not covering the observed value;
- signer revoked, wrong key usage or untrusted chain;
- laboratory accreditation schedule out of scope or expired;
- uncertainty missing/ambiguous or silently converted;
- historical replay using the latest XSD rather than the pinned historical XSD.

**Targets**
- 100% detection of malformed/unsupported schemas and altered bytes;
- 100% detection of invalid/missing signature controls where authentication is claimed;
- zero silent semantic coercions;
- 100% exact item/channel/measurand/range/time applicability;
- byte-identical preservation of the original DCC artifact;
- deterministic extraction for the same XSD, mapping profile and XML bytes;
- historical replay reproduces the original validation decision using the pinned schema and mapping release.

Measure XML parse/XSD validation latency, signature-verification latency, extraction coverage, semantic loss, ambiguous mappings, manual repair time and independent reviewer agreement separately.

## 8. Evidence and limitations

Recent metrology work demonstrates the value of machine-readable certificate exchange but does not establish aerospace-specific DCC compliance:
- NIST reported an international blind comparison of three tabletop Kibble balances. Data exchange used DCCs and automated evaluation enabled reproducible comparison of results across three institutes.
- A 29 October 2026 paper demonstrated DCC plus Digital Metrological Expert evaluation for a simulated gauge-block interlaboratory comparison using artificial measurement results. This is proof of principle, not production validation for aerospace sensors.
- PTB's DCC schema and DKD expert reports provide a practical starting point, but the DCC implementation must be tested against the exact version and domain profile actually selected.

No DCC XML parsing, XSD validation, byte verification, XMLDSig verification, SANAS-scope verification or calibration-certificate authenticity test has been performed in LAPD v0.1. The new profile is a design contract and research package only.
