//! Restricted deterministic-CBOR encoder/decoder for FAS transition v1.
//!
//! This crate intentionally contains no cryptography. Canonical encoding is a
//! precondition for hashes/signatures, not an authentication mechanism.

#![forbid(unsafe_code)]

const SCHEMA_VERSION: u64 = 1;
const MESSAGE_KIND: &[u8] = b"FAS-TRANSITION";
const ARRAY_LENGTH: u64 = 17;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TransitionEnvelopeV1 {
    pub network_id: [u8; 32],
    pub match_id: [u8; 16],
    pub shard_id: u32,
    pub authority_epoch: u64,
    pub height: u64,
    pub tick_start: u64,
    pub tick_end: u64,
    pub prior_certificate_digest: [u8; 32],
    pub prior_state_root: [u8; 32],
    pub input_batch_digest: [u8; 32],
    pub ruleset_digest: [u8; 32],
    pub execution_profile_digest: [u8; 32],
    pub resulting_state_root: [u8; 32],
    pub disclosure_manifest_digest: [u8; 32],
    pub validator_set_digest: [u8; 32],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnvelopeError {
    UnexpectedEnd,
    InvalidMajorType { expected: u8, actual: u8 },
    IndefiniteLengthNotAllowed,
    ReservedAdditionalInformation(u8),
    NonPreferredInteger,
    InvalidArrayLength { expected: u64, actual: u64 },
    InvalidFieldLength { expected: usize, actual: u64 },
    UnsupportedSchemaVersion(u64),
    WrongMessageKind,
    ShardIdOutOfRange(u64),
    InvalidTickRange { start: u64, end: u64 },
    TrailingBytes(usize),
    NonCanonicalEncoding,
}

impl TransitionEnvelopeV1 {
    pub fn validate(&self) -> Result<(), EnvelopeError> {
        if self.tick_end < self.tick_start {
            return Err(EnvelopeError::InvalidTickRange {
                start: self.tick_start,
                end: self.tick_end,
            });
        }
        Ok(())
    }

    /// Encode the exact 17-element FAS transition-v1 array.
    pub fn encode_canonical(&self) -> Result<Vec<u8>, EnvelopeError> {
        self.validate()?;

        let mut output = Vec::with_capacity(360);
        write_head(&mut output, 4, ARRAY_LENGTH);
        write_uint(&mut output, SCHEMA_VERSION);
        write_bytes(&mut output, MESSAGE_KIND);
        write_bytes(&mut output, &self.network_id);
        write_bytes(&mut output, &self.match_id);
        write_uint(&mut output, u64::from(self.shard_id));
        write_uint(&mut output, self.authority_epoch);
        write_uint(&mut output, self.height);
        write_uint(&mut output, self.tick_start);
        write_uint(&mut output, self.tick_end);
        write_bytes(&mut output, &self.prior_certificate_digest);
        write_bytes(&mut output, &self.prior_state_root);
        write_bytes(&mut output, &self.input_batch_digest);
        write_bytes(&mut output, &self.ruleset_digest);
        write_bytes(&mut output, &self.execution_profile_digest);
        write_bytes(&mut output, &self.resulting_state_root);
        write_bytes(&mut output, &self.disclosure_manifest_digest);
        write_bytes(&mut output, &self.validator_set_digest);
        Ok(output)
    }

    /// Decode and reject anything outside the restricted deterministic-CBOR
    /// profile. A successful result round-trips to exactly the input bytes.
    pub fn decode_canonical(input: &[u8]) -> Result<Self, EnvelopeError> {
        let mut decoder = Decoder::new(input);
        let array_length = decoder.read_length(4)?;
        if array_length != ARRAY_LENGTH {
            return Err(EnvelopeError::InvalidArrayLength {
                expected: ARRAY_LENGTH,
                actual: array_length,
            });
        }

        let schema = decoder.read_uint()?;
        if schema != SCHEMA_VERSION {
            return Err(EnvelopeError::UnsupportedSchemaVersion(schema));
        }

        let message_kind = decoder.read_fixed_bytes::<14>()?;
        if message_kind.as_slice() != MESSAGE_KIND {
            return Err(EnvelopeError::WrongMessageKind);
        }

        let network_id = decoder.read_fixed_bytes::<32>()?;
        let match_id = decoder.read_fixed_bytes::<16>()?;
        let shard = decoder.read_uint()?;
        let shard_id = u32::try_from(shard).map_err(|_| EnvelopeError::ShardIdOutOfRange(shard))?;
        let authority_epoch = decoder.read_uint()?;
        let height = decoder.read_uint()?;
        let tick_start = decoder.read_uint()?;
        let tick_end = decoder.read_uint()?;
        let prior_certificate_digest = decoder.read_fixed_bytes::<32>()?;
        let prior_state_root = decoder.read_fixed_bytes::<32>()?;
        let input_batch_digest = decoder.read_fixed_bytes::<32>()?;
        let ruleset_digest = decoder.read_fixed_bytes::<32>()?;
        let execution_profile_digest = decoder.read_fixed_bytes::<32>()?;
        let resulting_state_root = decoder.read_fixed_bytes::<32>()?;
        let disclosure_manifest_digest = decoder.read_fixed_bytes::<32>()?;
        let validator_set_digest = decoder.read_fixed_bytes::<32>()?;

        if decoder.remaining() != 0 {
            return Err(EnvelopeError::TrailingBytes(decoder.remaining()));
        }

        let envelope = Self {
            network_id,
            match_id,
            shard_id,
            authority_epoch,
            height,
            tick_start,
            tick_end,
            prior_certificate_digest,
            prior_state_root,
            input_batch_digest,
            ruleset_digest,
            execution_profile_digest,
            resulting_state_root,
            disclosure_manifest_digest,
            validator_set_digest,
        };
        envelope.validate()?;

        if envelope.encode_canonical()? != input {
            return Err(EnvelopeError::NonCanonicalEncoding);
        }
        Ok(envelope)
    }
}

fn write_uint(output: &mut Vec<u8>, value: u64) {
    write_head(output, 0, value);
}

fn write_bytes(output: &mut Vec<u8>, value: &[u8]) {
    write_head(output, 2, value.len() as u64);
    output.extend_from_slice(value);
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

struct Decoder<'a> {
    input: &'a [u8],
    cursor: usize,
}

impl<'a> Decoder<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, cursor: 0 }
    }

    fn remaining(&self) -> usize {
        self.input.len().saturating_sub(self.cursor)
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], EnvelopeError> {
        let end = self
            .cursor
            .checked_add(count)
            .ok_or(EnvelopeError::UnexpectedEnd)?;
        let bytes = self
            .input
            .get(self.cursor..end)
            .ok_or(EnvelopeError::UnexpectedEnd)?;
        self.cursor = end;
        Ok(bytes)
    }

    fn read_head(&mut self, expected_major: u8) -> Result<u64, EnvelopeError> {
        let initial = *self.take(1)?.first().ok_or(EnvelopeError::UnexpectedEnd)?;
        let actual_major = initial >> 5;
        if actual_major != expected_major {
            return Err(EnvelopeError::InvalidMajorType {
                expected: expected_major,
                actual: actual_major,
            });
        }

        let additional = initial & 0x1f;
        match additional {
            0..=23 => Ok(u64::from(additional)),
            24 => {
                let value = u64::from(self.take(1)?[0]);
                if value < 24 {
                    return Err(EnvelopeError::NonPreferredInteger);
                }
                Ok(value)
            }
            25 => {
                let raw: [u8; 2] = self
                    .take(2)?
                    .try_into()
                    .map_err(|_| EnvelopeError::UnexpectedEnd)?;
                let value = u64::from(u16::from_be_bytes(raw));
                if value <= 0xff {
                    return Err(EnvelopeError::NonPreferredInteger);
                }
                Ok(value)
            }
            26 => {
                let raw: [u8; 4] = self
                    .take(4)?
                    .try_into()
                    .map_err(|_| EnvelopeError::UnexpectedEnd)?;
                let value = u64::from(u32::from_be_bytes(raw));
                if value <= 0xffff {
                    return Err(EnvelopeError::NonPreferredInteger);
                }
                Ok(value)
            }
            27 => {
                let raw: [u8; 8] = self
                    .take(8)?
                    .try_into()
                    .map_err(|_| EnvelopeError::UnexpectedEnd)?;
                let value = u64::from_be_bytes(raw);
                if value <= 0xffff_ffff {
                    return Err(EnvelopeError::NonPreferredInteger);
                }
                Ok(value)
            }
            31 => Err(EnvelopeError::IndefiniteLengthNotAllowed),
            reserved => Err(EnvelopeError::ReservedAdditionalInformation(reserved)),
        }
    }

    fn read_uint(&mut self) -> Result<u64, EnvelopeError> {
        self.read_head(0)
    }

    fn read_length(&mut self, major: u8) -> Result<u64, EnvelopeError> {
        self.read_head(major)
    }

    fn read_fixed_bytes<const N: usize>(&mut self) -> Result<[u8; N], EnvelopeError> {
        let length = self.read_length(2)?;
        if length != N as u64 {
            return Err(EnvelopeError::InvalidFieldLength {
                expected: N,
                actual: length,
            });
        }
        self.take(N)?
            .try_into()
            .map_err(|_| EnvelopeError::UnexpectedEnd)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTOR_HEX: &str = "91014e4641532d5452414e534954494f4e582011111111111111111111111111111111111111111111111111111111111111115022222222222222222222222222222222070b010a0c582033333333333333333333333333333333333333333333333333333333333333335820444444444444444444444444444444444444444444444444444444444444444458205555555555555555555555555555555555555555555555555555555555555555582066666666666666666666666666666666666666666666666666666666666666665820777777777777777777777777777777777777777777777777777777777777777758208888888888888888888888888888888888888888888888888888888888888888582099999999999999999999999999999999999999999999999999999999999999995820aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    fn hex(bytes: &[u8]) -> String {
        let mut output = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            use std::fmt::Write as _;
            write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
        }
        output
    }

    fn fixture() -> TransitionEnvelopeV1 {
        TransitionEnvelopeV1 {
            network_id: [0x11; 32],
            match_id: [0x22; 16],
            shard_id: 7,
            authority_epoch: 11,
            height: 1,
            tick_start: 10,
            tick_end: 12,
            prior_certificate_digest: [0x33; 32],
            prior_state_root: [0x44; 32],
            input_batch_digest: [0x55; 32],
            ruleset_digest: [0x66; 32],
            execution_profile_digest: [0x77; 32],
            resulting_state_root: [0x88; 32],
            disclosure_manifest_digest: [0x99; 32],
            validator_set_digest: [0xaa; 32],
        }
    }

    #[test]
    fn canonical_encoding_matches_frozen_language_neutral_vector() {
        let encoded = fixture().encode_canonical().expect("valid fixture");
        assert_eq!(encoded.len(), 345);
        assert_eq!(hex(&encoded), VECTOR_HEX);
    }

    #[test]
    fn decode_round_trips_frozen_vector() {
        let expected = fixture();
        let bytes = expected.encode_canonical().expect("valid fixture");
        assert_eq!(TransitionEnvelopeV1::decode_canonical(&bytes), Ok(expected));
    }

    #[test]
    fn decoder_rejects_non_preferred_integer_representation() {
        let mut bytes = fixture().encode_canonical().expect("valid fixture");
        // The shard_id (7) follows array header, version, message-kind,
        // network_id and match_id. Replace the one-byte integer with 0x18 0x07.
        let shard_offset = 1 + 1 + 1 + 14 + 2 + 32 + 1 + 16;
        assert_eq!(bytes[shard_offset], 7);
        bytes.splice(shard_offset..=shard_offset, [0x18, 0x07]);
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&bytes),
            Err(EnvelopeError::NonPreferredInteger)
        );
    }

    #[test]
    fn decoder_rejects_indefinite_array_and_map_substitution() {
        let mut indefinite = fixture().encode_canonical().expect("valid fixture");
        indefinite[0] = 0x9f;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&indefinite),
            Err(EnvelopeError::IndefiniteLengthNotAllowed)
        );

        let mut map = fixture().encode_canonical().expect("valid fixture");
        map[0] = 0xa0;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&map),
            Err(EnvelopeError::InvalidMajorType {
                expected: 4,
                actual: 5
            })
        );
    }

    #[test]
    fn decoder_rejects_unknown_schema_and_wrong_message_kind() {
        let mut schema = fixture().encode_canonical().expect("valid fixture");
        schema[1] = 2;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&schema),
            Err(EnvelopeError::UnsupportedSchemaVersion(2))
        );

        let mut kind = fixture().encode_canonical().expect("valid fixture");
        kind[3] = b'X';
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&kind),
            Err(EnvelopeError::WrongMessageKind)
        );
    }

    #[test]
    fn decoder_rejects_wrong_field_length_and_wrong_array_length() {
        let mut short_network = fixture().encode_canonical().expect("valid fixture");
        short_network[17..19].copy_from_slice(&[0x58, 0x1f]);
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&short_network),
            Err(EnvelopeError::InvalidFieldLength {
                expected: 32,
                actual: 31
            })
        );

        let mut wrong_array = fixture().encode_canonical().expect("valid fixture");
        wrong_array[0] = 0x90;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&wrong_array),
            Err(EnvelopeError::InvalidArrayLength {
                expected: 17,
                actual: 16
            })
        );
    }

    #[test]
    fn decoder_rejects_trailing_bytes() {
        let mut bytes = fixture().encode_canonical().expect("valid fixture");
        bytes.push(0);
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&bytes),
            Err(EnvelopeError::TrailingBytes(1))
        );
    }

    #[test]
    fn encoder_and_decoder_reject_tick_rollback() {
        let mut invalid = fixture();
        invalid.tick_start = 13;
        assert_eq!(
            invalid.encode_canonical(),
            Err(EnvelopeError::InvalidTickRange { start: 13, end: 12 })
        );

        let mut bytes = fixture().encode_canonical().expect("valid fixture");
        // tick_start=10 is at offset 71; tick_end=12 is at offset 72.
        bytes[72] = 9;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&bytes),
            Err(EnvelopeError::InvalidTickRange { start: 10, end: 9 })
        );
    }

    #[test]
    fn fixed_field_order_and_message_discriminator_are_stable() {
        let bytes = fixture().encode_canonical().expect("valid fixture");
        assert_eq!(&bytes[0..3], &[0x91, 0x01, 0x4e]);
        assert_eq!(&bytes[3..17], MESSAGE_KIND);
        assert_eq!(bytes[17], 0x58);
        assert_eq!(bytes[18], 0x20);
    }

    #[test]
    fn decoder_rejects_tag_and_float_major_types() {
        let mut tagged = fixture().encode_canonical().expect("valid fixture");
        tagged[0] = 0xc0;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&tagged),
            Err(EnvelopeError::InvalidMajorType {
                expected: 4,
                actual: 6
            })
        );

        let mut float = fixture().encode_canonical().expect("valid fixture");
        float[0] = 0xf9;
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&float),
            Err(EnvelopeError::InvalidMajorType {
                expected: 4,
                actual: 7
            })
        );
    }

    #[test]
    fn decoder_rejects_truncated_input() {
        let mut bytes = fixture().encode_canonical().expect("valid fixture");
        bytes.truncate(bytes.len() - 1);
        assert_eq!(
            TransitionEnvelopeV1::decode_canonical(&bytes),
            Err(EnvelopeError::UnexpectedEnd)
        );
    }
}
