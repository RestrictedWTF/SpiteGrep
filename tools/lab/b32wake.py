import json
import sys
from pathlib import Path

from b29 import read
from b32 import TREES
from b32trace import join

PAGE = """<!doctype html>
<html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>SpiteGrep · After 250 ms idle</title>
<style>
:root{color-scheme:dark;--fg:#eef3f5;--sub:#adbdca;--dark:#10151b;--rule:#303c49;--mint:#74e3bd}
*{box-sizing:border-box}body{background:var(--dark);color:var(--fg);font:15px/1.5 system-ui;margin:0}
main{max-width:1160px;padding:3vw 4vw 5rem;margin:auto}
p{color:var(--sub);max-width:92ch;margin:.45rem 0}h1{font-size:clamp(28px,4vw,48px);letter-spacing:-.04em;margin:.35rem 0}
h2{font-size:20px;margin:1.4rem 0 .3rem}small,label{color:var(--mint);font:600 12px/1.5 monospace;letter-spacing:.06em;text-transform:uppercase}
header{border-bottom:1px solid var(--rule);padding-bottom:1rem}
.filters,#legend{display:flex;flex-wrap:wrap;gap:.9rem;margin:1.2rem 0}
select{display:block;background:#192430;border:1px solid #435664;border-radius:4px;padding:7px;color:var(--fg);font:14px system-ui;margin-top:4px}
table{border-collapse:collapse;width:100%;white-space:nowrap;font-variant-numeric:tabular-nums}
td,th{border-bottom:1px solid var(--rule);padding:7px 10px;text-align:right}
td:first-child,th:first-child{text-align:left;padding-left:5px}
th{color:var(--sub);font-size:13px;font-weight:500}
.active{background:#1b3035}button{color:var(--fg);font:inherit;border:none;background:transparent;cursor:pointer;text-decoration:underline;text-underline-offset:4px}
#legend span{display:flex;align-items:center;gap:5px}i{height:11px;width:11px;border-radius:2px}
canvas{width:100%;height:265px;display:block;cursor:crosshair}
#detail{min-height:95px;font-variant-numeric:tabular-nums;border-top:1px solid var(--rule);padding-top:10px}
</style>
<main>
<header><small>SpiteGrep / B32 / i7-14650HX</small><h1>After 250 ms idle</h1>
<p>Independent service · automatic file changes · three registered queries · retained readers · full private result copy. All times in µs. Each row is a separate instrumented experiment.</p></header>
<div class="filters">
<label>Tree<select id="tree"><option value="">All trees</option><option value="python">CPython 725</option><option value="cpython">CPython 3,196</option><option value="blood">Blood 6,228</option></select></label>
<label>Save<select id="kind"><option value="">All saves</option><option>hot</option><option>mixed</option><option>resize</option></select></label>
<label>CPU at entry<select id="cpu"><option value="">All cores</option><option value="P">Performance</option><option value="E">Efficiency</option></select></label>
<label>Collection<select id="when"><option value="">All timings</option><option value="1">During save</option><option value="0">Other</option></select></label>
<label>Query<select id="query"><option value="">All queries</option><option>0</option><option>1</option><option>2</option></select></label></div>
<div style="overflow:auto"><table><thead><tr><th>Inspect trial</th><th>Saves</th><th>Median</th><th>p95</th><th>p99</th><th>≥100</th><th>Save included p99</th></tr></thead><tbody id="rows"></tbody></table></div>
<h2 id="title"></h2><p id="scale"></p>
<div id="legend"></div>
<canvas tabindex="0" aria-label="Latency by request, sorted fastest to slowest. Arrow keys select a request."></canvas>
<div id="detail" aria-live="polite"></div>
<p>Click a trial name to inspect its samples. Point at a bar or use the arrow keys to examine a request. The dashed line marks 100 µs. Phase boundaries use the Windows performance counter and may differ slightly from the independent full timer.</p>
<p>Each tree and edit combination contains 72 measured saves per trial. At that size p99 is the maximum. The CPU samples are endpoints. Filtering by processor or collection timing does not establish causation. The first three columns of time exclude the save itself.</p>
</main>
<script>
const data=__DATA__, ids=Object.keys(data), names={idlefixedtrace:'Fixed start',idlewindowtrace:'Movable start',idlecontroltrace:'Direct poll',idleownertrace:'Two waiters',idledualtrace:'Two queues',idlelatetrace:'Deferred refill',idlelinetrace:'Line spans',idlesignaltrace:'Read signal',idlecombinedtrace:'Signal + line spans',idleplaintrace:'Prefetch only',idletouchtrace:'Buffer writes',idleprimetrace:'Metadata query',idleprimetouchtrace:'Metadata + writes'};
const get=id=>document.getElementById(id), plot=document.querySelector('canvas');
const labels=['Dispatch','Drain','File load','Other refresh','Update & emit','Delivery'],colors=['#b6a0ff','#ffbf78','#68c8ff','#74e3bd','#ef8fa4','#b6c3d4'];
get('legend').innerHTML=labels.map((s,i)=>'<span><i style="background:'+colors[i]+'"></i>'+s+'</span>').join('');
let active=ids[0], list=[], at=0;
const us=n=>(n/1000).toFixed(1);
function select(){
 get('rows').replaceChildren();
 for(const key of ids){
 const rows=data[key].filter(r=>['tree','kind','cpu','when','query'].every((id,i)=>!get(id).value||get(id).value===String(r[i]))).sort((a,b)=>a[5]-b[5]);
 const n=rows.length, tr=get('rows').insertRow(), link=document.createElement('button');
 link.textContent=names[key]||key;link.onclick=()=>{active=key;select()};tr.insertCell().append(link);
 const tx=rows.map(r=>r[6]).sort((a,b)=>a-b);
 const fields=n?[n,((rows[(n-1)>>1][5]+rows[n>>1][5])/2000).toFixed(2),us(rows[Math.ceil(.95*n)-1][5]),us(rows[Math.ceil(.99*n)-1][5]),rows.filter(r=>r[5]>=100000).length,us(tx[Math.ceil(.99*n)-1])]:[0,'—','—','—','—','—'];
 for(const v of fields)tr.insertCell().textContent=v;
 if(active===key){tr.className='active';list=rows;at=Math.max(0,Math.ceil(n*.99)-1)}
 }
 draw()
}
function draw(){
 const w=plot.clientWidth,h=plot.clientHeight,d=window.devicePixelRatio||1;
 plot.width=Math.round(w*d);plot.height=Math.round(h*d);
 const ctx=plot.getContext('2d');ctx.scale(d,d);
 get('title').textContent=names[active]+' · fastest to slowest';
 get('detail').textContent='';get('scale').textContent='No observations match this filter.';
 const n=list.length;if(!n)return;
 const dx=(w-42)/n,s=(h-28)/250000;
 get('scale').textContent='Chart capped at 250 µs. '+list.filter(r=>r[5]>250000).length+' higher values retain exact timings in the table and details.';
 for(let j=0;j<n;j++){
 let top=h-14;
 for(let i=0;i<6;i++){
 let height=list[j][11+i]*s;top-=height;ctx.fillStyle=colors[i];ctx.fillRect(40+j*dx,top,dx+.2,height+.1)
 }}
 ctx.font='12px monospace';
 for(const tick of [0,50,100,150,200,250]){
 const y=h-14-s*tick*1000;ctx.fillStyle='#ccd9e0';ctx.fillText(tick,2,y+4);
 ctx.setLineDash(tick===100?[6,4]:[]);ctx.strokeStyle=tick===100?'#fff':'#53616e66';ctx.beginPath();ctx.moveTo(40,y);ctx.lineTo(w,y);ctx.stroke()
 }
 ctx.fillStyle='#fff';ctx.fillRect(40+dx*(at+.5),0,1,h-9);
 const r=list[at],tree={python:'CPython 725',cpython:'CPython 3,196',blood:'Blood 6,228'}[r[0]];
 get('detail').innerHTML='<strong>'+us(r[5])+' µs</strong> · '+tree+' · '+r[1]+' · query '+r[4]+' · seed '+r[7]+' · round '+r[8]+' · CPU '+r[9]+' → '+r[10]+' · '+(r[3]?'collected during save':'other collection timing')+'<p>'+labels.map((l,i)=>l+' '+us(r[11+i])).join(' &nbsp; / &nbsp; ')+'</p>';
 if (r.length>17) get('detail').innerHTML+='<p>Preparation '+us(r[17])+' µs · after close '+us(r[18])+' µs · transfer '+us(r[19])+' µs · other file work '+us(r[13]-r[19])+' µs</p>';
}
plot.onpointermove=e=>{if(list.length){at=Math.max(0,Math.min(list.length-1,Math.floor((e.offsetX-40)*list.length/(plot.clientWidth-42))));draw()}};
plot.onkeydown=e=>{if(list.length&&['ArrowLeft','ArrowRight'].includes(e.key)){e.preventDefault();at=Math.max(0,Math.min(list.length-1,at+(e.key==='ArrowLeft'?-1:1)));draw()}};
document.querySelectorAll('select').forEach(x=>x.onchange=select);window.onresize=draw;select();
</script></html>"""


