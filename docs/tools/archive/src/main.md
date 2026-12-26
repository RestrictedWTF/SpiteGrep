# Persistent trigram archive lab

[Source](../../../../tools/archive/src/main.rs) · [Results](../../../research/b22/README.md#persistent-signature-experiment)

This isolated Cargo workspace uses [rkyv checked access](https://docs.rs/rkyv/0.8.18/rkyv/fn.access.html). Only use the fixed B10 CPython fixture and a private output directory. The lab creates a fresh generation exclusively, closes it, then reopens it 24 times per access strategy. A read-only file handle with sharing disabled guards the mapping. Never modify or replace the fixture under test.

Keep the original bytes and every candidate bit for verification outside the measured phases. Truncation, version, file count, power-of-two sizes and false negatives are checked. Neither structural validation nor path names prove freshness. An application must still reconcile on-disk state. No archived data is consulted by the CLI or library.
