# Differential CLI checks

[Runner](../../../tools/lab/b23diff.py)

Use a fixed seed to generate 4,000 cases in each of seven families. Capture the packaged ripgrep 16 status, output digest and presence of stderr. Normalize elapsed fields in JSON, preserve record order and use path sorting for multiple explicit inputs and walks. All other stdout comparisons use exact bytes. Include malformed UTF-8 and NUL payloads. Tests run on disposable files and piped input. Record comparison counts in the target folder.

Report reference exits outside 0–2 separately. For limited inverted searches with context, a second implementation selects the first nonmatching record, includes the requested neighbors and uses distinct match and context prefixes. An independent result is never reported as agreement with ripgrep when the output differs. The generator's narrow fallback only applies to its own cases.
