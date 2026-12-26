# Mapped search timing

[Source](../../../../tools/catalog/examples/measure.rs) · [Summary calculations](../../lab/b29.md)

Measure source reads, one in-memory signature build and one archive creation separately. Exclude cloning the input for the builder. Reopen each archive, check the checksum and schema, construct a view and count a known symbol. Then compare live documents already in RAM and count on the reconciled view. Measure against a precompiled query. Keep the file guard and owner alive as long as a view exists.

For the resident study, rotate four strategies for each pattern. Compare every count and all emitted bytes with a line-oriented reference. Report one isolated candidate pass, then time a count which repeats selection, then full-line output which repeats selection again. Use a reusable vector. The second and third operations benefit from earlier reads. Avoid adding the isolated selection time to either complete operation. No answers are cached.
