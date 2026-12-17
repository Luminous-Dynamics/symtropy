// Copyright (C) 2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Atomic snapshots, append-only event journals, and crash-tail recovery.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{
    collections::BTreeSet,
    error::Error,
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
use symtropy_game_state::{EventChain, EventEnvelope, StableId, StateError};

/// Current on-disk save schema.
pub const SAVE_SCHEMA_VERSION: u32 = 1;

/// Atomic world-state checkpoint anchored to an event-chain hash.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveSnapshot<S> {
    /// Persistence schema used by this file.
    pub schema_version: u32,
    /// Stable save-slot identity.
    pub save_id: StableId,
    /// Scenario or content version required to interpret the state.
    pub content_version: String,
    /// Authoritative simulation tick represented by the snapshot.
    pub simulation_tick: u64,
    /// Event-chain head included in the state, or `GENESIS`.
    pub event_head_hash: String,
    /// Typed authoritative world state.
    pub state: S,
}

impl<S> SaveSnapshot<S> {
    /// Creates a snapshot at the current event-chain head.
    pub fn new(
        save_id: StableId,
        content_version: impl Into<String>,
        simulation_tick: u64,
        event_head_hash: impl Into<String>,
        state: S,
    ) -> Self {
        Self {
            schema_version: SAVE_SCHEMA_VERSION,
            save_id,
            content_version: content_version.into(),
            simulation_tick,
            event_head_hash: event_head_hash.into(),
            state,
        }
    }
}

/// Result of explicitly recovering the final journal record boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalTailRecovery {
    /// The journal was empty or already ended at a verified record boundary.
    None,
    /// A valid final event was present but lacked its trailing newline.
    CompletedRecordDelimiter,
    /// An invalid unterminated final segment was truncated.
    DiscardedIncompleteRecord {
        /// Number of bytes removed from the final incomplete segment.
        bytes: usize,
    },
}

/// Result of reading an append-only journal after a possible process crash.
#[derive(Debug, Clone, PartialEq)]
pub struct JournalLoad<T> {
    /// Verified chain reconstructed from complete records.
    pub chain: EventChain<T>,
    /// Bytes ignored from an incomplete final record.
    pub discarded_tail_bytes: usize,
}

/// Directory-backed save slot.
#[derive(Debug, Clone)]
pub struct SaveStore {
    root: PathBuf,
}

