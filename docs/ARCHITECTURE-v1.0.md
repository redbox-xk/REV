# REV — Architecture Specification v1.0

**Status:** Engineering baseline for research implementation.  
**Protocol status:** Experimental; not a network standard.  
**Normative language:** MUST, MUST NOT, SHOULD, MAY are requirements terms.  
**Security posture:** No production security claim is made by this document.

## 1. Executive decision record

REV is an independent implementation and specification effort. Independence means independently specified, implemented, tested, and governed; it does not imply novel cryptography or consensus mathematics.

### 1.1 Architecture decisions

| ID | Decision | Rationale | Status |
|---|---|---|---|
| ADR-001 | Account-based ledger for v0.x | Direct support for balances, nonces, and future native execution | Accepted for prototype |
| ADR-002 | Integer-only deterministic execution | Avoid floating-point and platform-dependent behavior | Accepted |
| ADR-003 | SHA-256 and Ed25519 as established placeholders | Reduce cryptographic novelty risk | Accepted for research |
| ADR-004 | Tendermint-style round-based BFT as the ECLIPSE baseline | Explicit prevote/precommit, locking, and accountable vote evidence | Candidate; full specification and review required |
| ADR-005 | Fixed, equal-weight validator committee for the first consensus simulator | Removes stake-accounting ambiguity while proving the state machine | Proposed for M2 |
| ADR-006 | Stake-weighted validator power only after a separately reviewed staking model | Prevents mixing validator count and stake weight in safety proofs | Deferred |
| ADR-007 | Keep the current Rust workspace compact until subsystem APIs stabilize | Avoid premature crate boundaries and duplicated interfaces | Accepted |
| ADR-008 | No public network with economic value before formal and independent review gates | Test success alone does not establish BFT safety | Mandatory |

A decision may be changed only through a recorded ADR with migration and compatibility consequences.

## 2. System boundary and execution model

REV is divided into six named research areas:

- **ORIGIN:** canonical data structures, ledger state, block validation, state transition, and commitments.
- **ECLIPSE:** validator membership snapshots, proposals, signed votes, locking, quorum certificates, commit, and round changes.
- **ABYSS:** interfaces and evaluation of cryptographic primitives. No original primitive is approved.
- **NEXUS:** deterministic execution of native operations; no general-purpose VM in v0.x.
- **EQUILIBRIUM:** issuance, fees, staking, rewards, slashing, and incentive analysis.
- **ASCENSION:** governance, parameter changes, validator-set transitions, and protocol upgrades.

The dependency direction MUST be explicit. ORIGIN MUST NOT depend on networking or wall-clock services. NEXUS MUST NOT choose consensus outcomes. ECLIPSE MUST certify a specific block identity and validator-set context; it MUST NOT mutate application state directly. Governance and monetary policy changes become effective only through deterministic, versioned state transitions.

### 2.1 Node pipeline

A node processes a candidate block through these stages:

1. **Decode:** parse bounded canonical bytes; reject malformed or non-canonical encodings.
2. **Stateless validation:** check field ranges, signatures, domain identifiers, and structural rules.
3. **Stateful validation and execution:** execute transactions in order against an isolated overlay of the parent state.
4. **Commitment calculation:** calculate transaction, receipt, and resulting state commitments.
5. **Consensus verification:** verify the commit certificate against the exact block ID and validator-set snapshot.
6. **Durable commit:** atomically persist the block, certificate, state transition metadata, and new state root.
7. **Publish:** expose the new committed state only after durable commit succeeds.

The pure application transition is:

`(S_{h+1}, R_h) = Apply(S_h, B_h, P_h)`

where `S_h` is the parent state, `B_h` is the canonical block body/header, `P_h` is the protocol-parameter snapshot, and `R_h` is the ordered receipt set.

Consensus verification is separate:

`VerifyCommit(B_h, QC_h, V_h, D_h) -> Accept | Reject`

The node may make a block canonical only when both deterministic execution and commit-certificate verification succeed. This avoids treating a certificate as an execution input while preserving the consensus gate.

## 3. Canonical state and block model

### 3.1 v0.x state

The first executable state model is intentionally narrow:

- Account identifier: fixed 32-byte value in the protocol format.
- Native balance: unsigned 128-bit integer in the smallest indivisible unit.
- Account nonce: unsigned 64-bit integer.
- Chain metadata: chain ID, protocol version, current height, and current state root.

