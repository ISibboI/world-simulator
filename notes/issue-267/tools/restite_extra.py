"""#267 restite round: restite and extracted melt of continental crust (fractions of its mass, mean
over seeds) at 0/500/1000 Myr from the dumps' layer_parts, and per seed the largest number of
continental cells > 50 km in any dump (plateau episodes). Run from agent-scratch/runs.
Usage: python3 restite_extra.py [RESTITE_RUN [PLATEAU_RUN...]] (default rs; rs pm2 k4d main)."""
import csv, glob, statistics as st, sys
RUN = sys.argv[1] if len(sys.argv) > 1 else "rs"
PLATEAU = sys.argv[1:] or ["rs", "pm2", "k4d", "main"]
for t in ("00000","00500","01000"):
    vals=[]
    for s in range(8):
        r,e,m=0,0,0
        for x in csv.DictReader(open(f"{RUN}/seed-{s}/cells_{t}.csv")):
            if x["cls"]!="0": continue
            mm=float(x["thick"])*float(x["dens"])
            m+=mm
            for p in x["layer_parts"].split(";"):
                sh,f,rr,ee=map(float,p.split(":"))
                r+=mm*sh*rr; e+=mm*sh*ee
        vals.append((r/m,e/m, r*1e-12))
    print(t, "restite frac %.4f extracted frac %.4f restite mass rel %.4g"%(st.mean(v[0] for v in vals),st.mean(v[1] for v in vals),st.mean(v[2] for v in vals)))
# plateau: max cells >50 km per seed
for run in PLATEAU:
    mx=[]
    for s in range(8):
        best=0
        for f in sorted(glob.glob(f"{run}/seed-{s}/cells_*.csv")):
            n=sum(1 for x in csv.DictReader(open(f)) if x["cls"]=="0" and float(x["thick"])>50e3)
            best=max(best,n)
        mx.append(best)
    print(run,"max cells >50km per seed",mx, "seeds with >500:",sum(1 for v in mx if v>500))
