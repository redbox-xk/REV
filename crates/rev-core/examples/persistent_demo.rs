//! Demonstrates local ORIGIN snapshot persistence.
//!
//! Run with: cargo run -p rev-core --example persistent_demo -- ./rev-state.json

use rev_core::{
    ledger::{Chain, Transaction},
    persistence::{load_snapshot, save_snapshot},
};
use std::{env, error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("rev-state.json"));

    let mut chain = if path.exists() {
        load_snapshot(&path)?
    } else {
        Chain::new([("genesis-alice", 1_000), ("genesis-bob", 250)])
    };

    let next_nonce = chain.nonce("genesis-alice");
    chain.append_block(
        vec![Transaction::transfer(
            "genesis-alice",
            "genesis-bob",
            25,
            next_nonce,
        )],
        chain.height().saturating_add(1),
    )?;
    save_snapshot(&path, &chain)?;

    println!("REV ORIGIN local state saved");
    println!("height: {}", chain.height());
    println!("tip: {}", chain.tip_hash());
    println!("alice: {}", chain.balance("genesis-alice"));
    println!("bob: {}", chain.balance("genesis-bob"));
    println!("snapshot: {}", path.display());

    Ok(())
}