The current prototype uses string account identifiers and u64 balances. Those are prototype conveniences, not the v1 network format. A migration to fixed-width account IDs and u128 balances is a consensus-breaking change and MUST occur before encoding is frozen.

Validator, governance, and contract-storage subtrees are not implemented in the current prototype. They MUST NOT be represented as if they already exist.

### 3.2 State commitment

The production design must select exactly one authenticated data structure before state-root compatibility is frozen. Candidate choices include a sparse Merkle tree and a Merkle-Patricia trie; they are not interchangeable.

The chosen structure must define:
- Key derivation and namespace separation.
- Leaf and internal-node encoding.
- Empty-tree and empty-branch hashes.
- Inclusion and non-inclusion proof formats.
- Update semantics and canonical ordering.
- Versioning and migration rules.
- Test vectors for empty, single-leaf, collision-path, and multi-leaf states.

A top-level commitment, if multiple subtrees are selected, MUST use a domain-separated encoding with explicit subtree identifiers and lengths. Concatenating untyped hashes is prohibited.

### 3.3 Block header minimum

Before a public testnet, the canonical header must bind at least:

- protocol version;
- chain ID;
- height;
- epoch and validator-set identifier;
- parent block ID;
- transaction root;
- receipt root;
- resulting state root;
- timestamp;
- proposer identity or a defined null value;
- consensus-relevant metadata.

A block ID is the hash of the canonical header bytes under a versioned domain. The block body is separately committed by the transaction root. The exact header schema and encoding remain an open protocol decision and MUST be published with byte-level vectors before implementation is declared stable.

### 3.4 Transaction format and arithmetic

The proposed transaction fields are version, chain ID, nonce, sender, recipient, amount, gas limit, gas price, payload, signature scheme, and signature. The final schema MUST define:
- fixed-width versus length-prefixed fields;
- maximum payload and total transaction sizes;
- supported signature schemes and exact signature lengths;
- address derivation and public-key binding;
- canonical integer representation;
- rejection of trailing bytes and unknown mandatory fields;
- replay protection and protocol-version rules.

All cost calculations MUST use checked arithmetic. In particular, the affordability check MUST calculate `gas_limit * gas_price` and `amount + fee` with checked multiplication and addition. Overflow MUST reject the transaction. A transaction's maximum fee reservation, actual fee charged, unused-gas refund, nonce consumption, and failure semantics must be specified separately.

## 4. Consensus model — ECLIPSE

### 4.1 Security target

The target safety statement is:

> No two honest nodes decide different block IDs at the same height, assuming the declared Byzantine voting-power bound, correct cryptographic verification, correct persistent signer behavior, and a validator-set transition protocol satisfying the consensus proof assumptions.

The target liveness statement is:

> After the network reaches the declared synchrony condition, and assuming sufficient honest voting power remains online and messages are eventually delivered within the protocol's bounds, the protocol eventually decides a valid block.

These are target properties, not properties currently established by the repository.

### 4.2 Quorum model — do not mix units

For the first simulator, use a fixed committee with equal voting power. Let `N` be the committee size and `q` the number of distinct valid votes. A quorum is:

`3q > 2N`

For a later stake-weighted design, let `W` be total active voting power and `w(Q)` the voting power represented by a certificate. A quorum is:

`3 * w(Q) > 2 * W`

All multiplication and summation MUST be overflow-safe. The validator-set snapshot and total power MUST be fixed for the height/epoch being certified. A certificate MUST NOT mix keys or weights from different snapshots.

The count-based and stake-weighted models are separate protocol modes. A proof for one MUST NOT be reused as a proof for the other without explicitly showing the mapping and assumptions.

### 4.3 Baseline state machine

ECLIPSE SHOULD begin as a faithful, versioned implementation of a reviewed Tendermint-style protocol, rather than a loosely similar custom state machine. The full state machine must define:
- height, round, and step;
- deterministic proposer selection;
- proposal validity and block availability;
- prevote and precommit messages;
- quorum/Proof-of-Lock-Change (PoLC) interpretation;
- locked block, locked round, valid block, and valid round;
- exact lock and unlock conditions;
- nil votes and timeout behavior;
- commit certificate and block decision;
- round advancement and recovery after restart.

A validator MUST NOT precommit a block merely because it received an arbitrary quorum of votes. The precommit rule MUST be tied to the specified prevote quorum and lock transition. Unlocking MUST require the exact higher-round justification defined by the chosen protocol. The implementation must follow the selected reference protocol's complete rules, not only the happy-path sequence.