impl SaveStore {
    /// Creates or opens a save directory.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, PersistenceError> {
        let root = root.into();
        fs::create_dir_all(&root).map_err(PersistenceError::Io)?;
        Ok(Self { root })
    }

    /// Returns the directory containing this save slot.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes a complete snapshot through a synchronized temporary file and rename.
    pub fn write_snapshot<S: Serialize>(
        &self,
        snapshot: &SaveSnapshot<S>,
    ) -> Result<(), PersistenceError> {
        if snapshot.schema_version != SAVE_SCHEMA_VERSION {
            return Err(PersistenceError::UnsupportedSchema(snapshot.schema_version));
        }
        let final_path = self.root.join("snapshot.json");
        let temporary_path = self.root.join("snapshot.json.partial");
        let file = File::create(&temporary_path).map_err(PersistenceError::Io)?;
        let mut writer = BufWriter::new(file);
        serde_json::to_writer_pretty(&mut writer, snapshot).map_err(PersistenceError::Json)?;
        writer.write_all(b"\n").map_err(PersistenceError::Io)?;
        writer.flush().map_err(PersistenceError::Io)?;
        writer.get_ref().sync_all().map_err(PersistenceError::Io)?;
        fs::rename(&temporary_path, &final_path).map_err(PersistenceError::Io)?;
        sync_directory(&self.root)?;
        Ok(())
    }

    /// Reads and schema-checks the latest complete snapshot.
    pub fn read_snapshot<S: DeserializeOwned>(&self) -> Result<SaveSnapshot<S>, PersistenceError> {
        let file = File::open(self.root.join("snapshot.json")).map_err(PersistenceError::Io)?;
        let snapshot: SaveSnapshot<S> =
            serde_json::from_reader(BufReader::new(file)).map_err(PersistenceError::Json)?;
        if snapshot.schema_version != SAVE_SCHEMA_VERSION {
            return Err(PersistenceError::UnsupportedSchema(snapshot.schema_version));
        }
        Ok(snapshot)
    }

    /// Appends one event only when its predecessor matches the verified durable journal head.
    ///
    /// Writers using this API are serialized by an exclusive OS file lock. The
    /// lock is advisory: tools or processes that modify journal.jsonl without
    /// using SaveStore do not participate in this coordination protocol.
    ///
    /// A journal ending in an incomplete record is rejected. Callers must run
    /// the explicit recovery path before appending; this method never appends
    /// after an ignored crash tail.
    pub fn append_event<T: Serialize + DeserializeOwned>(
        &self,
        namespace: impl Into<String>,
        seed: u64,
        event: &EventEnvelope<T>,
    ) -> Result<(), PersistenceError> {
        event.verify_hash().map_err(PersistenceError::State)?;

        // Serialize before taking the lock. No bytes reach the journal if the
        // caller's payload cannot be encoded.
        let mut record = serde_json::to_vec(event).map_err(PersistenceError::Json)?;
        record.push(10);

        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(self.root.join("journal.jsonl"))
            .map_err(PersistenceError::Io)?;

        file.lock().map_err(PersistenceError::Io)?;

        let namespace = namespace.into();
        let mut existing = Vec::new();
        file.read_to_end(&mut existing)
            .map_err(PersistenceError::Io)?;
        let head = verify_journal_contents::<T>(&existing, &namespace, seed)?;
        let event_id = event.event_id.as_str().to_owned();

        if head.last_event_id.as_deref() == Some(event_id.as_str()) && head.hash == event.event_hash
        {
            // Reconcile an unknown acknowledgement after the record reached disk.
            // Repeat the durability barriers before reporting idempotent success.
            file.sync_data().map_err(PersistenceError::Io)?;
            sync_directory(&self.root)?;
            return Ok(());
        }
        if event.previous_hash != head.hash {
            return Err(PersistenceError::JournalHeadMismatch {
                durable_head: head.hash,
                incoming_previous: event.previous_hash.clone(),
            });
        }
        let ordinal = u64::try_from(head.event_ids.len())
            .map_err(|_| PersistenceError::State(StateError::EventOverflow))?;
        let expected_id = StableId::derive(&namespace, seed, ordinal);
        if event.event_id != expected_id {
            return Err(PersistenceError::JournalEventIdMismatch {
                expected: expected_id.as_str().to_owned(),
                actual: event.event_id.as_str().to_owned(),
            });
        }
        if head.event_ids.contains(&event_id) {
            return Err(PersistenceError::DuplicateJournalEventId(event_id));
        }
        if let Some(previous_tick) = head.last_tick {
            if event.simulation_tick < previous_tick {
                return Err(PersistenceError::JournalTickMovedBackward {
                    previous: previous_tick,
                    actual: event.simulation_tick,
                });
            }
        }

        validate_causal_parents(event, &head.event_ids)?;

        // The file is still exclusively locked here. O_APPEND ensures this
        // write lands at EOF even though the preceding read ended at EOF.
        file.write_all(&record).map_err(PersistenceError::Io)?;
        file.sync_data().map_err(PersistenceError::Io)?;
        // Persist the directory entry when the journal was created. On
        // Windows sync_directory is explicitly best-effort/no-op per its docs.
        sync_directory(&self.root)?;
        Ok(())
    }

    /// Explicitly recovers a final journal tail while holding the journal's exclusive lock.
    ///
    /// A complete valid JSON event without its newline is finalized by adding the
    /// delimiter. A malformed unterminated final record is truncated back to the
    /// last complete newline, matching load_journal's crash-tail policy. Complete
    /// malformed records and valid-JSON events with invalid hashes/links are never
    /// silently discarded.
    pub fn recover_journal_tail<T: Serialize + DeserializeOwned>(
        &self,
        namespace: impl Into<String>,
        seed: u64,
    ) -> Result<JournalTailRecovery, PersistenceError> {
        let path = self.root.join("journal.jsonl");
        let mut file = match OpenOptions::new().read(true).write(true).open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(JournalTailRecovery::None);
            }
            Err(error) => return Err(PersistenceError::Io(error)),
        };
        file.lock().map_err(PersistenceError::Io)?;

        let namespace = namespace.into();
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(PersistenceError::Io)?;
        if bytes.is_empty() || bytes.last() == Some(&b'\n') {
            verify_journal_contents::<T>(&bytes, &namespace, seed)?;
            return Ok(JournalTailRecovery::None);
        }

        let tail_start = bytes
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |position| position + 1);
        let mut head = verify_journal_contents::<T>(&bytes[..tail_start], &namespace, seed)?;
        let tail = &bytes[tail_start..];

        match serde_json::from_slice::<EventEnvelope<T>>(tail) {
            Ok(event) => {
                event.verify_hash().map_err(PersistenceError::State)?;
                let ordinal = u64::try_from(head.event_ids.len())
                    .map_err(|_| PersistenceError::State(StateError::EventOverflow))?;
                let expected_id = StableId::derive(&namespace, seed, ordinal);
                if event.event_id != expected_id {
                    return Err(PersistenceError::JournalEventIdMismatch {
                        expected: expected_id.as_str().to_owned(),
                        actual: event.event_id.as_str().to_owned(),
                    });
                }
                if event.previous_hash != head.hash {
                    return Err(PersistenceError::JournalChainMismatch {
                        event_id: event.event_id.as_str().to_owned(),
                        expected: head.hash,
                        actual: event.previous_hash,
                    });
                }
                if let Some(previous_tick) = head.last_tick {
                    if event.simulation_tick < previous_tick {
                        return Err(PersistenceError::JournalTickMovedBackward {
                            previous: previous_tick,
                            actual: event.simulation_tick,
                        });
                    }
                }
                let event_id = event.event_id.as_str().to_owned();
                if head.event_ids.contains(&event_id) {
                    return Err(PersistenceError::DuplicateJournalEventId(event_id));
                }
                validate_causal_parents(&event, &head.event_ids)?;

                // The record is valid and hash-linked; only its final delimiter
                // was missing. Finish that record instead of discarding it.
                file.seek(SeekFrom::End(0)).map_err(PersistenceError::Io)?;
                file.write_all(b"\n").map_err(PersistenceError::Io)?;
                file.sync_data().map_err(PersistenceError::Io)?;
                sync_directory(&self.root)?;
                head.event_ids.insert(event_id);
                Ok(JournalTailRecovery::CompletedRecordDelimiter)
            }
            Err(_) => {
                // Only the unterminated final segment is discarded. Every
                // preceding complete record has already passed full validation.
                let discarded_bytes = tail.len();
                file.set_len(tail_start as u64)
                    .map_err(PersistenceError::Io)?;
                file.sync_data().map_err(PersistenceError::Io)?;
                sync_directory(&self.root)?;
                Ok(JournalTailRecovery::DiscardedIncompleteRecord {
                    bytes: discarded_bytes,
                })
            }
        }
    }

    /// Loads complete journal records and discards only a malformed final partial line.
    pub fn load_journal<T: DeserializeOwned + Serialize>(
        &self,
        namespace: impl Into<String>,
        seed: u64,
    ) -> Result<JournalLoad<T>, PersistenceError> {
        let path = self.root.join("journal.jsonl");
        let mut file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(JournalLoad {
                    chain: EventChain::new(namespace, seed),
                    discarded_tail_bytes: 0,
                });
            }
            Err(error) => return Err(PersistenceError::Io(error)),
        };
        // Readers take a shared lock so they observe either the pre-append or
        // post-append journal, never a writer's partially emitted final record.
        file.lock_shared().map_err(PersistenceError::Io)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(PersistenceError::Io)?;

        let ends_with_newline = bytes.last().is_none_or(|byte| *byte == b'\n');
        let mut events = Vec::new();
        let mut offset = 0usize;
        let mut discarded_tail_bytes = 0usize;
        for segment in bytes.split_inclusive(|byte| *byte == b'\n') {
            let line = segment.strip_suffix(b"\n").unwrap_or(segment);
            if line.is_empty() {
                offset += segment.len();
                continue;
            }
            match serde_json::from_slice::<EventEnvelope<T>>(line) {
                Ok(event) => events.push(event),
                Err(error) => {
                    let is_final_segment = offset + segment.len() == bytes.len();
                    if is_final_segment && !ends_with_newline {
                        discarded_tail_bytes = segment.len();
                        break;
                    }
                    return Err(PersistenceError::InvalidJournalRecord {
                        byte_offset: offset,
                        source: error,
                    });
                }
            }
            offset += segment.len();
        }

        let chain = EventChain::from_events(namespace, seed, events);
        chain.verify().map_err(PersistenceError::State)?;
        Ok(JournalLoad {
            chain,
            discarded_tail_bytes,
        })
    }

    /// Confirms that a snapshot's event anchor is present in the loaded journal.
    pub fn verify_snapshot_anchor<S, T>(
        &self,
        snapshot: &SaveSnapshot<S>,
        journal: &JournalLoad<T>,
    ) -> Result<(), PersistenceError> {
        if snapshot.event_head_hash == "GENESIS"
            || journal
                .chain
                .events()
                .iter()
                .any(|event| event.event_hash == snapshot.event_head_hash)
        {
            Ok(())
        } else {
            Err(PersistenceError::MissingSnapshotAnchor(
                snapshot.event_head_hash.clone(),
            ))
        }
    }
}

