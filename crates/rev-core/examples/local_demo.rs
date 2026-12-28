use rev_core::{
    consensus::{QuorumCertificate, ValidatorSet},
    Chain, Transaction,
};

fn main() {
    let mut chain = Chain::new([("alice", 1_000_u64)]);
    let tx = Transaction::transfer("alice", "bob", 125, 0);
    let block_hash = chain
        .append_block(vec![tx], 1)
        .expect("valid local transfer");

    let validators =
        ValidatorSet::new(["validator-a", "validator-b", "validator-c", "validator-d"]);
    let certificate = QuorumCertificate::new(
        block_hash.clone(),
        vec![
            "validator-a".into(),
            "validator-b".into(),
            "validator-c".into(),
        ],
    );
    validators
        .verify_simulated(&certificate)
        .expect("simulated quorum");

    println!("REV local prototype");
    println!("height: {}", chain.height());
    println!("tip: {block_hash}");
    println!("alice: {}", chain.balance("alice"));
    println!("bob: {}", chain.balance("bob"));
}
