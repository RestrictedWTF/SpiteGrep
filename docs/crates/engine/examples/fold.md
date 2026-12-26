# Resident engine timing

[Driver](../../../../crates/engine/examples/fold.rs) · [Commands](../../../tools/lab/README.md#b25)

Load the B12 log outside timing and create three stress inputs. For each query check the optimized and control counts against the reference strategy. Alternate their order for three warmups and the requested number of rounds. Time only Query::count, with source already resident, and recheck the count after every sample. The control requests the scalar backend with automatic planning. This disables the two Archmage shortcuts, while memchr and regex retain their own acceleration. The result measures engine dispatch and matching and excludes launch, file reading, regex construction and result formatting.
