# Local caller control

[Source](../../../tools/lab/b12local.py) · [Rust example](../../crates/cli/examples/local.md)

Replay the B12 measured service schedule, including all warmups, through the same session code in the process that writes the files. Run both one and four workers. The whole process uses CPU 8 or the four service CPUs respectively. Validate fixture restoration before and after all runs. Verify replay order and summarize through a complete owned output copy. Keep this control separate from the service. It changes client placement, process topology and the route to the filesystem cache.

B13 reuses the schedule reader and analysis with a separate output directory and the public `Searcher` example. Its B12 reference arm supplies the four-worker replay sequence.
