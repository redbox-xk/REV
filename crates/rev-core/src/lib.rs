//! REV ORIGIN prototype.
//!
//! This crate is an experimental deterministic account-ledger model.
//! It is not a production blockchain and does not implement distributed
//! consensus, networking, signatures, mempool policy, or a secure wallet.

pub mod consensus;
pub mod hash;
pub mod ledger;
pub mod persistence;

pub use ledger::{AccountId, Block, Chain, LedgerError, Transaction};

#[cfg(test)]
mod tests {
    use crate::{
        consensus::{QuorumCertificate, ValidatorSet},
        ledger::{Block, Chain, Transaction},
    };

    #[test]
    fn transfer_updates_balances_and_nonce() {
        let mut chain = Chain::new([("alice".to_string(), 100)]);
        let tx = Transaction::transfer("alice", "bob", 25, 0);
        chain.append_block(vec![tx], 1).unwrap();

        assert_eq!(chain.balance("alice"), 75);
        assert_eq!(chain.balance("bob"), 25);
        assert_eq!(chain.nonce("alice"), 1);
    }

    #[test]
    fn invalid_transaction_does_not_mutate_chain() {
        let mut chain = Chain::new([("alice".to_string(), 10)]);
        let before = chain.tip_hash();
        let tx = Transaction::transfer("alice", "bob", 50, 0);

        assert!(chain.append_block(vec![tx], 1).is_err());
        assert_eq!(chain.tip_hash(), before);
        assert_eq!(chain.balance("alice"), 10);
        assert_eq!(chain.balance("bob"), 0);
    }

    #[test]
    fn replayed_nonce_is_rejected() {
        let mut chain = Chain::new([("alice".to_string(), 100)]);
        chain.append_block(vec![Transaction::transfer("alice", "bob", 1, 0)], 1).unwrap();

        let replay = Transaction::transfer("alice", "carol", 1, 0);
        assert!(chain.append_block(vec![replay], 2).is_err());
    }

    #[test]
    fn block_hash_changes_when_content_changes() {
        let a = Block::new(1, "parent", vec![Transaction::transfer("a", "b", 1, 0)], 10);
        let b = Block::new(1, "parent", vec![Transaction::transfer("a", "b", 2, 0)], 10);
        assert_ne!(a.hash(), b.hash());
    }

    #[test]
    fn quorum_requires_more_than_two_thirds() {
        let set = ValidatorSet::new(vec!["v1", "v2", "v3", "v4"]);
        let qc = QuorumCertificate::new(
            "block-hash",
            vec!["v1".into(), "v2".into(), "v3".into()],
        );
        assert!(set.verify_simulated(&qc).is_ok());
    }

    #[test]
    fn insufficient_quorum_is_rejected() {
        let set = ValidatorSet::new(vec!["v1", "v2", "v3", "v4"]);
        let qc = QuorumCertificate::new("block-hash", vec!["v1".into(), "v2".into()]);
        assert!(set.verify_simulated(&qc).is_err());
    }
}