/// Verified metadata accumulated while inspecting a durable journal.
#[derive(Debug, Default)]
struct VerifiedJournalHead {
    hash: String,
    last_tick: Option<u64>,
    last_event_id: Option<String>,
    event_ids: BTreeSet<String>,
}

/// Verifies every complete journal record before a new append is permitted.
/// An incomplete final line is not silently skipped here: append must not
/// convert a recoverable crash tail into a malformed middle-of-file record.
fn verify_journal_contents<T: Serialize + DeserializeOwned>(
    bytes: &[u8],
    namespace: &str,
    seed: u64,
) -> Result<VerifiedJournalHead, PersistenceError> {
    let mut head = VerifiedJournalHead {
        hash: "GENESIS".to_owned(),
        last_tick: None,
        last_event_id: None,
        event_ids: BTreeSet::new(),
    };
    if bytes.is_empty() {
        return Ok(head);
    }
    if bytes.last() != Some(&10) {
        let tail_start = bytes
            .iter()
            .rposition(|byte| *byte == 10)
            .map_or(0, |position| position + 1);
        return Err(PersistenceError::IncompleteJournalTail {
            bytes: bytes.len() - tail_start,
        });
    }

    let mut offset = 0usize;
    for segment in bytes.split_inclusive(|byte| *byte == 10) {
        let line = segment.strip_suffix(&[10][..]).unwrap_or(segment);
        if line.is_empty() {
            offset += segment.len();
            continue;
        }
        let event = serde_json::from_slice::<EventEnvelope<T>>(line).map_err(|source| {
            PersistenceError::InvalidJournalRecord {
                byte_offset: offset,
                source,
            }
        })?;
        event.verify_hash().map_err(PersistenceError::State)?;
        let ordinal = u64::try_from(head.event_ids.len())
            .map_err(|_| PersistenceError::State(StateError::EventOverflow))?;
        let expected_id = StableId::derive(namespace, seed, ordinal);
        if event.event_id != expected_id {
            return Err(PersistenceError::JournalEventIdMismatch {
                expected: expected_id.as_str().to_owned(),
                actual: event.event_id.as_str().to_owned(),
            });
        }
        if event.previous_hash != head.hash {
            return Err(PersistenceError::JournalChainMismatch {
                event_id: event.event_id.as_str().to_owned(),
                expected: head.hash,
                actual: event.previous_hash,
            });
        }
        if let Some(previous_tick) = head.last_tick {
            if event.simulation_tick < previous_tick {
                return Err(PersistenceError::JournalTickMovedBackward {
                    previous: previous_tick,
                    actual: event.simulation_tick,
                });
            }
        }
        let event_id = event.event_id.as_str().to_owned();
        if head.event_ids.contains(&event_id) {
            return Err(PersistenceError::DuplicateJournalEventId(event_id));
        }
        validate_causal_parents(&event, &head.event_ids)?;
        head.event_ids.insert(event_id.clone());
        head.last_event_id = Some(event_id);
        head.last_tick = Some(event.simulation_tick);
        head.hash = event.event_hash;
        offset += segment.len();
    }
    Ok(head)
}

