# REV Threat Model — Initial Register

**Status:** Initial, incomplete research document.

## Assets

- Ledger balances and nonces.
- Block history and state commitments.
- Validator-set configuration.
- Future monetary issuance and governance controls.
- Node availability and network connectivity.

## Adversaries

The eventual design must consider:
- Byzantine validators that may equivocate, censor, halt, or coordinate.
- Network attackers able to delay, reorder, replay, or partition messages.
- Malicious transaction submitters.
- Compromised node operators and signing keys.
- Software supply-chain and build-system attackers.
- Economic attackers exploiting incentives, liquidity, or governance concentration.
- Implementation attackers exploiting serialization ambiguity, integer errors, memory bugs, or side channels.

## Initial invariants

1. Invalid transactions never change committed state.
2. Transaction nonces prevent simple replay within an account.
3. Arithmetic overflow is rejected.
4. Block height and parent linkage are checked.
5. A block transition is atomic.
6. Consensus votes must eventually be authenticated and bound to chain ID, protocol version, height, round, and block ID.

## Known gaps

The prototype has no network protocol, durable database, mempool, finality protocol, fork-choice rules, operational key management, access-control model, or production hardening. Authenticated Ed25519 votes and certificate verification now exist as a local building block, but no complete consensus state machine exists.

The quorum-count simulator is not a BFT protocol and must not be interpreted as one. Authenticated signatures prove that configured keys signed a specific local vote payload; they do not prove that the protocol is safe or live. A >2/3 count alone does not prove safety or liveness.

## Required future analyses

- Safety under the declared Byzantine threshold.
- Liveness under explicit network synchrony assumptions.
- Partition and recovery behavior.
- Replay and cross-network domain separation, including chain ID and protocol version binding in signed vote payloads.
- Key compromise and validator rotation.
- Denial-of-service and resource-exhaustion resistance.
- Economic bribery, cartel, and governance-capture scenarios.
- Formal verification of state transition and consensus invariants.

## Release gate

No public testnet with economic value until the consensus specification, implementation, adversarial test suite, and independent security review are complete.