def build(root):
    topology = read(root / "cpus.csv")
    classes = {int(r["cpu"]): int(r["efficiency"]) for r in topology}
    fast = max(classes.values())
    data = {}
    folders = {
        name: root / name
        for name in (
            "idlecontroltrace",
            "idleownertrace",
            "idledualtrace",
            "idlelatetrace",
        )
    }
    if (root / "idlesignaltrace").exists():
        previous = root.parent / "wake"
        assert read(previous / "cpus.csv") == topology
        folders = {
            "idlecontroltrace": previous / "idlecontroltrace",
            **{
                name: root / name
                for name in ("idlelinetrace", "idlesignaltrace", "idlecombinedtrace")
            },
        }
    preparing = (root / "idleprimetouchtrace").exists()
    if preparing:
        from b32prepare import TRIALS

        folders = {f"idle{x}trace": root / f"idle{x}trace" for x in TRIALS}
    windows = (root / "idlewindowtrace").exists()
    if windows:
        folders = {key: root / key for key in ("idlefixedtrace", "idlewindowtrace")}
    for key, folder in folders.items():
        records = []
        for tree in TREES:
            for case, r in join(folder, tree):
                assert case in ("hot", "mixed", "resize")
                records.append(
                    [
                        tree,
                        case,
                        "P" if classes[r["host_start"]] == fast else "E",
                        r["early"],
                        r["query"],
                        r["full"],
                        r["transaction"],
                        r["seed"],
                        r["round"],
                        r["host_start"],
                        r["host_end"],
                        r["dispatch"],
                        r["drain"],
                        r["read"],
                        r["compare"],
                        r["update"] + r["publish"],
                        r["finished"] - r["published"],
                    ]
                )
                if preparing:
                    records[-1].extend(
                        [
                            r["prepared"] - r["collected"],
                            max(0, r["prepared"] - max(r["collected"], r["closed"])),
                            r["transfer"],
                        ]
                    )
        assert len(records) == 648
        data[key] = records
    page = PAGE
    if preparing:
        page = page.replace(
            "Each row is a separate instrumented experiment.",
            "All four trials use the experimental read signal and check the complete saved file after close. Preparation can overlap the save and dispatch.",
        )
    if windows:
        page = page.replace(
            "Each row is a separate instrumented experiment.",
            "Both settings use the experimental read signal with ordinary prefetching. The movable start permits a complete private answer to begin at a different offset.",
        )
    return page.replace("__DATA__", json.dumps(data, separators=(",", ":")))


if __name__ == "__main__":
    Path(sys.argv[2]).write_text(build(Path(sys.argv[1])), encoding="utf-8")
