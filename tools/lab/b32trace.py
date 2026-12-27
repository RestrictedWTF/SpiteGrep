import itertools
import subprocess
import sys
from pathlib import Path

from b23 import write
from b29 import read
from b32 import CASES, TREES, timing


def join(folder, tree, *, guarded=False, pause_ms=None):
    client = read(folder / f"{tree}.client.csv")
    host = read(folder / f"{tree}.host.csv")
    assert len(host) == len(client) + 21
    assert all(int(row["serial"]) == i for i, row in enumerate(host, 1))
    limit = max(int(r["round"]) for r in client) + 1
    schedule = [
        r
        for r in read(Path("docs/research/b21/burst/edits.csv"))
        if r["tree"] == tree and int(r["round"]) < limit
    ]
    assert limit in (36, 120)
    serial = 3
    for client_row, previous in zip(client, schedule, strict=True):
        serial += 1
        server = host[serial - 1]
        assert int(client_row["serial"]) == serial
        for k in ("tree", "case", "seed", "round", "query", "edit", "mask"):
            assert client_row[k] == previous[k]
        assert client_row["hits"] == previous["matches"]
        assert client_row["input"] == previous["input_bytes"]
        assert int(server["changed"]) == 1 and int(server["rescan"]) == 0
        r = {
            k: int(v)
            for k, v in (client_row | server).items()
            if v and k not in ("tree", "case", "arm")
        }
        if pause_ms == "mixed":
            ms = r["requested_ms"]
            assert ms == 0 or (ms > 0 and r["idle_ns"] >= (ms - 1) * 1_000_000)
        elif pause_ms is None:
            assert (r["idle_ns"] >= 249000000) == folder.name.startswith("idle")
        else:
            assert pause_ms > 0 and r["idle_ns"] >= (pause_ms - 1) * 1_000_000
        assert (
            r["saving"]
            <= r["closed"]
            <= r["enter"]
            <= r["refreshed"]
            <= r["updated"]
            <= r["published"]
            <= r["applied"]
            <= r["finished"]
        )
        if guarded and r["candidate"] == 3:
            assert r["read_ns"] > 0 and r["transfer_ns"] == 0
            assert r["attempts"] > 0 and r["callbacks"] > 0
        else:
            assert r["read_ns"] >= r["transfer_ns"] > 0
        assert r["kept"] <= min(r["staged"], r["bytes"])
        if r["callbacks"]:
            assert 0 < r["wake"] <= r["collected"] <= r["enter"]
        else:
            assert r["wake"] == r["collected"] == 0
        r.update(
            save=r["closed"] - r["saving"],
            transaction=r["finished"] - r["saving"],
            dispatch=r["enter"] - r["closed"],
            drain=r["drain_ns"],
            read=r["read_ns"],
            transfer=r["transfer_ns"],
            compare=r["refreshed"] - r["enter"] - r["read_ns"] - r["drain_ns"],
            update=r["updated"] - r["refreshed"],
            publish=r["published"] - r["updated"],
            apply=r["applied"] - r["published"],
            finish=r["finished"] - r["applied"],
            full=r["full_ns"],
            early=int(r["saving"] <= r["collected"] <= r["closed"]),
        )
        assert r["compare"] >= 0
        assert r["full"] > 0 and r["payload"] >= 16
        if r["round"] >= 0:
            yield previous["case"], r
        if r["round"] == limit - 1:
            serial += 3
    assert serial == len(host)


def compare(base, before, after):
    assert before.resolve() != after.resolve()
    trees = list(itertools.permutations(TREES))
    for i, order in enumerate(trees):
        for j, tree in enumerate(order):
            for key, path in (("before", before), ("after", after))[
                :: 1 - 2 * ((i + j) % 2)
            ]:
                folder = base / f"{key}{i + 1}"
                folder.mkdir(exist_ok=True)
                with (folder / f"{tree}-overlap.csv").open("xb") as f:
                    subprocess.run(
                        [path, tree, "overlap", "0"], stdout=f, check=True, timeout=45
                    )


def summarize(base, *, modes=None):
    out = []
    phases = []
    for folder in sorted(base.glob("*trace")):
        if modes is not None and folder.name not in {
            f"idle{mode}trace" for mode in modes
        }:
            continue
        sets = {t: list(join(folder, t)) for t in TREES}
        sets["combined"] = list(itertools.chain.from_iterable(sets.values()))
        for tree, records in sets.items():
            for case in ("all", *CASES):
                data = [r for k, r in records if case == "all" or k == case]
                for group, d in [
                    ("all", data),
                    ("miss", [r for r in data if r["full"] >= 100000]),
                    ("largest", [r for r in data if r["query"] == 0]),
                ]:
                    if not d:
                        continue
                    key = (folder.name, tree, case, group, len(d))
                    out.append(
                        (
                            *key,
                            sum(r["early"] for r in d),
                            sum(r["full"] >= 100000 for r in d),
                            *timing(r["full"] for r in d),
                        )
                    )
                    for field in (
                        "transaction",
                        "save",
                        "dispatch",
                        "drain",
                        "read",
                        "transfer",
                        "compare",
                        "update",
                        "publish",
                        "apply",
                        "finish",
                        "full",
                    ):
                        phases.append((*key, field, *timing(r[field] for r in d)))
    assert out
    write(
        base / "latency.csv",
        "trial tree case group n early misses median_us p95_us p99_us",
        out,
    )
    write(
        base / "stages.csv",
        "trial tree case group n stage median_us p95_us p99_us",
        phases,
    )


if __name__ == "__main__":
    base = Path(sys.argv[1])
    if len(sys.argv) == 4:
        compare(base, Path(sys.argv[2]), Path(sys.argv[3]))
    if any(base.glob("*/*-overlap.csv")):
        from b32 import edits

        edits(base)
    summarize(base)
