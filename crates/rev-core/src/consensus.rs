//! ECLIPSE authenticated-vote research scaffolding.
//!
//! This module verifies Ed25519 votes and quorum certificates. It is not a
//! complete BFT consensus protocol: proposal dissemination, leader selection,
//! locks, view changes, timeout handling, validator reconfiguration, and
//! safety/liveness proofs are intentionally out of scope.

use std::collections::{BTreeMap, BTreeSet};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatorSet {
    members: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuorumCertificate {
    pub block_hash: String,
    pub voters: Vec<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConsensusError {
    #[error("validator set must not be empty")]
    EmptyValidatorSet,
    #[error("protocol version zero is reserved")]
    InvalidProtocolVersion,
    #[error("certificate contains duplicate voters")]
    DuplicateVoter,
    #[error("certificate contains an unknown validator")]
    UnknownValidator,
    #[error("certificate does not reach the configured quorum")]
    InsufficientQuorum,
    #[error("validator identifier or block hash is empty")]
    EmptyField,
    #[error("validator public key is invalid")]
    InvalidPublicKey,
    #[error("vote signature has an invalid length")]
    InvalidSignatureLength,
    #[error("vote signature verification failed")]
    InvalidSignature,
    #[error("certificate votes do not agree on chain, height, step, round, and block")]
    ConflictingVotes,
    #[error("validator already signed a different block for this vote slot")]
    EquivocationPrevented,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedValidatorSet {
    protocol_version: u32,
    validator_set_id: String,
    members: BTreeMap<String, VerifyingKey>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VoteStep {
    Prevote,
    Precommit,
}

impl VoteStep {
    fn as_byte(self) -> u8 {
        match self {
            Self::Prevote => 1,
            Self::Precommit => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vote {
    pub chain_id: String,
    pub protocol_version: u32,
    pub validator_set_id: String,
    pub step: VoteStep,
    pub height: u64,
    pub round: u64,
    pub block_hash: String,
    pub validator_id: String,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedQuorumCertificate {
    pub chain_id: String,
    pub protocol_version: u32,
    pub validator_set_id: String,
    pub step: VoteStep,
    pub height: u64,
    pub round: u64,
    pub block_hash: String,
    pub votes: Vec<Vote>,
}

/// All consensus fields bound into a validator vote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoteTarget {
    pub chain_id: String,
    pub protocol_version: u32,
    pub validator_set_id: String,
    pub height: u64,
    pub step: VoteStep,
    pub round: u64,
    pub block_hash: String,
    pub validator_id: String,
}

type VoteSlot = (String, u32, String, u64, VoteStep, u64, String);

/// In-memory guard against signing conflicting blocks in the same vote slot.
///
/// This guard is process-local. A production signer must persist this state
/// atomically before releasing signatures and protect it against rollback.
#[derive(Debug, Default)]
pub struct VoteGuard {
    signed: BTreeMap<VoteSlot, String>,
}

impl ValidatorSet {
    pub fn new<I, S>(members: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            members: members.into_iter().map(Into::into).collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Checks >2/3 quorum arithmetic only. This is not signature verification.
    pub fn verify_simulated(&self, qc: &QuorumCertificate) -> Result<(), ConsensusError> {
        if self.members.is_empty() {
            return Err(ConsensusError::EmptyValidatorSet);
        }
        let voters: BTreeSet<_> = qc.voters.iter().collect();
        if voters.len() != qc.voters.len() {
            return Err(ConsensusError::DuplicateVoter);
        }
        if voters.iter().any(|v| !self.members.contains(*v)) {
            return Err(ConsensusError::UnknownValidator);
        }
        if (voters.len() as u128) * 3 <= (self.members.len() as u128) * 2 {
            return Err(ConsensusError::InsufficientQuorum);
        }
        Ok(())
    }
}

impl QuorumCertificate {
    pub fn new(block_hash: impl Into<String>, voters: Vec<String>) -> Self {
        Self {
            block_hash: block_hash.into(),
            voters,
        }
    }
}

impl AuthenticatedValidatorSet {
    /// Constructs a validator set from validator IDs and 32-byte Ed25519 keys.
    pub fn new<I, S>(
        protocol_version: u32,
        validator_set_id: impl Into<String>,
        members: I,
    ) -> Result<Self, ConsensusError>
    where
        I: IntoIterator<Item = (S, [u8; 32])>,
        S: Into<String>,
    {
        if protocol_version == 0 {
            return Err(ConsensusError::InvalidProtocolVersion);
        }
        let validator_set_id = validator_set_id.into();
        if validator_set_id.is_empty() {
            return Err(ConsensusError::EmptyField);
        }
        let mut keys = BTreeMap::new();
        for (id, bytes) in members {
            let id = id.into();
            if id.is_empty() {
                return Err(ConsensusError::EmptyField);
            }
            let key =
                VerifyingKey::from_bytes(&bytes).map_err(|_| ConsensusError::InvalidPublicKey)?;
            if keys.insert(id, key).is_some() {
                return Err(ConsensusError::DuplicateVoter);
            }
        }
        if keys.is_empty() {
            return Err(ConsensusError::EmptyValidatorSet);
        }
        Ok(Self {
            protocol_version,
            validator_set_id,
            members: keys,
        })
    }

    pub fn len(&self) -> usize {
        self.members.len()
    }

    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// Verifies every signature and requires a strict >2/3 validator quorum.
    pub fn verify_certificate(
        &self,
        qc: &AuthenticatedQuorumCertificate,
    ) -> Result<(), ConsensusError> {
        if self.members.is_empty() {
            return Err(ConsensusError::EmptyValidatorSet);
        }
        if qc.chain_id.is_empty() || qc.block_hash.is_empty() {
            return Err(ConsensusError::EmptyField);
        }

        if qc.protocol_version != self.protocol_version
            || qc.validator_set_id != self.validator_set_id
        {
            return Err(ConsensusError::ConflictingVotes);
        }

        let mut seen = BTreeSet::new();
        for vote in &qc.votes {
            if vote.chain_id != qc.chain_id
                || vote.protocol_version != qc.protocol_version
                || vote.validator_set_id != qc.validator_set_id
                || vote.step != qc.step
                || vote.height != qc.height
                || vote.round != qc.round
                || vote.block_hash != qc.block_hash
            {
                return Err(ConsensusError::ConflictingVotes);
            }
            if !seen.insert(vote.validator_id.as_str()) {
                return Err(ConsensusError::DuplicateVoter);
            }
            let key = self
                .members
                .get(&vote.validator_id)
                .ok_or(ConsensusError::UnknownValidator)?;
            let signature_bytes: [u8; 64] = vote
                .signature
                .as_slice()
                .try_into()
                .map_err(|_| ConsensusError::InvalidSignatureLength)?;
            let signature = Signature::from_bytes(&signature_bytes);
            key.verify_strict(&vote.signing_bytes(), &signature)
                .map_err(|_| ConsensusError::InvalidSignature)?;
        }

        if (seen.len() as u128) * 3 <= (self.members.len() as u128) * 2 {
            return Err(ConsensusError::InsufficientQuorum);
        }
        Ok(())
    }
}

impl VoteGuard {
    /// Signs at most one block per (chain, height, step, round, validator) slot.
    pub fn sign_once(
        &mut self,
        target: VoteTarget,
        key: &SigningKey,
    ) -> Result<Vote, ConsensusError> {
        let vote = Vote::sign(target, key)?;
        let slot = (
            vote.chain_id.clone(),
            vote.protocol_version,
            vote.validator_set_id.clone(),
            vote.height,
            vote.step,
            vote.round,
            vote.validator_id.clone(),
        );
        if let Some(previous_hash) = self.signed.get(&slot) {
            if previous_hash != &vote.block_hash {
                return Err(ConsensusError::EquivocationPrevented);
            }
            return Ok(vote);
        }
        self.signed.insert(slot, vote.block_hash.clone());
        Ok(vote)
    }
}

impl Vote {
    pub fn sign(target: VoteTarget, key: &SigningKey) -> Result<Self, ConsensusError> {
        let mut vote = Self {
            chain_id: target.chain_id,
            protocol_version: target.protocol_version,
            validator_set_id: target.validator_set_id,
            step: target.step,
            height: target.height,
            round: target.round,
            block_hash: target.block_hash,
            validator_id: target.validator_id,
            signature: Vec::new(),
        };
        if vote.protocol_version == 0 {
            return Err(ConsensusError::InvalidProtocolVersion);
        }
        if vote.chain_id.is_empty()
            || vote.validator_set_id.is_empty()
            || vote.block_hash.is_empty()
            || vote.validator_id.is_empty()
        {
            return Err(ConsensusError::EmptyField);
        }
        vote.signature = key.sign(&vote.signing_bytes()).to_bytes().to_vec();
        Ok(vote)
    }

    /// Canonical V1 signed payload. All integers are unsigned big-endian;
    /// strings are UTF-8 with u32 big-endian byte lengths.
    pub fn signing_bytes(&self) -> Vec<u8> {
        let mut out = b"REV:ECLIPSE:VOTE:V1\0".to_vec();
        encode_string(&mut out, &self.chain_id);
        out.extend_from_slice(&self.protocol_version.to_be_bytes());
        encode_string(&mut out, &self.validator_set_id);
        out.push(self.step.as_byte());
        out.extend_from_slice(&self.height.to_be_bytes());
        out.extend_from_slice(&self.round.to_be_bytes());
        encode_string(&mut out, &self.block_hash);
        encode_string(&mut out, &self.validator_id);
        out
    }
}

fn encode_string(out: &mut Vec<u8>, value: &str) {
    let bytes = value.as_bytes();
    let length = u32::try_from(bytes.len()).expect("protocol string exceeds u32 length");
    out.extend_from_slice(&length.to_be_bytes());
    out.extend_from_slice(bytes);
}

#[cfg(test)]
mod authenticated_tests {
    use super::{
        AuthenticatedQuorumCertificate, AuthenticatedValidatorSet, ConsensusError, Vote, VoteGuard,
        VoteStep, VoteTarget,
    };
    use ed25519_dalek::SigningKey;

    fn fixture() -> (Vec<SigningKey>, AuthenticatedValidatorSet) {
        let keys: Vec<_> = (1_u8..=4)
            .map(|seed| SigningKey::from_bytes(&[seed; 32]))
            .collect();
        let validators = AuthenticatedValidatorSet::new(
            1,
            "validators-v1",
            keys.iter()
                .enumerate()
                .map(|(i, key)| (format!("v{}", i + 1), key.verifying_key().to_bytes())),
        )
        .unwrap();
        (keys, validators)
    }

    fn votes(keys: &[SigningKey]) -> Vec<Vote> {
        keys.iter()
            .take(3)
            .enumerate()
            .map(|(i, key)| {
                Vote::sign(
                    VoteTarget {
                        chain_id: "rev-test-chain".into(),
                        protocol_version: 1,
                        validator_set_id: "validators-v1".into(),
                        height: 7,
                        step: VoteStep::Precommit,
                        round: 2,
                        block_hash: "block-abc".into(),
                        validator_id: format!("v{}", i + 1),
                    },
                    key,
                )
                .unwrap()
            })
            .collect()
    }

    #[test]
    fn empty_authenticated_validator_set_is_rejected() {
        let result =
            AuthenticatedValidatorSet::new(1, "validators-v1", Vec::<(String, [u8; 32])>::new());
        assert_eq!(result, Err(ConsensusError::EmptyValidatorSet));
    }

    #[test]
    fn duplicate_authenticated_validator_id_is_rejected() {
        let key = SigningKey::from_bytes(&[3; 32]).verifying_key().to_bytes();
        let result = AuthenticatedValidatorSet::new(1, "validators-v1", [("v1", key), ("v1", key)]);
        assert_eq!(result, Err(ConsensusError::DuplicateVoter));
    }

    #[test]
    fn malformed_signature_length_is_rejected() {
        let (keys, validators) = fixture();
        let mut signed = votes(&keys);
        signed[0].signature.pop();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::InvalidSignatureLength)
        );
    }

    #[test]
    fn zero_protocol_version_cannot_be_signed() {
        let key = SigningKey::from_bytes(&[4; 32]);
        let target = VoteTarget {
            chain_id: "rev-test-chain".into(),
            protocol_version: 0,
            validator_set_id: "validators-v1".into(),
            height: 1,
            step: VoteStep::Prevote,
            round: 0,
            block_hash: "block".into(),
            validator_id: "v1".into(),
        };
        assert_eq!(
            Vote::sign(target, &key),
            Err(ConsensusError::InvalidProtocolVersion)
        );
    }

    #[test]
    fn empty_chain_identifier_cannot_be_signed() {
        let key = SigningKey::from_bytes(&[4; 32]);
        assert_eq!(
            Vote::sign(
                VoteTarget {
                    chain_id: "".into(),
                    protocol_version: 1,
                    validator_set_id: "validators-v1".into(),
                    height: 1,
                    step: VoteStep::Prevote,
                    round: 0,
                    block_hash: "block".into(),
                    validator_id: "v1".into(),
                },
                &key
            ),
            Err(ConsensusError::EmptyField)
        );
    }

    #[test]
    fn vote_guard_allows_repeat_but_blocks_equivocation() {
        let key = SigningKey::from_bytes(&[5; 32]);
        let mut guard = VoteGuard::default();
        let make_target = |block_hash: &str| VoteTarget {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            height: 9,
            step: VoteStep::Prevote,
            round: 1,
            block_hash: block_hash.into(),
            validator_id: "v1".into(),
        };
        let first = guard.sign_once(make_target("block-a"), &key).unwrap();
        let repeated = guard.sign_once(make_target("block-a"), &key).unwrap();
        assert_eq!(first, repeated);
        assert_eq!(
            guard.sign_once(make_target("block-b"), &key),
            Err(ConsensusError::EquivocationPrevented)
        );
    }

    #[test]
    fn vote_signing_payload_matches_v1_vector() {
        let key = SigningKey::from_bytes(&[9; 32]);
        let vote = Vote::sign(
            VoteTarget {
                chain_id: "c".into(),
                protocol_version: 1,
                validator_set_id: "validators-v1".into(),
                height: 1,
                step: VoteStep::Prevote,
                round: 2,
                block_hash: "b".into(),
                validator_id: "v".into(),
            },
            &key,
        )
        .unwrap();
        let expected = concat!(
            "5245563a45434c495053453a564f54453a563100",
            "0000000163",
            "00000001",
            "0000000d76616c696461746f72732d7631",
            "01",
            "0000000000000001",
            "0000000000000002",
            "0000000162",
            "0000000176"
        );
        assert_eq!(hex::encode(vote.signing_bytes()), expected);
    }

    #[test]
    fn valid_signed_quorum_certificate_is_accepted() {
        let (keys, validators) = fixture();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: votes(&keys),
        };
        assert!(validators.verify_certificate(&qc).is_ok());
    }

    #[test]
    fn certificate_from_wrong_protocol_version_is_rejected() {
        let (keys, validators) = fixture();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 2,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: votes(&keys),
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::ConflictingVotes)
        );
    }

    #[test]
    fn certificate_from_wrong_validator_set_is_rejected() {
        let (keys, validators) = fixture();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v2".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: votes(&keys),
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::ConflictingVotes)
        );
    }

    #[test]
    fn forged_signature_is_rejected() {
        let (keys, validators) = fixture();
        let mut signed = votes(&keys);
        signed[0].signature[0] ^= 0x80;
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::InvalidSignature)
        );
    }

    #[test]
    fn duplicate_validator_vote_is_rejected() {
        let (keys, validators) = fixture();
        let mut signed = votes(&keys);
        signed[1] = signed[0].clone();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::DuplicateVoter)
        );
    }

    #[test]
    fn unknown_validator_is_rejected() {
        let (keys, validators) = fixture();
        let mut signed = votes(&keys);
        signed[0].validator_id = "unknown".into();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::UnknownValidator)
        );
    }

    #[test]
    fn cross_chain_vote_replay_is_rejected() {
        let (keys, validators) = fixture();
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "different-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: votes(&keys),
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::ConflictingVotes)
        );
    }

    #[test]
    fn vote_from_different_consensus_step_is_rejected() {
        let (keys, validators) = fixture();
        let mut signed = votes(&keys);
        signed[0].step = VoteStep::Prevote;
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::ConflictingVotes)
        );
    }

    #[test]
    fn conflicting_height_round_or_block_is_rejected() {
        let (keys, validators) = fixture();
        let mut signed = votes(&keys);
        signed[0].round = 3;
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::ConflictingVotes)
        );
    }

    #[test]
    fn insufficient_authenticated_quorum_is_rejected() {
        let (keys, validators) = fixture();
        let signed = votes(&keys[..2]);
        let qc = AuthenticatedQuorumCertificate {
            chain_id: "rev-test-chain".into(),
            protocol_version: 1,
            validator_set_id: "validators-v1".into(),
            step: VoteStep::Precommit,
            height: 7,
            round: 2,
            block_hash: "block-abc".into(),
            votes: signed,
        };
        assert_eq!(
            validators.verify_certificate(&qc),
            Err(ConsensusError::InsufficientQuorum)
        );
    }
}