fn validate_causal_parents<T>(
    event: &EventEnvelope<T>,
    prior_event_ids: &BTreeSet<String>,
) -> Result<(), PersistenceError> {
    let event_id = event.event_id.as_str().to_owned();
    let mut unique = BTreeSet::new();
    for parent in &event.causal_parents {
        let parent_id = parent.as_str().to_owned();
        if parent_id == event_id {
            return Err(PersistenceError::SelfCausalParent(event_id));
        }
        if !unique.insert(parent_id.clone()) {
            return Err(PersistenceError::DuplicateCausalParent {
                event_id,
                parent_id,
            });
        }
        if !prior_event_ids.contains(&parent_id) {
            return Err(PersistenceError::UnresolvedCausalParent {
                event_id,
                parent_id,
            });
        }
    }
    Ok(())
}

/// Flush directory metadata so that a create/rename inside it survives a crash.
///
/// **Unix only — on Windows this is deliberately a no-op**, and callers do not
/// get the same durability guarantee there. The standard library offers no
/// portable way to obtain a directory handle to fsync on Windows
/// (`File::open` on a directory fails), so there is nothing to flush. NTFS
/// metadata journaling still makes the rename itself atomic, but
/// "durable once this returns" holds only on Unix; treat Windows as
/// best-effort.
///
/// The `path` parameter is genuinely unused on non-Unix targets, hence the
/// scoped `cfg_attr` — it keeps `-D warnings` green there without weakening
/// `unused_variables` on Unix, where the parameter *is* used.
///
/// Found 2026-07-28. This had been invisible for five weeks because CI's
/// default `fail-fast` cancelled the Windows leg before it could report; the
/// Linux and macOS legs never see this code path.
#[cfg_attr(not(unix), allow(unused_variables))]
fn sync_directory(path: &Path) -> Result<(), PersistenceError> {
    #[cfg(unix)]
    {
        File::open(path)
            .and_then(|directory| directory.sync_all())
            .map_err(PersistenceError::Io)?;
    }
    Ok(())
}

