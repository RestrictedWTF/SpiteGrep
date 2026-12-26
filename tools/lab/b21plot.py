from b12stats import rows


def chart(folder):
    data = {
        (r["version"], r["tree"], r["case"]): r
        for r in rows(folder, "traffic")
        if r["query"] == "all"
    }
    trees = {
        "python": "CPython 725",
        "cpython": "CPython 3,196",
        "blood": "Blood 6,228",
    }
    cases = [(t, c) for t in trees for c in ("hot", "mixed", "resize")]
    ink = "#142940"
    muted = "#56697f"
    late = "#345779"
    extra = "#ce6020"
    rule = "#d6e0eb"
    canvas = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1140 690" role="img" aria-labelledby="title desc">',
        '<title id="title">Where the 100 µs misses happened</title>',
        '<desc id="desc">Two panels show the count already late at page readiness and the additional misses during final assembly. Each bar represents 240 automatic searches after real saves.</desc>',
        '<rect width="1140" height="690" rx="14" fill="#f8fafc"/>',
        '<g font-family="Segoe UI,Arial,sans-serif">',
    ]

    def text(x, y, value, size=15, color=ink, weight=400, anchor="start"):
        canvas.append(
            f'<text x="{x:.1f}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{value}</text>'
        )

    def rect(x, y, w, h, color):
        canvas.append(
            f'<rect x="{x:.1f}" y="{y}" width="{w:.1f}" height="{h}" fill="{color}"/>'
        )

    text(36, 47, "Where the 100 µs misses happened", 28, ink, 700)
    text(
        36,
        77,
        "240 saves per row and version   /   250 ms idle   /   24 logical CPUs eligible   /   Lower counts are better",
        16,
        muted,
    )
    rect(36, 104, 16, 16, late)
    text(62, 118, "Already late at page readiness", 16)
    rect(340, 104, 16, 16, extra)
    text(366, 118, "Crossed the deadline while completing the independent vector", 16)
    peak = max(
        int(data[v, *case]["full_misses"]) for v in ("B20", "B21") for case in cases
    )
    limit = max(20, ((peak + 19) // 20) * 20)
    scale = 340 / limit
    for i, (tree, case) in enumerate(cases):
        y = 246 + 43 * i
        if i % 3 == 0:
            rect(36, y - 26, 1066, 1, rule)
            text(36, y + 5, trees[tree], 16, ink, 600)
        text(182, y + 5, case.title(), 15, muted)
    for x, v, title in [
        (276, "B20", "B20  ·  Ordered copy"),
        (716, "B21", "B21  ·  Overlapped copy"),
    ]:
        text(x, 169, title, 19, ink, 700)
        for tick in range(0, limit + 1, 20):
            rect(x + tick * scale, 206, 1, 400, rule)
            text(x + tick * scale, 201, tick, 13, muted, anchor="middle")
        for i, case in enumerate(cases):
            y = 246 + 43 * i
            r = data[v, *case]
            a, b = int(r["ready_misses"]), int(r["crossings"])
            if int(r["n"]) != 240 or a + b != int(r["full_misses"]):
                raise ValueError(r)
            canvas.append(
                f"<g><title>{a} late at readiness, {b} additional during completion</title>"
            )
            rect(x, y - 10, scale * a, 20, late)
            rect(x + scale * a, y - 10, scale * b, 20, extra)
            text(x + scale * (a + b) + 8, y + 5, a + b, 15, ink, 600)
            canvas.append("</g>")
        total = data[v, "all", "all"]
        text(
            x,
            645,
            f"{total['full_misses']} total  ·  {total['crossings']} during completion",
            16,
            ink,
            600,
        )
    canvas.append("</g></svg>")
    (folder / "misses.svg").write_text(
        "\n".join(canvas) + "\n", encoding="utf8", newline="\n"
    )
