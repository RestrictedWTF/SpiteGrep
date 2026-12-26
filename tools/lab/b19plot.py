from collections import defaultdict
from html import escape

from b12stats import rows


def chart(root):
    groups = defaultdict(list)
    for r in rows(root, "paired"):
        groups[r["arm"]].append(r)
    series = {}
    for arm, group in groups.items():
        take = int(group[0]["n"]) // 2
        series[arm] = [
            r for r in rows(root / arm, "edits") if 0 <= int(r["round"]) < take
        ]
        if len(series[arm]) != sum(int(r["n"]) for r in group):
            raise ValueError(arm)
    ink = "#17263c"
    muted = "#52647b"
    red = "#bd3746"
    colors = {"base": "#7689a5", "burst": "#007a6f"}
    canvas = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 500" role="img" aria-labelledby="title desc">',
        '<title id="title">Share of post-edit searches completed below each latency</title>',
        '<desc id="desc">Higher is faster. Two panels compare private results and an additional full copy on the same unpinned edit schedules.</desc>',
        '<rect width="1000" height="500" rx="15" fill="#f8fafc"/>',
        '<g font-family="Segoe UI,Arial,sans-serif">',
    ]

    def label(x, y, value, size=14, color=ink, weight=400, anchor="start"):
        canvas.append(
            f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{color}" text-anchor="{anchor}">{escape(value)}</text>'
        )

    def line(x, y, end, bottom, color="#dce3eb", width=1, dash="none"):
        canvas.append(
            f'<path d="M{x} {y} L{end} {bottom}" fill="none" stroke="{color}" stroke-width="{width}" stroke-dasharray="{dash}"/>'
        )

    label(36, 42, "How many searches finished in time?", 26, ink, 700)
    label(
        36,
        70,
        f"{len(series['burst']):,} matched saves per version   /   250 ms idle   /   All {int(series['burst'][0]['allowed']).bit_count()} logical CPUs eligible",
        16,
        muted,
    )
    for x, col, title in [
        (74, "ready_ns", "Client-owned pages"),
        (560, "owned_ns", "Pages + full copy"),
    ]:
        label(x, 116, title, 19, ink, 700)
        for p in (0, 25, 50, 75, 100):
            y = 393 - 2.2 * p
            line(x, y, x + 390, y)
            label(x - 9, y + 5, f"{p}%", 13, muted, anchor="end")
        for t in (0, 50, 100, 150, 200, 250, 300):
            left = x + 1.3 * t
            if t == 100:
                line(left, 173, left, 393, red, 1.6, "4 4")
            label(
                left,
                415,
                str(t),
                14,
                red if t == 100 else muted,
                600 if t == 100 else 400,
                "middle",
            )
        for i, arm in enumerate(("base", "burst")):
            color = colors[arm]
            raw = [int(r[col]) for r in series[arm]]

            def share(us, raw=raw):
                return 100 * sum(n < us * 1000 for n in raw) / len(raw)

            points = " ".join(
                f"{x + 1.3 * t:.1f},{393 - 2.2 * share(t):.1f}" for t in range(301)
            )
            canvas.append(
                f'<polyline fill="none" stroke="{color}" stroke-linejoin="round" stroke-width="3" points="{points}"/>'
            )
            pct = share(100)
            canvas.append(
                f'<circle cx="{x + 130}" cy="{393 - 2.2 * pct:.1f}" r="5" stroke="white" stroke-width="1.5" fill="{color}"/>'
            )
            pos = x + i * 196
            line(pos, 145, pos + 22, 145, color, 3)
            label(pos + 28, 150, f"B{18 + i}  {pct:.1f}% < 100 µs", 14, ink, 600)
    label(500, 451, "Microseconds after file close", 16, ink, 600, "middle")
    label(
        500,
        480,
        "All nine cases combined. Slow requests beyond 300 µs remain in the denominator.",
        14,
        muted,
        400,
        "middle",
    )
    canvas.append("</g></svg>")
    (root / "delivery.svg").write_text(
        "\n".join(canvas) + "\n", encoding="utf-8", newline="\n"
    )
