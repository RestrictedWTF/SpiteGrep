# B2 process attribution

[Source](../../../tools/lab/phases.py)

Export the pinned B2 source from local Git history into target/b3/snapshot and build the native release. Copy the unmodified executable and instrument the temporary CLI with Instant timestamps around argument handling, query compilation, opening the input, stream processing and final count output. A Read wrapper sums the time spent inside read calls. Subtract those calls from stream processing. The timer around the stream also includes buffer setup, line framing and search.

Run five warmups and 30 measured rounds in randomized order on one logical processor. Each round checks the instrumented count, unmodified rebuild and a version-only launch. The outer timer includes process creation, pipe handling and completion. Subtract the internal phases to get the residual. It includes reporting on stderr, cleanup and harness overhead. The version run is a separate control. All times in profile.csv are nanoseconds except round and calls.