/// Persistence and recovery failures.
#[derive(Debug)]
pub enum PersistenceError {
    /// Filesystem operation failed.
    Io(io::Error),
    /// JSON encoding or decoding failed.
    Json(serde_json::Error),
    /// State-chain validation failed.
    State(StateError),
    /// Snapshot uses an unsupported schema version.
    UnsupportedSchema(u32),
    /// A complete journal record was malformed.
    InvalidJournalRecord {
        byte_offset: usize,
        source: serde_json::Error,
    },
    /// Snapshot refers to an event not present in the recovered journal.
    MissingSnapshotAnchor(String),
    /// A journal event ID does not match the declared namespace/seed/ordinal.
    JournalEventIdMismatch { expected: String, actual: String },
    /// The new event was authored against a stale journal head.
    JournalHeadMismatch {
        durable_head: String,
        incoming_previous: String,
    },
    /// A journal ends with a record lacking its terminating newline.
    IncompleteJournalTail { bytes: usize },
    /// A complete record does not link to the previously verified hash.
    JournalChainMismatch {
        event_id: String,
        expected: String,
        actual: String,
    },
    /// Event ticks moved backward in the durable journal.
    JournalTickMovedBackward { previous: u64, actual: u64 },
    /// An event ID already exists in the durable journal.
    DuplicateJournalEventId(String),
    /// An event declared itself as a direct causal parent.
    SelfCausalParent(String),
    /// An event declared the same direct causal parent multiple times.
    DuplicateCausalParent { event_id: String, parent_id: String },
    /// A direct causal parent is not present earlier in this journal.
    UnresolvedCausalParent { event_id: String, parent_id: String },
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "persistence I/O failed: {error}"),
            Self::Json(error) => write!(formatter, "persistence JSON failed: {error}"),
            Self::State(error) => write!(formatter, "persisted state failed verification: {error}"),
            Self::UnsupportedSchema(version) => {
                write!(formatter, "unsupported save schema {version}")
            }
            Self::InvalidJournalRecord {
                byte_offset,
                source,
            } => write!(
                formatter,
                "invalid complete journal record at byte {byte_offset}: {source}"
            ),
            Self::MissingSnapshotAnchor(hash) => {
                write!(formatter, "snapshot anchor is absent from journal: {hash}")
            }
            Self::JournalEventIdMismatch { expected, actual } => write!(
                formatter,
                "journal event ID mismatch: expected {expected}, got {actual}"
            ),
            Self::JournalHeadMismatch {
                durable_head,
                incoming_previous,
            } => write!(
                formatter,
                "stale journal append: durable head is {durable_head}, incoming event expects {incoming_previous}"
            ),
            Self::IncompleteJournalTail { bytes } => write!(
                formatter,
                "journal has an incomplete final record ({bytes} bytes); recover before appending"
            ),
            Self::JournalChainMismatch {
                event_id,
                expected,
                actual,
            } => write!(
                formatter,
                "journal event {event_id} links to {actual}, expected {expected}"
            ),
            Self::JournalTickMovedBackward { previous, actual } => write!(
                formatter,
                "journal tick moved backward from {previous} to {actual}"
            ),
            Self::DuplicateJournalEventId(event_id) => {
                write!(formatter, "duplicate journal event ID: {event_id}")
            }
            Self::SelfCausalParent(event_id) => {
                write!(
                    formatter,
                    "event {event_id} declares itself as a causal parent"
                )
            }
            Self::DuplicateCausalParent {
                event_id,
                parent_id,
            } => write!(
                formatter,
                "event {event_id} declares causal parent {parent_id} more than once"
            ),
            Self::UnresolvedCausalParent {
                event_id,
                parent_id,
            } => write!(
                formatter,
                "event {event_id} has missing or forward causal parent {parent_id}"
            ),
        }
    }
}

impl Error for PersistenceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::State(error) => Some(error),
            Self::InvalidJournalRecord { source, .. } => Some(source),
            Self::UnsupportedSchema(_)
            | Self::MissingSnapshotAnchor(_)
            | Self::JournalEventIdMismatch { .. }
            | Self::JournalHeadMismatch { .. }
            | Self::IncompleteJournalTail { .. }
            | Self::JournalChainMismatch { .. }
            | Self::JournalTickMovedBackward { .. }
            | Self::DuplicateJournalEventId(_)
            | Self::SelfCausalParent(_)
            | Self::DuplicateCausalParent { .. }
            | Self::UnresolvedCausalParent { .. } => None,
        }
    }
}

