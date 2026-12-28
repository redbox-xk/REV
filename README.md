# REV — Revolutionary Evolution

> **The old world was built on trust. The next will be built on verification.**

REV is an independent Layer-1 blockchain research and engineering project. Its purpose is to investigate a distinct protocol architecture for deterministic state transition, accountable validator agreement, cryptographic commitments, and transparent monetary rules.

**Status:** Genesis research / experimental prototype.  
**Network:** Not launched. No mainnet, public testnet, token, or production consensus currently exists.

## Principles

- **Independent:** a purpose-built protocol, not an Ethereum token or an assumed fork.
- **Verifiable:** every accepted state transition must be independently reproducible.
- **Explicit:** consensus, monetary rules, trust assumptions, and upgrade powers are documented.
- **Conservative:** established cryptographic primitives are used in prototypes until any replacement survives independent cryptanalysis.
- **Auditable:** no claim of novelty, security, decentralization, or performance without evidence.

## Research architecture

| Designation | Responsibility | Current status |
|---|---|---|
| ORIGIN | Ledger and deterministic state transition | Experimental deterministic ledger with canonical V1 encodings and snapshot persistence |
| ECLIPSE | Byzantine validator agreement | Ed25519 vote/QC verifier, chain and phase binding, in-memory anti-equivocation guard; no complete BFT state machine |
| ABYSS | Cryptographic research track | No original primitive approved |
| NEXUS | Deterministic execution | Future module |
| EQUILIBRIUM | Monetary policy and incentives | Economics research |
| ASCENSION | Governance and protocol upgrades | Specification research |

## Repository map

- `docs/ARCHITECTURE-v1.0.md` — strengthened system architecture, protocol decisions, safety requirements, and milestone gates
- `docs/SECURITY-ANALYSIS.md` — evidence-based security status matrix and release gates
- `SECURITY.md` — private vulnerability reporting policy
- `CONTRIBUTING.md` — protocol-critical contribution and review rules
- `docs/PROTOCOL-v0.1.md` — initial protocol boundary and invariants
- `docs/THREAT-MODEL.md` — adversary model and security requirements
- `docs/RESEARCH-REGISTER.md` — prior-art and originality register
- `crates/rev-core/` — experimental Rust ledger, persistence, and authenticated validator-vote prototype

## Build

Requires a current stable Rust toolchain.

```bash
cargo test --workspace
cargo run -p rev-core --example local_demo
```

## Important security notice

This repository is experimental research software. The prototype hash uses SHA-256 as a well-studied placeholder; it is **not** the proposed ABYSS construction. The repository includes authenticated Ed25519 vote and quorum-certificate verification plus an in-memory anti-equivocation guard. These are consensus building blocks only, not a network consensus protocol: there are no proposal rounds, persistent locks, commit rules, view changes, networking, validator reconfiguration, or safety/liveness proof. Do not use this software to hold funds, secure production assets, or operate validators with economic value.

## Development rule

A novel construction is not presumed secure because it is new or complex. Every proposed primitive and consensus change requires a written specification, reproducible tests, attack analysis, and independent review before it can be considered for a public network.

Read the [architecture specification](docs/ARCHITECTURE-v1.0.md), [security analysis](docs/SECURITY-ANALYSIS.md), [protocol boundary](docs/PROTOCOL-v0.1.md), [threat model](docs/THREAT-MODEL.md), [security policy](SECURITY.md), and [contribution rules](CONTRIBUTING.md) before treating any roadmap item as implemented.
