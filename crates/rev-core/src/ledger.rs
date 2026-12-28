//! ORIGIN: deterministic account-ledger prototype.

use crate::hash::digest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub type AccountId = String;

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

    pub fn hash(&self) -> String {
        let bytes = serde_json::to_vec(self).expect("serializing a transaction cannot fail");
        digest(b"REV/ORIGIN/TRANSACTION/V0", &bytes)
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

    pub fn hash(&self) -> String {
        let bytes = serde_json::to_vec(self).expect("serializing a block cannot fail");
        digest(b"REV/ORIGIN/BLOCK/V0", &bytes)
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
        let balances = allocations
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect();
        let genesis = Block::new(0, "REV_GENESIS_V0", Vec::new(), 0);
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
