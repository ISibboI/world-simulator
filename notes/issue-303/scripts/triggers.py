# One line per plate of each DIAG303 trigger: what drives it, what its fastest sample is, and
# where the in-step iteration of torque balance and sheet ends (per series of sweeps).
# `python3 triggers.py [--rot] RUN_DIR...` (--rot: only plates rotating faster than 100 cm/yr)
import re,sys
from pathlib import Path
ANSI=re.compile(r"\x1b\[[0-9;]*m")
def kv(l): return dict(re.findall(r"(\w+)=\"?([^ \[\]\"]+)",l))
def f(d,k):
    try: return float(d.get(k,"nan"))
    except ValueError: return float("nan")
only_rot="--rot" in sys.argv
print("seed    t plate cells cont tr col rdg oth | tb_rot    rot    def    mat du_old | drive(ridge suct pull)->resp       lag->resp | sample: weak nb wnb blk sliv shown cont F/drag | last sweep per series: rot def mat (change)")
for d in [a for a in sys.argv[1:] if not a.startswith("--")]:
    for s in sorted(Path(d).glob("seed-*"),key=lambda p:int(p.name.split("-")[1])):
        seed=s.name.split("-")[1]
        cur=None; rows=[]; t=None
        try: lines=open(s/"log.txt",errors="replace")
        except OSError: continue
        for l in lines:
            if "DIAG303" not in l: continue
            l=ANSI.sub("",l)
            if "DIAG303 begin" in l:
                t=float(kv(l)["time"]); rows=[]; swept=False
            elif "DIAG303 plate" in l:
                # The reports during the sweeps (WS_DIAG303_DETAIL) are not triggers.
                cur={"p":kv(l),"sw":{}}
                if not swept: rows.append(cur)
            elif "DIAG303 torques" in l: cur["t"]=kv(l)
            elif "DIAG303 sheet" in l: cur["s"]=kv(l)
            elif "DIAG303 sample" in l: cur["c"]=kv(l)
            elif "DIAG303 sweep" in l:
                swept=True
                k=kv(l); sw=int(k["sweep"]); series=k.get("series","base")
                for m in re.finditer(r"(\d+):rot([0-9.]+)/def([0-9.]+)/mat([0-9.]+)/fit([0-9.]+)/median([0-9.]+)/change([0-9.]+)",l):
                    for r in rows:
                        if r["p"]["plate"]==m.group(1): r["sw"][series]=(sw,)+tuple(float(x) for x in m.groups()[1:])
            elif "DIAG303 end" in l:
                for r in rows:
                    p,tq,c=r["p"],r.get("t",{}),r.get("c",{})
                    if only_rot and f(p,"rotation")<=100: continue
                    sweeps="  ".join("%s %d: %.0f %.0f %.0f (%.0f)"%(name,v[0],v[1],v[2],v[3],v[6]) for name,v in r["sw"].items())
                    print("%4s %5.0f %4s %5s %4s %3s %3s %3s %3s | %6.0f %6.0f %6.0f %6.0f %6.0f | %6.0f (%5.0f %5.0f %5.0f)->%6.1f %9.0f->%6.1f | %5s %2s %2s %3s %5s %2s %5s %7.0f | %s"%(
                        seed,t,p["plate"],p["cells"],p["continental"],p["trenches"],p["collisions"],p["ridges"],p["others"],
                        f(p,"tb_rotation"),f(p,"rotation"),f(p,"deformation"),f(p,"material"),f(p,"max_du_old"),
                        f(tq,"drive_total"),f(tq,"ridge"),f(tq,"suction"),f(tq,"pull"),f(tq,"drive_response"),f(tq,"lag_total"),f(tq,"lag_response"),
                        c.get("weak","?"),c.get("same_plate_neighbours","?"),c.get("weak_neighbours","?"),c.get("block","?"),c.get("slivers_only","?"),c.get("shown","?"),c.get("continental","?"),f(c,"force_over_drag"),sweeps))
