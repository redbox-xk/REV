# Security Policy

## Scope

REV is experimental research software. It is not suitable for custody, production payments, validator operation with economic value, or deployment of a public network.

## Reporting a vulnerability

Do not publish an unpatched vulnerability, exploit, private key, signing record, or sensitive operational detail in a public issue or pull request.

Use GitHub's private vulnerability reporting / Security Advisories for this repository where enabled. If private reporting is unavailable, contact the repository maintainers through a private channel listed on the repository owner's GitHub profile and request a confidential security contact. Do not send secrets or private keys.

Include:
- affected commit, branch, crate, and version;
- impact and preconditions;
- minimal reproducible steps or a proof of concept;
- whether the issue affects consensus safety, state integrity, key security, availability, or build supply chain;
- suggested mitigation, if known.

## Handling

Maintainers should acknowledge reports, preserve confidentiality, reproduce the issue, assess affected versions, prepare a fix and regression test, and coordinate disclosure after a fix is available. A public advisory should identify affected commits/releases, severity rationale, mitigations, and remaining risks.

## Consensus-critical changes

Changes to vote encoding, quorum calculation, validator membership, locking, commit rules, state transition, persistence, or protocol upgrades are security-critical. They require:
- a specification change;
- test vectors and adversarial regression tests;
- explicit threat-model impact;
- independent review before any economic deployment.

A green CI run does not constitute a security audit or prove consensus safety.
