# Resident count driver

[Source](../../../../crates/engine/examples/measure.rs)

Load the generated log once. Before timing, compare each arm's full sequence of records with the line-by-line regex and check the expected count. Compile each query once. Calibrate from three passes to aim for at least 25 ms per sample and retain each repetition count. Timed passes count matching lines with an empty emitter and black-box inputs and results.

Run five warmups and 30 measured rounds for L, then R. Shuffle seven arms within each round using a seeded xorshift. Archmage sparse appears twice. ISPC and Highway substitute only the classifier. Fused changes newline recovery. Filtered and regex expose the cost of verification with and without the pair filter. The output records elapsed nanoseconds for the entire batch.
