import csv, sys, glob, os
from collections import Counter
run=sys.argv[1]; c=Counter()
for path in sorted(glob.glob(os.path.join(run,'seed-*','cells_*.csv'))):
    t=int(path[-9:-4])
    if t<500: continue
    with open(path) as f:
        r=csv.reader(f); h=next(r); ix={k:i for i,k in enumerate(h)}
        for row in r:
            if row[ix['cls']]!='2' or row[ix['ocean']]!='1': continue
            age=float(row[ix['age']]); fel=float(row[ix['felsic']])
            if age<500 or fel<=0.2: continue
            th=float(row[ix['thick']]); de=float(row[ix['dens']]); meta=float(row[ix['meta']])
            mass=th*de; mm=meta*2750
            bf=max(0,(fel*mass-mm))/max(mass-mm,1e-9)
            c[(row[ix['path']], 'basement felsic<=0.2' if bf<=0.2 else 'basement felsic>0.2')]+=1
            c['meta_km_sum']+=meta/1000; c['n']+=1
for k,v in sorted(c.items(), key=lambda kv:str(kv[0])): print(k,v)
