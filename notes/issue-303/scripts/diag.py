# Prints the DIAG303 blocks of a log compactly.
import re,sys
ANSI=re.compile(r"\x1b\[[0-9;]*m")
HEAD=re.compile(r"^\S+\s+DEBUG world_simulator::tectonics(::[a-z_0-9]+)?: ")
NUM=re.compile(r"(\d+\.\d{2})\d+")
t0=float(sys.argv[2]) if len(sys.argv)>2 else 0
t1=float(sys.argv[3]) if len(sys.argv)>3 else 1e9
sweeps=(sys.argv[4] if len(sys.argv)>4 else "some")
on=False
for l in open(sys.argv[1],errors="replace"):
    if "DIAG303" not in l: continue
    l=HEAD.sub("",ANSI.sub("",l)).rstrip()
    l=NUM.sub(r"\1",l)
    if "DIAG303 begin" in l:
        t=float(re.search(r"time=([0-9.]+)",l).group(1)); on=t0<=t<=t1
    if not on: continue
    if "DIAG303 sweep" in l and sweeps=="some":
        k=int(re.search(r"sweep=(\d+)",l).group(1))
        if k not in (0,1,2,3,5,10,20): continue
    l=l.replace("DIAG303 torques (cm/yr at the fastest cell against the drag alone; responses against drag and couplings)","DIAG303 torques")
    print(l[:1800])
