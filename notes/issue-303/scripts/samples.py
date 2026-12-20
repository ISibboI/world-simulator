# Classifies the fastest sample of every plate whose deformation exceeds a threshold at a
# DIAG303 trigger (the plate's fastest active sample, shown or hidden).
# `python3 samples.py [threshold cm/yr, default 500] RUN_DIR...`
import re,sys
from pathlib import Path
from collections import Counter
ANSI=re.compile(r"\x1b\[[0-9;]*m")
def kv(l): return dict(re.findall(r"(\w+)=\"?([^ \[\]\"]+)",l))
args=sys.argv[1:]; thr=500.0
if args and re.fullmatch(r"[0-9.]+",args[0]): thr=float(args.pop(0))
for d in args:
    n=0; cls=Counter(); nb=Counter(); crust=Counter(); shown=Counter(); sizes=[]; fd=[]; us=[]; plate_cells=[]
    for s in sorted(Path(d).glob("seed-*")):
        swept=False; cur=None
        try: lines=open(s/"log.txt",errors="replace")
        except OSError: continue
        for l in lines:
            if "DIAG303" not in l: continue
            l=ANSI.sub("",l)
            if "DIAG303 begin" in l: swept=False
            elif "DIAG303 sweep" in l: swept=True
            elif "DIAG303 plate" in l and not swept: cur=kv(l)
            elif "DIAG303 sample" in l and not swept and cur is not None:
                c=kv(l)
                try: u=float(c["u"])
                except (KeyError,ValueError): continue
                if u<=thr: continue
                n+=1; us.append(u); plate_cells.append(int(cur["cells"]))
                weak=c.get("weak")=="true"; k=int(c.get("same_plate_neighbours","-1")); sl=c.get("slivers_only")=="true"
                kind="weak (3+ neighbours)" if weak else ("block of slivers only (size %s)"%("1" if c.get("block")=="1" else "2+") if sl else "rigid block with resolved samples")
                cls[kind]+=1; nb[min(k,3)]+=1
                crust["continental" if c.get("continental")=="true" else "oceanic"]+=1
                shown["hidden" if c.get("shown")=="0" else "shown"]+=1
                try: fd.append(float(c["force_over_drag"]))
                except (KeyError,ValueError): pass
    if not n: print(d,"no samples above",thr); continue
    med=lambda v: sorted(v)[len(v)//2]
    print("%s: %d plate-triggers with a sample faster than %.0f cm/yr"%(d,n,thr))
    print("   kind:",dict(cls)); print("   same-plate neighbours (3 = 3 or more):",dict(sorted(nb.items()))); print("   ",dict(shown),dict(crust))
    print("   speed median %.0f max %.0f cm/yr; force/drag median %.0f cm/yr; plate cells median %d, min %d, max %d; plates under 123 cells: %d"%(med(us),max(us),med(fd) if fd else float('nan'),med(plate_cells),min(plate_cells),max(plate_cells),sum(1 for x in plate_cells if x<123)))
