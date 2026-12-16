//! FAS-002 cryptographic vote profile.
//!
//! This crate signs an exact canonical transition digest inside the RFC 9052
//! COSE "Signature" Sig_structure. It does not implement a full COSE_Sign
//! container, manifest authority chain, key custody, or a consensus protocol.

#![forbid(unsafe_code)]

use std::collections::BTreeSet;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest as ShaDigest, Sha256};
use symtropy_fas_certificate_envelope::{EnvelopeError, TransitionEnvelopeV1};

const TRANSITION_DOMAIN: &[u8] = b"LUMINOUS-SYMTROPY-FAS-TRANSITION-V1\0";
const VALIDATOR_SET_DOMAIN: &[u8] = b"LUMINOUS-SYMTROPY-FAS-VALIDATORS-V1\0";
const FAS_CONTENT_TYPE: &str = "application/vnd.luminous.fas-transition-v1+cbor";
const COSE_ALGORITHM_EDDSA: i64 = -8;
const MANIFEST_SCHEMA_VERSION: u64 = 1;
const MAX_COSE_SIGNERS: usize = 64;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ValidatorId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct KeyVersion(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransitionDigest([u8; 32]);

impl TransitionDigest {
    pub fn from_envelope(envelope: &TransitionEnvelopeV1) -> Result<Self, CryptoError> {
        let canonical_bytes = envelope
            .encode_canonical()
            .map_err(CryptoError::EnvelopeEncoding)?;
        let mut preimage = Vec::with_capacity(TRANSITION_DOMAIN.len() + canonical_bytes.len());
        preimage.extend_from_slice(TRANSITION_DOMAIN);
        preimage.extend_from_slice(&canonical_bytes);
        let digest = Sha256::digest(&preimage);
        let mut output = [0u8; 32];
        output.copy_from_slice(&digest);
        Ok(Self(output))
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatorManifestContext {
    pub network_id: [u8; 32],
    pub shard_id: u32,
    pub authority_epoch: u64,
    pub activation_height: u64,
    pub previous_manifest_digest: [u8; 32],
    pub trust_anchor_digest: [u8; 32],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidatorKeyEntry {
    pub validator_id: ValidatorId,
    pub key_version: KeyVersion,
    pub public_key: [u8; 32],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManifestError {
    EmptyMembership,
    DuplicateValidatorId(ValidatorId),
    DuplicatePublicKey,
    InvalidPublicKey(ValidatorId),
    WeakPublicKey(ValidatorId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatorManifest {
    network_id: [u8; 32],
    shard_id: u32,
    authority_epoch: u64,
    activation_height: u64,
    previous_manifest_digest: [u8; 32],
    trust_anchor_digest: [u8; 32],
    validators: Vec<ValidatorKeyEntry>,
}

impl ValidatorManifest {
    pub fn new(
        context: ValidatorManifestContext,
        mut validators: Vec<ValidatorKeyEntry>,
    ) -> Result<Self, ManifestError> {
        if validators.is_empty() {
            return Err(ManifestError::EmptyMembership);
        }
        validators.sort_by_key(|entry| entry.validator_id);

        let mut seen_ids = BTreeSet::new();
        let mut seen_keys = BTreeSet::new();
        for entry in &validators {
            if !seen_ids.insert(entry.validator_id) {
                return Err(ManifestError::DuplicateValidatorId(entry.validator_id));
            }
            if !seen_keys.insert(entry.public_key) {
                return Err(ManifestError::DuplicatePublicKey);
            }
            let key = VerifyingKey::from_bytes(&entry.public_key)
                .map_err(|_| ManifestError::InvalidPublicKey(entry.validator_id))?;
            if key.is_weak() {
                return Err(ManifestError::WeakPublicKey(entry.validator_id));
            }
        }

        Ok(Self {
            network_id: context.network_id,
            shard_id: context.shard_id,
            authority_epoch: context.authority_epoch,
            activation_height: context.activation_height,
            previous_manifest_digest: context.previous_manifest_digest,
            trust_anchor_digest: context.trust_anchor_digest,
            validators,
        })
    }

    pub fn validators(&self) -> &[ValidatorKeyEntry] {
        &self.validators
    }

    pub fn authority_epoch(&self) -> u64 {
        self.authority_epoch
    }

    /// Canonical, fixed-order manifest bytes. These bytes commit to the
    /// predecessor and trust-anchor digests, but this crate does not verify
    /// either authority chain.
    pub fn encode_canonical(&self) -> Vec<u8> {
        let mut output = Vec::with_capacity(128 + self.validators.len() * 48);
        write_head(&mut output, 4, 8);
        write_uint(&mut output, MANIFEST_SCHEMA_VERSION);
        write_bstr(&mut output, &self.network_id);
        write_uint(&mut output, u64::from(self.shard_id));
        write_uint(&mut output, self.authority_epoch);
        write_uint(&mut output, self.activation_height);
        write_bstr(&mut output, &self.previous_manifest_digest);
        write_bstr(&mut output, &self.trust_anchor_digest);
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
        let bytes = self.encode_canonical();
        let mut preimage = Vec::with_capacity(VALIDATOR_SET_DOMAIN.len() + bytes.len());
        preimage.extend_from_slice(VALIDATOR_SET_DOMAIN);
        preimage.extend_from_slice(&bytes);
        let digest = Sha256::digest(&preimage);
        let mut output = [0u8; 32];
        output.copy_from_slice(&digest);
        output
    }

    fn key_entry(
        &self,
        validator_id: ValidatorId,
        key_version: KeyVersion,
    ) -> Result<&ValidatorKeyEntry, CryptoError> {
        let entry = self
            .validators
            .iter()
            .find(|entry| entry.validator_id == validator_id)
            .ok_or(CryptoError::UnknownValidator(validator_id))?;
        if entry.key_version != key_version {
            return Err(CryptoError::KeyVersionMismatch {
                validator_id,
                expected: entry.key_version,
                actual: key_version,
            });
        }
        Ok(entry)
    }

    fn validate_envelope(&self, envelope: &TransitionEnvelopeV1) -> Result<(), CryptoError> {
        if envelope.network_id != self.network_id {
            return Err(CryptoError::NetworkMismatch);
        }
        if envelope.shard_id != self.shard_id {
            return Err(CryptoError::ShardMismatch);
        }
        if envelope.authority_epoch != self.authority_epoch {
            return Err(CryptoError::EpochMismatch {
                expected: self.authority_epoch,
                actual: envelope.authority_epoch,
            });
        }
        if envelope.height < self.activation_height {
            return Err(CryptoError::ManifestNotActive {
                activation_height: self.activation_height,
                envelope_height: envelope.height,
            });
        }
        if envelope.validator_set_digest != self.digest() {
            return Err(CryptoError::ValidatorSetDigestMismatch);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SignedVote {
    pub validator_id: ValidatorId,
    pub key_version: KeyVersion,
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoseSignV1 {
    pub payload: [u8; 32],
    pub votes: Vec<SignedVote>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CryptoError {
    EnvelopeEncoding(EnvelopeError),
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
    SigningKeyMismatch(ValidatorId),
    InvalidPublicKey(ValidatorId),
    WeakPublicKey(ValidatorId),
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
    TooManyCoseSigners(usize),
    MalformedCoseSign,
    CoseBodyProtectedHeadersMismatch,
    CoseSignerProtectedHeadersMismatch,
    CosePayloadMismatch,
    NonCanonicalCoseSign,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedQuorum {
    pub validator_count: usize,
    pub fault_budget: usize,
    pub quorum: usize,
    pub signer_ids: Vec<ValidatorId>,
}

/// Sign the exact FAS transition digest as the COSE_Signature Sig_structure.
///
/// Validator identity and key version are encoded inside the protected COSE
/// `kid` header; changing either invalidates the signature.
pub fn sign_vote(
    envelope: &TransitionEnvelopeV1,
    manifest: &ValidatorManifest,
    validator_id: ValidatorId,
    key_version: KeyVersion,
    signing_key: &SigningKey,
) -> Result<SignedVote, CryptoError> {
    manifest.validate_envelope(envelope)?;
    let entry = manifest.key_entry(validator_id, key_version)?;
    if signing_key.verifying_key().to_bytes() != entry.public_key {
        return Err(CryptoError::SigningKeyMismatch(validator_id));
    }
    let digest = TransitionDigest::from_envelope(envelope)?;
    let structure = build_signature_structure(digest, validator_id, key_version);
    let signature = signing_key.sign(&structure);
    Ok(SignedVote {
        validator_id,
        key_version,
        signature: signature.to_bytes(),
    })
}

/// Verify one vote against the exact active validator manifest.
pub fn verify_vote(
    envelope: &TransitionEnvelopeV1,
    manifest: &ValidatorManifest,
    vote: &SignedVote,
) -> Result<(), CryptoError> {
    manifest.validate_envelope(envelope)?;
    let entry = manifest.key_entry(vote.validator_id, vote.key_version)?;
    let key = VerifyingKey::from_bytes(&entry.public_key)
        .map_err(|_| CryptoError::InvalidPublicKey(vote.validator_id))?;
    if key.is_weak() {
        return Err(CryptoError::WeakPublicKey(vote.validator_id));
    }

    let digest = TransitionDigest::from_envelope(envelope)?;
    let structure = build_signature_structure(digest, vote.validator_id, vote.key_version);
    let signature = Signature::from_bytes(&vote.signature);
    key.verify_strict(&structure, &signature)
        .map_err(|_| CryptoError::InvalidSignature(vote.validator_id))
}

/// Verify distinct authorized votes over the same envelope and enforce the
/// reference n >= 3f+1, q = 2f+1 committee rule.
pub fn verify_quorum(
    envelope: &TransitionEnvelopeV1,
    manifest: &ValidatorManifest,
    votes: &[SignedVote],
    fault_budget: usize,
) -> Result<VerifiedQuorum, CryptoError> {
    manifest.validate_envelope(envelope)?;
    let validator_count = manifest.validators.len();
    let minimum_committee = fault_budget
        .checked_mul(3)
        .and_then(|value| value.checked_add(1))
        .ok_or(CryptoError::InvalidFaultBudget)?;
    if validator_count < minimum_committee {
        return Err(CryptoError::CommitteeTooSmall {
            validators: validator_count,
            required: minimum_committee,
        });
    }

    let quorum = fault_budget
        .checked_mul(2)
        .and_then(|value| value.checked_add(1))
        .ok_or(CryptoError::InvalidFaultBudget)?;
    if votes.len() > validator_count {
        return Err(CryptoError::TooManyVotes {
            validators: validator_count,
            votes: votes.len(),
        });
    }

    let mut signers = BTreeSet::new();
    for vote in votes {
        if !signers.insert(vote.validator_id) {
            return Err(CryptoError::DuplicateSigner(vote.validator_id));
        }
        verify_vote(envelope, manifest, vote)?;
    }
    if signers.len() < quorum {
        return Err(CryptoError::InsufficientQuorum {
            required: quorum,
            actual: signers.len(),
        });
    }

    Ok(VerifiedQuorum {
        validator_count,
        fault_budget,
        quorum,
        signer_ids: signers.into_iter().collect(),
    })
}

/// Encode a constrained COSE_Sign object:
/// [body_protected, {}, payload, [[signer_protected, {}, signature], ...]].
///
/// FAS v1 uses only protected security-sensitive headers, an attached 32-byte
/// transition-digest payload, and empty unprotected maps. This is a deliberately
/// strict profile, not a general-purpose COSE implementation.
pub fn encode_cose_sign(
    envelope: &TransitionEnvelopeV1,
    votes: &[SignedVote],
) -> Result<Vec<u8>, CryptoError> {
    if votes.len() > MAX_COSE_SIGNERS {
        return Err(CryptoError::TooManyCoseSigners(votes.len()));
    }

    let digest = TransitionDigest::from_envelope(envelope)?;
    encode_cose_sign_parts(digest.as_bytes(), votes)
}

fn encode_cose_sign_parts(
    payload: &[u8; 32],
    votes: &[SignedVote],
) -> Result<Vec<u8>, CryptoError> {
    if votes.len() > MAX_COSE_SIGNERS {
        return Err(CryptoError::TooManyCoseSigners(votes.len()));
    }

    let mut ordered_votes = votes.to_vec();
    ordered_votes.sort_by_key(|vote| vote.validator_id);

    let body_protected = body_protected_headers();
    let mut output = Vec::with_capacity(
        64 + body_protected.len() + ordered_votes.len().saturating_mul(96),
    );

    write_head(&mut output, 4, 4);
    write_bstr(&mut output, &body_protected);
    write_head(&mut output, 5, 0);
    write_bstr(&mut output, payload);
    write_head(&mut output, 4, ordered_votes.len() as u64);

    for vote in &ordered_votes {
        let signer_protected =
            signer_protected_headers(vote.validator_id, vote.key_version);
        write_head(&mut output, 4, 3);
        write_bstr(&mut output, &signer_protected);
        write_head(&mut output, 5, 0);
        write_bstr(&mut output, &vote.signature);
    }

    Ok(output)
}

/// Parse only the FAS v1 COSE_Sign profile. Reject any unprotected headers,
/// unexpected protected headers, non-preferred CBOR encodings or trailing data.
pub fn decode_cose_sign(input: &[u8]) -> Result<CoseSignV1, CryptoError> {
    let mut decoder = CborDecoder::new(input);
    if decoder.read_length(4)? != 4 {
        return Err(CryptoError::MalformedCoseSign);
    }

    let body_protected = decoder.read_bstr(128)?;
    if body_protected != body_protected_headers() {
        return Err(CryptoError::CoseBodyProtectedHeadersMismatch);
    }
    if decoder.read_length(5)? != 0 {
        return Err(CryptoError::MalformedCoseSign);
    }

    let payload = decoder.read_fixed_bstr::<32>()?;
    let signature_count = decoder.read_length(4)? as usize;
    if signature_count > MAX_COSE_SIGNERS {
        return Err(CryptoError::TooManyCoseSigners(signature_count));
    }

    let mut votes = Vec::with_capacity(signature_count);
    for _ in 0..signature_count {
        if decoder.read_length(4)? != 3 {
            return Err(CryptoError::MalformedCoseSign);
        }

        let signer_protected = decoder.read_bstr(64)?;
        let (validator_id, key_version) =
            parse_signer_protected_headers(&signer_protected)?;
        if signer_protected != signer_protected_headers(validator_id, key_version) {
            return Err(CryptoError::CoseSignerProtectedHeadersMismatch);
        }
        if decoder.read_length(5)? != 0 {
            return Err(CryptoError::MalformedCoseSign);
        }

        let signature = decoder.read_fixed_bstr::<64>()?;
        votes.push(SignedVote {
            validator_id,
            key_version,
            signature,
        });
    }

    if decoder.remaining() != 0 {
        return Err(CryptoError::MalformedCoseSign);
    }

    let canonical = encode_cose_sign_parts(&payload, &votes)?;
    if canonical != input {
        return Err(CryptoError::NonCanonicalCoseSign);
    }

    Ok(CoseSignV1 { payload, votes })
}

/// Verify a serialized FAS v1 COSE_Sign object, including its exact payload,
/// protected headers, member signatures and distinct-signer quorum.
pub fn verify_cose_sign(
    envelope: &TransitionEnvelopeV1,
    manifest: &ValidatorManifest,
    encoded: &[u8],
    fault_budget: usize,
) -> Result<VerifiedQuorum, CryptoError> {
    let cose = decode_cose_sign(encoded)?;
    let expected_digest = TransitionDigest::from_envelope(envelope)?;
    if cose.payload != *expected_digest.as_bytes() {
        return Err(CryptoError::CosePayloadMismatch);
    }
    verify_quorum(envelope, manifest, &cose.votes, fault_budget)
}

fn parse_signer_protected_headers(
    encoded: &[u8],
) -> Result<(ValidatorId, KeyVersion), CryptoError> {
    let mut decoder = CborDecoder::new(encoded);
    if decoder.read_length(5)? != 2 {
        return Err(CryptoError::CoseSignerProtectedHeadersMismatch);
    }
    if decoder.read_uint()? != 1 || decoder.read_length(1)? != 7 {
        return Err(CryptoError::CoseSignerProtectedHeadersMismatch);
    }
    if decoder.read_uint()? != 4 {
        return Err(CryptoError::CoseSignerProtectedHeadersMismatch);
    }
    let key_id = decoder.read_fixed_bstr::<8>()?;
    if decoder.remaining() != 0 {
        return Err(CryptoError::CoseSignerProtectedHeadersMismatch);
    }

    let validator_id = u32::from_be_bytes(
        key_id[..4]
            .try_into()
            .map_err(|_| CryptoError::CoseSignerProtectedHeadersMismatch)?,
    );
    let key_version = u32::from_be_bytes(
        key_id[4..]
            .try_into()
            .map_err(|_| CryptoError::CoseSignerProtectedHeadersMismatch)?,
    );
    Ok((ValidatorId(validator_id), KeyVersion(key_version)))
}

struct CborDecoder<'a> {
    input: &'a [u8],
    cursor: usize,
}

impl<'a> CborDecoder<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, cursor: 0 }
    }

    fn remaining(&self) -> usize {
        self.input.len().saturating_sub(self.cursor)
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], CryptoError> {
        let end = self
            .cursor
            .checked_add(count)
            .ok_or(CryptoError::MalformedCoseSign)?;
        let value = self
            .input
            .get(self.cursor..end)
            .ok_or(CryptoError::MalformedCoseSign)?;
        self.cursor = end;
        Ok(value)
    }

    fn read_head(&mut self, expected_major: u8) -> Result<u64, CryptoError> {
        let initial = self.take(1)?[0];
        let actual_major = initial >> 5;
        if actual_major != expected_major {
            return Err(CryptoError::MalformedCoseSign);
        }
        let additional = initial & 0x1f;
        match additional {
            0..=23 => Ok(u64::from(additional)),
            24 => {
                let value = u64::from(self.take(1)?[0]);
                if value < 24 {
                    return Err(CryptoError::MalformedCoseSign);
                }
                Ok(value)
            }
            25 => {
                let bytes: [u8; 2] = self
                    .take(2)?
                    .try_into()
                    .map_err(|_| CryptoError::MalformedCoseSign)?;
                let value = u64::from(u16::from_be_bytes(bytes));
                if value <= 0xff {
                    return Err(CryptoError::MalformedCoseSign);
                }
                Ok(value)
            }
            26 => {
                let bytes: [u8; 4] = self
                    .take(4)?
                    .try_into()
                    .map_err(|_| CryptoError::MalformedCoseSign)?;
                let value = u64::from(u32::from_be_bytes(bytes));
                if value <= 0xffff {
                    return Err(CryptoError::MalformedCoseSign);
                }
                Ok(value)
            }
            27 => {
                let bytes: [u8; 8] = self
                    .take(8)?
                    .try_into()
                    .map_err(|_| CryptoError::MalformedCoseSign)?;
                let value = u64::from_be_bytes(bytes);
                if value <= 0xffff_ffff {
                    return Err(CryptoError::MalformedCoseSign);
                }
                Ok(value)
            }
            _ => Err(CryptoError::MalformedCoseSign),
        }
    }

    fn read_uint(&mut self) -> Result<u64, CryptoError> {
        self.read_head(0)
    }

    fn read_length(&mut self, major: u8) -> Result<u64, CryptoError> {
        self.read_head(major)
    }

    fn read_bstr(&mut self, maximum: usize) -> Result<Vec<u8>, CryptoError> {
        let length = usize::try_from(self.read_length(2)?)
            .map_err(|_| CryptoError::MalformedCoseSign)?;
        if length > maximum {
            return Err(CryptoError::MalformedCoseSign);
        }
        Ok(self.take(length)?.to_vec())
    }

    fn read_fixed_bstr<const N: usize>(&mut self) -> Result<[u8; N], CryptoError> {
        let length = self.read_length(2)?;
        if length != N as u64 {
            return Err(CryptoError::MalformedCoseSign);
        }
        self.take(N)?
            .try_into()
            .map_err(|_| CryptoError::MalformedCoseSign)
    }
}

/// Return deterministic protected-header bytes for the FAS v1 body.
///
/// COSE header label 3 is Content Type. The profile-specific media type binds
/// the payload family and version. The returned bytes are placed in the COSE
/// body's `protected` bstr.
pub fn body_protected_headers() -> Vec<u8> {
    let mut output = Vec::new();
    write_head(&mut output, 5, 1);
    write_uint(&mut output, 3);
    write_text(&mut output, FAS_CONTENT_TYPE);
    output
}

/// Return deterministic protected-header bytes for one FAS EdDSA signer.
///
/// COSE label 1 is algorithm (-8 / EdDSA); label 4 is kid. The 8-byte kid is
/// validator_id || key_version, each big-endian u32. Both are protected by the
/// COSE Sig_structure.
pub fn signer_protected_headers(
    validator_id: ValidatorId,
    key_version: KeyVersion,
) -> Vec<u8> {
    let mut key_id = [0u8; 8];
    key_id[..4].copy_from_slice(&validator_id.0.to_be_bytes());
    key_id[4..].copy_from_slice(&key_version.0.to_be_bytes());

    let mut output = Vec::new();
    write_head(&mut output, 5, 2);
    write_uint(&mut output, 1);
    write_head(&mut output, 1, (-1 - COSE_ALGORITHM_EDDSA) as u64);
    write_uint(&mut output, 4);
    write_bstr(&mut output, &key_id);
    output
}

/// Construct RFC 9052's COSE `Signature` Sig_structure:
/// [context, body_protected, signer_protected, external_aad, payload].
///
/// The external AAD is the empty byte string in FAS v1 and the payload is the
/// 32-byte domain-separated FAS transition digest.
pub fn build_signature_structure(
    digest: TransitionDigest,
    validator_id: ValidatorId,
    key_version: KeyVersion,
) -> Vec<u8> {
    let body_protected = body_protected_headers();
    let signer_protected = signer_protected_headers(validator_id, key_version);

    let mut output = Vec::with_capacity(128 + body_protected.len() + signer_protected.len());
    write_head(&mut output, 4, 5);
    write_text(&mut output, "Signature");
    write_bstr(&mut output, &body_protected);
    write_bstr(&mut output, &signer_protected);
    write_bstr(&mut output, &[]);
    write_bstr(&mut output, digest.as_bytes());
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
    let major_bits = major << 5;
    match value {
        0..=23 => output.push(major_bits | value as u8),
        24..=0xff => {
            output.push(major_bits | 24);
            output.push(value as u8);
        }
        0x100..=0xffff => {
            output.push(major_bits | 25);
            output.extend_from_slice(&(value as u16).to_be_bytes());
        }
        0x1_0000..=0xffff_ffff => {
            output.push(major_bits | 26);
            output.extend_from_slice(&(value as u32).to_be_bytes());
        }
        _ => {
            output.push(major_bits | 27);
            output.extend_from_slice(&value.to_be_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NETWORK: [u8; 32] = [0x11; 32];
    const PREVIOUS_MANIFEST: [u8; 32] = [0x22; 32];
    const TRUST_ANCHOR: [u8; 32] = [0x33; 32];

    fn signing_keys() -> Vec<SigningKey> {
        vec![
            SigningKey::from_bytes(&[1; 32]),
            SigningKey::from_bytes(&[2; 32]),
            SigningKey::from_bytes(&[3; 32]),
            SigningKey::from_bytes(&[4; 32]),
        ]
    }

    fn entries(keys: &[SigningKey]) -> Vec<ValidatorKeyEntry> {
        keys.iter()
            .enumerate()
            .map(|(index, key)| ValidatorKeyEntry {
                validator_id: ValidatorId(index as u32 + 1),
                key_version: KeyVersion(1),
                public_key: key.verifying_key().to_bytes(),
            })
            .collect()
    }

    fn manifest_context() -> ValidatorManifestContext {
        ValidatorManifestContext {
            network_id: NETWORK,
            shard_id: 7,
            authority_epoch: 11,
            activation_height: 1,
            previous_manifest_digest: PREVIOUS_MANIFEST,
            trust_anchor_digest: TRUST_ANCHOR,
        }
    }

    fn fixture() -> (Vec<SigningKey>, ValidatorManifest, TransitionEnvelopeV1) {
        let keys = signing_keys();
        let manifest = ValidatorManifest::new(manifest_context(), entries(&keys))
        .expect("fixture manifest is valid");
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
        (keys, manifest, envelope)
    }

    fn vote(
        keys: &[SigningKey],
        manifest: &ValidatorManifest,
        envelope: &TransitionEnvelopeV1,
        index: usize,
    ) -> SignedVote {
        sign_vote(
            envelope,
            manifest,
            ValidatorId(index as u32 + 1),
            KeyVersion(1),
            &keys[index],
        )
        .expect("known fixture signer")
    }

    fn hex(bytes: &[u8]) -> String {
        let mut output = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            use std::fmt::Write as _;
            write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
        }
        output
    }

    #[test]
    fn rfc8032_test_vector_one_matches_exact_signature() {
        let seed: [u8; 32] = [
            0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec,
            0x2c, 0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03,
            0x1c, 0xae, 0x7f, 0x60,
        ];
        let expected_public_key = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
        let expected_signature = concat!(
            "e5564300c360ac729086e2cc806e828a",
            "84877f1eb8e5d974d873e06522490155",
            "5fb8821590a33bacc61e39701cf9b46b",
            "d25bf5f0595bbe24655141438e7a100b"
        );

        let signing_key = SigningKey::from_bytes(&seed);
        let signature = signing_key.sign(&[]);
        assert_eq!(hex(&signing_key.verifying_key().to_bytes()), expected_public_key);
        assert_eq!(hex(&signature.to_bytes()), expected_signature);
        signing_key
            .verifying_key()
            .verify_strict(&[], &signature)
            .expect("RFC 8032 known-answer signature verifies");
    }

    #[test]
    fn cose_signature_structure_matches_frozen_byte_vector() {
        let digest = TransitionDigest([0x11; 32]);
        let structure =
            build_signature_structure(digest, ValidatorId(7), KeyVersion(2));
        assert_eq!(hex(&structure), "85695369676e61747572655833a103782f6170706c69636174696f6e2f766e642e6c756d696e6f75732e6661732d7472616e736974696f6e2d76312b63626f724da20127044800000007000000024058201111111111111111111111111111111111111111111111111111111111111111");
    }

    #[test]
    fn manifest_is_canonical_and_digest_is_independent_of_input_order() {
        let keys = signing_keys();
        let entries = entries(&keys);
        let forward = ValidatorManifest::new(manifest_context(), entries.clone())
        .expect("forward manifest");
        let reverse = ValidatorManifest::new(manifest_context(), entries.into_iter().rev().collect())
        .expect("reverse manifest");

        assert_eq!(forward.encode_canonical(), reverse.encode_canonical());
        assert_eq!(forward.digest(), reverse.digest());
    }

    #[test]
    fn valid_vote_binds_validator_identity_and_key_version() {
        let (keys, manifest, envelope) = fixture();
        let signed = vote(&keys, &manifest, &envelope, 0);
        verify_vote(&envelope, &manifest, &signed).expect("valid vote");
        assert_eq!(signed.validator_id, ValidatorId(1));
        assert_eq!(signed.key_version, KeyVersion(1));
    }

    #[test]
    fn three_of_four_distinct_votes_certify_the_same_transition() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let verified = verify_quorum(&envelope, &manifest, &votes, 1).expect("3-of-4 quorum");

        assert_eq!(verified.validator_count, 4);
        assert_eq!(verified.fault_budget, 1);
        assert_eq!(verified.quorum, 3);
        assert_eq!(
            verified.signer_ids,
            vec![ValidatorId(1), ValidatorId(2), ValidatorId(3)]
        );
    }

    #[test]
    fn two_of_four_votes_do_not_meet_the_quorum_threshold() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..2)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();

        assert_eq!(
            verify_quorum(&envelope, &manifest, &votes, 1),
            Err(CryptoError::InsufficientQuorum {
                required: 3,
                actual: 2
            })
        );
    }

    #[test]
    fn duplicate_validator_identity_cannot_count_twice() {
        let (keys, manifest, envelope) = fixture();
        let first = vote(&keys, &manifest, &envelope, 0);
        assert_eq!(
            verify_quorum(&envelope, &manifest, &[first, first], 0),
            Err(CryptoError::DuplicateSigner(ValidatorId(1)))
        );
    }

    #[test]
    fn signature_from_one_transition_cannot_certify_another() {
        let (keys, manifest, envelope) = fixture();
        let signed = vote(&keys, &manifest, &envelope, 0);
        let mut other = envelope;
        other.tick_end += 1;

        assert_eq!(
            verify_vote(&other, &manifest, &signed),
            Err(CryptoError::InvalidSignature(ValidatorId(1)))
        );
    }

    #[test]
    fn signature_from_wrong_network_is_rejected_before_verification() {
        let (keys, manifest, envelope) = fixture();
        let signed = vote(&keys, &manifest, &envelope, 0);
        let mut wrong_network = envelope;
        wrong_network.network_id[0] ^= 1;

        assert_eq!(
            verify_vote(&wrong_network, &manifest, &signed),
            Err(CryptoError::NetworkMismatch)
        );
    }

    #[test]
    fn signature_from_wrong_epoch_is_rejected_before_verification() {
        let (keys, manifest, envelope) = fixture();
        let signed = vote(&keys, &manifest, &envelope, 0);
        let mut wrong_epoch = envelope;
        wrong_epoch.authority_epoch += 1;

        assert_eq!(
            verify_vote(&wrong_epoch, &manifest, &signed),
            Err(CryptoError::EpochMismatch {
                expected: 11,
                actual: 12
            })
        );
    }

    #[test]
    fn old_manifest_is_not_active_before_its_activation_height() {
        let (keys, manifest, mut envelope) = fixture();
        envelope.height = 0;
        assert_eq!(
            sign_vote(
                &envelope,
                &manifest,
                ValidatorId(1),
                KeyVersion(1),
                &keys[0]
            ),
            Err(CryptoError::ManifestNotActive {
                activation_height: 1,
                envelope_height: 0
            })
        );
    }

    #[test]
    fn key_version_is_part_of_the_protected_signer_identity() {
        let (keys, manifest, envelope) = fixture();
        let mut signed = vote(&keys, &manifest, &envelope, 0);
        signed.key_version = KeyVersion(2);

        assert_eq!(
            verify_vote(&envelope, &manifest, &signed),
            Err(CryptoError::KeyVersionMismatch {
                validator_id: ValidatorId(1),
                expected: KeyVersion(1),
                actual: KeyVersion(2)
            })
        );
    }

    #[test]
    fn a_private_key_not_bound_to_the_manifest_cannot_vote() {
        let (keys, manifest, envelope) = fixture();
        assert_eq!(
            sign_vote(
                &envelope,
                &manifest,
                ValidatorId(1),
                KeyVersion(1),
                &keys[1]
            ),
            Err(CryptoError::SigningKeyMismatch(ValidatorId(1)))
        );
    }

    #[test]
    fn altered_signature_bytes_are_rejected() {
        let (keys, manifest, envelope) = fixture();
        let mut signed = vote(&keys, &manifest, &envelope, 0);
        signed.signature[0] ^= 1;
        assert_eq!(
            verify_vote(&envelope, &manifest, &signed),
            Err(CryptoError::InvalidSignature(ValidatorId(1)))
        );
    }

    #[test]
    fn manifest_rejects_duplicate_validator_ids() {
        let keys = signing_keys();
        let mut values = entries(&keys);
        values[1].validator_id = values[0].validator_id;
        assert_eq!(
            ValidatorManifest::new(manifest_context(), values),
            Err(ManifestError::DuplicateValidatorId(ValidatorId(1)))
        );
    }

    #[test]
    fn manifest_rejects_duplicate_public_keys() {
        let keys = signing_keys();
        let mut values = entries(&keys);
        values[1].public_key = values[0].public_key;
        assert_eq!(
            ValidatorManifest::new(manifest_context(), values),
            Err(ManifestError::DuplicatePublicKey)
        );
    }

    #[test]
    fn manifest_rejects_a_weak_low_order_public_key() {
        let keys = signing_keys();
        let mut values = entries(&keys);
        let mut weak_identity = [0u8; 32];
        weak_identity[0] = 1;
        values[0].public_key = weak_identity;

        assert_eq!(
            ValidatorManifest::new(manifest_context(), values),
            Err(ManifestError::WeakPublicKey(ValidatorId(1)))
        );
    }

    #[test]
    fn manifest_rejects_an_invalid_non_canonical_public_key() {
        let keys = signing_keys();
        let mut values = entries(&keys);
        values[0].public_key = [0xff; 32];

        assert_eq!(
            ValidatorManifest::new(manifest_context(), values),
            Err(ManifestError::InvalidPublicKey(ValidatorId(1)))
        );
    }

    #[test]
    fn envelope_must_commit_to_the_exact_validator_manifest() {
        let (keys, manifest, mut envelope) = fixture();
        let signed = vote(&keys, &manifest, &envelope, 0);
        envelope.validator_set_digest[0] ^= 1;

        assert_eq!(
            verify_vote(&envelope, &manifest, &signed),
            Err(CryptoError::ValidatorSetDigestMismatch)
        );
    }

    #[test]
    fn committee_below_three_f_plus_one_is_rejected() {
        let keys = signing_keys();
        let manifest = ValidatorManifest::new(manifest_context(), entries(&keys[..2]))
        .expect("two-member manifest");
        let (_, _, mut envelope) = fixture();
        envelope.validator_set_digest = manifest.digest();

        assert_eq!(
            verify_quorum(&envelope, &manifest, &[], 1),
            Err(CryptoError::CommitteeTooSmall {
                validators: 2,
                required: 4
            })
        );
    }

    #[test]
    fn transition_digest_changes_when_a_bound_envelope_field_changes() {
        let (_, _, envelope) = fixture();
        let first = TransitionDigest::from_envelope(&envelope).expect("canonical envelope");
        let mut changed = envelope;
        changed.ruleset_digest[0] ^= 1;
        let second = TransitionDigest::from_envelope(&changed).expect("canonical envelope");
        assert_ne!(first, second);
    }

    #[test]
    fn signer_identity_and_key_version_change_the_cose_signature_input() {
        let first = build_signature_structure(
            TransitionDigest([0x11; 32]),
            ValidatorId(1),
            KeyVersion(1),
        );
        let other_validator = build_signature_structure(
            TransitionDigest([0x11; 32]),
            ValidatorId(2),
            KeyVersion(1),
        );
        let other_version = build_signature_structure(
            TransitionDigest([0x11; 32]),
            ValidatorId(1),
            KeyVersion(2),
        );
        assert_ne!(first, other_validator);
        assert_ne!(first, other_version);
    }

    #[test]
    fn serialized_cose_sign_round_trips_and_verifies_three_of_four() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let decoded = decode_cose_sign(&encoded).expect("COSE_Sign decodes");

        assert_eq!(
            decoded.payload,
            *TransitionDigest::from_envelope(&envelope)
                .expect("transition digest")
                .as_bytes()
        );
        assert_eq!(decoded.votes, votes);

        let verified =
            verify_cose_sign(&envelope, &manifest, &encoded, 1).expect("3-of-4 COSE quorum");
        assert_eq!(verified.quorum, 3);
        assert_eq!(verified.signer_ids, vec![ValidatorId(1), ValidatorId(2), ValidatorId(3)]);
    }

    #[test]
    fn cose_sign_encoder_sorts_signers_by_validator_identity() {
        let (keys, manifest, envelope) = fixture();
        let votes = vec![
            vote(&keys, &manifest, &envelope, 2),
            vote(&keys, &manifest, &envelope, 0),
            vote(&keys, &manifest, &envelope, 1),
        ];
        let canonical = encode_cose_sign(&envelope, &votes).expect("canonical COSE");
        let decoded = decode_cose_sign(&canonical).expect("canonical order");
        assert_eq!(
            decoded.votes.iter().map(|vote| vote.validator_id).collect::<Vec<_>>(),
            vec![ValidatorId(1), ValidatorId(2), ValidatorId(3)]
        );
    }

    #[test]
    fn cose_sign_decoder_rejects_noncanonical_signer_order() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let canonical = encode_cose_sign(&envelope, &votes).expect("canonical COSE");

        // Parse the canonical object, reverse the signer array, and build the
        // same semantic certificate using the raw profile encoder order.
        let parsed = decode_cose_sign(&canonical).expect("canonical source");
        let mut reversed = parsed.votes;
        reversed.reverse();

        let mut raw = Vec::new();
        let body = body_protected_headers();
        write_head(&mut raw, 4, 4);
        write_bstr(&mut raw, &body);
        write_head(&mut raw, 5, 0);
        write_bstr(&mut raw, &parsed.payload);
        write_head(&mut raw, 4, reversed.len() as u64);
        for vote in &reversed {
            let protected = signer_protected_headers(vote.validator_id, vote.key_version);
            write_head(&mut raw, 4, 3);
            write_bstr(&mut raw, &protected);
            write_head(&mut raw, 5, 0);
            write_bstr(&mut raw, &vote.signature);
        }

        assert_eq!(
            decode_cose_sign(&raw),
            Err(CryptoError::NonCanonicalCoseSign)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_wrong_payload() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let digest = TransitionDigest::from_envelope(&envelope).expect("digest");
        let payload_at = encoded
            .windows(32)
            .position(|window| window == digest.as_bytes())
            .expect("attached digest payload");
        encoded[payload_at] ^= 1;

        assert_eq!(
            verify_cose_sign(&envelope, &manifest, &encoded, 1),
            Err(CryptoError::CosePayloadMismatch)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_body_unprotected_headers() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let body_unprotected = encoded
            .iter()
            .position(|byte| *byte == 0xa0)
            .expect("body unprotected empty map");
        encoded.splice(body_unprotected..=body_unprotected, [0xa1, 0x01, 0x00]);

        assert_eq!(
            decode_cose_sign(&encoded),
            Err(CryptoError::MalformedCoseSign)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_signer_unprotected_headers() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let body_unprotected = encoded
            .iter()
            .position(|byte| *byte == 0xa0)
            .expect("body unprotected map");
        let signer_unprotected = encoded[body_unprotected + 1..]
            .iter()
            .position(|byte| *byte == 0xa0)
            .map(|offset| body_unprotected + 1 + offset)
            .expect("signer unprotected empty map");
        encoded.splice(signer_unprotected..=signer_unprotected, [0xa1, 0x01, 0x00]);

        assert_eq!(
            decode_cose_sign(&encoded),
            Err(CryptoError::MalformedCoseSign)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_changed_body_protected_headers() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let protected = body_protected_headers();
        let start = encoded
            .windows(protected.len())
            .position(|window| window == protected)
            .expect("body protected header");
        encoded[start + 2] ^= 1;

        assert_eq!(
            decode_cose_sign(&encoded),
            Err(CryptoError::CoseBodyProtectedHeadersMismatch)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_changed_signer_protected_key_id() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let protected = signer_protected_headers(ValidatorId(1), KeyVersion(1));
        let start = encoded
            .windows(protected.len())
            .position(|window| window == protected)
            .expect("signer protected header");
        let key_id_start = start + protected.len() - 8;
        encoded[key_id_start] ^= 1;

        assert_eq!(
            decode_cose_sign(&encoded),
            Err(CryptoError::CoseSignerProtectedHeadersMismatch)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_duplicate_signers() {
        let (keys, manifest, envelope) = fixture();
        let first = vote(&keys, &manifest, &envelope, 0);
        let second = vote(&keys, &manifest, &envelope, 1);
        let encoded = encode_cose_sign(&envelope, &[first, first, second])
            .expect("encoding may carry a candidate with duplicate signers");

        assert_eq!(
            verify_cose_sign(&envelope, &manifest, &encoded, 1),
            Err(CryptoError::DuplicateSigner(ValidatorId(1)))
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_insufficient_quorum() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..2)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");

        assert_eq!(
            verify_cose_sign(&envelope, &manifest, &encoded, 1),
            Err(CryptoError::InsufficientQuorum {
                required: 3,
                actual: 2
            })
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_altered_signature() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        let last = encoded.len() - 1;
        encoded[last] ^= 1;

        assert_eq!(
            verify_cose_sign(&envelope, &manifest, &encoded, 1),
            Err(CryptoError::InvalidSignature(ValidatorId(3)))
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_trailing_and_truncated_bytes() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");

        let mut trailing = encoded.clone();
        trailing.push(0);
        assert_eq!(
            decode_cose_sign(&trailing),
            Err(CryptoError::MalformedCoseSign)
        );

        let mut truncated = encoded;
        truncated.pop();
        assert_eq!(
            decode_cose_sign(&truncated),
            Err(CryptoError::MalformedCoseSign)
        );
    }

    #[test]
    fn serialized_cose_sign_rejects_non_canonical_and_indefinite_outer_array() {
        let (keys, manifest, envelope) = fixture();
        let votes = (0..3)
            .map(|index| vote(&keys, &manifest, &envelope, index))
            .collect::<Vec<_>>();
        let mut encoded = encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");

        encoded[0] = 0x9f;
        assert_eq!(
            decode_cose_sign(&encoded),
            Err(CryptoError::MalformedCoseSign)
        );

        let mut wrong_outer_length =
            encode_cose_sign(&envelope, &votes).expect("COSE_Sign encodes");
        wrong_outer_length[0] = 0x83;
        assert_eq!(
            decode_cose_sign(&wrong_outer_length),
            Err(CryptoError::MalformedCoseSign)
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
    fn shared_cross_implementation_fixture_matches_all_primary_bytes() {
        let (keys, manifest, envelope) = fixture();
        let encoded_envelope = envelope.encode_canonical().expect("canonical envelope");
        assert_eq!(hex(&encoded_envelope), shared_vector("envelope_bytes"));
        assert_eq!(hex(&manifest.encode_canonical()), shared_vector("manifest_bytes"));
        assert_eq!(hex(&manifest.digest()), shared_vector("manifest_digest"));

        let digest = TransitionDigest::from_envelope(&envelope).expect("transition digest");
        assert_eq!(hex(digest.as_bytes()), shared_vector("transition_digest"));
        assert_eq!(hex(&body_protected_headers()), shared_vector("body_protected"));
        assert_eq!(
            hex(&signer_protected_headers(ValidatorId(1), KeyVersion(1))),
            shared_vector("signer_1_key_version_1_protected")
        );
        assert_eq!(
            hex(&build_signature_structure(digest, ValidatorId(1), KeyVersion(1))),
            shared_vector("signature_structure_1_key_version_1")
        );
        let signed = vote(&keys, &manifest, &envelope, 0);
        assert_eq!(hex(&signed.signature), shared_vector("validator_1_signature"));
    }

    #[test]
    fn empty_manifest_is_rejected() {
        assert_eq!(
            ValidatorManifest::new(manifest_context(), Vec::new()),
            Err(ManifestError::EmptyMembership)
        );
    }
}
