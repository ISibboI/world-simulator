import re,sys
from pathlib import Path
ANSI=re.compile(r"\x1b\[[0-9;]*m")
tot=withev=0
for d in sys.argv[1:]:
  for s in sorted(Path(d).glob("seed-*")):
    ev=set(); rot={}
    for l in open(s/"log.txt",errors="replace"):
        l=ANSI.sub("",l)
        if "DEBUG" in l and "Tectonic step" not in l and "Fastest" not in l and "Collision and subduction" not in l:
            m=re.search(r"time=([0-9.]+)",l)
            if m: ev.add(round(float(m.group(1))))
        if "Tectonic step" in l:
            d2=dict(re.findall(r"(\w+)=([^ ]+)",l)); rot[round(float(d2["time"]))]=float(d2["rotation"])
    for t,r in sorted(rot.items()):
        if r>100 and t>5:
            tot+=1; e=(t in ev) or (t-1 in ev)
            withev+=e
            print(s, t, round(r), "event" if e else "-")
print("spikes", tot, "after events", withev)
