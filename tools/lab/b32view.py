import csv
import json
import sys
from pathlib import Path

PAGE = r"""<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>SpiteGrep · B32</title>
<style>
:root{color-scheme:dark;--ink:#eef3f5;--sub:#afbecb;--bg:#10151b;--rule:#303c49;--pass:#74e3bd;--miss:#ffae83}
*{box-sizing:border-box}
body{background:var(--bg);color:var(--ink);font:16px/1.55 system-ui;margin:0}
main{max-width:1100px;margin:auto;padding:4vw 4vw 60px}
header{border-bottom:1px solid var(--rule);padding-bottom:1rem}
h1,h2,p{margin:.4rem 0}h1{font-size:clamp(32px,5vw,58px);letter-spacing:-.05em;line-height:1.18}
h2{margin-top:2rem;font-size:23px;letter-spacing:-.025em}
p,.sub{color:var(--sub);max-width:88ch}
small,label{font:600 12px/2 ui-monospace,monospace;letter-spacing:.09em;text-transform:uppercase;color:var(--pass)}
.controls{display:flex;gap:1rem;flex-wrap:wrap;margin:1.4rem 0}
select{display:block;background:#192430;color:var(--ink);padding:.65rem;border-radius:5px;border:1px solid #4b5d6b;font:15px system-ui;max-width:100%}
.result{font-size:21px;font-weight:600;margin-bottom:1rem}
table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums;text-align:right;white-space:nowrap;font-size:15px}
td,th{padding:.6rem .55rem;border-bottom:1px solid var(--rule)}
th{font-size:13px;color:var(--sub);font-weight:500}
td:first-child,th:first-child{text-align:left;padding-left:0}
.bar{width:40%;min-width:160px}
.track{position:relative;background:#26323e;height:12px;border-radius:2px}
.track:after{content:"";position:absolute;left:var(--threshold);top:-3px;bottom:-3px;border-right:1px dashed white}
.track div{height:100%;background:currentColor;border-radius:2px}
.pass{color:var(--pass)}.miss{color:var(--miss)}.scroll{overflow-x:auto}
.note{font-size:14px;margin-top:.85rem}
a{color:var(--pass)}strong{color:white}tr:hover{background:#1a242e}
</style>
<main>
<header><small>SpiteGrep &nbsp; / &nbsp; B32 &nbsp; · &nbsp; Intel Core i7-14650HX</small>
<h1 id="title">From file close to full reply</h1>
<p>Windows 10 · 24 logical CPUs eligible · Normal priority · No editor hints</p></header>
<div class="controls">
<label>Run<select id="run"></select></label>
<label>Timing<select id="clock"><option value="full">Close → reply</option><option value="transaction">Save → reply</option><option value="write_close">Save → close</option></select></label>
<label>Pattern<select id="pattern"><option value="all">All three</option><option value="0">Largest · 0</option><option value="1">Pattern 1</option><option value="2">Pattern 2</option></select></label>
<label>Percentile<select id="metric"><option value="p99_us">p99</option><option value="p95_us">p95</option><option value="median_us">Median</option><option value="max_us">Maximum</option></select></label></div>
<div class="result" id="result" aria-live="polite"></div>
<div class="scroll"><table><thead><tr><th>Tree · edit</th><th>Time, µs</th><th id="against"></th><th id="change">Δ µs</th><th class="bar">100 µs target</th><th>≥ 100 µs</th><th>Samples</th></tr></thead><tbody id="cells"></tbody></table></div>
<p class="note" id="notes"></p>
<p class="note" id="scope"></p>
<p class="note">The optional 250 ms pause always precedes the timer. Each result includes every relative path and matching line. All answers were checked byte for byte. The three-pattern mix gives equal weight to each query. A passing percentile can hide slower individual queries.</p>
<h2>Reopen through first full answer</h2>
<p>Median of eight fresh mappings in a running process with warm files. Includes source validation and a large pair query. Excludes live reconciliation and process launch.</p>
<div class="scroll"><table><thead><tr><th>Tree</th><th>Rebuild, ms</th><th>Map, ms</th><th>Speedup</th><th>Extra disk, MB</th></tr></thead><tbody id="opens"></tbody></table></div>
<h2>1,024 distinct patterns per tree</h2>
<p>Mapped snapshots, compiled per call. No prior answers. Most hits return just a few lines. The fixed pair column shows how much a consistently large answer changes the tail.</p>
<div class="scroll"><table><thead><tr><th>Tree</th><th>Median, µs</th><th>p95, µs</th><th>p99, µs</th><th>Pair p99, µs</th></tr></thead><tbody id="mix"></tbody></table></div>
<p class="note"><a href="https://github.com/RestrictedWTF/SpiteGrep/tree/development/docs/research/b32">Methods and raw observations</a></p>
</main>
<script>
const data=PAYLOAD;
const el=id=>document.getElementById(id);
const trees={python:"CPython · 725",cpython:"CPython · 3,196",blood:"Blood · 6,228"};
const modes={recency:"Recent buffer",stores:"Cached staging",streamstore:"Streaming staging",wakeorder:"Reverse on wake",forward:"Forward pages",order:"Reverse pages",duplicate:"Skip repeated names",frame:"Reused storage",prime:"Wake only",baseline:"Control",rank:"Cached positions",stamp:"Metadata query",signal:"Independent · read signals",window:"Independent · movable start",retained:"Tracked · shared handles",direct:"Uncached · reopen files",tracked:"Tracked · reopen files",strict:"Independent · reopen files",overlap:"Independent overlap",adaptive:"Independent adaptive wait",shared:"Independent shared memory",pipe:"Independent pipe",stream:"Tracked · streaming stores"};
const setNames={verifyrecentidle:"Reuse release · 250 ms idle",verifyrecentwarm:"Reuse release · warm",dualrecencyidle:"Buffer reuse · 250 ms idle",dualrecencywarm:"Buffer reuse · warm",dualstoresidle:"Client stores · 250 ms idle",dualstoreswarm:"Client stores · warm",dualwakeorderidle:"Order on wake · 250 ms idle",dualwakeorderwarm:"Order on wake · warm",dualorderidle:"Page order · 250 ms idle",dualorderwarm:"Page order · warm",dualduplicateidle:"Repeated names · 250 ms idle",dualduplicatewarm:"Repeated names · warm",verifyidle:"Request reuse release · 250 ms idle",verifywarm:"Request reuse release · warm",dualframeidle:"Request storage · 250 ms idle",dualframewarm:"Request storage · warm",dualframereverse:"Request storage · warm reverse",dualgateidle:"Parked probe · 250 ms idle",dualgatewarm:"Parked probe · warm",dualgatereverse:"Parked probe · warm reverse",dualrankidle:"File positions · 250 ms idle",dualrankwarm:"File positions · warm",dualstampidle:"Archive experiment · 250 ms idle",dualstampwarm:"Archive experiment · warm",dualidle:"Both clocks · 250 ms idle",dualwarm:"Both clocks · warm",notifyidle:"Read signals · 250 ms idle",notifywarm:"Read signals · warm",earlywarm:"Earlier registration · warm",windowwarm:"Owned copy · warm",windowidle:"Owned copy · 250 ms idle",linesafter:"SIMD line spans · warm",linesbefore:"4 KiB control · warm",pollafter:"Direct poll · warm",idleafter:"Direct poll · 250 ms idle",pollbefore:"Direct poll control",after:"Event probe · warm",before:"Event probe control",policy:"Open policy · warm",pages:"Original · warm",matrix:"Coarse pages · warm",idleservice:"Original · 250 ms idle",delta:"Warm · delta",idle:"Delta · 250 ms idle",reuse:"Earlier build",control:"Control",confirm:"Confirmation",idletiming:"250 ms · instrumented"};
const runs=[...new Set(data.edits.map(r=>r.trial+"/"+r.arm))].sort((a,b)=>Object.keys(setNames).indexOf(a.split("/")[0])-Object.keys(setNames).indexOf(b.split("/")[0]));
for(const id of runs){
 const [series,arm]=id.split("/");
 el("run").add(new Option((setNames[series]||series)+" / "+modes[arm],id));
}
el("run").value=runs.includes("verifyrecentidle/recency")?"verifyrecentidle/recency":runs.includes("dualrecencyidle/recency")?"dualrecencyidle/recency":runs.includes("dualstoresidle/streamstore")?"dualstoresidle/streamstore":runs.includes("dualwakeorderidle/forward")?"dualwakeorderidle/forward":runs.includes("dualorderidle/forward")?"dualorderidle/forward":runs.includes("dualduplicateidle/duplicate")?"dualduplicateidle/duplicate":runs.includes("verifyidle/prime")?"verifyidle/prime":runs.includes("dualframeidle/frame")?"dualframeidle/frame":runs.includes("dualgateidle/prime")?"dualgateidle/prime":runs.includes("dualrankidle/rank")?"dualrankidle/rank":runs.includes("dualidle/signal")?"dualidle/signal":runs.includes("notifyidle/signal")?"notifyidle/signal":runs.includes("windowwarm/window")?"windowwarm/window":runs.includes("linesafter/overlap")?"linesafter/overlap":runs.includes("pollafter/overlap")?"pollafter/overlap":runs.includes("pages/overlap")?"pages/overlap":runs[0];
function draw(){
 const run=el("run").value, field=el("metric").value;
 const hasPair=run.startsWith("dual");
 const hasClocks=hasPair||run.startsWith("verify");
 const clock=el("clock");
 clock.disabled=!hasClocks;
 if(!hasClocks||!clock.value)clock.value="full";
 const span=clock.value;
 const series=hasClocks?data.clocks:data.edits;
 const subset=series.filter(r=>r.trial===run.split("/")[0]&&r.query===el("pattern").value&&(!hasClocks||r.clock===span));
 const rows=subset.filter(r=>r.arm===run.split("/")[1]);
 el("title").textContent=span==="full"?"From file close to full reply":span==="transaction"?"From save start to full reply":"Time to write and close the file";
 el("scope").textContent=span==="transaction"?"Includes the write, close, search and full client copy.":span==="write_close"?"Only the file save is timed here. The query runs after this clock stops.":hasClocks?"Includes search and the complete private copy. Select Save → reply to include the write.":"Excludes the save. This earlier run recorded only post-close latency.";
 const peak=Math.max(120,...rows.map(r=>+r[field]));
 const pass=rows.filter(r=>+r[field]<100).length;
 el("result").textContent=pass+" of "+rows.length+" workloads below 100 µs · "+el("metric").selectedOptions[0].text;
 const paired=hasPair?subset.filter(r=>r.arm!==rows[0].arm):[];
 const other=r=>paired.find(s=>s.tree===r.tree&&s.case===r.case);
 el("against").hidden=el("change").hidden=!hasPair;
 if(hasPair){
  const name=({window:"Directory only",signal:"Read signals"}[paired[0].arm]||modes[paired[0].arm]);
  el("against").textContent=name+", µs";
  const faster=rows.filter(r=>+r[field]<+other(r)[field]).length;
  el("result").textContent+=" · Faster in "+faster+"/9 vs "+name;
 }
 el("cells").replaceChildren();
 for(const t in trees)for(const r of rows.filter(r=>r.tree===t)){
  const v=+r[field],tone=v<100?"pass":"miss";
  const line=el("cells").insertRow();
  line.insertCell().textContent=trees[t]+" / "+r.case;
  const val=line.insertCell(); val.className=tone; val.textContent=v.toFixed(2);
  if(hasPair){
   const base=+other(r)[field],delta=v-base;
   line.insertCell().textContent=base.toFixed(2);
   const diff=line.insertCell();
   diff.textContent=(delta>0?"+":"")+delta.toFixed(2);
   diff.className=delta<0?"pass":delta>0?"miss":"";
  }
  const cell=line.insertCell();cell.className="bar "+tone;
  const bar=document.createElement("div");bar.className="track";bar.style.setProperty("--threshold",10000/peak+"%");
  const fill=document.createElement("div");fill.style.width=100*v/peak+"%";bar.append(fill);cell.append(bar);
  for(const value of [r.misses,r.n])line.insertCell().textContent=Number(value).toLocaleString("en-US");
 }
 const arm=rows[0].arm;
 if(run.startsWith("verifyrecent")){
  el("notes").textContent="Both programs rebuilt with adaptive copying. Same address within 600 µs selects cached writes for staging. "+(run.startsWith("verifyrecentidle")?"240 measured saves per workload after 250 ms idle.":"Six passes with 1,440 measured saves per workload.")+" This is a separate confirmation run.";
 }else if(run.startsWith("dualrecency")){
  el("notes").textContent="One prime host and two clients. The candidate uses cached writes when the same buffer address returns within 600 µs. "+(run.startsWith("dualrecencyidle")?"240 saves per workload after 250 ms idle.":"Six passes with 1,440 saves per workload.");
 }else if(run.startsWith("dualstores")){
  el("notes").textContent="One prime host and two clients. The candidate uses cached AVX2 stores while staging a movable result. Both assemble the final private copy the same way. "+(run.startsWith("dualstoresidle")?"240 saves per workload after 250 ms idle.":"Six passes with 1,440 saves per workload.");
 }else if(run.startsWith("dualwakeorder")){
  el("notes").textContent="The candidate visits page pairs in reverse only when a parked read signal triggers the archive probe. The control always proceeds from the start. Each query returns its own complete copy. "+(run.startsWith("dualwakeorderidle")?"240 saves per workload after 250 ms idle.":"Six passes with 1,440 saves per workload.");
 }else if(run.startsWith("dualorder")){
  el("notes").textContent="The control visits pages from the start. The experiment starts at the last page in the prefetch range. Both prime hosts prepare source and scratch, verify a full live read and return a complete private answer. "+(run.startsWith("dualorderidle")?"240 saves per workload after 250 ms idle.":"Six passes with 1,440 saves per workload.");
 }else if(run.startsWith("dualduplicate")){
  el("notes").textContent="One client, two prime hosts. The changed watcher skips allocating an exact repeat of the sole pending filename. Both still read the changed file and return a private copy. "+(run.startsWith("dualduplicateidle")?"240 measured saves per workload, each after 250 ms idle.":"Six passes with 1,440 saves per workload.");
 }else if(run.startsWith("verify")){
  el("notes").textContent="Rebuilt client with reusable request storage. One independent prime service and a complete private answer. "+(run.startsWith("verifyidle")?"240 measured saves per workload with a 250 ms pause before each.":"Six passes with 1,440 measured saves per workload.")+" No paired comparison in this run.";
 }else if(run.startsWith("dualframe")){
  el("notes").textContent="The same prime host served both clients. One reuses request storage and skips repeated ownership updates. "+(run.startsWith("dualframeidle")?"72 samples per workload. Each p99 is the maximum.":"Six passes per tree. The reverse campaign flips the order within each pair.");
 }else if(run.startsWith("dualgate")){
  el("notes").textContent="Both modes use cached file positions, read signals and private copies. Wake only adds one archive metadata query when a parked listener receives an eligible file signal. Negative deltas mean the selected mode took less time.";
 }else if(run.startsWith("dualrank")){
  el("notes").textContent="Both services use read signals. Only the new host caches the live and archived positions of recent files. "+(run.startsWith("dualrankidle")?"This short trial has 72 samples per workload. Its p99 is the maximum.":"Six alternating passes per tree.");
 }else if(run.startsWith("dualstamp")){
  el("notes").textContent="Research build with read signals and no position cache. The experimental arm also queries the saved archive’s metadata while the editor writes. The same client and host run both arms.";
 }else el("notes").textContent=arm==="signal"?"Independent service with retained readers, optional early signals and a movable private copy. The host reads the saved file after receiving the request.":arm==="window"?"Independent service with a fresh contiguous client copy. The start of the private answer can shift to preserve more pages. The same 600 µs polling budget applies.":(arm==="shared"||arm==="adaptive"||arm==="overlap"||arm==="strict")?"Independent host with a shared mailbox. Includes delivery of changes and a fresh full client copy. Overlap and adaptive wait can poll for 600 µs before parking.":arm==="pipe"?"Persistent independent process with retained handles and three registered patterns. Includes the request write and all pipe delivery.":arm==="direct"?"Embedded Rust. Fresh lookup for a precompiled pattern on every request.":"Embedded Rust. Three registered answers are incrementally updated. The caller receives a complete private copy.";
}
for(const id of ["run","pattern","metric","clock"])el(id).onchange=draw;
draw();
function row(table,values){
 const tr=el(table).insertRow();
 for(const v of values)tr.insertCell().textContent=v;
}
for(const t in trees){
 const start=arm=>data.restart.find(r=>r.tree===t&&r.arm===arm);
 const a=+start("rebuilt").total_ms,b=+start("mapped").total_ms;
 row("opens",[trees[t],a.toFixed(2),b.toFixed(2),(a/b).toFixed(2)+"×",(start("mapped").sidecar/1e6).toFixed(2)]);
 const r=data.mixed[t];
 if(r)row("mix",[trees[t],...r]);
}
</script></html>"""


