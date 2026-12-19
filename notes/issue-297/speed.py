import re,sys,statistics as st
from pathlib import Path
ANSI=re.compile(r"\x1b\[[0-9;]*m")
SNAP=re.compile(r"world_simulator: t = +([0-9.]+) Myr .*mean speed +([0-9.]+) cm/yr")
t0,t1=float(sys.argv[1]),float(sys.argv[2])
for d in sys.argv[3:]:
    vals=[]
    for s in sorted(Path(d).glob("seed-*")):
        v=[float(m.group(2)) for l in open(s/"log.txt",errors="replace") if (m:=SNAP.search(ANSI.sub("",l))) and t0<=float(m.group(1))<=t1]
        if v: vals.append(st.mean(v))
    print(f"{d:60} n={len(vals)} mean speed {st.mean(vals):.2f} sd {st.stdev(vals) if len(vals)>1 else 0:.2f}  per seed {' '.join(f'{x:.2f}' for x in vals)}")
