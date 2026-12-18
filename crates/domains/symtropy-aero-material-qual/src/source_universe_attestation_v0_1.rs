// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Source-scoped inventory closure. A positive result is limited to the exact
//! owner/query/projection/exclusion/snapshot/cutoff tuple; it is not global truth.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub const SCHEMA: &str = "AeroSourceUniverseAttestationV0_1";
const CANON: &str = "rust-serde-json-struct-order-v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ReceiptStatus {
    Verified,
    Unverified,
    Failed,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Consistency {
    AtomicSnapshot,
    ContiguousEventLog,
    Unverified,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Cursor {
    Exhausted,
    Open,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Disposition {
    #[serde(rename = "BOUND_FOR_DECLARED_QUERY")]
    BoundForDeclaredQuery,
    #[serde(rename = "INCOMPLETE")]
    Incomplete,
    #[serde(rename = "UNVERIFIED")]
    Unverified,
    #[serde(rename = "OUT_OF_SCOPE")]
    OutOfScope,
    #[serde(rename = "REJECTED")]
    Rejected,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub scope_id: String,
    pub claim_id: String,
    pub owner_namespace: String,
    pub source_system_ref: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub query_commitment_sha256: String,
    pub projection_profile_sha256: String,
    pub exclusion_policy_sha256: String,
    pub as_known_at_unix_ms: u64,
    pub sequence_start_exclusive: u64,
    pub sequence_end_inclusive: u64,
    pub required_consistency: Consistency,
    pub require_independent_reconciliation: bool,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub record_ref: String,
    pub record_sha256: String,
    pub owner_namespace: String,
    pub source_system_ref: String,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub relation_ref: String,
    pub source_sequence: u64,
    pub effective_from_unix_ms: u64,
    pub effective_until_unix_ms: u64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exclusion {
    pub record_ref: String,
    pub source_sequence: u64,
    pub policy_rule_ref: String,
    pub reason_code: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageReceipt {
    pub page_index: u64,
    pub cursor_in_sha256: Option<String>,
    pub cursor_out_sha256: Option<String>,
    pub sequence_start_exclusive: u64,
    pub sequence_end_inclusive: u64,
    pub record_refs: Vec<String>,
    pub page_sha256: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub snapshot_ref: String,
    pub created_at_unix_ms: u64,
    pub sequence_start_exclusive: u64,
    pub sequence_end_inclusive: u64,
    pub sequence_range_contiguous: bool,
    pub consistency: Consistency,
    pub cursor: Cursor,
    pub page_count: u64,
    pub expected_page_count: u64,
    pub pages: Vec<PageReceipt>,
    pub records: Vec<Record>,
    pub exclusions: Vec<Exclusion>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerReceipt {
    pub status: ReceiptStatus,
    pub owner_namespace: String,
    pub source_system_ref: String,
    pub scope_id: String,
    pub claim_id: String,
    pub subject_ref: String,
    pub configuration_ref: String,
    pub query_commitment_sha256: String,
    pub projection_profile_sha256: String,
    pub exclusion_policy_sha256: String,
    pub snapshot_ref: String,
    pub page_manifest_sha256: String,
    pub inventory_manifest_sha256: String,
    pub inventory_root_sha256: String,
    pub exclusion_manifest_sha256: String,
    pub inventory_count: u64,
    pub exclusion_count: u64,
    pub sequence_start_exclusive: u64,
    pub sequence_end_inclusive: u64,
    pub receiver_first_seen_at_unix_ms: u64,
    pub authority_effective_from_unix_ms: u64,
    pub authority_effective_until_unix_ms: u64,
    pub receipt_sha256: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reconciliation {
    pub status: ReceiptStatus,
    pub observer_namespace: String,
    pub source_system_ref: String,
    pub snapshot_ref: String,
    pub query_commitment_sha256: String,
    pub projection_profile_sha256: String,
    pub exclusion_policy_sha256: String,
    pub page_manifest_sha256: String,
    pub inventory_manifest_sha256: String,
    pub exclusion_manifest_sha256: String,
    pub matched_count: u64,
    pub owner_only_count: u64,
    pub observer_only_count: u64,
    pub receiver_first_seen_at_unix_ms: u64,
    pub receipt_sha256: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub schema: String,
    pub scope: Scope,
    pub snapshot: Snapshot,
    pub owner_receipt: OwnerReceipt,
    pub reconciliation: Option<Reconciliation>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub disposition: Disposition,
    pub scope_id: String,
    pub claim_id: String,
    pub owner_namespace: String,
    pub source_system_ref: String,
    pub configuration_ref: String,
    pub snapshot_ref: String,
    pub as_known_at_unix_ms: u64,
    pub query_commitment_sha256: String,
    pub projection_profile_sha256: String,
    pub exclusion_policy_sha256: String,
    pub page_manifest_sha256: String,
    pub inventory_count: u64,
    pub exclusion_count: u64,
    pub inventory_manifest_sha256: String,
    pub inventory_root_sha256: String,
    pub exclusion_manifest_sha256: String,
    pub owner_receipt_sha256: String,
    pub independent_reconciliation_used: bool,
    pub complete_for_declared_query: bool,
    pub global_dependency_universe_proven: bool,
    pub physical_truth_established: bool,
    pub engineering_acceptance_granted: bool,
    pub physical_work_authorized: bool,
    pub assurance_state_mutated: bool,
    pub reason_codes: Vec<String>,
}
#[derive(Serialize)]
struct InventoryManifest<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    scope: &'a Scope,
    snapshot_ref: &'a str,
    records: Vec<&'a Record>,
}
#[derive(Serialize)]
struct ExclusionManifest<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    scope: &'a Scope,
    snapshot_ref: &'a str,
    exclusions: Vec<&'a Exclusion>,
}
#[derive(Serialize)]
struct Leaf<'a> {
    domain: &'static str,
    entry: &'a Record,
}
#[derive(Serialize)]
struct PageBody<'a> {
    page_index: u64,
    cursor_in_sha256: &'a Option<String>,
    cursor_out_sha256: &'a Option<String>,
    sequence_start_exclusive: u64,
    sequence_end_inclusive: u64,
    record_refs: &'a [String],
}
#[derive(Serialize)]
struct PageManifest<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    snapshot_ref: &'a str,
    pages: Vec<&'a PageReceipt>,
}

#[derive(Serialize)]
struct OwnerReceiptBodyV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    status: ReceiptStatus,
    owner_namespace: &'a str,
    source_system_ref: &'a str,
    scope_id: &'a str,
    claim_id: &'a str,
    subject_ref: &'a str,
    configuration_ref: &'a str,
    query_commitment_sha256: &'a str,
    projection_profile_sha256: &'a str,
    exclusion_policy_sha256: &'a str,
    snapshot_ref: &'a str,
    page_manifest_sha256: &'a str,
    inventory_manifest_sha256: &'a str,
    inventory_root_sha256: &'a str,
    exclusion_manifest_sha256: &'a str,
    inventory_count: u64,
    exclusion_count: u64,
    sequence_start_exclusive: u64,
    sequence_end_inclusive: u64,
    receiver_first_seen_at_unix_ms: u64,
    authority_effective_from_unix_ms: u64,
    authority_effective_until_unix_ms: u64,
}
#[derive(Serialize)]
struct ReconciliationBodyV0_1<'a> {
    schema: &'static str,
    canonicalization_profile: &'static str,
    status: ReceiptStatus,
    observer_namespace: &'a str,
    source_system_ref: &'a str,
    snapshot_ref: &'a str,
    query_commitment_sha256: &'a str,
    projection_profile_sha256: &'a str,
    exclusion_policy_sha256: &'a str,
    page_manifest_sha256: &'a str,
    inventory_manifest_sha256: &'a str,
    exclusion_manifest_sha256: &'a str,
    matched_count: u64,
    owner_only_count: u64,
    observer_only_count: u64,
    receiver_first_seen_at_unix_ms: u64,
}
fn digest(bytes: &[u8]) -> [u8; 32] {
    let d = Sha256::digest(bytes);
    let mut out = [0; 32];
    out.copy_from_slice(&d);
    out
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn hash<T: Serialize>(v: &T) -> Result<String, String> {
    serde_json::to_vec(v)
        .map(|b| hex(&digest(&b)))
        .map_err(|_| "AERO_SOURCE_UNIVERSE_SERIALIZATION_FAILED".into())
}
fn id(s: &str) -> bool {
    !s.trim().is_empty() && s == s.trim() && s.bytes().all(|b| b.is_ascii_graphic())
}
fn sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn owner_receipt_sha256(receipt: &OwnerReceipt) -> Result<String, String> {
    hash(&OwnerReceiptBodyV0_1 {
        schema: "AeroSourceUniverseOwnerReceiptV0_1",
        canonicalization_profile: CANON,
        status: receipt.status,
        owner_namespace: &receipt.owner_namespace,
        source_system_ref: &receipt.source_system_ref,
        scope_id: &receipt.scope_id,
        claim_id: &receipt.claim_id,
        subject_ref: &receipt.subject_ref,
        configuration_ref: &receipt.configuration_ref,
        query_commitment_sha256: &receipt.query_commitment_sha256,
        projection_profile_sha256: &receipt.projection_profile_sha256,
        exclusion_policy_sha256: &receipt.exclusion_policy_sha256,
        snapshot_ref: &receipt.snapshot_ref,
        page_manifest_sha256: &receipt.page_manifest_sha256,
        inventory_manifest_sha256: &receipt.inventory_manifest_sha256,
        inventory_root_sha256: &receipt.inventory_root_sha256,
        exclusion_manifest_sha256: &receipt.exclusion_manifest_sha256,
        inventory_count: receipt.inventory_count,
        exclusion_count: receipt.exclusion_count,
        sequence_start_exclusive: receipt.sequence_start_exclusive,
        sequence_end_inclusive: receipt.sequence_end_inclusive,
        receiver_first_seen_at_unix_ms: receipt.receiver_first_seen_at_unix_ms,
        authority_effective_from_unix_ms: receipt.authority_effective_from_unix_ms,
        authority_effective_until_unix_ms: receipt.authority_effective_until_unix_ms,
    })
}
pub fn reconciliation_sha256(receipt: &Reconciliation) -> Result<String, String> {
    hash(&ReconciliationBodyV0_1 {
        schema: "AeroSourceUniverseReconciliationV0_1",
        canonicalization_profile: CANON,
        status: receipt.status,
        observer_namespace: &receipt.observer_namespace,
        source_system_ref: &receipt.source_system_ref,
        snapshot_ref: &receipt.snapshot_ref,
        query_commitment_sha256: &receipt.query_commitment_sha256,
        projection_profile_sha256: &receipt.projection_profile_sha256,
        exclusion_policy_sha256: &receipt.exclusion_policy_sha256,
        page_manifest_sha256: &receipt.page_manifest_sha256,
        inventory_manifest_sha256: &receipt.inventory_manifest_sha256,
        exclusion_manifest_sha256: &receipt.exclusion_manifest_sha256,
        matched_count: receipt.matched_count,
        owner_only_count: receipt.owner_only_count,
        observer_only_count: receipt.observer_only_count,
        receiver_first_seen_at_unix_ms: receipt.receiver_first_seen_at_unix_ms,
    })
}
pub fn page_sha256(page: &PageReceipt) -> Result<String, String> {
    hash(&PageBody {
        page_index: page.page_index,
        cursor_in_sha256: &page.cursor_in_sha256,
        cursor_out_sha256: &page.cursor_out_sha256,
        sequence_start_exclusive: page.sequence_start_exclusive,
        sequence_end_inclusive: page.sequence_end_inclusive,
        record_refs: &page.record_refs,
    })
}
pub fn page_manifest(input: &Input) -> Result<String, String> {
    let mut pages = input.snapshot.pages.iter().collect::<Vec<_>>();
    pages.sort_by_key(|page| page.page_index);
    hash(&PageManifest {
        schema: "AeroSourceUniversePageManifestV0_1",
        canonicalization_profile: CANON,
        snapshot_ref: &input.snapshot.snapshot_ref,
        pages,
    })
}
pub fn inventory_manifest(input: &Input) -> Result<String, String> {
    let mut records = input.snapshot.records.iter().collect::<Vec<_>>();
    records.sort_by(|a, b| a.record_ref.cmp(&b.record_ref));
    hash(&InventoryManifest {
        schema: "AeroSourceUniverseInventoryManifestV0_1",
        canonicalization_profile: CANON,
        scope: &input.scope,
        snapshot_ref: &input.snapshot.snapshot_ref,
        records,
    })
}
pub fn exclusion_manifest(input: &Input) -> Result<String, String> {
    let mut exclusions = input.snapshot.exclusions.iter().collect::<Vec<_>>();
    exclusions.sort_by(|a, b| a.record_ref.cmp(&b.record_ref));
    hash(&ExclusionManifest {
        schema: "AeroSourceUniverseExclusionManifestV0_1",
        canonicalization_profile: CANON,
        scope: &input.scope,
        snapshot_ref: &input.snapshot.snapshot_ref,
        exclusions,
    })
}
pub fn merkle_root(records: &[Record]) -> Result<String, String> {
    if records.is_empty() {
        return Ok(hex(&digest(b"AERO_SOURCE_UNIVERSE_EMPTY_V0_1")));
    }
    let mut rows = records.iter().collect::<Vec<_>>();
    rows.sort_by(|a, b| a.record_ref.cmp(&b.record_ref));
    let mut level = Vec::new();
    for row in rows {
        level.push(digest(
            &serde_json::to_vec(&Leaf {
                domain: "AERO_SOURCE_UNIVERSE_LEAF_V0_1",
                entry: row,
            })
            .map_err(|_| "AERO_SOURCE_UNIVERSE_LEAF_SERIALIZATION_FAILED")?,
        ));
    }
    while level.len() > 1 {
        let mut next = Vec::new();
        for pair in level.chunks(2) {
            let right = pair.get(1).unwrap_or(&pair[0]);
            let mut node = b"AERO_SOURCE_UNIVERSE_NODE_V0_1".to_vec();
            node.extend_from_slice(&pair[0]);
            node.extend_from_slice(right);
            next.push(digest(&node));
        }
        level = next;
    }
    Ok(hex(&level[0]))
}
fn initial(i: &Input) -> Assessment {
    Assessment {
        disposition: Disposition::Rejected,
        scope_id: i.scope.scope_id.clone(),
        claim_id: i.scope.claim_id.clone(),
        owner_namespace: i.scope.owner_namespace.clone(),
        source_system_ref: i.scope.source_system_ref.clone(),
        configuration_ref: i.scope.configuration_ref.clone(),
        snapshot_ref: i.snapshot.snapshot_ref.clone(),
        as_known_at_unix_ms: i.scope.as_known_at_unix_ms,
        query_commitment_sha256: i.scope.query_commitment_sha256.clone(),
        projection_profile_sha256: i.scope.projection_profile_sha256.clone(),
        exclusion_policy_sha256: i.scope.exclusion_policy_sha256.clone(),
        page_manifest_sha256: String::new(),
        inventory_count: i.snapshot.records.len() as u64,
        exclusion_count: i.snapshot.exclusions.len() as u64,
        inventory_manifest_sha256: String::new(),
        inventory_root_sha256: String::new(),
        exclusion_manifest_sha256: String::new(),
        owner_receipt_sha256: i.owner_receipt.receipt_sha256.clone(),
        independent_reconciliation_used: i.reconciliation.is_some(),
        complete_for_declared_query: false,
        global_dependency_universe_proven: false,
        physical_truth_established: false,
        engineering_acceptance_granted: false,
        physical_work_authorized: false,
        assurance_state_mutated: false,
        reason_codes: Vec::new(),
    }
}
pub fn evaluate(i: &Input) -> Assessment {
    let mut out = initial(i);
    let s = &i.scope;
    let p = &i.snapshot;
    let r = &i.owner_receipt;
    let (mut bad, mut scope_bad, mut unknown, mut open) = (false, false, false, false);
    let mut reasons = BTreeSet::new();
    if i.schema != SCHEMA {
        bad = true;
        reasons.insert("SCHEMA_MISMATCH".into());
    }
    for value in [
        &s.scope_id,
        &s.claim_id,
        &s.owner_namespace,
        &s.source_system_ref,
        &s.subject_ref,
        &s.configuration_ref,
        &p.snapshot_ref,
    ] {
        if !id(value) {
            bad = true;
            reasons.insert("INVALID_IDENTIFIER".into());
        }
    }
    for value in [
        &s.query_commitment_sha256,
        &s.projection_profile_sha256,
        &s.exclusion_policy_sha256,
        &r.page_manifest_sha256,
        &r.inventory_manifest_sha256,
        &r.inventory_root_sha256,
        &r.exclusion_manifest_sha256,
        &r.receipt_sha256,
    ] {
        if !sha(value) {
            bad = true;
            reasons.insert("INVALID_DIGEST".into());
        }
    }
    if owner_receipt_sha256(r).map_or(true, |expected| expected != r.receipt_sha256) {
        bad = true;
        reasons.insert("OWNER_RECEIPT_COMMITMENT_MISMATCH".into());
    }
    if r.status == ReceiptStatus::Failed {
        bad = true;
        reasons.insert("OWNER_RECEIPT_FAILED".into());
    }
    if r.status == ReceiptStatus::Unverified {
        unknown = true;
        reasons.insert("OWNER_RECEIPT_UNVERIFIED".into());
    }
    if r.owner_namespace != s.owner_namespace
        || r.source_system_ref != s.source_system_ref
        || r.scope_id != s.scope_id
        || r.claim_id != s.claim_id
        || r.subject_ref != s.subject_ref
        || r.configuration_ref != s.configuration_ref
        || r.query_commitment_sha256 != s.query_commitment_sha256
        || r.projection_profile_sha256 != s.projection_profile_sha256
        || r.exclusion_policy_sha256 != s.exclusion_policy_sha256
        || r.snapshot_ref != p.snapshot_ref
    {
        bad = true;
        reasons.insert("OWNER_RECEIPT_SCOPE_MISMATCH".into());
    }
    if p.consistency != s.required_consistency {
        scope_bad = true;
        reasons.insert("CONSISTENCY_MODE_MISMATCH".into());
    }
    if p.consistency == Consistency::Unverified {
        unknown = true;
        reasons.insert("SNAPSHOT_CONSISTENCY_UNVERIFIED".into());
    }
    if p.created_at_unix_ms > s.as_known_at_unix_ms
        || r.receiver_first_seen_at_unix_ms > s.as_known_at_unix_ms
    {
        unknown = true;
        reasons.insert("NOT_KNOWN_AT_CUTOFF".into());
    }
    if !(r.authority_effective_from_unix_ms <= s.as_known_at_unix_ms
        && s.as_known_at_unix_ms < r.authority_effective_until_unix_ms)
    {
        unknown = true;
        reasons.insert("OWNER_AUTHORITY_NOT_EFFECTIVE".into());
    }
    if p.cursor != Cursor::Exhausted
        || p.page_count == 0
        || p.page_count != p.expected_page_count
        || p.pages.len() as u64 != p.page_count
    {
        open = true;
        reasons.insert("ENUMERATION_NOT_CLOSED".into());
    }
    let mut expected_cursor: Option<String> = None;
    let mut expected_sequence = p.sequence_start_exclusive;
    let mut paged_refs = BTreeSet::new();
    for (index, page) in p.pages.iter().enumerate() {
        if page.page_index != index as u64
            || page.cursor_in_sha256 != expected_cursor
            || (index + 1 == p.pages.len() && page.cursor_out_sha256.is_some())
            || (index + 1 < p.pages.len() && page.cursor_out_sha256.is_none())
        {
            open = true;
            reasons.insert("PAGE_CURSOR_CHAIN_NOT_CLOSED".into());
        }
        if page.sequence_start_exclusive != expected_sequence
            || page.sequence_end_inclusive <= page.sequence_start_exclusive
        {
            open = true;
            reasons.insert("PAGE_SEQUENCE_PARTITION_NOT_CLOSED".into());
        }
        if page.cursor_in_sha256.as_ref().is_some_and(|v| !sha(v))
            || page.cursor_out_sha256.as_ref().is_some_and(|v| !sha(v))
        {
            bad = true;
            reasons.insert("PAGE_CURSOR_DIGEST_INVALID".into());
        }
        for ref_id in &page.record_refs {
            if !paged_refs.insert(ref_id.clone()) {
                bad = true;
                reasons.insert("PAGE_RECORD_REFERENCE_DUPLICATED".into());
            }
        }
        let page_commitment_mismatch = match page_sha256(page) {
            Ok(expected) => expected != page.page_sha256,
            Err(_) => true,
        };
        if page_commitment_mismatch {
            bad = true;
            reasons.insert("PAGE_COMMITMENT_MISMATCH".into());
        }
        for record in p
            .records
            .iter()
            .filter(|record| page.record_refs.contains(&record.record_ref))
        {
            if record.source_sequence <= page.sequence_start_exclusive
                || record.source_sequence > page.sequence_end_inclusive
            {
                scope_bad = true;
                reasons.insert("PAGE_RECORD_OUTSIDE_PAGE_SEQUENCE".into());
            }
        }
        expected_cursor = page.cursor_out_sha256.clone();
        expected_sequence = page.sequence_end_inclusive;
    }
    let all_record_refs = p
        .records
        .iter()
        .map(|record| record.record_ref.clone())
        .collect::<BTreeSet<_>>();
    if paged_refs != all_record_refs || expected_sequence != p.sequence_end_inclusive {
        open = true;
        reasons.insert("PAGE_RECORD_PARTITION_NOT_CLOSED".into());
    }
    if !p.sequence_range_contiguous
        || p.sequence_start_exclusive != s.sequence_start_exclusive
        || p.sequence_end_inclusive != s.sequence_end_inclusive
    {
        open = true;
        reasons.insert("SEQUENCE_RANGE_NOT_CLOSED".into());
    }
    if r.sequence_start_exclusive != p.sequence_start_exclusive
        || r.sequence_end_inclusive != p.sequence_end_inclusive
    {
        bad = true;
        reasons.insert("RECEIPT_SEQUENCE_MISMATCH".into());
    }
    let mut refs = BTreeSet::new();
    for x in &p.records {
        if !id(&x.record_ref) || !id(&x.relation_ref) || !sha(&x.record_sha256) {
            bad = true;
            reasons.insert("INVALID_RECORD".into());
        }
        if !refs.insert(x.record_ref.clone()) {
            bad = true;
            reasons.insert("DUPLICATE_RECORD".into());
        }
        if x.owner_namespace != s.owner_namespace
            || x.source_system_ref != s.source_system_ref
            || x.claim_id != s.claim_id
            || x.subject_ref != s.subject_ref
            || x.configuration_ref != s.configuration_ref
        {
            scope_bad = true;
            reasons.insert("RECORD_SCOPE_MISMATCH".into());
        }
        if x.source_sequence <= s.sequence_start_exclusive
            || x.source_sequence > s.sequence_end_inclusive
            || x.effective_from_unix_ms >= x.effective_until_unix_ms
        {
            scope_bad = true;
            reasons.insert("RECORD_OUTSIDE_RANGE".into());
        }
    }
    let mut excluded = BTreeSet::new();
    for x in &p.exclusions {
        if !id(&x.record_ref) || !id(&x.policy_rule_ref) || !id(&x.reason_code) {
            bad = true;
            reasons.insert("INVALID_EXCLUSION".into());
        }
        if !excluded.insert(x.record_ref.clone()) || refs.contains(&x.record_ref) {
            bad = true;
            reasons.insert("DUPLICATE_OR_OVERLAPPING_EXCLUSION".into());
        }
        if x.source_sequence <= s.sequence_start_exclusive
            || x.source_sequence > s.sequence_end_inclusive
        {
            scope_bad = true;
            reasons.insert("EXCLUSION_OUTSIDE_RANGE".into());
        }
    }
    if r.inventory_count != p.records.len() as u64 || r.exclusion_count != p.exclusions.len() as u64
    {
        bad = true;
        reasons.insert("RECEIPT_COUNT_MISMATCH".into());
    }
    match (
        page_manifest(i),
        inventory_manifest(i),
        merkle_root(&p.records),
        exclusion_manifest(i),
    ) {
        (Ok(pages), Ok(a), Ok(b), Ok(c)) => {
            out.page_manifest_sha256 = pages.clone();
            out.inventory_manifest_sha256 = a.clone();
            out.inventory_root_sha256 = b.clone();
            out.exclusion_manifest_sha256 = c.clone();
            if r.page_manifest_sha256 != pages
                || r.inventory_manifest_sha256 != a
                || r.inventory_root_sha256 != b
                || r.exclusion_manifest_sha256 != c
            {
                bad = true;
                reasons.insert("COMMITMENT_MISMATCH".into());
            }
        }
        _ => {
            bad = true;
            reasons.insert("COMMITMENT_SERIALIZATION_FAILED".into());
        }
    }
    if let Some(x) = &i.reconciliation {
        if reconciliation_sha256(x).map_or(true, |expected| expected != x.receipt_sha256) {
            bad = true;
            reasons.insert("RECONCILIATION_COMMITMENT_MISMATCH".into());
        }
        if x.status == ReceiptStatus::Failed {
            bad = true;
            reasons.insert("RECONCILIATION_FAILED".into());
        }
        if x.status == ReceiptStatus::Unverified {
            unknown = true;
            reasons.insert("RECONCILIATION_UNVERIFIED".into());
        }
        if x.observer_namespace == s.owner_namespace
            || x.source_system_ref != s.source_system_ref
            || x.snapshot_ref != p.snapshot_ref
            || x.query_commitment_sha256 != s.query_commitment_sha256
            || x.projection_profile_sha256 != s.projection_profile_sha256
            || x.exclusion_policy_sha256 != s.exclusion_policy_sha256
            || x.page_manifest_sha256 != r.page_manifest_sha256
            || x.inventory_manifest_sha256 != out.inventory_manifest_sha256
            || x.exclusion_manifest_sha256 != out.exclusion_manifest_sha256
            || x.matched_count != p.records.len() as u64
            || x.owner_only_count != 0
            || x.observer_only_count != 0
            || !sha(&x.receipt_sha256)
        {
            bad = true;
            reasons.insert("RECONCILIATION_MISMATCH".into());
        }
        if x.receiver_first_seen_at_unix_ms > s.as_known_at_unix_ms {
            unknown = true;
            reasons.insert("RECONCILIATION_NOT_KNOWN_AT_CUTOFF".into());
        }
    } else if s.require_independent_reconciliation {
        open = true;
        reasons.insert("RECONCILIATION_REQUIRED".into());
    }
    out.disposition = if bad {
        Disposition::Rejected
    } else if scope_bad {
        Disposition::OutOfScope
    } else if unknown {
        Disposition::Unverified
    } else if open {
        Disposition::Incomplete
    } else {
        Disposition::BoundForDeclaredQuery
    };
    out.complete_for_declared_query = out.disposition == Disposition::BoundForDeclaredQuery;
    out.reason_codes = reasons.into_iter().collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Input {
        let s = Scope {
            scope_id: "scope:materials".into(),
            claim_id: "claim:wing".into(),
            owner_namespace: "owner:materials".into(),
            source_system_ref: "system:ledger".into(),
            subject_ref: "part:wing".into(),
            configuration_ref: "config:r17".into(),
            query_commitment_sha256: "a".repeat(64),
            projection_profile_sha256: "b".repeat(64),
            exclusion_policy_sha256: "c".repeat(64),
            as_known_at_unix_ms: 500,
            sequence_start_exclusive: 10,
            sequence_end_inclusive: 12,
            required_consistency: Consistency::ContiguousEventLog,
            require_independent_reconciliation: true,
        };
        let rec = |id: &str, hash: &str, seq| Record {
            record_ref: id.into(),
            record_sha256: hash.repeat(64),
            owner_namespace: s.owner_namespace.clone(),
            source_system_ref: s.source_system_ref.clone(),
            claim_id: s.claim_id.clone(),
            subject_ref: s.subject_ref.clone(),
            configuration_ref: s.configuration_ref.clone(),
            relation_ref: "relation:material-for".into(),
            source_sequence: seq,
            effective_from_unix_ms: 100,
            effective_until_unix_ms: 900,
        };
        let p = Snapshot {
            snapshot_ref: "snapshot:ledger".into(),
            created_at_unix_ms: 490,
            sequence_start_exclusive: 10,
            sequence_end_inclusive: 12,
            sequence_range_contiguous: true,
            consistency: Consistency::ContiguousEventLog,
            cursor: Cursor::Exhausted,
            page_count: 2,
            expected_page_count: 2,
            pages: vec![
                PageReceipt {
                    page_index: 0,
                    cursor_in_sha256: None,
                    cursor_out_sha256: Some("1".repeat(64)),
                    sequence_start_exclusive: 10,
                    sequence_end_inclusive: 11,
                    record_refs: vec!["record:lot-1".into()],
                    page_sha256: String::new(),
                },
                PageReceipt {
                    page_index: 1,
                    cursor_in_sha256: Some("1".repeat(64)),
                    cursor_out_sha256: None,
                    sequence_start_exclusive: 11,
                    sequence_end_inclusive: 12,
                    record_refs: vec!["record:lot-2".into()],
                    page_sha256: String::new(),
                },
            ],
            records: vec![rec("record:lot-1", "d", 11), rec("record:lot-2", "e", 12)],
            exclusions: vec![Exclusion {
                record_ref: "record:unrelated".into(),
                source_sequence: 11,
                policy_rule_ref: "rule:exclude".into(),
                reason_code: "UNRELATED".into(),
            }],
        };
        let mut i = Input {
            schema: SCHEMA.into(),
            scope: s.clone(),
            snapshot: p,
            owner_receipt: OwnerReceipt {
                status: ReceiptStatus::Verified,
                owner_namespace: s.owner_namespace.clone(),
                source_system_ref: s.source_system_ref.clone(),
                scope_id: s.scope_id.clone(),
                claim_id: s.claim_id.clone(),
                subject_ref: s.subject_ref.clone(),
                configuration_ref: s.configuration_ref.clone(),
                query_commitment_sha256: s.query_commitment_sha256.clone(),
                projection_profile_sha256: s.projection_profile_sha256.clone(),
                exclusion_policy_sha256: s.exclusion_policy_sha256.clone(),
                snapshot_ref: "snapshot:ledger".into(),
                page_manifest_sha256: "0".repeat(64),
                inventory_manifest_sha256: "0".repeat(64),
                inventory_root_sha256: "0".repeat(64),
                exclusion_manifest_sha256: "0".repeat(64),
                inventory_count: 0,
                exclusion_count: 0,
                sequence_start_exclusive: 10,
                sequence_end_inclusive: 12,
                receiver_first_seen_at_unix_ms: 495,
                authority_effective_from_unix_ms: 400,
                authority_effective_until_unix_ms: 600,
                receipt_sha256: "f".repeat(64),
            },
            reconciliation: None,
        };
        for page in &mut i.snapshot.pages {
            page.page_sha256 = page_sha256(page).unwrap();
        }
        i.owner_receipt.page_manifest_sha256 = page_manifest(&i).unwrap();
        i.owner_receipt.inventory_manifest_sha256 = inventory_manifest(&i).unwrap();
        i.owner_receipt.inventory_root_sha256 = merkle_root(&i.snapshot.records).unwrap();
        i.owner_receipt.exclusion_manifest_sha256 = exclusion_manifest(&i).unwrap();
        i.owner_receipt.inventory_count = 2;
        i.owner_receipt.exclusion_count = 1;
        i.reconciliation = Some(Reconciliation {
            status: ReceiptStatus::Verified,
            observer_namespace: "observer:audit".into(),
            source_system_ref: s.source_system_ref,
            snapshot_ref: "snapshot:ledger".into(),
            query_commitment_sha256: s.query_commitment_sha256.clone(),
            projection_profile_sha256: s.projection_profile_sha256.clone(),
            exclusion_policy_sha256: s.exclusion_policy_sha256.clone(),
            page_manifest_sha256: i.owner_receipt.page_manifest_sha256.clone(),
            inventory_manifest_sha256: i.owner_receipt.inventory_manifest_sha256.clone(),
            exclusion_manifest_sha256: i.owner_receipt.exclusion_manifest_sha256.clone(),
            matched_count: 2,
            owner_only_count: 0,
            observer_only_count: 0,
            receiver_first_seen_at_unix_ms: 496,
            receipt_sha256: "9".repeat(64),
        });
        let owner_digest = owner_receipt_sha256(&i.owner_receipt).unwrap();
        i.owner_receipt.receipt_sha256 = owner_digest;
        let observer_digest = reconciliation_sha256(i.reconciliation.as_ref().unwrap()).unwrap();
        i.reconciliation.as_mut().unwrap().receipt_sha256 = observer_digest;
        i
    }
    #[test]
    fn rust_receipt_hashes_match_shared_python_known_answer_fixture() {
        let input: Input = serde_json::from_str(include_str!(
            "../../../../docs/research/aviation/examples/aero_source_universe_attestation_v0_1.json"
        ))
        .unwrap();
        assert_eq!(
            owner_receipt_sha256(&input.owner_receipt).unwrap(),
            "49211ce06357e10eab2986f9ab52a8ac7a5ebf1b05a53539c283097e7273979c"
        );
        let observer = input.reconciliation.as_ref().unwrap();
        assert_eq!(
            reconciliation_sha256(observer).unwrap(),
            "59e75efb611cec5c867b0f91a2b043b5d5618816b7e8cabddb3dbf1ea82e6d69"
        );
        assert_eq!(
            evaluate(&input).disposition,
            Disposition::BoundForDeclaredQuery
        );
    }
    #[test]
    fn rust_deserialization_rejects_uncommitted_unknown_fields() {
        let input = sample();
        let mut top = serde_json::to_value(&input).unwrap();
        top["unbound_extension"] = serde_json::json!("not-covered-by-receipt");
        assert!(serde_json::from_value::<Input>(top).is_err());

        let mut owner = serde_json::to_value(&input).unwrap();
        owner["owner_receipt"]["unbound_extension"] = serde_json::json!("not-covered-by-receipt");
        assert!(serde_json::from_value::<Input>(owner).is_err());

        let mut observer = serde_json::to_value(&input).unwrap();
        observer["reconciliation"]["unbound_extension"] =
            serde_json::json!("not-covered-by-receipt");
        assert!(serde_json::from_value::<Input>(observer).is_err());

        let mut scope = serde_json::to_value(&input).unwrap();
        scope["scope"]["unbound_extension"] = serde_json::json!("not-covered-by-receipt");
        assert!(serde_json::from_value::<Input>(scope).is_err());

        let mut page = serde_json::to_value(&input).unwrap();
        page["snapshot"]["pages"][0]["unbound_extension"] =
            serde_json::json!("not-covered-by-receipt");
        assert!(serde_json::from_value::<Input>(page).is_err());
    }
    #[test]
    fn binds_declared_query_only_and_never_escalates_authority() {
        let x = evaluate(&sample());
        assert_eq!(x.disposition, Disposition::BoundForDeclaredQuery);
        assert!(x.complete_for_declared_query);
        assert!(!x.global_dependency_universe_proven && !x.physical_truth_established);
        assert!(
            !x.engineering_acceptance_granted
                && !x.physical_work_authorized
                && !x.assurance_state_mutated
        );
    }
    #[test]
    fn open_cursor_and_missing_pages_are_incomplete() {
        let mut x = sample();
        x.snapshot.cursor = Cursor::Open;
        assert_eq!(evaluate(&x).disposition, Disposition::Incomplete);
        let mut x = sample();
        x.snapshot.page_count = 1;
        assert_eq!(evaluate(&x).disposition, Disposition::Incomplete);
    }
    #[test]
    fn disconnected_page_cursor_is_incomplete_even_when_owner_commits_it() {
        let mut x = sample();
        x.snapshot.pages[1].cursor_in_sha256 = Some("2".repeat(64));
        x.snapshot.pages[1].page_sha256 = page_sha256(&x.snapshot.pages[1]).unwrap();
        x.owner_receipt.page_manifest_sha256 = page_manifest(&x).unwrap();
        let owner_page_digest = x.owner_receipt.page_manifest_sha256.clone();
        x.reconciliation.as_mut().unwrap().page_manifest_sha256 = owner_page_digest;
        let owner_digest = owner_receipt_sha256(&x.owner_receipt).unwrap();
        x.owner_receipt.receipt_sha256 = owner_digest;
        let observer_digest = reconciliation_sha256(x.reconciliation.as_ref().unwrap()).unwrap();
        x.reconciliation.as_mut().unwrap().receipt_sha256 = observer_digest;
        assert_eq!(evaluate(&x).disposition, Disposition::Incomplete);
    }
    #[test]
    fn sequence_gap_is_incomplete() {
        let mut x = sample();
        x.snapshot.sequence_range_contiguous = false;
        assert_eq!(evaluate(&x).disposition, Disposition::Incomplete);
    }
    #[test]
    fn late_receipt_cannot_backfill_history() {
        let mut x = sample();
        x.owner_receipt.receiver_first_seen_at_unix_ms = 501;
        x.owner_receipt.receipt_sha256 = owner_receipt_sha256(&x.owner_receipt).unwrap();
        assert_eq!(evaluate(&x).disposition, Disposition::Unverified);
    }
    #[test]
    fn mutation_without_new_owner_commitment_is_rejected() {
        let mut x = sample();
        x.snapshot.records[0].record_sha256 = "8".repeat(64);
        assert_eq!(evaluate(&x).disposition, Disposition::Rejected);
    }
    #[test]
    fn independent_reconciliation_detects_omission() {
        let mut x = sample();
        x.snapshot.records.pop();
        x.reconciliation.as_mut().unwrap().matched_count = 1;
        assert_eq!(evaluate(&x).disposition, Disposition::Rejected);
    }
    #[test]
    fn observer_exclusion_manifest_must_match_owner_exclusion_manifest() {
        let mut x = sample();
        x.reconciliation.as_mut().unwrap().exclusion_manifest_sha256 = "0".repeat(64);
        assert_eq!(evaluate(&x).disposition, Disposition::Rejected);
    }
    #[test]
    fn required_reconciliation_cannot_be_skipped() {
        let mut x = sample();
        x.reconciliation = None;
        assert_eq!(evaluate(&x).disposition, Disposition::Incomplete);
    }
    #[test]
    fn every_owner_receipt_body_field_is_bound() {
        let mutations: [fn(&mut OwnerReceipt); 22] = [
            |r| r.status = ReceiptStatus::Unverified,
            |r| r.owner_namespace.push_str("-x"),
            |r| r.source_system_ref.push_str("-x"),
            |r| r.scope_id.push_str("-x"),
            |r| r.claim_id.push_str("-x"),
            |r| r.subject_ref.push_str("-x"),
            |r| r.configuration_ref.push_str("-x"),
            |r| r.query_commitment_sha256.replace_range(0..1, "0"),
            |r| r.projection_profile_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_policy_sha256.replace_range(0..1, "0"),
            |r| r.snapshot_ref.push_str("-x"),
            |r| r.page_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_root_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_count += 1,
            |r| r.exclusion_count += 1,
            |r| r.sequence_start_exclusive += 1,
            |r| r.sequence_end_inclusive += 1,
            |r| r.receiver_first_seen_at_unix_ms += 1,
            |r| r.authority_effective_from_unix_ms += 1,
            |r| r.authority_effective_until_unix_ms += 1,
        ];
        for mutate in mutations {
            let mut x = sample();
            mutate(&mut x.owner_receipt);
            let out = evaluate(&x);
            assert_eq!(out.disposition, Disposition::Rejected);
            assert!(
                out.reason_codes
                    .contains(&"OWNER_RECEIPT_COMMITMENT_MISMATCH".into())
            );
        }
    }
    #[test]
    fn every_observer_receipt_body_field_is_bound() {
        let mutations: [fn(&mut Reconciliation); 14] = [
            |r| r.status = ReceiptStatus::Unverified,
            |r| r.observer_namespace.push_str("-x"),
            |r| r.source_system_ref.push_str("-x"),
            |r| r.snapshot_ref.push_str("-x"),
            |r| r.query_commitment_sha256.replace_range(0..1, "0"),
            |r| r.projection_profile_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_policy_sha256.replace_range(0..1, "0"),
            |r| r.page_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_manifest_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_manifest_sha256.replace_range(0..1, "0"),
            |r| r.matched_count += 1,
            |r| r.owner_only_count += 1,
            |r| r.observer_only_count += 1,
            |r| r.receiver_first_seen_at_unix_ms += 1,
        ];
        for mutate in mutations {
            let mut x = sample();
            mutate(x.reconciliation.as_mut().unwrap());
            let out = evaluate(&x);
            assert_eq!(out.disposition, Disposition::Rejected);
            assert!(
                out.reason_codes
                    .contains(&"RECONCILIATION_COMMITMENT_MISMATCH".into())
            );
        }
    }
    #[test]
    fn tampered_receipt_digest_fields_are_rejected() {
        let mut owner = sample();
        owner.owner_receipt.receipt_sha256 = "0".repeat(64);
        assert_eq!(evaluate(&owner).disposition, Disposition::Rejected);
        let mut observer = sample();
        observer.reconciliation.as_mut().unwrap().receipt_sha256 = "0".repeat(64);
        assert_eq!(evaluate(&observer).disposition, Disposition::Rejected);
        let mut malformed = sample();
        malformed.owner_receipt.receipt_sha256 = "not-a-sha256".into();
        let result = evaluate(&malformed);
        assert_eq!(result.disposition, Disposition::Rejected);
        assert!(result.reason_codes.contains(&"INVALID_DIGEST".into()));
        let mut malformed_observer = sample();
        malformed_observer
            .reconciliation
            .as_mut()
            .unwrap()
            .receipt_sha256 = "not-a-sha256".into();
        let observer_result = evaluate(&malformed_observer);
        assert_eq!(observer_result.disposition, Disposition::Rejected);
        assert!(
            observer_result
                .reason_codes
                .contains(&"RECONCILIATION_COMMITMENT_MISMATCH".into())
        );
    }
    #[test]
    fn receipt_digest_fields_are_required_during_deserialization() {
        let input = sample();
        let mut owner_value = serde_json::to_value(&input).unwrap();
        owner_value["owner_receipt"]
            .as_object_mut()
            .unwrap()
            .remove("receipt_sha256");
        assert!(serde_json::from_value::<Input>(owner_value).is_err());
        let mut observer_value = serde_json::to_value(&input).unwrap();
        observer_value["reconciliation"]
            .as_object_mut()
            .unwrap()
            .remove("receipt_sha256");
        assert!(serde_json::from_value::<Input>(observer_value).is_err());
    }
    #[test]
    fn every_owner_receipt_body_field_is_bound_to_its_digest() {
        let mutations: [fn(&mut OwnerReceipt); 22] = [
            |r| r.status = ReceiptStatus::Unverified,
            |r| r.owner_namespace.push_str("-x"),
            |r| r.source_system_ref.push_str("-x"),
            |r| r.scope_id.push_str("-x"),
            |r| r.claim_id.push_str("-x"),
            |r| r.subject_ref.push_str("-x"),
            |r| r.configuration_ref.push_str("-x"),
            |r| r.query_commitment_sha256.replace_range(0..1, "0"),
            |r| r.projection_profile_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_policy_sha256.replace_range(0..1, "0"),
            |r| r.snapshot_ref.push_str("-x"),
            |r| r.page_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_root_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_count += 1,
            |r| r.exclusion_count += 1,
            |r| r.sequence_start_exclusive += 1,
            |r| r.sequence_end_inclusive += 1,
            |r| r.receiver_first_seen_at_unix_ms += 1,
            |r| r.authority_effective_from_unix_ms += 1,
            |r| r.authority_effective_until_unix_ms += 1,
        ];
        for mutate in mutations {
            let mut input = sample();
            mutate(&mut input.owner_receipt);
            let out = evaluate(&input);
            assert_eq!(out.disposition, Disposition::Rejected);
            assert!(
                out.reason_codes
                    .contains(&"OWNER_RECEIPT_COMMITMENT_MISMATCH".into())
            );
        }
    }
    #[test]
    fn every_reconciliation_body_field_is_bound_to_its_digest() {
        let mutations: [fn(&mut Reconciliation); 14] = [
            |r| r.status = ReceiptStatus::Unverified,
            |r| r.observer_namespace.push_str("-x"),
            |r| r.source_system_ref.push_str("-x"),
            |r| r.snapshot_ref.push_str("-x"),
            |r| r.query_commitment_sha256.replace_range(0..1, "0"),
            |r| r.projection_profile_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_policy_sha256.replace_range(0..1, "0"),
            |r| r.page_manifest_sha256.replace_range(0..1, "0"),
            |r| r.inventory_manifest_sha256.replace_range(0..1, "0"),
            |r| r.exclusion_manifest_sha256.replace_range(0..1, "0"),
            |r| r.matched_count += 1,
            |r| r.owner_only_count += 1,
            |r| r.observer_only_count += 1,
            |r| r.receiver_first_seen_at_unix_ms += 1,
        ];
        for mutate in mutations {
            let mut input = sample();
            mutate(input.reconciliation.as_mut().unwrap());
            let out = evaluate(&input);
            assert_eq!(out.disposition, Disposition::Rejected);
            assert!(
                out.reason_codes
                    .contains(&"RECONCILIATION_COMMITMENT_MISMATCH".into())
            );
        }
    }
    #[test]
    fn stale_owner_receipt_body_mutation_is_rejected() {
        let mut x = sample();
        x.owner_receipt.status = ReceiptStatus::Unverified;
        let out = evaluate(&x);
        assert_eq!(out.disposition, Disposition::Rejected);
        assert!(
            out.reason_codes
                .contains(&"OWNER_RECEIPT_COMMITMENT_MISMATCH".into())
        );
    }
    #[test]
    fn stale_observer_receipt_body_mutation_is_rejected() {
        let mut x = sample();
        x.reconciliation
            .as_mut()
            .unwrap()
            .observer_namespace
            .push_str("-tampered");
        let out = evaluate(&x);
        assert_eq!(out.disposition, Disposition::Rejected);
        assert!(
            out.reason_codes
                .contains(&"RECONCILIATION_COMMITMENT_MISMATCH".into())
        );
    }
    #[test]
    fn committed_late_observer_receipt_remains_unverified() {
        let mut x = sample();
        x.reconciliation
            .as_mut()
            .unwrap()
            .receiver_first_seen_at_unix_ms = 501;
        let digest = reconciliation_sha256(x.reconciliation.as_ref().unwrap()).unwrap();
        x.reconciliation.as_mut().unwrap().receipt_sha256 = digest;
        assert_eq!(evaluate(&x).disposition, Disposition::Unverified);
    }
    #[test]
    fn order_does_not_change_inventory_commitments() {
        let mut x = sample();
        let a = evaluate(&x);
        x.snapshot.records.reverse();
        x.snapshot.exclusions.reverse();
        let b = evaluate(&x);
        assert_eq!(a.inventory_manifest_sha256, b.inventory_manifest_sha256);
        assert_eq!(a.inventory_root_sha256, b.inventory_root_sha256);
        assert_eq!(a.exclusion_manifest_sha256, b.exclusion_manifest_sha256);
    }
}
