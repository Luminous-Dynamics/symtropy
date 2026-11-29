import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

const args = process.argv.slice(2);
if (args.length !== 2) {
  throw new Error("usage: dependency_adequacy_reference.mjs <corpus.json> <rust-receipt.json>");
}
const corpus = JSON.parse(readFileSync(args[0], "utf8"));
const receipt = JSON.parse(readFileSync(args[1], "utf8"));
assert.equal(corpus.schema, "luminous.orbital-dependency-adequacy.corpus.v0.1");
assert.equal(corpus.claim_ceiling, "synthetic-independent-dependency-grammar-adequacy-only");
assert.equal(receipt.receipt_schema, "luminous.orbital-dependency-adequacy.receipt.v0.1");
assert.equal(receipt.result, "pass");
assert.equal(receipt.authority_granted, false);

function edgeKey(edge) { return edge.from_node_id + "\u0000" + edge.to_node_id; }
function sha256(bytes) { return createHash("sha256").update(bytes).digest("hex"); }
function updateField(hash, value) {
  const bytes = Buffer.from(value, "utf8");
  const length = Buffer.alloc(8);
  length.writeBigUInt64BE(BigInt(bytes.length));
  hash.update(length);
  hash.update(bytes);
}
function updateCount(hash, count) {
  const bytes = Buffer.alloc(8);
  bytes.writeBigUInt64BE(BigInt(count));
  hash.update(bytes);
}
function edgeDigest(edge) {
  const hash = createHash("sha256");
  hash.update(Buffer.from("LUMINOUS-DEPENDENCY-ADEQUACY-EDGE-V1\0", "utf8"));
  updateField(hash, edge.from_node_id);
  updateField(hash, edge.to_node_id);
  return hash.digest("hex");
}
function edgeSetDigest(domain, scope, edges) {
  const hash = createHash("sha256");
  hash.update(Buffer.from(domain, "utf8"));
  updateField(hash, scope);
  const ordered = edges.slice().sort((a, b) =>
    a.from_node_id.localeCompare(b.from_node_id)
      || a.to_node_id.localeCompare(b.to_node_id));
  updateCount(hash, ordered.length);
  for (const edge of ordered) {
    updateField(hash, edge.from_node_id);
    updateField(hash, edge.to_node_id);
  }
  return hash.digest("hex");
}
function composedGraphDigest(testCase) {
  const hash = createHash("sha256");
  hash.update(Buffer.from("LUMINOUS-DEPENDENCY-ADEQUACY-COMPOSED-GRAPH-V1\0", "utf8"));
  updateField(hash, testCase.graph_scope_sha256);
  const nodes = testCase.nodes.slice().sort((a, b) => a.node_id.localeCompare(b.node_id));
  updateCount(hash, nodes.length);
  for (const node of nodes) {
    updateField(hash, node.node_id);
    updateField(hash, node.node_kind);
    updateField(hash, node.subject_id);
    updateField(hash, node.scope_sha256);
  }
  const edges = testCase.composed_edges.slice().sort((a, b) =>
    a.from_node_id.localeCompare(b.from_node_id)
      || a.to_node_id.localeCompare(b.to_node_id));
  updateCount(hash, edges.length);
  for (const edge of edges) {
    updateField(hash, edge.from_node_id);
    updateField(hash, edge.to_node_id);
  }
  return hash.digest("hex");
}
function independentGrammarDigest(testCase) {
  const hash = createHash("sha256");
  hash.update(Buffer.from("LUMINOUS-DEPENDENCY-ADEQUACY-INDEPENDENT-GRAMMAR-V1\0", "utf8"));
  updateField(hash, testCase.graph_scope_sha256);
  const rules = testCase.independent_requirements.slice()
    .sort((a, b) => a.requirement_id.localeCompare(b.requirement_id));
  updateCount(hash, rules.length);
  for (const rule of rules) {
    for (const field of [
      "requirement_id", "rule_id",
      "producer_kind", "producer_subject_id", "producer_scope_sha256",
      "consumer_kind", "consumer_subject_id", "consumer_scope_sha256"
    ]) updateField(hash, rule[field]);
  }
  return hash.digest("hex");
}
function sorted(values) { return values.slice().sort(); }