#[cfg(test)]
mod append_guard_tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestEvent {
        action: String,
    }

    fn temporary_store(name: &str) -> SaveStore {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time after epoch")
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("symtropy-{name}-{}-{nonce}", std::process::id()));
        SaveStore::open(root).expect("create temporary save store")
    }

    fn append_test_event(
        chain: &mut EventChain<TestEvent>,
        tick: u64,
        action: &str,
        parents: Vec<StableId>,
    ) -> StableId {
        chain
            .append(
                tick,
                "repair",
                None,
                None,
                parents,
                TestEvent {
                    action: action.into(),
                },
            )
            .expect("append test event")
    }

    #[test]
    fn append_rejects_event_from_wrong_namespace_or_seed() {
        let store = temporary_store("append-wrong-chain-identity");
        let mut wrong_chain = EventChain::new("another-namespace", 999);
        append_test_event(&mut wrong_chain, 1, "isolate", Vec::new());
        assert!(matches!(
            store.append_event("journal", 17, &wrong_chain.events()[0]),
            Err(PersistenceError::JournalEventIdMismatch { .. })
        ));

        let mut wrong_seed_chain = EventChain::new("journal", 999);
        append_test_event(&mut wrong_seed_chain, 1, "isolate", Vec::new());
        assert!(matches!(
            store.append_event("journal", 17, &wrong_seed_chain.events()[0]),
            Err(PersistenceError::JournalEventIdMismatch { .. })
        ));
        assert!(
            !store.root().join("journal.jsonl").exists()
                || fs::metadata(store.root().join("journal.jsonl"))
                    .expect("metadata")
                    .len()
                    == 0
        );
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn append_accepts_only_the_durable_previous_hash() {
        let store = temporary_store("append-head");
        let mut first_chain = EventChain::new("journal", 11);
        append_test_event(&mut first_chain, 1, "isolate", Vec::new());
        store
            .append_event("journal", 11, &first_chain.events()[0])
            .expect("append first event");

        let mut second_chain = EventChain::new("journal", 11);
        append_test_event(&mut second_chain, 1, "isolate", Vec::new());
        append_test_event(&mut second_chain, 2, "brace", Vec::new());
        store
            .append_event("journal", 11, &second_chain.events()[1])
            .expect("append successor");

        let loaded: JournalLoad<TestEvent> =
            store.load_journal("journal", 11).expect("load journal");
        assert_eq!(loaded.chain.events().len(), 2);
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn stale_append_is_rejected_without_changing_journal_bytes() {
        let store = temporary_store("stale-append");
        let mut first_chain = EventChain::new("journal", 12);
        append_test_event(&mut first_chain, 1, "isolate", Vec::new());
        store
            .append_event("journal", 12, &first_chain.events()[0])
            .expect("append first");
        append_test_event(&mut first_chain, 2, "settled", Vec::new());
        store
            .append_event("journal", 12, &first_chain.events()[1])
            .expect("append current head");

        // This fork was authored from GENESIS rather than the current durable
        // head, and uses a distinct event identity to isolate head mismatch.
        let mut stale_chain = EventChain::new("journal", 12);
        append_test_event(&mut stale_chain, 1, "isolate", Vec::new());
        append_test_event(&mut stale_chain, 2, "alternate", Vec::new());
        let before = fs::read(store.root().join("journal.jsonl")).expect("read before");
        assert!(matches!(
            store.append_event("journal", 12, &stale_chain.events()[1]),
            Err(PersistenceError::JournalHeadMismatch { .. })
        ));
        let after = fs::read(store.root().join("journal.jsonl")).expect("read after");
        assert_eq!(before, after);
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn exact_retry_is_idempotent() {
        let store = temporary_store("append-retry");
        let mut chain = EventChain::new("journal", 13);
        append_test_event(&mut chain, 1, "isolate", Vec::new());
        let event = &chain.events()[0];
        store
            .append_event("journal", 13, event)
            .expect("first append");
        store
            .append_event("journal", 13, event)
            .expect("exact retry");
        let bytes = fs::read(store.root().join("journal.jsonl")).expect("read journal");
        assert_eq!(
            bytes
                .split(|byte| *byte == b'\n')
                .filter(|line| !line.is_empty())
                .count(),
            1
        );
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn append_refuses_incomplete_crash_tail() {
        let store = temporary_store("append-tail");
        fs::write(store.root().join("journal.jsonl"), b"{\"partial\":").expect("write tail");
        let mut chain = EventChain::new("journal", 14);
        append_test_event(&mut chain, 1, "isolate", Vec::new());
        assert!(matches!(
            store.append_event("journal", 14, &chain.events()[0]),
            Err(PersistenceError::IncompleteJournalTail { .. })
        ));
        let bytes = fs::read(store.root().join("journal.jsonl")).expect("read tail");
        assert_eq!(bytes, b"{\"partial\":");
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn append_rejects_malformed_complete_record() {
        let store = temporary_store("append-malformed");
        fs::write(store.root().join("journal.jsonl"), b"not-json\n").expect("write malformed");
        let mut chain = EventChain::new("journal", 15);
        append_test_event(&mut chain, 1, "isolate", Vec::new());
        assert!(matches!(
            store.append_event("journal", 15, &chain.events()[0]),
            Err(PersistenceError::InvalidJournalRecord { .. })
        ));
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn append_rejects_unresolved_causal_parent() {
        let store = temporary_store("append-parent");
        let mut chain = EventChain::new("journal", 16);
        let missing = StableId::derive("missing", 1, 0);
        append_test_event(&mut chain, 1, "isolate", vec![missing]);
        assert!(matches!(
            store.append_event("journal", 16, &chain.events()[0]),
            Err(PersistenceError::UnresolvedCausalParent { .. })
        ));
        assert!(
            !store.root().join("journal.jsonl").exists()
                || fs::metadata(store.root().join("journal.jsonl"))
                    .expect("metadata")
                    .len()
                    == 0
        );
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn append_rejects_duplicate_causal_parent() {
        let store = temporary_store("append-duplicate-parent");
        let mut chain = EventChain::new("journal", 17);
        let parent = append_test_event(&mut chain, 1, "measure", Vec::new());
        append_test_event(&mut chain, 2, "brace", vec![parent.clone(), parent]);
        store
            .append_event("journal", 17, &chain.events()[0])
            .expect("append parent");
        assert!(matches!(
            store.append_event("journal", 17, &chain.events()[1]),
            Err(PersistenceError::DuplicateCausalParent { .. })
        ));
        let loaded: JournalLoad<TestEvent> =
            store.load_journal("journal", 17).expect("load only parent");
        assert_eq!(loaded.chain.events().len(), 1);
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn append_serializes_competing_writers_under_file_lock() {
        use std::sync::{Arc, Barrier};
        use std::thread;

        let store = temporary_store("append-concurrent");
        let mut first_chain = EventChain::new("journal", 18);
        append_test_event(&mut first_chain, 1, "a", Vec::new());
        let mut second_chain = EventChain::new("journal", 18);
        append_test_event(&mut second_chain, 1, "b", Vec::new());

        let barrier = Arc::new(Barrier::new(2));
        let store_a = store.clone();
        let barrier_a = Arc::clone(&barrier);
        let event_a = first_chain.events()[0].clone();
        let thread_a = thread::spawn(move || {
            barrier_a.wait();
            store_a.append_event("journal", 18, &event_a)
        });
        let store_b = store.clone();
        let barrier_b = Arc::clone(&barrier);
        let event_b = second_chain.events()[0].clone();
        let thread_b = thread::spawn(move || {
            barrier_b.wait();
            store_b.append_event("journal", 18, &event_b)
        });

        let result_a = thread_a.join().expect("writer A joined");
        let result_b = thread_b.join().expect("writer B joined");
        assert_ne!(result_a.is_ok(), result_b.is_ok());
        assert!(matches!(
            (result_a, result_b),
            (Err(PersistenceError::JournalHeadMismatch { .. }), Ok(()))
                | (Ok(()), Err(PersistenceError::JournalHeadMismatch { .. }))
        ));
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestState {
        gate_open: bool,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct TestEvent {
        action: String,
    }

    fn append_recovery_test_event(
        chain: &mut EventChain<TestEvent>,
        tick: u64,
        action: &str,
    ) -> StableId {
        chain
            .append(
                tick,
                "repair",
                None,
                None,
                Vec::new(),
                TestEvent {
                    action: action.into(),
                },
            )
            .expect("append recovery test event")
    }

    fn temporary_store(name: &str) -> SaveStore {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time after epoch")
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("symtropy-{name}-{}-{nonce}", std::process::id()));
        SaveStore::open(root).expect("create temporary save store")
    }

    #[test]
    fn snapshot_round_trips_atomically() {
        let store = temporary_store("snapshot");
        let snapshot = SaveSnapshot::new(
            StableId::parse("save:firstlight:test").expect("valid id"),
            "firstlight-v0.1",
            42,
            "GENESIS",
            TestState { gate_open: true },
        );
        store.write_snapshot(&snapshot).expect("write snapshot");
        let loaded: SaveSnapshot<TestState> = store.read_snapshot().expect("read snapshot");
        assert_eq!(loaded, snapshot);
        assert!(!store.root().join("snapshot.json.partial").exists());
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn incomplete_final_record_is_discarded() {
        let store = temporary_store("tail");
        let mut chain = EventChain::new("journal", 7);
        chain
            .append(
                1,
                "repair",
                None,
                None,
                Vec::new(),
                TestEvent {
                    action: "isolate".into(),
                },
            )
            .expect("append event");
        store
            .append_event("journal", 7, &chain.events()[0])
            .expect("persist event");
        let mut file = OpenOptions::new()
            .append(true)
            .open(store.root().join("journal.jsonl"))
            .expect("open journal");
        file.write_all(b"{\"partial\":").expect("write crash tail");
        file.sync_all().expect("sync crash tail");

        let loaded: JournalLoad<TestEvent> =
            store.load_journal("journal", 7).expect("recover journal");
        assert_eq!(loaded.chain.events().len(), 1);
        assert!(loaded.discarded_tail_bytes > 0);
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn snapshot_anchor_must_exist() {
        let store = temporary_store("anchor");
        let snapshot = SaveSnapshot::new(
            StableId::parse("save:firstlight:anchor").expect("valid id"),
            "firstlight-v0.1",
            8,
            "missing",
            TestState { gate_open: false },
        );
        let journal: JournalLoad<TestEvent> = JournalLoad {
            chain: EventChain::new("journal", 1),
            discarded_tail_bytes: 0,
        };
        assert!(matches!(
            store.verify_snapshot_anchor(&snapshot, &journal),
            Err(PersistenceError::MissingSnapshotAnchor(_))
        ));
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn recover_final_valid_record_without_newline_adds_delimiter() {
        let store = temporary_store("recover-valid-tail");
        let mut chain = EventChain::new("journal", 21);
        append_recovery_test_event(&mut chain, 1, "isolate");
        let bytes = serde_json::to_vec(&chain.events()[0]).expect("serialize event");
        fs::write(store.root().join("journal.jsonl"), bytes)
            .expect("write complete event without delimiter");

        assert_eq!(
            store
                .recover_journal_tail::<TestEvent>("journal", 21)
                .expect("recover valid tail"),
            JournalTailRecovery::CompletedRecordDelimiter
        );
        let journal: JournalLoad<TestEvent> = store
            .load_journal("journal", 21)
            .expect("load recovered journal");
        assert_eq!(journal.chain.events().len(), 1);
        assert_eq!(journal.discarded_tail_bytes, 0);
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn recover_incomplete_tail_truncates_only_final_segment() {
        let store = temporary_store("recover-partial-tail");
        let mut chain = EventChain::new("journal", 22);
        append_recovery_test_event(&mut chain, 1, "isolate");
        store
            .append_event("journal", 22, &chain.events()[0])
            .expect("append complete event");
        let before = fs::read(store.root().join("journal.jsonl")).expect("read complete journal");
        let mut expected = before.clone();
        expected.extend_from_slice(b"{\"partial\":");
        fs::write(store.root().join("journal.jsonl"), &expected).expect("append partial tail");

        assert_eq!(
            store
                .recover_journal_tail::<TestEvent>("journal", 22)
                .expect("recover partial tail"),
            JournalTailRecovery::DiscardedIncompleteRecord { bytes: 11 }
        );
        let after = fs::read(store.root().join("journal.jsonl")).expect("read recovered journal");
        assert_eq!(after, before);
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn recovery_does_not_discard_malformed_complete_record() {
        let store = temporary_store("recover-malformed-complete");
        let malformed = b"not-json\n";
        fs::write(store.root().join("journal.jsonl"), malformed)
            .expect("write malformed complete record");
        assert!(matches!(
            store.recover_journal_tail::<TestEvent>("journal", 22),
            Err(PersistenceError::InvalidJournalRecord { .. })
        ));
        assert_eq!(
            fs::read(store.root().join("journal.jsonl")).expect("read unchanged journal"),
            malformed
        );
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn recovery_does_not_discard_valid_json_with_bad_event_hash() {
        let store = temporary_store("recover-bad-hash");
        let mut chain = EventChain::new("journal", 23);
        append_recovery_test_event(&mut chain, 1, "isolate");
        let mut value = serde_json::to_value(&chain.events()[0]).expect("event JSON");
        value["event_hash"] = serde_json::Value::String("bad-hash".into());
        let bytes = serde_json::to_vec(&value).expect("serialize altered event");
        fs::write(store.root().join("journal.jsonl"), &bytes)
            .expect("write altered event without delimiter");
        assert!(matches!(
            store.recover_journal_tail::<TestEvent>("journal", 23),
            Err(PersistenceError::State(
                StateError::EventHashMismatch { .. }
            ))
        ));
        assert_eq!(
            fs::read(store.root().join("journal.jsonl")).expect("read unchanged journal"),
            bytes
        );
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }

    #[test]
    fn recovery_of_absent_or_already_complete_journal_is_noop() {
        let store = temporary_store("recover-noop");
        assert_eq!(
            store
                .recover_journal_tail::<TestEvent>("journal", 24)
                .expect("absent journal"),
            JournalTailRecovery::None
        );
        let mut chain = EventChain::new("journal", 24);
        append_recovery_test_event(&mut chain, 1, "isolate");
        store
            .append_event("journal", 24, &chain.events()[0])
            .expect("append event");
        assert_eq!(
            store
                .recover_journal_tail::<TestEvent>("journal", 24)
                .expect("complete journal"),
            JournalTailRecovery::None
        );
        fs::remove_dir_all(store.root()).expect("remove temporary store");
    }
}