def read(path):
    with path.open(newline="") as f:
        return list(csv.DictReader(f))


def render(root):
    mixed = {}
    with (root / "mapped/summary.csv").open(newline="") as f:
        rows = list(csv.reader(f))[1:]
    for t in ("cpython", "blood"):

        def group(kind, tree=t):
            return next(r for r in rows if r[:4] == [tree, kind, "postings", "lines"])

        mixed[t] = group("mixed")[7:10] + [group("pair")[9]]
    payload = {
        "clocks": [],
        "edits": read(root / "edits.csv"),
        "restart": read(root / "restart.csv"),
        "mixed": mixed,
    }
    dispatch = root / "dispatch/edits.csv"
    if dispatch.is_file():
        payload["edits"].extend(read(dispatch))
    lines = root / "lines/linewarm/edits.csv"
    if lines.is_file():
        for entry in read(lines):
            entry["trial"] = "lines" + entry["trial"]
            payload["edits"].append(entry)
    for family in ("regular", "parked"):
        path = root / "window" / family / "edits.csv"
        if path.is_file():
            for entry in read(path):
                entry["trial"] = "window" + entry["trial"]
                payload["edits"].append(entry)
    for folder, prefix in (
        ("warm", "notify"),
        ("idle", "notify"),
        ("earlier", "early"),
    ):
        path = root / "notify" / folder / "edits.csv"
        if path.is_file():
            for entry in read(path):
                entry["trial"] = prefix + entry["trial"]
                payload["edits"].append(entry)
    for folder in ("warm", "idle"):
        for prefix, base in (("verify", "frame"), ("verifyrecent", "recency")):
            path = root / base / "verify" / folder / "clocks.csv"
            if not path.is_file():
                continue
            for entry in read(path):
                assert entry["arm"] == "prime" and entry["trial"] == folder
                entry["trial"] = prefix + folder
                if base == "recency":
                    entry["arm"] = "recency"
                payload["clocks"].append(entry)
                if entry["clock"] == "full":
                    payload["edits"].append(entry)
        path = root / "clocks" / folder / "clocks.csv"
        if path.is_file():
            for entry in read(path):
                entry["trial"] = "dual" + entry["trial"]
                payload["clocks"].append(entry)
                if entry["clock"] == "full":
                    payload["edits"].append(entry)
        for family, base, policy in (
            ("recency", root / "recency/release", "prime"),
            ("stores", root / "stores/release", "prime"),
            ("wakeorder", root / "wakerev/release", "prime"),
            ("order", root / "buffers/release", "prime"),
            ("duplicate", root / "duplicate", "prime"),
            ("rank", root / "rank", "signal"),
            ("stamp", root / "reader/release", "signal"),
        ):
            path = base / folder / "clocks.csv"
            if not path.is_file():
                continue
            for entry in read(path):
                assert entry["arm"] == policy
                assert entry["trial"] in (folder + "before", folder + "after")
                control = {
                    "order": "forward",
                    "wakeorder": "forward",
                    "stores": "streamstore",
                    "recency": "streamstore",
                }.get(family, "baseline")
                entry["arm"] = family if entry["trial"].endswith("after") else control
                entry["trial"] = "dual" + family + folder
                payload["clocks"].append(entry)
                if entry["clock"] == "full":
                    payload["edits"].append(entry)
    for folder in ("warm", "idle", "reverse"):
        path = root / "frame" / folder / "clocks.csv"
        if path.is_file():
            prefix = "idle" if folder == "idle" else "warm"
            for entry in read(path):
                assert entry["arm"] == "prime"
                assert entry["trial"] in (prefix + "before", prefix + "after")
                entry["arm"] = (
                    "frame" if entry["trial"].endswith("after") else "baseline"
                )
                entry["trial"] = "dualframe" + folder
                payload["clocks"].append(entry)
                if entry["clock"] == "full":
                    payload["edits"].append(entry)
        path = root / "gate" / folder / "clocks.csv"
        if path.is_file():
            for entry in read(path):
                assert entry["arm"] in ("signal", "prime")
                entry["trial"] = "dualgate" + folder
                payload["clocks"].append(entry)
                if entry["clock"] == "full":
                    payload["edits"].append(entry)
    return PAGE.replace("PAYLOAD", json.dumps(payload).replace("<", r"\u003c"))


if __name__ == "__main__":
    Path(sys.argv[2]).write_text(render(Path(sys.argv[1])), encoding="utf-8")
