# Living Garden Compiler — Deterministic Feasibility Engine v0.1

Status: prototype specification.

## 1. Purpose

The feasibility engine answers a narrow question before layout optimization:

**Given a plant candidate, intended use, garden zone, and recorded evidence gates, may this candidate enter a generated layout, remain conditional, or be blocked?**

It does not predict growth, yield, plant health, medicinal effect, or legal compliance autonomously. It evaluates supplied evidence states.

## 2. Separation of decisions

There are two separate outputs:

1. **Design eligibility** — whether a plant can be included as a candidate for a physical layout.
2. **Edible-harvest qualification** — whether harvest for consumption can be marked qualified.

A plant may be eligible as ornamental or habitat planting while an edible-harvest gate remains blocked. A botanical-study plant may be recorded without being assigned any therapeutic use.

## 3. Decision states

### Design eligibility
- ELIGIBLE: botanical identity and legal status are verified permitted, and all site/space fit gates pass.
- CONDITIONAL: identity and legal status are verified permitted, no site-fit gate is failed, but one or more site/space facts remain unassessed.
- BLOCKED: identity is failed/unassessed, legal status is prohibited/unassessed, or any explicit site/space mismatch is recorded.

The strict identity/legal block avoids turning an unknown taxon or unreviewed species into a planting recommendation. Unknown site performance can remain a conditional candidate for further assessment, not an automatic planting instruction.

### Edible-harvest qualification
- QUALIFIED: intended use is food or culinary; design eligibility is ELIGIBLE; botanical identity, edible species/use/part verification, soil qualification, irrigation-water qualification and harvest-hygiene qualification all pass.
- BLOCKED: any required gate is failed, conditional, missing or unassessed.
- NOT_APPLICABLE: intended use is ornamental or botanical study.

This is an evidence workflow state, not a statutory food-safety certification.

## 4. Required evidence gates

- identity;
- legal species status;
- light fit;
- frost / temperature fit;
- water fit;
- soil / drainage fit;
- mature size / space fit;
- soil contaminant review for edible harvest;
- irrigation-water review for edible harvest;
- edible-species/use/part verification (the species and harvested part must be documented as food or culinary use);\n- harvest hygiene review for edible harvest.

The engine receives PASS / FAIL / UNASSESSED from qualified sources or explicit site observations. It does not infer these statuses from a species name or generic climate label.

## 5. Explicit abstention

A missing plant requirement does not mean "tolerant." A missing soil test does not mean "clean." An unavailable legal status does not mean "allowed." An unmeasured irrigation value does not mean zero.

The engine returns CONDITIONAL or BLOCKED, with reason codes, instead of silently filling missing values.

## 6. Why this is intentionally not a full optimizer yet

The correct development order is:
1. schema and hard-gate semantics;
2. deterministic evaluator;
3. synthetic unit fixtures;
4. rule-based candidate filtering and spatial feasibility;
5. small exact optimization fixtures;
6. heuristic / evolutionary optimization;
7. field validation.

This avoids optimizing an invalid or unsafe candidate set.

## 7. Acceptance tests

- Unknown identity blocks design eligibility.
- Unknown or prohibited legal status blocks design eligibility.
- Any explicit site or space mismatch blocks design eligibility.
- Unknown site fit yields CONDITIONAL only if identity and legal status pass and no explicit mismatch exists.
- Food and culinary harvest remain blocked unless species/use/part, soil, irrigation-water and harvest-hygiene gates all pass.
- Ornamental/botanical-study use returns NOT_APPLICABLE for edible harvest.
- Reason codes identify every blocking or unresolved gate.
- Deterministic input produces deterministic output; no random scores or hidden plant assumptions.
\n\n## 8. Additional edible-use gate\n\nThe engine requires a distinct PASS for the intended edible species, plant part and use. A verified plant identity alone is insufficient: an identified species may have parts that are unsuitable for food or may require specific preparation. The engine does not infer edibility from a common name, family, traditional-use record or visual similarity.\n