import math


def chart(folder, samples):
    ink = "#17263c"
    muted = "#56657d"
    wait = "#8657b8"
    scan = "#b6c7d9"
    fast, slow = "#007c74", "#ce590e"
    red = "#c4354d"
    canvas = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1120 628" role="img" aria-labelledby="title desc">',
        '<title id="title">When did the service wake and read the file?</title>',
        '<desc id="desc">Rows show post-edit page latency from fastest to slowest. Purple shows the first scheduler delay, often before the save completed. File reads are coloured by the class of the core that issued them.</desc>',
        '<rect width="1120" height="628" rx="16" fill="#f8fafc"/>',
        '<g font-family="Segoe UI,Arial,sans-serif">',
    ]

    def label(x, y, title, size=15, color=ink, weight=400, anchor="start"):
        canvas.append(
            f'<text x="{x:.1f}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{title}</text>'
        )

    def bar(x, y, end, bottom, color, width):
        canvas.append(
            f'<path d="M{x:.1f} {y:.1f}L{end:.1f} {bottom:.1f}" fill="none" stroke="{color}" stroke-width="{width}"/>'
        )

    label(34, 42, "The first wake and the file read", 27, ink, 700)
    label(
        34,
        70,
        "CPython resize   /   120 saves per trace   /   Each row is one request, ordered by time to private pages",
        16,
        muted,
    )
    for left, color, text in [
        (36, wait, "Ready to dispatch"),
        (252, scan, "Close to pages"),
        (448, fast, "P-core read"),
        (625, slow, "E-core read"),
        (810, red, "100 µs deadline"),
    ]:
        bar(left, 104, left + 24, 104, color, 5)
        label(left + 32, 109, text)
    points = [r for sample in samples for r in sample]
    lo = math.floor(min(r["ready_rel_us"] for r in points) / 50) * 50
    hi = max(150, math.ceil(max(r["pages_us"] for r in points) / 50) * 50)
    step = 50 if hi - lo <= 500 else 100
    for x, name, group in zip([40, 594], ["B19", "B20"], samples, strict=True):

        def at(t, x=x):
            return x + 482 * (t - lo) / (hi - lo)

        late = sum(r["pages_us"] >= 100 for r in group)
        label(x, 155, name, 22, ink, 700)
        label(x + 482, 155, f"{late} at or above 100 µs", 15, muted, 500, "end")
        for tick in range(lo, hi + 1, step):
            bar(at(tick), 182, at(tick), 546, "#dbe2ec", 1)
            label(
                at(tick),
                568,
                str(tick),
                14,
                red if tick == 100 else muted,
                500,
                "middle",
            )
        for i, r in enumerate(sorted(group, key=lambda s: s["pages_us"])):
            y = 185 + i * 3
            core = "P" if r["read_class"] else "E"
            canvas.append(
                f"<g><title>Round {int(r['round'])} · {r['pages_us']:.1f} µs to pages · {core}-core read · {int(r['input_bytes']):,} bytes</title>"
            )
            bar(at(0), y, at(r["pages_us"]), y, scan, 2.3)
            bar(at(r["ready_rel_us"]), y, at(r["dispatch_rel_us"]), y, wait, 2.3)
            bar(
                at(r["file_start_rel_us"]),
                y,
                at(r["file_end_rel_us"]),
                y,
                fast if core == "P" else slow,
                2.3,
            )
            canvas.append("</g>")
        for tick, color in [(0, ink), (100, red)]:
            bar(at(tick), 182, at(tick), 546, color, 1.4)
        label(x + 241, 600, "Time relative to file close (µs)", 15, ink, 500, "middle")
    canvas.append("</g></svg>")
    (folder / "scheduler.svg").write_text(
        "\n".join(canvas) + "\n", encoding="utf8", newline="\n"
    )
