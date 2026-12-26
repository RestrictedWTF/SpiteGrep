# Revisioned edit commands

`edit_lines` builds a single request. Separate fields with TAB.

```text
edit    REV    PATH    OFFSET:REMOVE:HEX,OFFSET:REMOVE:HEX    lines    PATTERN
```

The receiver also accepts `count` in the operation field. REV is the current unsigned decimal session revision. PATH is one UTF-8 relative name without a tab. Offsets and removal lengths are unsigned decimal byte counts in the original file. Insertions use two hex digits per byte, including binary bytes and LF. Empty hex deletes a range. An insertion removes zero bytes. The protocol accepts 1 to 1,024 changes and the usual 1 MiB request bound. The pattern may contain tabs. CR and LF cannot occur literally in the request.

`parse_edits` decodes the edit field. The editor checks ranges, order and membership against its own snapshot. The tests cover all byte values, malformed hex, invalid lengths, oversized requests and field delimiters. The [editor service](../../cli/src/editor.md) defines retry behavior.