function evaluateCase(testCase) {
  assert.equal(
    edgeSetDigest("LUMINOUS-DEPENDENCY-ADEQUACY-PRODUCER-EDGES-V1\0", testCase.graph_scope_sha256, testCase.producer_manifest_edges),
    testCase.producer_manifest_sha256,
    testCase.case_id + ": producer edge-manifest digest"
  );
  assert.equal(
    edgeSetDigest("LUMINOUS-DEPENDENCY-ADEQUACY-CONSUMER-EDGES-V1\0", testCase.graph_scope_sha256, testCase.consumer_manifest_edges),
    testCase.consumer_manifest_sha256,
    testCase.case_id + ": consumer edge-manifest digest"
  );
  assert.equal(composedGraphDigest(testCase), testCase.composed_graph_sha256, testCase.case_id + ": composed graph digest");
  assert.equal(independentGrammarDigest(testCase), testCase.independent_grammar_sha256, testCase.case_id + ": independent grammar digest");
  const requirementIds = new Set();
  const requiredEdges = new Map();
  const resolutions = [];
  const ambiguous = [];
  const unavailable = [];
  for (const rule of testCase.independent_requirements) {
    assert(!requirementIds.has(rule.requirement_id), "duplicate requirement ID");
    requirementIds.add(rule.requirement_id);
    const producers = testCase.nodes.filter((node) =>
      node.node_kind === rule.producer_kind &&
      node.subject_id === rule.producer_subject_id &&
      node.scope_sha256 === rule.producer_scope_sha256);
    const consumers = testCase.nodes.filter((node) =>
      node.node_kind === rule.consumer_kind &&
      node.subject_id === rule.consumer_subject_id &&
      node.scope_sha256 === rule.consumer_scope_sha256);
    if (producers.length > 1 || consumers.length > 1) {
      ambiguous.push(rule.requirement_id);
      resolutions.push({
        requirement_id: rule.requirement_id,
        producer_node_id: producers.length ? producers[0].node_id : null,
        consumer_node_id: consumers.length ? consumers[0].node_id : null,
        status: "AMBIGUOUS_ENDPOINT"
      });
    } else if (producers.length === 0 || consumers.length === 0) {
      unavailable.push(rule.requirement_id);
      resolutions.push({
        requirement_id: rule.requirement_id,
        producer_node_id: null,
        consumer_node_id: consumers.length ? consumers[0].node_id : null,
        status: "REQUIRED_ENDPOINT_UNAVAILABLE"
      });
    } else {
      const edge = { from_node_id: producers[0].node_id, to_node_id: consumers[0].node_id };
      const key = edgeKey(edge);
      assert(!requiredEdges.has(key), "duplicate independently required edge");
      requiredEdges.set(key, edge);
      resolutions.push({
        requirement_id: rule.requirement_id,
        producer_node_id: producers[0].node_id,
        consumer_node_id: consumers[0].node_id,
        status: "RESOLVED"
      });
    }
  }
  const producerEdges = new Set(testCase.producer_manifest_edges.map(edgeKey));
  const consumerEdges = new Set(testCase.consumer_manifest_edges.map(edgeKey));
  const composedEdges = new Set(testCase.composed_edges.map(edgeKey));
  const missing = Array.from(requiredEdges.entries())
    .filter((entry) => !composedEdges.has(entry[0]))
    .map((entry) => entry[1]);
  const common = missing.filter((edge) => {
    const key = edgeKey(edge);
    return !producerEdges.has(key) && !consumerEdges.has(key) && !composedEdges.has(key);
  });
  const extra = ambiguous.length === 0 && unavailable.length === 0
    ? testCase.composed_edges.filter((edge) => !requiredEdges.has(edgeKey(edge)))
    : [];
  const coveredRoots = new Set(resolutions
    .map((resolution) => resolution.consumer_node_id)
    .filter((id) => id !== null));
  const uncoveredRoots = testCase.required_root_node_ids.filter((root) => !coveredRoots.has(root));
  let status;
  if (ambiguous.length || uncoveredRoots.length) status = "dependency_model_inadequate";
  else if (unavailable.length) status = "dependency_source_unavailable";
  else if (common.length) status = "common_mode_dependency_omission";
  else if (missing.length) status = "missing_dependency_edge";
  else status = "graph_complete_within_declared_grammar";
  const missingIds = sorted(missing.map(edgeDigest));
  const commonIds = sorted(common.map(edgeDigest));
  const extraIds = sorted(extra.map(edgeDigest));
  const ambiguousIds = sorted(ambiguous);
  const unavailableIds = sorted(unavailable);
  const uncoveredRootIds = sorted(uncoveredRoots);
  resolutions.sort((a, b) => a.requirement_id.localeCompare(b.requirement_id));
  const expectedMissing = sorted(testCase.expected_missing_edges.map(edgeKey));
  const expectedCommon = sorted(testCase.expected_common_mode_edges.map(edgeKey));
  const expectedExtra = sorted(testCase.expected_extra_composed_edges.map(edgeKey));
  const expectedMatch =
    status === testCase.expected_status &&
    JSON.stringify(sorted(missing.map(edgeKey))) === JSON.stringify(expectedMissing) &&
    JSON.stringify(sorted(common.map(edgeKey))) === JSON.stringify(expectedCommon) &&
    JSON.stringify(sorted(extra.map(edgeKey))) === JSON.stringify(expectedExtra) &&
    JSON.stringify(ambiguousIds) === JSON.stringify(sorted(testCase.expected_ambiguous_requirement_ids)) &&
    JSON.stringify(unavailableIds) === JSON.stringify(sorted(testCase.expected_unavailable_requirement_ids)) &&
    JSON.stringify(uncoveredRootIds) === JSON.stringify(sorted(testCase.expected_uncovered_required_root_node_ids));
  return {
    case_id: testCase.case_id,
    status,
    node_count: testCase.nodes.length,
    composed_edge_count: testCase.composed_edges.length,
    independently_required_edge_count: requiredEdges.size,
    missing_edge_ids: missingIds,
    common_mode_missing_edge_ids: commonIds,
    extra_composed_edge_ids: extraIds,
    ambiguous_requirement_ids: ambiguousIds,
    unavailable_requirement_ids: unavailableIds,
    uncovered_required_root_node_ids: uncoveredRootIds,
    resolutions,
    authority_granted: false,
    expected_result_matched: expectedMatch
  };
}

