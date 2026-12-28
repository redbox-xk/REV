# ORIGIN local persistence

REV currently supports versioned JSON snapshots for a single local process.

## API

- `save_snapshot(path, &chain)` serializes the complete ledger state.
- A domain-separated SHA-256 checksum detects accidental or malicious changes to
  the serialized state.
- The snapshot is written to a uniquely named temporary file, synchronized, and
  renamed into place.
- `load_snapshot(path)` rejects malformed JSON, unsupported format versions,
  and checksum mismatches.

## Run the persistence example

```bash
cargo run -p rev-core --example persistent_demo -- ./rev-state.json
```

Run it again to load the prior state and append another transfer. The example
uses a local fixture genesis allocation; it is not a production genesis process.

## Scope and limitations

This is not a database engine, replicated storage, crash-consistent consensus
log, or authenticated state proof. The checksum is unkeyed: it detects changes
relative to the stored checksum but does not prove who created the snapshot.
A party able to rewrite both state and checksum can forge a new snapshot.
There is no cross-process writer lock, pruning, migration framework, or
state-root commitment in block headers yet. Do not use this format as the
sole source of funds or validator state on a live network.
