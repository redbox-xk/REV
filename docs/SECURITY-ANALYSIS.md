# REV Security Analysis — Initial Evidence Matrix

**Status:** Living document. Current state is experimental research only.  
**Rule:** TESTED is not PROVEN. A green CI run is not a security proof.

## Evidence labels

- **PROVEN:** machine-checked or complete mathematical proof under explicit assumptions, independently reviewed.
- **ARGUED:** written structured argument or proof sketch, not fully verified.
- **TESTED:** test evidence only.
- **ASSUMED:** relies on a stated external assumption.
- **UNKNOWN:** insufficient evidence.
- **NOT APPLICABLE:** property does not apply.

UNKNOWN is allowed in research work but blocks any release that depends on the property. No production-security claim may be made from this matrix.

## Current implementation matrix

| Component | Property | Status | Current evidence / limitation |
|---|---|---|---|
| ORIGIN | Canonical transaction encoding | TESTED | Exact byte-vector unit test; cross-language vectors not yet published |
| ORIGIN | Canonical block encoding | TESTED | Transaction-order test; full header format not frozen |
| ORIGIN | Genesis allocation commitment | TESTED | Allocation-value and input-order tests |
| ORIGIN | Atomic in-memory block execution | TESTED | Temporary balance/nonce maps; broaden failure-path and property tests |
| ORIGIN | Deterministic execution across platforms | UNKNOWN | No independent implementation or x86_64/ARM64 differential suite |
| ORIGIN | State-root correctness | UNKNOWN | No production authenticated state tree |
| ORIGIN | Crash-safe durable commit | UNKNOWN | JSON snapshot prototype; no WAL/database crash matrix |
| ORIGIN | Snapshot corruption detection | TESTED | Checksum detects modified serialized state; checksum is not authentication |
| ORIGIN | Transaction authorization | UNKNOWN | Ledger transfer prototype has no sender signature verification |
| ECLIPSE | Ed25519 vote verification | TESTED | Local positive/negative signature tests |
| ECLIPSE | Vote domain binding | TESTED | Chain, height, round, step, block, validator are in signed payload; protocol-version and validator-set ID binding remain outstanding |
| ECLIPSE | Quorum arithmetic | TESTED | Strict >2/3 validator-count helper; not stake-weighted |
| ECLIPSE | Duplicate/unknown vote rejection | TESTED | Unit tests |
| ECLIPSE | Same-slot in-memory equivocation prevention | TESTED | Process-local VoteGuard; no persistence or rollback protection |
| ECLIPSE | Cross-round locking safety | UNKNOWN | No round state machine, lock/PoLC implementation, or proof |
| ECLIPSE | BFT safety | UNKNOWN | No complete protocol or reviewed proof |
| ECLIPSE | Partial-synchrony liveness | UNKNOWN | No timeout/view-change implementation or liveness analysis |
| ECLIPSE | Validator-set transition safety | UNKNOWN | Not implemented |
| ABYSS | SHA-256 placeholder behavior | ASSUMED | Relies on established SHA-256 security properties; not a REV-original primitive |
| ABYSS | Original primitive | NOT APPLICABLE | No original primitive approved or enabled |
| NEXUS | Deterministic VM execution | NOT APPLICABLE | No VM implemented |
| EQUILIBRIUM | Monetary/economic security | NOT APPLICABLE | No issuance, staking, rewards, or slashing enabled |
| ASCENSION | Governance security | NOT APPLICABLE | No on-chain governance implemented |

## Release gates

### Experimental local development
May proceed with UNKNOWN items if limitations remain visible and tests do not claim stronger properties than they establish.

### Public testnet without economic value
Requires, at minimum:
- canonical protocol encoding frozen with test vectors;
- deterministic state transition independently reproduced;
- full ECLIPSE state machine and explicit synchrony/fault assumptions;
- safety proof reviewed independently;
- durable signer lock and anti-equivocation state;
- validator-set transition rules;
- adversarial simulation and crash/recovery tests;
- documented operational key management and incident response.

### Network with economic value
Additionally requires:
- independent security audit and remediation;
- complete economics and slashing specification;
- validator admission, withdrawal, and recovery rules;
- governance and upgrade controls;
- multi-client or independent implementation verification;
- security monitoring and incident-response exercises;
- public disclosure of residual assumptions and known limitations.

No single test suite, benchmark, or audit report guarantees security.
