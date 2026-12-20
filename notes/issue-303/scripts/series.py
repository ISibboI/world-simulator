# Per rotation trigger (a plate faster than the threshold): how the in-step iteration of torque
# balance and sheet develops from the same state, per series of sweeps (base: as the step
# solves; tight: sheet solved to a tight tolerance; attach: sliver samples attached).
# Columns: fastest rotation / fastest deformation over all plates at sweeps 0, 1, 2, 5, 10, 20,
# and the CG iterations of the last sweep. `python3 series.py RUN_DIR...`
import re,sys
from pathlib import Path
ANSI=re.compile(r"\x1b\[[0-9;]*m")
def kv(l): return dict(re.findall(r"(\w+)=\"?([^ \[\]\"]+)",l))
for d in sys.argv[1:]:
    for s in sorted(Path(d).glob("seed-*"),key=lambda p:int(p.name.split("-")[1])):
        seed=s.name.split("-")[1]; t=None; data={}; plates=None
        try: lines=open(s/"log.txt",errors="replace")
        except OSError: continue
        for l in lines:
            if "DIAG303" not in l: continue
            l=ANSI.sub("",l)
            if "DIAG303 begin" in l: t=float(kv(l)["time"]); data={}; plates=re.search(r"plates=\[([^\]]*)\]",l).group(1)
            elif "DIAG303 sweep" in l:
                k=kv(l); m=re.search(r'plates=\["(\d+):rot([0-9.]+)/def([0-9.]+)/mat([0-9.]+)/fit([0-9.]+)',l)
                data.setdefault(k.get("series","base"),{})[int(k["sweep"])]=(float(k["rotation"]),float(k["deformation"]),int(k["cg"]),float(m.group(2)) if m else float("nan"),float(m.group(5)) if m else float("nan"))
            elif "DIAG303 end" in l and data:
                print("seed %s t=%.0f plates [%s]"%(seed,t,plates))
                for name,sw in data.items():
                    last=max(sw)
                    print("   %-7s all plates rot/def: "%name+"  ".join("%d: %.0f/%.0f"%(i,sw[i][0],sw[i][1]) for i in (0,1,2,5,10,20) if i in sw)+"   | first plate rot (material fit): "+"  ".join("%d: %.0f (%.0f)"%(i,sw[i][3],sw[i][4]) for i in (0,1,5,last) if i in sw)+"   | cg last %d"%sw[last][2])
