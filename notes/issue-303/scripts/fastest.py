# Per step of the #297 debug logs: the fastest plate's size, rotation and material speed.
import re,sys,collections
from pathlib import Path
ANSI=re.compile(r"\x1b\[[0-9;]*m")
thr=float(sys.argv[1])
rows=[]
steps=0
for d in sys.argv[2:]:
    for s in sorted(Path(d).glob("seed-*")):
        for l in open(s/"log.txt",errors="replace"):
            if "Fastest plate" not in l: continue
            l=ANSI.sub("",l)
            k=dict(re.findall(r"(\w+)=([^ ]+)",l))
            steps+=1
            t=float(k["time"])
            if t<5: continue
            if float(k["total"])>thr:
                rows.append((str(s)[-28:],round(t),int(k["cells"]),float(k["total"]),float(k["torque_balance"]),float(k["frame"]),float(k["material"]),int(k["trenches"]),int(k["collisions"]),int(k["others"])))
print("steps",steps,"above",thr,":",len(rows))
for r in rows:
    print("%-28s t=%4d cells=%5d rot=%8.1f tb=%8.1f frame=%7.1f material=%8.1f tr=%d col=%d oth=%d"%r)
