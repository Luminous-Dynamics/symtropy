//! Independent ring-based FAS transition certificate verifier.
//!
//! This deliberately does not depend on the primary ed25519-dalek crypto
//! profile. It independently reconstructs the FAS manifest digest, COSE
//! protected headers and RFC 9052 Sig_structure, then verifies Ed25519 with
//! ring. The trust-anchor authority chain remains an external dependency.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use ring::{
    digest,
    signature::{self, UnparsedPublicKey},
};
use symtropy_fas_certificate_envelope::TransitionEnvelopeV1;

const MANIFEST_DOMAIN: &[u8] = b"LUMINOUS-SYMTROPY-FAS-VALIDATORS-V1\0";
const TRANSITION_DOMAIN: &[u8] = b"LUMINOUS-SYMTROPY-FAS-TRANSITION-V1\0";
const CONTENT_TYPE: &str = "application/vnd.luminous.fas-transition-v1+cbor";
const SCHEMA_VERSION: u64 = 1;
const COSE_EDDSA: i64 = -8;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ValidatorId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct KeyVersion(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatorKey {
    pub validator_id: ValidatorId,
    pub key_version: KeyVersion,
    pub public_key: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ManifestContext {
    pub network_id: [u8; 32],
    pub shard_id: u32,
    pub authority_epoch: u64,
    pub activation_height: u64,
    pub previous_manifest_digest: [u8; 32],
    pub trust_anchor_digest: [u8; 32],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManifestError {
    EmptyMembership,
    DuplicateValidatorId(ValidatorId),
    DuplicatePublicKey,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatorManifest {
    context: ManifestContext,
    validators: Vec<ValidatorKey>,
}

impl ValidatorManifest {
    pub fn new(
        context: ManifestContext,
        mut validators: Vec<ValidatorKey>,
    ) -> Result<Self, ManifestError> {
        if validators.is_empty() {
            return Err(ManifestError::EmptyMembership);
        }
        validators.sort_by_key(|entry| entry.validator_id);

        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for entry in &validators {
            if !ids.insert(entry.validator_id) {
                return Err(ManifestError::DuplicateValidatorId(entry.validator_id));
            }
            if !keys.insert(entry.public_key) {
                return Err(ManifestError::DuplicatePublicKey);
            }
        }

        Ok(Self {
            context,
            validators,
        })
    }

    pub fn validators(&self) -> &[ValidatorKey] {
        &self.validators
    }

    /// Independent fixed-order v1 manifest encoding.
    pub fn encode_canonical(&self) -> Vec<u8> {
        let mut output = Vec::with_capacity(256 + self.validators.len() * 48);
        write_head(&mut output, 4, 8);
        write_uint(&mut output, SCHEMA_VERSION);
        write_bstr(&mut output, &self.context.network_id);
        write_uint(&mut output, u64::from(self.context.shard_id));
        write_uint(&mut output, self.context.authority_epoch);
        write_uint(&mut output, self.context.activation_height);
        write_bstr(&mut output, &self.context.previous_manifest_digest);
        write_bstr(&mut output, &self.context.trust_anchor_digest);
        write_head(&mut output, 4, self.validators.len() as u64);
        for entry in &self.validators {
            write_head(&mut output, 4, 3);
            write_uint(&mut output, u64::from(entry.validator_id.0));
            write_uint(&mut output, u64::from(entry.key_version.0));
            write_bstr(&mut output, &entry.public_key);
        }
        output
    }

    pub fn digest(&self) -> [u8; 32] {
        let canonical = self.encode_canonical();
        let mut preimage = Vec::with_capacity(MANIFEST_DOMAIN.len() + canonical.len());
        preimage.extend_from_slice(MANIFEST_DOMAIN);
        preimage.extend_from_slice(&canonical);
        sha256(&preimage)
    }

    fn entry(
        &self,
        validator_id: ValidatorId,
        key_version: KeyVersion,
    ) -> Result<&ValidatorKey, VerifyError> {
        let entry = self
            .validators
            .iter()
            .find(|entry| entry.validator_id == validator_id)
            .ok_or(VerifyError::UnknownValidator(validator_id))?;
        if entry.key_version != key_version {
            return Err(VerifyError::KeyVersionMismatch {
                validator_id,
                expected: entry.key_version,
                actual: key_version,
            });
        }
        Ok(entry)
    }

    fn validate_envelope(&self, envelope: &TransitionEnvelopeV1) -> Result<(), VerifyError> {
        if envelope.network_id != self.context.network_id {
            return Err(VerifyError::NetworkMismatch);
        }
        if envelope.shard_id != self.context.shard_id {
            return Err(VerifyError::ShardMismatch);
        }
        if envelope.authority_epoch != self.context.authority_epoch {
            return Err(VerifyError::EpochMismatch {
                expected: self.context.authority_epoch,
                actual: envelope.authority_epoch,
            });
        }
        if envelope.height < self.context.activation_height {
            return Err(VerifyError::ManifestNotActive {
                activation_height: self.context.activation_height,
                envelope_height: envelope.height,
            });
        }
        if envelope.validator_set_digest != self.digest() {
            return Err(VerifyError::ValidatorSetDigestMismatch);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Vote {
    pub validator_id: ValidatorId,
    pub key_version: KeyVersion,
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VerifyError {
    InvalidEnvelope,
    NetworkMismatch,
    ShardMismatch,
    EpochMismatch {
        expected: u64,
        actual: u64,
    },
    ManifestNotActive {
        activation_height: u64,
        envelope_height: u64,
    },
    ValidatorSetDigestMismatch,
    UnknownValidator(ValidatorId),
    KeyVersionMismatch {
        validator_id: ValidatorId,
        expected: KeyVersion,
        actual: KeyVersion,
    },
    InvalidSignature(ValidatorId),
    InvalidFaultBudget,
    CommitteeTooSmall {
        validators: usize,
        required: usize,
    },
    TooManyVotes {
        validators: usize,
        votes: usize,
    },
    DuplicateSigner(ValidatorId),
    InsufficientQuorum {
        required: usize,
        actual: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedCertificate {
    pub validator_count: usize,
    pub fault_budget: usize,
    pub quorum: usize,
    pub signer_ids: Vec<ValidatorId>,
    pub transition_digest: [u8; 32],
}

pub fn transition_digest(
    envelope: &TransitionEnvelopeV1,
) -> Result<[u8; 32], VerifyError> {
    let canonical = envelope
        .encode_canonical()
        .map_err(|_| VerifyError::InvalidEnvelope)?;
    let mut preimage = Vec::with_capacity(TRANSITION_DOMAIN.len() + canonical.len());
    preimage.extend_from_slice(TRANSITION_DOMAIN);
    preimage.extend_from_slice(&canonical);
    Ok(sha256(&preimage))
}

pub fn verify_vote(
    envelope: &TransitionEnvelopeV1,
    manifest: &ValidatorManifest,
    vote: &Vote,
) -> Result<(), VerifyError> {
    manifest.validate_envelope(envelope)?;
    let entry = manifest.entry(vote.validator_id, vote.key_version)?;
    let digest = transition_digest(envelope)?;
    let message = signature_structure(digest, vote.validator_id, vote.key_version);
    let public_key = UnparsedPublicKey::new(&signature::ED25519, &entry.public_key);
    public_key
        .verify(&message, &vote.signature)
        .map_err(|_| VerifyError::InvalidSignature(vote.validator_id))
}

pub fn verify_quorum(
    envelope: &TransitionEnvelopeV1,
    manifest: &ValidatorManifest,
    votes: &[Vote],
    fault_budget: usize,
) -> Result<VerifiedCertificate, VerifyError> {
    manifest.validate_envelope(envelope)?;
    let count = manifest.validators.len();

    let minimum_committee = fault_budget
        .checked_mul(3)
        .and_then(|value| value.checked_add(1))
        .ok_or(VerifyError::InvalidFaultBudget)?;
    if count < minimum_committee {
        return Err(VerifyError::CommitteeTooSmall {
            validators: count,
            required: minimum_committee,
        });
    }

    let quorum = fault_budget
        .checked_mul(2)
        .and_then(|value| value.checked_add(1))
        .ok_or(VerifyError::InvalidFaultBudget)?;
    if votes.len() > count {
        return Err(VerifyError::TooManyVotes {
            validators: count,
            votes: votes.len(),
        });
    }

    let mut signers = BTreeSet::new();
    for vote in votes {
        if !signers.insert(vote.validator_id) {
            return Err(VerifyError::DuplicateSigner(vote.validator_id));
        }
        verify_vote(envelope, manifest, vote)?;
    }

    if signers.len() < quorum {
        return Err(VerifyError::InsufficientQuorum {
            required: quorum,
            actual: signers.len(),
        });
    }

    Ok(VerifiedCertificate {
        validator_count: count,
        fault_budget,
        quorum,
        signer_ids: signers.into_iter().collect(),
        transition_digest: transition_digest(envelope)?,
    })
}

/// Independent COSE body protected-header encoder: { 3: content-type }.
pub fn body_protected_headers() -> Vec<u8> {
    let mut output = Vec::new();
    write_head(&mut output, 5, 1);
    write_uint(&mut output, 3);
    write_text(&mut output, CONTENT_TYPE);
    output
}

/// Independent COSE signer protected-header encoder: { 1: -8, 4: kid }.
pub fn signer_protected_headers(
    validator_id: ValidatorId,
    key_version: KeyVersion,
) -> Vec<u8> {
    let mut kid = [0u8; 8];
    kid[..4].copy_from_slice(&validator_id.0.to_be_bytes());
    kid[4..].copy_from_slice(&key_version.0.to_be_bytes());

    let mut output = Vec::new();
    write_head(&mut output, 5, 2);
    write_uint(&mut output, 1);
    write_head(&mut output, 1, (-1 - COSE_EDDSA) as u64);
    write_uint(&mut output, 4);
    write_bstr(&mut output, &kid);
    output
}

/// Independently reconstruct RFC 9052's five-element COSE Signature Sig_structure.
pub fn signature_structure(
    digest: [u8; 32],
    validator_id: ValidatorId,
    key_version: KeyVersion,
) -> Vec<u8> {
    let body = body_protected_headers();
    let signer = signer_protected_headers(validator_id, key_version);
    let mut output = Vec::with_capacity(128 + body.len() + signer.len());
    write_head(&mut output, 4, 5);
    write_text(&mut output, "Signature");
    write_bstr(&mut output, &body);
    write_bstr(&mut output, &signer);
    write_bstr(&mut output, &[]);
    write_bstr(&mut output, &digest);
    output
}

fn sha256(message: &[u8]) -> [u8; 32] {
    let digest = digest::digest(&digest::SHA256, message);
    let mut output = [0u8; 32];
    output.copy_from_slice(digest.as_ref());
    output
}

fn write_uint(output: &mut Vec<u8>, value: u64) {
    write_head(output, 0, value);
}

fn write_bstr(output: &mut Vec<u8>, value: &[u8]) {
    write_head(output, 2, value.len() as u64);
    output.extend_from_slice(value);
}

fn write_text(output: &mut Vec<u8>, value: &str) {
    write_head(output, 3, value.len() as u64);
    output.extend_from_slice(value.as_bytes());
}

fn write_head(output: &mut Vec<u8>, major: u8, value: u64) {
    let bits = major << 5;
    match value {
        0..=23 => output.push(bits | value as u8),
        24..=0xff => {
            output.push(bits | 24);
            output.push(value as u8);
        }
        0x100..=0xffff => {
            output.push(bits | 25);
            output.extend_from_slice(&(value as u16).to_be_bytes());
        }
        0x1_0000..=0xffff_ffff => {
            output.push(bits | 26);
            output.extend_from_slice(&(value as u32).to_be_bytes());
        }
        _ => {
            output.push(bits | 27);
            output.extend_from_slice(&value.to_be_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NETWORK: [u8; 32] = [0x11; 32];
    const PREVIOUS: [u8; 32] = [0x22; 32];
    const TRUST: [u8; 32] = [0x33; 32];

    const PUBLIC_KEYS: [[u8; 32]; 4] = [
        [
            0x8a, 0x88, 0xe3, 0xdd, 0x74, 0x09, 0xf1, 0x95, 0xfd, 0x52, 0xdb, 0x2d, 0x3c, 0xba,
            0x5d, 0x72, 0xca, 0x67, 0x09, 0xbf, 0x1d, 0x94, 0x12, 0x1b, 0xf3, 0x74, 0x88, 0x01,
            0xb4, 0x0f, 0x6f, 0x5c,
        ],
        [
            0x81, 0x39, 0x77, 0x0e, 0xa8, 0x7d, 0x17, 0x5f, 0x56, 0xa3, 0x54, 0x66, 0xc3, 0x4c,
            0x7e, 0xcc, 0xcb, 0x8d, 0x8a, 0x91, 0xb4, 0xee, 0x37, 0xa2, 0x5d, 0xf6, 0x0f, 0x5b,
            0x8f, 0xc9, 0xb3, 0x94,
        ],
        [
            0xed, 0x49, 0x28, 0xc6, 0x28, 0xd1, 0xc2, 0xc6, 0xea, 0xe9, 0x03, 0x38, 0x90, 0x59,
            0x95, 0x61, 0x29, 0x59, 0x27, 0x3a, 0x5c, 0x63, 0xf9, 0x36, 0x36, 0xc1, 0x46, 0x14,
            0xac, 0x87, 0x37, 0xd1,
        ],
        [
            0xca, 0x93, 0xac, 0x17, 0x05, 0x18, 0x70, 0x71, 0xd6, 0x7b, 0x83, 0xc7, 0xff, 0x0e,
            0xfe, 0x81, 0x08, 0xe8, 0xec, 0x45, 0x30, 0x57, 0x5d, 0x77, 0x26, 0x87, 0x93, 0x33,
            0xdb, 0xda, 0xbe, 0x7c,
        ],
    ];

    const SIGNATURES: [[u8; 64]; 4] = [
        [
            0xd5, 0xde, 0x72, 0xa0, 0xba, 0x62, 0x9b, 0xac, 0x7a, 0x5c, 0x57, 0x63, 0xa6, 0x57,
            0x8e, 0x29, 0x6a, 0xad, 0xcb, 0x56, 0xe4, 0xfc, 0xf4, 0x1b, 0x86, 0xa3, 0xfc, 0x23,
            0x6b, 0x34, 0xc1, 0x6b, 0x8e, 0x89, 0x0c, 0xfc, 0x16, 0x2c, 0xff, 0x8e, 0x2a, 0x8a,
            0x22, 0xba, 0xdc, 0xcf, 0xca, 0x07, 0xc0, 0x95, 0xee, 0x8e, 0x5c, 0x9e, 0x2a, 0xaa,
            0xb6, 0x36, 0x70, 0x49, 0xf6, 0x46, 0x3f, 0x09,
        ],
        [
            0x56, 0x04, 0x4d, 0x1d, 0xb0, 0xda, 0xb1, 0xa3, 0x63, 0x4a, 0x04, 0xf3, 0x37, 0xc9,
            0xda, 0x71, 0x2b, 0x69, 0xb4, 0x3c, 0x67, 0xd8, 0x55, 0x5a, 0x71, 0xf7, 0xe1, 0xd4,
            0x7b, 0x84, 0xf4, 0x86, 0x76, 0x0a, 0xdd, 0x97, 0xbe, 0x28, 0x69, 0xf6, 0x42, 0xf0,
            0xb1, 0x3a, 0xb8, 0x0e, 0x9d, 0xb4, 0xe7, 0xdc, 0xba, 0xb4, 0x39, 0x3d, 0x1a, 0x8d,
            0xcc, 0xfd, 0x65, 0x48, 0x2c, 0xe8, 0x67, 0x0f,
        ],
        [
            0x6b, 0x74, 0x60, 0xbf, 0xa2, 0x63, 0x2c, 0x76, 0xb6, 0x1a, 0xab, 0xe7, 0x86, 0xca,
            0xdf, 0x39, 0xb1, 0x4e, 0x32, 0xe0, 0xd8, 0x46, 0x63, 0x89, 0x67, 0x2f, 0xe1, 0x77,
            0x4d, 0x42, 0x8b, 0x1e, 0x55, 0xa9, 0x85, 0x92, 0x5e, 0xae, 0xc2, 0x39, 0xd1, 0xf5,
            0xe6, 0x3e, 0xd3, 0x30, 0xeb, 0xc3, 0x7c, 0x4a, 0xf6, 0xeb, 0x07, 0x11, 0x41, 0x93,
            0xfa, 0xb6, 0x11, 0x12, 0x5f, 0x5d, 0x3e, 0x07,
        ],
        [
            0xa9, 0x0d, 0x4c, 0xae, 0x5c, 0xd0, 0xa7, 0xdb, 0x56, 0xf8, 0x67, 0x45, 0x8f, 0x15,
            0x1b, 0x5d, 0x25, 0x37, 0xdc, 0x6d, 0xfe, 0x09, 0xa7, 0xa2, 0x58, 0xea, 0x66, 0xaf,
            0x2a, 0x2c, 0xe2, 0xa6, 0x76, 0x71, 0x00, 0xad, 0x05, 0xd0, 0x8c, 0x64, 0x0a, 0xdc,
            0xf8, 0x44, 0xfb, 0x25, 0xed, 0xd1, 0xfc, 0x17, 0xc9, 0x8b, 0xdc, 0x16, 0x27, 0x46,
            0xd3, 0x99, 0x28, 0xef, 0x92, 0xeb, 0xfb, 0x08,
        ],
    ];

    fn fixture() -> (ValidatorManifest, TransitionEnvelopeV1, Vec<Vote>) {
        let context = ManifestContext {
            network_id: NETWORK,
            shard_id: 7,
            authority_epoch: 11,
            activation_height: 1,
            previous_manifest_digest: PREVIOUS,
            trust_anchor_digest: TRUST,
        };
        let entries = PUBLIC_KEYS
            .iter()
            .enumerate()
            .map(|(index, public_key)| ValidatorKey {
                validator_id: ValidatorId(index as u32 + 1),
                key_version: KeyVersion(1),
                public_key: *public_key,
            })
            .collect();
        let manifest = ValidatorManifest::new(context, entries).expect("fixture manifest");
        let envelope = TransitionEnvelopeV1 {
            network_id: NETWORK,
            match_id: [0x44; 16],
            shard_id: 7,
            authority_epoch: 11,
            height: 1,
            tick_start: 10,
            tick_end: 12,
            prior_certificate_digest: [0x55; 32],
            prior_state_root: [0x66; 32],
            input_batch_digest: [0x77; 32],
            ruleset_digest: [0x88; 32],
            execution_profile_digest: [0x99; 32],
            resulting_state_root: [0xaa; 32],
            disclosure_manifest_digest: [0xbb; 32],
            validator_set_digest: manifest.digest(),
        };
        let votes = SIGNATURES
            .iter()
            .enumerate()
            .map(|(index, signature)| Vote {
                validator_id: ValidatorId(index as u32 + 1),
                key_version: KeyVersion(1),
                signature: *signature,
            })
            .collect();
        (manifest, envelope, votes)
    }

    fn hex(bytes: &[u8]) -> String {
        let mut output = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            use std::fmt::Write as _;
            write!(&mut output, "{byte:02x}").expect("write to String");
        }
        output
    }

    #[test]
    fn independent_ring_verifier_accepts_external_three_of_four_certificate() {
        let (manifest, envelope, votes) = fixture();
        let certificate = verify_quorum(&envelope, &manifest, &votes[..3], 1)
            .expect("independent ring-based 3-of-4 verifier");
        assert_eq!(certificate.validator_count, 4);
        assert_eq!(certificate.fault_budget, 1);
        assert_eq!(certificate.quorum, 3);
        assert_eq!(
            certificate.signer_ids,
            vec![ValidatorId(1), ValidatorId(2), ValidatorId(3)]
        );
    }

    #[test]
    fn external_manifest_and_transition_digest_vectors_match() {
        let (manifest, envelope, _) = fixture();
        assert_eq!(
            hex(&manifest.digest()),
            "d434b97c4001d76582cae153d504c5ce144199d3edf2ebf5f53004884554c0c2"
        );
        assert_eq!(
            hex(&transition_digest(&envelope).expect("envelope digest")),
            "4dcdd9c17a0a442ed5c02ecde159d1fa3f69ae66a98d8fe68ad7ccc262158656"
        );
    }

    #[test]
    fn independent_cose_sig_structure_matches_external_vector() {
        let digest = [
            0x4d, 0xcd, 0xd9, 0xc1, 0x7a, 0x0a, 0x44, 0x2e, 0xd5, 0xc0, 0x2e, 0xcd, 0xe1, 0x59,
            0xd1, 0xfa, 0x3f, 0x69, 0xae, 0x66, 0xa9, 0x8d, 0x8f, 0xe6, 0x8a, 0xd7, 0xcc, 0xc2,
            0x62, 0x15, 0x86, 0x56,
        ];
        let structure = signature_structure(digest, ValidatorId(1), KeyVersion(1));
        assert_eq!(
            hex(&structure),
            "85695369676e61747572655833a103782f6170706c69636174696f6e2f766e642e6c756d696e6f75732e6661732d7472616e736974696f6e2d76312b63626f724da20127044800000001000000014058204dcdd9c17a0a442ed5c02ecde159d1fa3f69ae66a98d8fe68ad7ccc262158656"
        );
    }

    #[test]
    fn one_signature_from_each_manifest_member_verifies() {
        let (manifest, envelope, votes) = fixture();
        for vote in &votes {
            verify_vote(&envelope, &manifest, vote).expect("external signature verifies");
        }
    }

    #[test]
    fn invalid_or_altered_signature_rejects() {
        let (manifest, envelope, mut votes) = fixture();
        votes[0].signature[0] ^= 1;
        assert_eq!(
            verify_vote(&envelope, &manifest, &votes[0]),
            Err(VerifyError::InvalidSignature(ValidatorId(1)))
        );
    }

    #[test]
    fn a_signature_cannot_be_replayed_for_a_changed_transition() {
        let (manifest, envelope, votes) = fixture();
        let mut altered = envelope;
        altered.tick_end += 1;
        assert_eq!(
            verify_vote(&altered, &manifest, &votes[0]),
            Err(VerifyError::InvalidSignature(ValidatorId(1)))
        );
    }

    #[test]
    fn wrong_network_and_epoch_reject_before_signature_verification() {
        let (manifest, envelope, votes) = fixture();
        let mut wrong_network = envelope;
        wrong_network.network_id[0] ^= 1;
        assert_eq!(
            verify_vote(&wrong_network, &manifest, &votes[0]),
            Err(VerifyError::NetworkMismatch)
        );

        let mut wrong_epoch = envelope;
        wrong_epoch.authority_epoch += 1;
        assert_eq!(
            verify_vote(&wrong_epoch, &manifest, &votes[0]),
            Err(VerifyError::EpochMismatch {
                expected: 11,
                actual: 12
            })
        );
    }

    #[test]
    fn wrong_key_version_and_unknown_signer_reject() {
        let (manifest, envelope, mut votes) = fixture();
        votes[0].key_version = KeyVersion(2);
        assert_eq!(
            verify_vote(&envelope, &manifest, &votes[0]),
            Err(VerifyError::KeyVersionMismatch {
                validator_id: ValidatorId(1),
                expected: KeyVersion(1),
                actual: KeyVersion(2)
            })
        );

        let unknown = Vote {
            validator_id: ValidatorId(99),
            key_version: KeyVersion(1),
            signature: [0; 64],
        };
        assert_eq!(
            verify_vote(&envelope, &manifest, &unknown),
            Err(VerifyError::UnknownValidator(ValidatorId(99)))
        );
    }

    #[test]
    fn duplicate_signer_and_insufficient_quorum_reject() {
        let (manifest, envelope, votes) = fixture();
        assert_eq!(
            verify_quorum(&envelope, &manifest, &[votes[0], votes[0]], 1),
            Err(VerifyError::DuplicateSigner(ValidatorId(1)))
        );
        assert_eq!(
            verify_quorum(&envelope, &manifest, &votes[..2], 1),
            Err(VerifyError::InsufficientQuorum {
                required: 3,
                actual: 2
            })
        );
    }

    #[test]
    fn wrong_manifest_commitment_and_inactive_manifest_reject() {
        let (manifest, mut envelope, votes) = fixture();
        envelope.validator_set_digest[0] ^= 1;
        assert_eq!(
            verify_vote(&envelope, &manifest, &votes[0]),
            Err(VerifyError::ValidatorSetDigestMismatch)
        );

        let (_, mut envelope, _) = fixture();
        envelope.height = 0;
        assert_eq!(
            verify_vote(&envelope, &manifest, &votes[0]),
            Err(VerifyError::ManifestNotActive {
                activation_height: 1,
                envelope_height: 0
            })
        );
    }

    #[test]
    fn committee_size_below_three_f_plus_one_rejects() {
        let (manifest, envelope, _) = fixture();
        assert_eq!(
            verify_quorum(&envelope, &manifest, &[], 2),
            Err(VerifyError::CommitteeTooSmall {
                validators: 4,
                required: 7
            })
        );
    }

    #[test]
    fn too_many_votes_reject() {
        let (manifest, envelope, votes) = fixture();
        let all = [votes[0], votes[1], votes[2], votes[3], votes[0]];
        assert_eq!(
            verify_quorum(&envelope, &manifest, &all, 1),
            Err(VerifyError::TooManyVotes {
                validators: 4,
                votes: 5
            })
        );
    }

    #[test]
    fn manifest_sorting_is_independent_of_input_order() {
        let (manifest, _, _) = fixture();
        let mut reversed = manifest.validators.clone();
        reversed.reverse();
        let rebuilt =
            ValidatorManifest::new(manifest.context, reversed).expect("reverse manifest");
        assert_eq!(manifest.encode_canonical(), rebuilt.encode_canonical());
        assert_eq!(manifest.digest(), rebuilt.digest());
    }

    #[test]
    fn duplicate_manifest_identity_or_key_rejects() {
        let (manifest, _, _) = fixture();
        let mut duplicated_id = manifest.validators.clone();
        duplicated_id[1].validator_id = duplicated_id[0].validator_id;
        assert_eq!(
            ValidatorManifest::new(manifest.context, duplicated_id),
            Err(ManifestError::DuplicateValidatorId(ValidatorId(1)))
        );

        let mut duplicated_key = manifest.validators.clone();
        duplicated_key[1].public_key = duplicated_key[0].public_key;
        assert_eq!(
            ValidatorManifest::new(manifest.context, duplicated_key),
            Err(ManifestError::DuplicatePublicKey)
        );
    }

    #[test]
    fn empty_manifest_rejects() {
        let (manifest, _, _) = fixture();
        assert_eq!(
            ValidatorManifest::new(manifest.context, Vec::new()),
            Err(ManifestError::EmptyMembership)
        );
    }

    fn shared_vector(name: &str) -> &'static str {
        let prefix = format!("{name}=");
        include_str!("../../fixtures/fas-v1-cross-implementation-vectors.txt")
            .lines()
            .find_map(|line| line.strip_prefix(&prefix))
            .expect("shared cross-implementation vector exists")
    }

    #[test]
    fn shared_cross_implementation_fixture_matches_independent_bytes() {
        let (manifest, envelope, votes) = fixture();
        assert_eq!(
            hex(&envelope.encode_canonical().expect("canonical envelope")),
            shared_vector("envelope_bytes")
        );
        assert_eq!(hex(&manifest.encode_canonical()), shared_vector("manifest_bytes"));
        assert_eq!(hex(&manifest.digest()), shared_vector("manifest_digest"));
        assert_eq!(
            hex(&transition_digest(&envelope).expect("transition digest")),
            shared_vector("transition_digest")
        );
        assert_eq!(hex(&body_protected_headers()), shared_vector("body_protected"));
        assert_eq!(
            hex(&signer_protected_headers(ValidatorId(1), KeyVersion(1))),
            shared_vector("signer_1_key_version_1_protected")
        );
        assert_eq!(
            hex(&signature_structure(
                transition_digest(&envelope).expect("transition digest"),
                ValidatorId(1),
                KeyVersion(1)
            )),
            shared_vector("signature_structure_1_key_version_1")
        );
        assert_eq!(
            hex(&votes[0].signature),
            shared_vector("validator_1_signature")
        );
        for (index, vote) in votes.iter().enumerate() {
            assert_eq!(
                hex(&vote.signature),
                shared_vector(&format!("validator_{}_signature", index + 1))
            );
        }
    }

    #[test]
    fn ring_verifies_the_rfc8032_first_known_answer_vector() {
        let public_key = [
            0xd7, 0x5a, 0x98, 0x01, 0x82, 0xb1, 0x0a, 0xb7, 0xd5, 0x4b, 0xfe, 0xd3, 0xc9, 0x64,
            0x07, 0x3a, 0x0e, 0xe1, 0x72, 0xf3, 0xda, 0xa6, 0x23, 0x25, 0xaf, 0x02, 0x1a, 0x68,
            0xf7, 0x07, 0x51, 0x1a,
        ];
        let signature = [
            0xe5, 0x56, 0x43, 0x00, 0xc3, 0x60, 0xac, 0x72, 0x90, 0x86, 0xe2, 0xcc, 0x80, 0x6e,
            0x82, 0x8a, 0x84, 0x87, 0x7f, 0x1e, 0xb8, 0xe5, 0xd9, 0x74, 0xd8, 0x73, 0xe0, 0x65,
            0x22, 0x49, 0x01, 0x55, 0x5f, 0xb8, 0x82, 0x15, 0x90, 0xa3, 0x3b, 0xac, 0xc6, 0x1e,
            0x39, 0x70, 0x1c, 0xf9, 0xb4, 0x6b, 0xd2, 0x5b, 0xf5, 0xf0, 0x59, 0x5b, 0xbe, 0x24,
            0x65, 0x51, 0x41, 0x43, 0x8e, 0x7a, 0x10, 0x0b,
        ];
        UnparsedPublicKey::new(&signature::ED25519, &public_key)
            .verify(&[], &signature)
            .expect("ring accepts RFC8032 vector 1");
    }
}
