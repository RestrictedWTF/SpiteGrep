# Completeness and archive validation

[Source](../../../../tools/catalog/tests/answers.rs)

Compare candidate inclusion, counts and full-line bytes against a line-by-line reference over random and fixed byte inputs. Include empty sets, partial 64-file rows, short and absent literals, two-literal alternatives, ordered expressions, invalid UTF-8 and broad fallbacks. Reconcile insertions, deletions, changed keys and same-size replacements. Test duplicate names, bad versions, invalid dimensions, truncation, byte corruption, file sharing and refusal to overwrite. The CLI fixture restores an old write time after a same-size edit, removes a source and adds another. It compares live output with the saved generation.