const expected = corpus.cases.map(evaluateCase).sort((a, b) => a.case_id.localeCompare(b.case_id));
const actual = receipt.evaluation.cases;
assert.equal(actual.length, expected.length);
for (let index = 0; index < expected.length; index += 1) {
  const got = actual[index];
  const want = expected[index];
  for (const field of [
    "case_id", "status", "node_count", "composed_edge_count",
    "independently_required_edge_count", "missing_edge_ids",
    "common_mode_missing_edge_ids", "extra_composed_edge_ids",
    "ambiguous_requirement_ids", "unavailable_requirement_ids",
    "uncovered_required_root_node_ids", "resolutions", "authority_granted",
    "expected_result_matched"
  ]) {
    assert.deepEqual(got[field], want[field], want.case_id + ": " + field);
  }
}
const count = (status) => expected.filter((item) => item.status === status).length;
const sum = (field) => expected.reduce((total, item) => total + item[field].length, 0);
const summary = receipt.evaluation.summary;
assert.equal(summary.case_count, expected.length);
assert.equal(summary.graph_complete_cases, count("graph_complete_within_declared_grammar"));
assert.equal(summary.missing_edge_cases, count("missing_dependency_edge"));
assert.equal(summary.common_mode_omission_cases, count("common_mode_dependency_omission"));
assert.equal(summary.dependency_model_inadequate_cases, count("dependency_model_inadequate"));
assert.equal(summary.dependency_source_unavailable_cases, count("dependency_source_unavailable"));
assert.equal(summary.missing_edges, sum("missing_edge_ids"));
assert.equal(summary.common_mode_missing_edges, sum("common_mode_missing_edge_ids"));
assert.equal(summary.extra_composed_edges, sum("extra_composed_edge_ids"));
assert.equal(summary.ambiguous_requirements, sum("ambiguous_requirement_ids"));
assert.equal(summary.unavailable_requirements, sum("unavailable_requirement_ids"));
assert.equal(summary.uncovered_required_roots, sum("uncovered_required_root_node_ids"));
assert.equal(summary.expected_result_mismatches, 0);
assert.equal(summary.authority_grants, 0);
assert.equal(receipt.evaluation.authority_granted, false);
assert.equal(receipt.fixture_sha256, sha256(readFileSync(args[0])));
console.log(JSON.stringify({
  result: "pass",
  independent_cases: expected.length,
  common_mode_omissions_detected: summary.common_mode_omission_cases,
  expected_result_mismatches: summary.expected_result_mismatches,
  authority_grants: summary.authority_grants
}, null, 2));
