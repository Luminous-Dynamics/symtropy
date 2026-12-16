# Smartphone comparator panel: repairability, support and ingress

**Source retrieval date:** 16 December 2026  
**Maturity:** current EPREL records, independent teardown-publisher assessments and manufacturer declarations. Not a matched independent laboratory comparison.

## What the current industry actually demonstrates

| Product/reference | Strongest demonstrated reference | Important limitation |
|---|---|---|
| Fairphone 5 | EPREL: 1,300 cycles, 300 drops, IP55, eight-year OS updates, EU repairability class A/index 4.37; iFixit 10/10 repairability | Old model, ended EU placement; iFixit 10/10 and EU index 4.37 are different rubrics |
| Fairphone 6 | EPREL: 1,000 cycles, 300 drops, IP55, eight-year OS updates, EU index 4.16 after correction; iFixit 10/10 | 300-drop, IP55; the 10/10 teardown score is not proof of secure restoration |
| OnePlus Nord 6 | EPREL: 1,600 cycles, IP68 (declared 15 m immersion depth), EU Class A/index 5.00, six-year update availability | Battery is not user-replaceable; 164 drops (Class C); manufacturer separately states four Android OS upgrades and six years of security updates |
| Google Pixel 10 | iFixit reports improved screen, battery and charge-port access, with adhesives still obstructing some repairs; production-supported GrapheneOS baseline | Battery access and service steps must be measured; repairability is not the strongest feature |
| Google Pixel 11 | Manufacturer lists IP68 and seven years of OS/security/Pixel Drop updates | Family-level specification; GrapheneOS experimental in the current captured compatibility state; OEM firmware support is not a whole-component graph commitment |
| Samsung Galaxy S26 | Samsung announces seven OS generations and seven years of security updates | Manufacturer commitment; regional SKUs and component-level firmware responsibilities still need verification |

## Keep scoring systems separate

Three different measures are being used:
1. **EU repairability index/class**: regulation-defined composite including disassembly, fasteners, tools, spare parts, software update duration and repair information.
2. **iFixit repairability score**: independent teardown publisher's 0–10 score, using its own versioned rubric. iFixit states Fairphone 2–6 are the only phones it has given 10/10; it also warns its scorecard changes over time.
3. **Restorability outcomes**: the proposed Luminous benchmark that measures the complete repair attempt denominator and actual functional, secure, data-integrity and return-to-service results.

These must not be averaged or treated as substitute evidence. A phone can score 10/10 on iFixit and still have a failed repair attempt, inaccessible regional parts, an unsupported controller, or an unqualified ingress claim after service.

## What this means for Luminous targets

The first target ladder was not sufficiently ambitious: 1,200–1,500 battery cycles would not exceed the OnePlus Nord 6's current EPREL 1,600-cycle record. The Nord 6 also reveals a useful trade-off: 1,600 cycles, IP68 and a maximum 5.00/5 repairability index, but a non-user-replaceable battery and only 164 repeated drops. Fairphone 5 offers the inverse profile in several dimensions: user-replaceable battery, 1,300 cycles, 300 drops, IP55 and eight years of update availability.

The revised research hypotheses are:
- **Battery:** 1,500 full-equivalent cycles to at least 80% rated capacity; 1,800 stretch.
- **Drops:** 360 standardized drops without defect; 450 stretch.
- **Repairability:** EU Class A with the maximum 5.00/5 EPREL index; separately report iFixit-style teardown observations only if an independent evaluator uses an explicitly versioned rubric. The 5.00/5 index is not evidence of every repair succeeding securely.
- **Ingress:** IP68 only under the exact declared test conditions, and separately requalify each serviced unit under the defined procedure.
- **Software/security:** ten-year device support strategy only when the complete critical component/firmware graph is support-evidenced. Four Android version upgrades plus six years of security updates for OnePlus Nord 6, seven-year OS/security commitments from Google and Samsung, and eight-year Fairphone commitments are useful product baselines but are not component-complete firmware guarantees.
- **Restorability:** improve the fraction of initiated repairs that return a unit to securely verified service, not simply the count of replaceable modules.

These remain hypotheses until a matched physical benchmark is conducted.

## Sources

- Fairphone 5 EPREL record: https://eprel.ec.europa.eu/screen/product/smartphonestable20231669/2378858
- Fairphone 6 EPREL record (corrected supplier information, 15 July 2026): https://eprel.ec.europa.eu/screen/product/smartphonestable20231669/2372958
- iFixit Smartphone Repairability Scores: https://www.ifixit.com/repairability/smartphone-repairability-scores
- iFixit Fairphone device listing: https://www.ifixit.com/Device/Fairphone
- Google Pixel 11 specifications: https://store.google.com/us/product/pixel_11_specs?hl=en-US
- Samsung Galaxy S26 launch/support announcement: https://news.samsung.com/us/samsung-unveils-galaxy-s26-series-most-intuitive-galaxy-ai-phone-yet/
- OnePlus Nord 6 EPREL record 2708774: https://eprel.ec.europa.eu/screen/product/smartphonestable20231669/2708774
- OnePlus Nord 6 manufacturer support/specification page: https://www.oneplus.com/global/nord-6
- EU smartphone ecodesign Regulation 2023/1670: https://eur-lex.europa.eu/eli/reg/2023/1670/2025-06-20/eng

## Claim ceiling

This source panel does not independently measure product reliability or repair-time distributions. Manufacturer specifications and registry entries remain declarations; iFixit scores remain an independent publisher's rubric, not certification or an assurance of secure repair.