### 4.4 Why the original proof sketch is insufficient

The statement "an honest validator sends at most one precommit per (height, round)" does not establish safety across different rounds. A validator may sign different blocks in different rounds unless its lock and unlock rules prohibit unsafe transitions.

For equal-weight voting power, two quorums each exceeding two-thirds have an intersection exceeding one-third of the committee. Under a Byzantine bound below one-third, that intersection contains honest voting power. This intersection fact alone is not a complete safety proof. The proof must additionally show that the honest validators in the intersection cannot legally precommit conflicting blocks across rounds under the exact lock/PoLC rules.

For stake-weighted voting power, the same intersection argument must be expressed in voting power, not validator count. The proof must account for the validator-set snapshot, power changes, rounding, and epoch transitions.

The ECLIPSE safety proof MUST be written against the implemented transition rules and reviewed independently before a testnet release.

### 4.5 Vote and certificate domain

Every signed consensus message MUST bind:
- protocol/network domain;
- chain ID;
- protocol version;
- validator-set or epoch identifier;
- height;
- round;
- message step/type;
- block ID, including an explicit nil representation;
- validator identity.

The canonical signing payload MUST have published test vectors. Unknown versions, malformed identifiers, invalid signature lengths, duplicate signers, unknown validators, mismatched message fields, and stale validator-set contexts MUST be rejected.

A quorum certificate is valid only if every included vote is individually valid, every vote refers to the same exact consensus target, signer identities are unique, and the aggregate voting power exceeds the configured strict threshold.

### 4.6 Durable signer safety

The current in-memory VoteGuard is only a unit-test building block. It does not provide durable anti-equivocation. The authenticated vote verifier now checks the configured protocol version and validator-set identifier as well as binding both into each signed payload.

The production signer must maintain a crash-safe signing record containing at least:
- chain and protocol domain;
- validator-set/epoch ID;
- height, round, and step;
- signed block ID;
- lock and valid-round state;
- justification certificate references;
- monotonic record sequence or equivalent rollback detection.

The signer MUST durably commit its safety state before releasing a signature. It MUST recover conservatively after a crash. Restoring an old snapshot MUST NOT silently permit conflicting signatures. The design must address disk rollback, backup restoration, concurrent signer processes, key compromise, and HSM/remote-signer failure. A local database transaction alone does not prevent an operator from restoring an older database copy.

The signer policy must also enforce cross-round locking rules. A one-vote-per-round guard is necessary but insufficient.

### 4.7 Validator-set transitions

Validator membership and voting power MUST be derived from a deterministic state snapshot with a clearly defined activation height or epoch. The specification must define:
- admission and exit;
- stake bonding and unbonding delays, if applicable;
- power calculation and rounding;
- key rotation and proof of key possession;
- jailed/inactive states;
- validator-set hash;
- boundary-height certificate verification;
- safety during old/new set overlap;
- recovery from a long-offline node.

A node MUST know which validator set verifies a certificate at every height without trusting an uncommitted external configuration.

## 5. ORIGIN — deterministic ledger

### 5.1 Required invariants

For every accepted block:
1. Parent ID equals the locally committed tip ID.
2. Height equals parent height plus one, with checked arithmetic.
3. Every transaction is canonical and valid under the active protocol version.
4. Transactions execute in canonical block order.
5. Every arithmetic operation is checked.
6. Execution is isolated; failure leaves committed state unchanged.
7. The resulting state root matches independent execution.
8. The block timestamp satisfies the specified consensus timestamp rule.
9. The commit certificate refers to the exact block ID and active validator-set snapshot.
10. Durable commit completes before the node exposes the new state as committed.

### 5.2 Atomicity boundary

Execution MUST occur against an overlay or copy-on-write state. A failed transaction MUST discard the entire candidate block transition unless a future protocol explicitly defines per-transaction failure receipts. A failed disk write MUST leave the previously committed state recoverable.

The storage protocol must define write-ahead logging or an equivalent crash-consistent method, fsync behavior, directory metadata durability, atomic replacement guarantees per supported filesystem, and recovery after power loss. The current JSON snapshot checksum detects accidental or unsophisticated corruption; it is not an authenticity mechanism and does not replace a database integrity design.

### 5.3 Determinism

Consensus-critical execution MUST NOT read:
- local wall-clock time;
- environment variables;
- filesystem or network state;
- process randomness;
- locale-dependent formatting;
- unordered iteration results;
- floating-point values;
- platform-dependent integer overflow behavior.

