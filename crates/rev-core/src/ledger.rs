//! ORIGIN: deterministic account-ledger prototype.

use crate::hash::digest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub type AccountId = String;

fn put_bytes(out: &mut Vec<u8>, value: &[u8]) {
    out.extend_from_slice(&(value.len() as u64).to_be_bytes());
    out.extend_from_slice(value);
}

fn put_string(out: &mut Vec<u8>, value: &str) {
    put_bytes(out, value.as_bytes());
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Transaction {
    pub from: AccountId,
    pub to: AccountId,
    pub amount: u64,
    pub nonce: u64,
}

impl Transaction {
    pub fn transfer(
        from: impl Into<String>,
        to: impl Into<String>,
        amount: u64,
        nonce: u64,
    ) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            amount,
            nonce,
        }
    }

    /// Protocol-defined, language-independent transaction encoding.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = b"REV/TRANSACTION/V1".to_vec();
        put_string(&mut out, &self.from);
        put_string(&mut out, &self.to);
        out.extend_from_slice(&self.amount.to_be_bytes());
        out.extend_from_slice(&self.nonce.to_be_bytes());
        out
    }

    pub fn hash(&self) -> String {
        digest(b"REV/ORIGIN/TRANSACTION/V1", &self.canonical_bytes())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Block {
    pub height: u64,
    pub parent_hash: String,
    pub transactions: Vec<Transaction>,
    pub timestamp: u64,
}

impl Block {
    pub fn new(
        height: u64,
        parent_hash: impl Into<String>,
        transactions: Vec<Transaction>,
        timestamp: u64,
    ) -> Self {
        Self {
            height,
            parent_hash: parent_hash.into(),
            transactions,
            timestamp,
        }
    }

    /// Protocol-defined block encoding. Transaction order is consensus-critical.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = b"REV/BLOCK/V1".to_vec();
        out.extend_from_slice(&self.height.to_be_bytes());
        put_string(&mut out, &self.parent_hash);
        out.extend_from_slice(&self.timestamp.to_be_bytes());
        out.extend_from_slice(&(self.transactions.len() as u64).to_be_bytes());
        for tx in &self.transactions {
            put_bytes(&mut out, &tx.canonical_bytes());
        }
        out
    }

    pub fn hash(&self) -> String {
        digest(b"REV/ORIGIN/BLOCK/V1", &self.canonical_bytes())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LedgerError {
    #[error("block height overflow")]
    InvalidHeight,
    #[error("block parent does not match current tip")]
    InvalidParent,
    #[error("transaction amount must be positive")]
    ZeroAmount,
    #[error("sender and recipient must differ")]
    SelfTransfer,
    #[error("transaction nonce is invalid")]
    InvalidNonce,
    #[error("transaction nonce overflow")]
    NonceOverflow,
    #[error("insufficient balance")]
    InsufficientBalance,
    #[error("account balance overflow")]
    BalanceOverflow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chain {
    balances: BTreeMap<AccountId, u64>,
    nonces: BTreeMap<AccountId, u64>,
    blocks: Vec<Block>,
}

impl Chain {
    /// Creates a deterministic local genesis state from sorted account entries.
    /// This is a test fixture, not a production genesis ceremony.
    pub fn new<I, K>(allocations: I) -> Self
    where
        I: IntoIterator<Item = (K, u64)>,
        K: Into<String>,
    {
        let balances: BTreeMap<AccountId, u64> = allocations
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect();

        let mut genesis_bytes = b"REV/GENESIS/ALLOCATIONS/V1".to_vec();
        genesis_bytes.extend_from_slice(&(balances.len() as u64).to_be_bytes());
        for (account, balance) in &balances {
            put_string(&mut genesis_bytes, account);
            genesis_bytes.extend_from_slice(&balance.to_be_bytes());
        }
        let allocation_commitment = digest(b"REV/ORIGIN/GENESIS/V1", &genesis_bytes);
        let genesis = Block::new(
            0,
            format!("REV_GENESIS_V1:{allocation_commitment}"),
            Vec::new(),
            0,
        );

        Self {
            balances,
            nonces: BTreeMap::new(),
            blocks: vec![genesis],
        }
    }

    pub fn balance(&self, account: &str) -> u64 {
        self.balances.get(account).copied().unwrap_or(0)
    }

    pub fn nonce(&self, account: &str) -> u64 {
        self.nonces.get(account).copied().unwrap_or(0)
    }

    pub fn height(&self) -> u64 {
        self.blocks.last().map(|block| block.height).unwrap_or(0)
    }

    pub fn tip_hash(&self) -> String {
        self.blocks.last().map(Block::hash).unwrap_or_default()
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub fn append_block(
        &mut self,
        transactions: Vec<Transaction>,
        timestamp: u64,
    ) -> Result<String, LedgerError> {
        let height = self
            .height()
            .checked_add(1)
            .ok_or(LedgerError::InvalidHeight)?;
        let parent_hash = self.tip_hash();
        let block = Block::new(height, parent_hash, transactions, timestamp);
        let mut next_balances = self.balances.clone();
        let mut next_nonces = self.nonces.clone();

        for tx in &block.transactions {
            if tx.amount == 0 {
                return Err(LedgerError::ZeroAmount);
            }
            if tx.from == tx.to {
                return Err(LedgerError::SelfTransfer);
            }

            let expected = next_nonces.get(&tx.from).copied().unwrap_or(0);
            if tx.nonce != expected {
                return Err(LedgerError::InvalidNonce);
            }
            let next_nonce = expected.checked_add(1).ok_or(LedgerError::NonceOverflow)?;

            let sender = next_balances.get(&tx.from).copied().unwrap_or(0);
            if sender < tx.amount {
                return Err(LedgerError::InsufficientBalance);
            }

            let recipient = next_balances.get(&tx.to).copied().unwrap_or(0);
            let new_recipient = recipient
                .checked_add(tx.amount)
                .ok_or(LedgerError::BalanceOverflow)?;

            next_balances.insert(tx.from.clone(), sender - tx.amount);
            next_balances.insert(tx.to.clone(), new_recipient);
            next_nonces.insert(tx.from.clone(), next_nonce);
        }

        let block_hash = block.hash();
        self.balances = next_balances;
        self.nonces = next_nonces;
        self.blocks.push(block);
        Ok(block_hash)
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, Chain, Transaction};

    #[test]
    fn canonical_transaction_encoding_is_stable() {
        let tx = Transaction::transfer("alice", "bob", 7, 3);
        assert_eq!(
            hex::encode(tx.canonical_bytes()),
            "5245562f5452414e53414354494f4e2f56310000000000000005616c6963650000000000000003626f6200000000000000070000000000000003"
        );
    }

    #[test]
    fn canonical_block_encoding_preserves_transaction_order() {
        let first = Transaction::transfer("alice", "bob", 1, 0);
        let second = Transaction::transfer("alice", "carol", 1, 1);
        let a = Block::new(1, "parent", vec![first.clone(), second.clone()], 10);
        let b = Block::new(1, "parent", vec![second, first], 10);
        assert_ne!(a.hash(), b.hash());
    }

    #[test]
    fn genesis_commitment_changes_with_allocations() {
        let a = Chain::new([("alice", 100)]);
        let b = Chain::new([("alice", 101)]);
        assert_ne!(a.tip_hash(), b.tip_hash());
    }

    #[test]
    fn allocation_input_order_does_not_change_genesis() {
        let a = Chain::new([("alice", 100), ("bob", 20)]);
        let b = Chain::new([("bob", 20), ("alice", 100)]);
        assert_eq!(a.tip_hash(), b.tip_hash());
    }
}
