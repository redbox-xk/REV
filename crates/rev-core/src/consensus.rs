//! ECLIPSE consensus research scaffolding.
//!
//! This is only a local quorum arithmetic simulator. It has NO authenticated
//! validator identities, signatures, networking, locking rules, view changes,
//! timeout protocol, or Byzantine safety/liveness proof. Never use it as
//! production consensus.

use std::collections::BTreeSet;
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
    #[error("certificate contains duplicate voters")]
    DuplicateVoter,
    #[error("certificate contains an unknown validator")]
    UnknownValidator,
    #[error("certificate does not reach the configured quorum")]
    InsufficientQuorum,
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

    /// Checks a >2/3 voting threshold using integer arithmetic.
    /// This does not establish BFT safety; protocol assumptions are still needed.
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
        if voters.len() * 3 <= self.members.len() * 2 {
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