Timestamps are data supplied in the candidate header and checked against protocol rules. They are not read from local time during state execution.

## 6. ABYSS — cryptographic policy

ABYSS is an interface and research register, not an approved cryptographic algorithm.

The first implementation may use SHA-256 and Ed25519 through narrow interfaces. The specification must define algorithm identifiers, domain separation, key encoding, signature verification rules, key rotation, and a migration mechanism.

No custom hash, signature scheme, KDF, or commitment primitive may be enabled by default. A candidate requires a full construction, test vectors, prior-art review, cryptanalysis, side-channel assessment, independent review, and a migration/rollback plan. Passing known-answer tests does not establish cryptographic security.

## 7. NEXUS — execution scope

NEXUS is not a general-purpose VM in v0.x. Begin with a closed set of native transaction types only after each operation has a complete state-transition specification.

Every operation must define:
- canonical input encoding;
- authorization requirements;
- state reads and writes;
- deterministic execution result;
- failure and rollback semantics;
- resource/gas accounting;
- event/receipt encoding;
- replay protection;
- upgrade compatibility.

A general-purpose VM is a separate project requiring an instruction-set specification, deterministic metering, resource limits, host-call rules, memory model, and adversarial testing.

## 8. EQUILIBRIUM — economic security

No supply, issuance, staking, rewards, slashing, or fee policy is approved in the current prototype.

Before enabling economic value, the specification must quantify:
- initial distribution and issuance;
- validator operating costs and reward schedule;
- active voting-power calculation;
- unbonding and withdrawal delays;
- slashable evidence and appeal/finality rules;
- maximum and minimum penalties;
- correlated-failure and cartel incentives;
- bribery and short/long-horizon attack costs;
- MEV and transaction-ordering policy;
- concentration and governance capture;
- recovery and compensation policy after protocol failure.

A nominal slash amount multiplied by token market price is not a sufficient attack-cost model. Market liquidity, borrowing, derivatives, external bribes, price impact, stake concentration, and whether an attacker can externalize losses must be modeled. Economic security is an argument under assumptions, not a protocol invariant.

## 9. ASCENSION — governance and upgrades

Every protocol upgrade must identify:
- the exact parameters or code rules being changed;
- who may propose and vote;
- voting-power snapshot;
- quorum and approval threshold;
- proposal deposit and spam controls;
- voting and execution delays;
- activation height/epoch;
- veto/emergency powers and their limits;
- client compatibility and rollback plan;
- replay protection across chains;
- treatment of offline nodes.

Governance MUST NOT be able to silently rewrite finalized history. Emergency powers, if any, must be narrowly scoped, time-limited, publicly auditable, and included in the threat model.

## 10. Security status vocabulary and release gates

Use exactly these evidence labels:

- **PROVEN:** a machine-checked proof or a complete mathematical proof with explicit assumptions and independent review.
- **ARGUED:** a written proof sketch or structured security argument not yet fully verified.
- **TESTED:** tests exercise the property; this is not a proof.
- **ASSUMED:** a dependency or environmental property is relied upon but not established by REV.
- **UNKNOWN:** insufficient evidence.
- **NOT APPLICABLE:** the property does not apply to the component.

A property can have more than one evidence item, but it must have one current status and links to evidence. "Tested" MUST NOT be presented as equivalent to "proven."

UNKNOWN is permitted in experimental research branches. It blocks any release that depends on that property. No component may be described as production-secure while a required property is UNKNOWN, merely ASSUMED without disclosure, or supported only by unit tests.

## 11. Verification and CI

### 11.1 Required test layers

1. Unit tests for parsing, arithmetic, signatures, and state transitions.
2. Property-based tests for invariants and generated operation sequences.
3. Differential tests against an independent implementation.
4. Canonical byte-level test vectors.
5. Fuzzing for all untrusted parsers and state-transition boundaries.
6. Crash/recovery tests at every durable-write boundary.
7. Consensus simulation with Byzantine, offline, delayed, duplicated, reordered, and partitioned messages.
8. Model checking of bounded consensus executions.
9. Cross-platform determinism tests on x86_64 and ARM64.
10. Benchmarks with reproducible hardware/software metadata.
11. Independent review and a documented remediation process.

### 11.2 CI merge gates

