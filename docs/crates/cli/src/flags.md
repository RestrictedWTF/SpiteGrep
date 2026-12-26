# One-shot options

[Parser](../../../../crates/cli/src/flags.rs) · [Command](command.md)

The option scanner accepts short clusters, attached values, separate values and long options with an equals sign. A bare double dash ends option processing. The initial mode is case-sensitive regex. Choose fixed strings with `-F`, ignore case with `-i`, smart case with `-S`, or restore case sensitivity with `-s`. Multiple `-e` and `-f` values supply alternate patterns. Use `-x` for a complete line and `-w` for words.

With no path, a terminal searches the current directory and a pipe reads standard input. `--files` defaults to the current directory. Explicit paths may be mixed. Filename prefixes default to on for directories and multiple inputs. Use `-H` or `-I` to override. Use `-n` and `-N` to control line numbers. Color and headings default to terminal output.

The parser keeps snapshot and service requests separate. Unsupported flags are errors. It does not implement ripgrep's configuration file, arbitrary encodings, PCRE2 or the complete set of interacting flag precedence rules. Names and pattern strings must be valid Unicode.
