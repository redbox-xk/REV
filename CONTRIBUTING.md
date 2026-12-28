# Contributing to REV

REV is an experimental protocol research repository. Contributions must improve correctness and evidence, not merely increase code volume.

## Before opening a pull request

1. Read `docs/ARCHITECTURE-v1.0.md`, `docs/PROTOCOL-v0.1.md`, and `docs/THREAT-MODEL.md`.
2. Identify the invariant or named threat addressed by the change.
3. State whether the change is consensus-critical, cryptographic, state-transition, persistence, economic, governance, or tooling-related.
4. Update the relevant specification before or with the implementation.
5. Add deterministic tests and byte-level vectors for consensus-visible encodings.
6. Include negative tests for malformed, replayed, duplicated, stale, and adversarial inputs where applicable.
7. Do not claim security, novelty, performance, or completion beyond the evidence.

## Consensus-critical review checklist

A change is consensus-critical if it can alter block validity, vote interpretation, validator power, block identity, state roots, finality, or upgrade activation.

Such a change MUST:
- define the exact state-machine rule and protocol version impact;
- specify canonical signed/hashed bytes;
- explain replay and cross-chain protection;
- preserve validator-set snapshot consistency;
- analyze quorum intersection and locking implications;
- cover crash/restart and signer rollback behavior;
- add adversarial tests and update the security matrix;
- receive independent review before public testnet activation.

A one-vote-per-round guard is not a substitute for a cross-round locking protocol. A signature verifier is not a consensus implementation.

## Local checks

Run:

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

If a check cannot be run locally, disclose that in the pull request. Do not mark a milestone complete solely because code was committed.

## Design constraints

- Prefer established cryptographic primitives.
- No custom cryptography enabled by default.
- No floating point or unchecked arithmetic in consensus-critical execution.
- No wall-clock, environment, filesystem, or network reads inside deterministic state transition.
- No unbounded parser input or unbounded resource consumption.
- No silent protocol behavior changes.
- No empty placeholder modules counted as completed work.

## Pull request contents

Include:
- problem statement and named threat/invariant;
- design decision and alternatives considered;
- compatibility/protocol-version impact;
- tests and exact results;
- security-status changes;
- known limitations and rollback/migration plan.