Minimum gates:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- documentation tests;
- dependency advisory and license policy checks;
- reproducible lockfile and toolchain;
- fuzz smoke tests on pull requests and scheduled extended fuzzing;
- artifact provenance and pinned third-party actions.

Performance regression thresholds should be enabled only after stable, repeatable baselines exist. Benchmarks MUST NOT be treated as a security gate.

## 12. Repository growth policy

The full future repository tree is a roadmap, not a requirement to create empty crates and placeholder documents immediately. Keep the current workspace compact while interfaces and protocol boundaries are changing. Split `rev-core` into `rev-consensus`, `rev-crypto`, `rev-network`, and other crates only when:
- each crate has a stable responsibility;
- dependency direction is acyclic;
- public APIs are specified;
- integration tests cover the boundary;
- ownership and security review responsibilities are clear.

Empty modules, fake testnets, placeholder benchmarks, and unimplemented proof files MUST NOT be counted as completed milestones.

## 13. Dependency-ordered milestones

### M0 — Repository foundation
Workspace, pinned toolchain, CI, threat model, protocol boundary, contribution and security process.

### M1 — ORIGIN correctness
Canonical v1 transaction/header formats, fixed-width identifiers, checked arithmetic, state transition invariants, state commitment design, independent test vectors, crash-safe persistence, property tests, fuzzing.

### M2 — ECLIPSE formal baseline
Choose and cite one baseline protocol; complete state-machine specification; locking and unlock rules; equal-weight simulator; certificate validation; durable signer state; model-checkable safety argument; partial-synchrony liveness assumptions.

### M3 — ECLIPSE adversarial simulator
Byzantine equivocation, invalid proposals, nil votes, delayed/reordered/duplicated messages, network partitions, proposer failure, crash/restart, signer rollback, validator-set boundary tests.

### M4 — Local multi-process testnet
At least four independently running validators, authenticated transport, persistent state, restart/recovery, observability, reproducible genesis, and adversarial scenarios. No economic value.

### M5 — EQUILIBRIUM and ASCENSION
Economic model, validator power policy, slashing evidence, governance thresholds, upgrade activation, and capture analysis.

### M6 — NEXUS native operations
Only after ORIGIN and ECLIPSE interfaces stabilize; deterministic operation handlers and gas/resource accounting.

### M7 — External audit and public testnet decision
Independent consensus review, cryptographic review, implementation audit, fuzzing report, incident plan, and explicit go/no-go decision.

A milestone is complete only when its artifacts, tests, and evidence are present. A commit or a green CI run alone does not complete a milestone.

## 14. Current implementation truth

At the time this document is introduced, the repository contains:
- an experimental account ledger with canonical transaction/block encodings and a genesis allocation commitment;
- versioned JSON snapshots with checksums and local write-sync-rename behavior;
- Ed25519 validator vote and quorum-certificate verification;
- chain/height/round/step/block/validator binding in signed vote payloads;
- an in-memory anti-equivocation guard;
- a simulation-only count-based quorum helper.

It does not contain:
- fixed-width production account addresses or the proposed u128 transaction economics;
- a production state commitment tree;
- transaction signature validation in ORIGIN;
- durable validator lock/anti-equivocation state;
- a complete ECLIPSE round state machine or view changes;
- stake-weighted voting power;
- network transport or a multi-process testnet;
- slashing, token issuance, governance, or a VM;
- formal safety/liveness proofs or an independent audit.

These omissions are intentional research boundaries. Do not infer implementation from planned directory names or future milestones.

## 15. Prior art and research references

ECLIPSE's proposed baseline is Tendermint-style round-based BFT. The implementation must study and cite the full state machine, vote-signing rules, lock/PoLC behavior, and accountability limitations before adapting it:

- Tendermint consensus specification: https://docs.tendermint.com/master/spec/consensus/consensus
- Tendermint validator signing rules: https://docs.tendermint.com/master/spec/consensus/signing
- Tendermint accountability and attack scenarios: https://docs.tendermint.com/master/spec/light-client/accountability

These references are prior art, not proof that a REV implementation is correct. The exact source revision used for implementation must be pinned in the research register.

## 16. Non-goals

This specification does not claim:
- production readiness;
- a launched or permissionless network;
- original cryptographic primitives;
- a novel BFT protocol;
- economic security;
- a completed VM;
- a security audit;
- guaranteed throughput, latency, or decentralization.

The standard for REV progress is verifiable implementation and evidence, not the number of modules, lines of code, or ambitious claims.
