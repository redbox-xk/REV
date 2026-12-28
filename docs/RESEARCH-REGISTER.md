# REV Research and Originality Register

**Purpose:** Track what is established prior art, what REV reuses, and what remains a research hypothesis.

| Area | Known prior art to study | REV research question | Status |
|---|---|---|---|
| Hashing | SHA-2, SHA-3, BLAKE3, Ascon | Is there a defensible new construction with a clear security argument? | Open |
| Consensus | PBFT, Tendermint, HotStuff, Casper | Can a distinct protocol improve a measurable property without weakening safety? | Open |
| Ledger | UTXO and account models | Which state model best supports deterministic verification and upgrades? | Prototype: account model |
| Execution | EVM, WASM runtimes | What deterministic execution boundary is appropriate? | Not started |
| Signatures | EdDSA, ECDSA, ML-DSA, SLH-DSA | Which established signature suites and migration paths are appropriate? | Open |
| Monetary policy | Fixed supply, issuance schedules, fee markets | What policy is stable under adversarial participation and changing demand? | Open |
| Governance | On-chain and social governance | How can upgrades be transparent, constrained, and recoverable? | Open |

## Originality rules

1. Do not label a construction “first,” “unique,” or “never-before-seen” without a documented prior-art review.
2. Combining known components is not automatically a novel cryptographic primitive.
3. A new consensus name is not a new consensus protocol.
4. Record sources, dates, design differences, and known attacks for every candidate.
5. Publish negative results and rejected designs.
6. Never substitute benchmark performance for a security argument.

## Candidate research program

### ABYSS
Investigate candidate hash/permutation constructions. Compare against established designs, document differential and algebraic properties, and submit candidates for external cryptanalysis. No candidate is approved for production.

### ECLIPSE
Specify a complete BFT protocol including validator authentication, proposal rules, voting phases, locking, commit, view changes, validator-set transitions, and formal safety/liveness claims.

Baseline references to study (not a claim of REV originality):
- Tendermint consensus state machine: https://docs.tendermint.com/master/spec/consensus/consensus
- Tendermint validator signing rules: https://docs.tendermint.com/master/spec/consensus/signing
- Tendermint accountability and attack scenarios: https://docs.tendermint.com/master/spec/light-client/accountability

REV's current authenticated vote verifier is a building block only. It does not implement Tendermint's complete lock/PoLC state machine and must not be described as a Tendermint implementation or a complete BFT protocol. Pin the exact reference revision before implementation and record every intentional deviation with its safety impact.

### EQUILIBRIUM
Model issuance, fees, validator costs, attack budgets, concentration, and governance incentives. Do not choose supply parameters by branding preference.

## Evidence required for a novelty claim

- Searchable literature and patent prior-art review.
- Full mathematical specification.
- Side-by-side construction comparison.
- Independent expert review.
- Reproducible cryptanalysis and attack results.
