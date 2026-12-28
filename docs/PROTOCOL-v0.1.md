# REV Protocol — Genesis Research Specification v0.1

**Status:** Draft for research. **Not a network standard.**

## 1. Scope

REV is intended to become an independently implemented Layer-1 network. This document defines the first narrow prototype boundary: deterministic account-ledger transitions and a research track for validator agreement. It does not claim a complete blockchain protocol.

## 2. Vocabulary

- **ORIGIN:** deterministic ledger and state-transition layer.
- **ECLIPSE:** proposed validator agreement research.
- **ABYSS:** cryptographic research program; no original primitive is approved.
- **NEXUS:** future deterministic transaction execution environment.
- **EQUILIBRIUM:** monetary policy and incentive research.
- **ASCENSION:** governance and upgrade process research.

## 3. State model

The prototype state is a mapping from account identifiers to unsigned integer balances and account nonces:

`State = (Balances: Account -> u64, Nonces: Account -> u64)`

The production protocol must define canonical account identifiers, asset precision, integer bounds, storage encoding, and migration rules before implementation.

## 4. Transaction transition

A transfer contains sender, recipient, positive amount, and sender nonce. A transition is valid only if:

1. Amount is positive.
2. Sender and recipient differ.
3. Nonce equals the sender's current nonce.
4. Sender balance covers the amount.
5. Recipient balance addition does not overflow.

Transactions in a block execute in listed order against a temporary state. The state is committed only if every transaction succeeds. A failed block must not partially mutate state.

## 5. Block linkage

A block commits to its height, parent block hash, ordered transactions, and timestamp. The prototype now defines explicit V1 byte encodings for transactions and blocks: fixed-width big-endian integers, length-prefixed UTF-8 strings, explicit transaction counts, and ordered transaction payloads. The genesis block's parent commitment includes the sorted initial allocation map, so different allocations produce different genesis hashes while input ordering does not. These encodings are experimental protocol choices and require independent cross-language test vectors before stabilization. Hashing remains domain-separated SHA-256, a conservative established placeholder—not ABYSS and not a claim of cryptographic originality.

Production design must freeze the V1 encoding with published byte-level test vectors, strict account-ID rules, and independent implementations in at least two languages.

## 6. Consensus research boundary

ECLIPSE now includes an authenticated-voting building block. Validators are identified by configured Ed25519 public keys. A V1 vote signature binds the chain identifier, protocol version, validator-set identifier, height, consensus step (prevote or precommit), round, block hash, and validator identifier using a domain-separated, length-prefixed canonical payload. The certificate verifier also checks the certificate's protocol version and validator-set identifier against the configured validator-set context. A certificate verifier rejects invalid signatures, unknown validators, duplicate validator votes, conflicting chain/height/step/round/block fields, and certificates that do not exceed the strict >2/3 validator-count threshold. A local `VoteGuard` also prevents a running signer from signing two different blocks in the same (chain, height, step, round, validator) slot. The earlier count-only simulator remains explicitly simulation-only.

This is not yet a Byzantine fault tolerant protocol. The implementation does not implement proposal dissemination, leader selection, persistent locks, commit rules, durable anti-equivocation storage, equivocation evidence/slashing, view changes, timeouts, networking, validator-set transitions, or recovery. The in-memory vote guard is not safe across process restarts, storage rollback, or multiple signer instances. The signed payload includes an explicit chain identifier to prevent cross-chain vote replay. The deployment specification must still assign and govern unique chain identifiers and finalize network/version domain rules before deployment.

Before any testnet, the protocol must state:
- Validator admission and removal.
- Fault threshold and synchrony assumptions.
- Proposal and voting phases.
- Locking and commit rules.
- Equivocation evidence and penalties.
- Timeout and view-change behavior.
- Safety and liveness arguments.
- Validator-set transition rules.


### ECLIPSE vote payload V1 test vector

The canonical signed payload is the byte concatenation of the ASCII domain tag `REV:ECLIPSE:VOTE:V1\0`, a u32 big-endian length-prefixed UTF-8 chain ID, u32 big-endian protocol version, a u32 big-endian length-prefixed UTF-8 validator-set ID, one step byte (`01` prevote, `02` precommit), u64 big-endian height, u64 big-endian round, then u32 length-prefixed UTF-8 block hash and validator ID.

For chain ID `c`, protocol version `1`, validator-set ID `validators-v1`, height `1`, prevote, round `2`, block hash `b`, and validator ID `v`, the expected payload is:

```text
5245563a45434c495053453a564f54453a563100
0000000163
00000001
0000000d76616c696461746f72732d7631
01
0000000000000001
0000000000000002
0000000162
0000000176
```

This vector validates encoding only; it is not a signature or a consensus-safety proof.

## 7. Monetary policy boundary

No native currency issuance, rewards, fees, staking, treasury, or supply limit is enabled in the prototype. EQUILIBRIUM requires a separate economic specification and adversarial incentive analysis.

## 8. Non-goals for v0.1

- Production use or custody of funds.
- Public token launch.
- Smart contracts or general-purpose virtual machine.
- Privacy claims.
- Post-quantum security claims.
- Permissionless validator operation.
- Original hash or signature algorithm deployment.

## 9. Versioning

Any consensus-critical change must update the specification, test vectors, compatibility notes, and threat model. A version number alone does not imply audit or stability.
