# South Africa applicability research — Culina Reference Kitchen

**Research cut:** 17 December 2026  
**Initial jurisdictional context:** Johannesburg, Gauteng, South Africa  
**Status:** evidence-led applicability register draft; not a legal opinion or compliance determination.  
**Tracking:** [CULINA-SA-REGULATORY-APPLICABILITY-001 #8194](https://github.com/Luminous-Dynamics/symtropy/issues/8194)  
**Parent:** [CULINA-REFERENCE-KITCHEN-001 #8183](https://github.com/Luminous-Dynamics/symtropy/issues/8183)

## 1. Why the regulatory boundary needs separate classes

"Kitchen compliance" is not a single property. A residential kitchen, an unoccupied research test cell, a consented human-research pilot, a commercial food premises, and a product being imported or sold can trigger different legal and technical obligations.

This register keeps these classes separate. It does not infer that a household is a commercial food premise, that a research prototype is exempt from electrical/building/fire rules, or that an imported product's Letter of Authority approves its fixed electrical installation.

## 2. Initial source ledger

| Domain | Initial instrument / source | What is verified at this research cut | What remains to be verified |
|---|---|---|---|
| Building ventilation | National Building Regulations and Building Standards Act 103 of 1977; Regulation O1; SANS 10400-O | Regulation O1 requires lighting and ventilation appropriate to the room's use; compliance with SANS 10400-O is a deemed-to-satisfy route. The accessible SANS 10400-O text identifies itself as **2011 Edition 3** and includes natural/artificial ventilation requirements and a competent-person rational-design route. | Current SABS edition, amendments and status; municipal application; occupancy classification; exact ventilation route for a selected room and use. Do not treat the 2011 accessible PDF as proof it remains the latest edition. |
| Fire protection | National Building Regulations Part T; SANS 10400-T | A later text identifies **SANS 10400-T:2024 Edition 5.1, Amendment 1**. Clause 4.43 is titled "Air-conditioning systems and artificial ventilation systems". | Obtain the licensed current SABS text; qualified fire/building review of hood, duct materials, fire stopping, penetrations, compartmentation, controls and interaction with fire/smoke systems. |
| Fixed electrical installation | OHS Act Electrical Installation Regulations, 2009; SANS 10142-1 | Regulation 5 refers to SANS 10142-1 or an updated revision for the defined electrical installation and requires registered-person control. The referenced boundary is the fixed electrical installation, not every aspect of appliance product design. | Current consolidated regulations and exact incorporated SANS revision; supply characteristics, load calculation, circuit protection, earthing, isolation, installation certificate and registered-person evidence for the actual site. |
| Appliance product conformity | NRCS compulsory specification VC 8055 and applicable product standards; NRCS Letter of Authority process | NRCS's electrotechnical LOA procedure describes LOAs for products in scope before importation/sale and lists household and commercial kitchen appliances among examples under VC 8055 / SANS IEC 60335 families. | Verify current VC 8055 scope, amendments, exact product family/part/edition, product classification, accepted evidence route and current LOA process for every exact SKU/configuration. |
| Food premises | Foodstuffs, Cosmetics and Disinfectants Act 54 of 1972; R638, Government Gazette 41730 (22 June 2018) | R638 defines "food premises" broadly and Regulation 3 provides a local-authority Certificate of Acceptability process for covered food premises. The regulations include requirements addressing premises, equipment, contamination and food handling. | Competent Environmental Health Practitioner must determine whether the proposed activity and exact premises are within scope, and any COA conditions. Do not assume identical treatment of private household, unoccupied research cell, pilot kitchen and food business. |
| Local authority | City of Johannesburg / selected local authority | National instruments do not establish that a particular property, building use, alteration, service connection or food-business operation has local approval. | Building Control, land use/zoning, Fire Safety, Environmental Health and relevant utility/provider determinations after an actual site and use are selected. |

## 3. Context classification matrix

| Context | Initial applicable domains to assess | Required evidence before any relevant activity | Explicit non-assumption |
|---|---|---|---|
| Ordinary private residential kitchen | Building/occupancy and ventilation; fixed wiring; appliance product safety; fire; water/drainage; resident privacy | Exact building/use classification; current local requirements; registered-person sign-off for electrical installation work; exact appliance product documentation where relevant | Do not automatically classify ordinary household cooking as a commercial food premise or infer commercial COA requirements without authority interpretation. |
| Unoccupied research/test cell (#4531) | Building/site approval; fire; electrical installation and test equipment; occupational health and safety; containment and safe isolation; instrument/metrology | M0 site/hazard review; qualified engineering/fire/electrical review; method-specific measurement plan; equipment and instrument identity; approvals/notifications as determined for the actual facility | "Unoccupied" does not mean unregulated or safe. A simulation or test-cell issue does not authorize construction, procurement, wiring, pressure work or energization. |
| Consented residential research pilot | All applicable residential/site requirements plus ethics, participant consent, privacy, safe operation and withdrawal | Separate ethics/privacy review; informed consent and withdrawal; exact site/equipment admission; monitoring and incident plan | Human study approval is not building, electrical, product or food-premises approval. |
| Commercial food premises | Building/ventilation/fire/electrical; R638 and local COA; applicable water and food-safety controls; business/land-use requirements | Environmental Health Practitioner/local authority determination; applicable COA and conditions; exact food handling, cleaning, storage, potable-water and ventilation evidence | R638 is not reduced to visual cleanliness or an appliance-cycle result; COA scope/conditions are premise- and activity-specific. |
| Product manufacture/import/sale | NRCS compulsory specifications and exact product-family standards; lab/report scope; LOA and other market requirements; product documentation | Exact model, variant, ratings, parts, firmware and supply; exact standard/edition; accepted test report and LOA where applicable; change-control and market-specific file | A product LOA does not certify the site's fixed electrical installation, building ventilation, food-premises COA or real-world performance. |

## 4. Cross-owner implications for Culina

- **#4531 test-cell owner:** site/use classification and professional hazard/design review are prior to any physical setup. This register cannot replace M0/M1.
- **#5894 kitchen metrology:** separate physical measurement validity from legal conformity; instrument calibration does not certify the appliance or installation.
- **#8177 air exposure:** international measurement methods such as ASTM are method comparators only; local building/fire requirements remain independently assessed.
- **#6032 hygiene:** food-contact cleanability and assay evidence do not confer a food-premises COA or prove all regulatory conditions.
- **#2374 culinary experience:** consent and participant autonomy remain independent gates. A participant study is not authorized by the reference profile.
- **#5618/#5621 workcell:** product conformity dossier and regional exact-SKU evidence are distinct from task success or benchmark performance.

## 5. Immediate engineering consequences

1. Keep residential and commercial kitchen tracks separate in the schema and reports.
2. Keep product, fixed installation, room/building, food-premises and human-study claim types separate.
3. Bind every claim to exact product/revision, premises/use, jurisdiction, instrument edition/amendment, method, authority and supporting evidence.
4. Unknown or unresolved safety-critical applicability must remain blocked/indeterminate; it cannot be promoted by a generic standards citation.
5. Do not embed copyrighted SANS clauses or distribute copies of standards. Buy/access current licensed standards through [SABS](https://www.sabs.co.za/standards).
6. Record written determinations from competent local authorities only after the site and planned use are known.

## 6. Source references

- [South African Government — R638 food premises regulations](https://www.gov.za/documents/notices/foodstuffs-cosmetics-and-disinfectants-act-regulations-general-hygiene-0) — official Gazette attachment; Regulation 3 establishes the local-authority COA process.
- [R638 Gazette text mirrored by Ugu District Municipality](https://ugu.gov.za/wp-content/uploads/2024/07/Regulation-R638-Regulations-governing-general-hygiene-requirements-for-food-premises.pdf) — definitions and COA provisions; consult the Gazette / competent authority for official interpretation.
- [Government Gazette — Electrical Installation Regulations explanatory notes](https://www.gov.za/sites/default/files/gcis_document/201409/35180gen258.pdf) — Regulation 5 notes on SANS 10142-1 or an updated revision and the defined installation boundary.
- [NRCS — Electrotechnical Letter of Authority Administration Procedure](https://www.nrcs.org.za/Documents/Electrotech/LOA%20Admin%20Procedure/LOA%20ADMIN%20Revised%2012_06%20May%202019.pdf) — Issue 12, revised 6 May 2019; VC 8055 / household and commercial appliance examples. This document's date requires a current procedure/scope check.
- [SABS standards catalogue](https://www.sabs.co.za/standards) — source to verify and license current SANS editions.
- [SANS 10400-O accessible edition copy](https://ndlambe.gov.za/wp-content/uploads/2023/05/SANS-10400-PART-O-LIGHT-VENTILATION-1.pdf) — cover identifies 2011 Edition 3; confirm current catalogue status with SABS.
- SANS 10400-T:2024 Edition 5.1 Amendment 1 was identified in an accessible institutional catalogue extract; obtain the licensed edition and verify its current status with SABS before use.

## 7. Claim ceiling

This document is an initial research register, not a legal opinion or compliance matrix signed by a competent person. It does not certify a design, site, appliance, hood, duct, fixed wiring, food premise, human study or test cell. No construction, procurement, modification, energization or occupancy is authorized.
