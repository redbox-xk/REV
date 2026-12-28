//! Domain-separated commitment helper for the prototype.
//!
//! SHA-256 is a temporary, established primitive. This module makes no claim
//! that ABYSS has been invented or cryptographically validated.

use sha2::{Digest, Sha256};

/// Hash bytes with a length-delimited domain and payload.
pub fn digest(domain: &[u8], payload: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(b"REV-PROTOTYPE-HASH-V0");
    h.update((domain.len() as u64).to_be_bytes());
    h.update(domain);
    h.update((payload.len() as u64).to_be_bytes());
    h.update(payload);
    hex::encode(h.finalize())
}

#[cfg(test)]
mod tests {
    use super::digest;

    #[test]
    fn domains_are_separated() {
        assert_ne!(digest(b"block", b"same"), digest(b"transaction", b"same"));
    }

    #[test]
    fn digest_is_deterministic() {
        assert_eq!(digest(b"test", b"payload"), digest(b"test", b"payload"));
    }
}
