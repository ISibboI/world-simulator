"""Sea floor >= thresholds split by total felsic and by basement felsic (metasediment removed)."""
import csv, sys, glob, os
import numpy as np
run, col = sys.argv[1], sys.argv[2]
per = {}
for path in sorted(glob.glob(os.path.join(run,'seed-*','cells_*.csv'))):
    t=int(path[-9:-4]); seed=path.split('seed-')[1].split('/')[0]
    if t<500: continue
    c={'sf':0}
    with open(path) as f:
        r=csv.reader(f); h=next(r); ix={k:i for i,k in enumerate(h)}
        for row in r:
            if row[ix['cls']]!='2' or row[ix['ocean']]!='1' or row[ix[col]]=='': continue
            c['sf']+=1; age=float(row[ix[col]])
            fel=float(row[ix['felsic']]); th=float(row[ix['thick']]); de=float(row[ix['dens']]); mm=float(row[ix['meta']])*2750; m=th*de
            bf=max(0,fel*m-mm)/max(m-mm,1e-9)
            for thr in (200,300,500):
                if age>=thr:
                    for k in (f'ge{thr}', f'ge{thr}_bmaf' if bf<=0.2 else f'ge{thr}_bfel', f'ge{thr}_maf' if fel<=0.2 else f'ge{thr}_hyb'):
                        c[k]=c.get(k,0)+1
            if age > t+180.5: c['impossible']=c.get('impossible',0)+1
    per.setdefault(seed,[]).append(c)
keys=sorted({k for v in per.values() for c in v for k in c if k!='sf'})
for k in keys:
    vals=[np.mean([100*c.get(k,0)/c['sf'] for c in v]) for v in per.values()]
    print(f'{k:14s} {np.mean(vals):.4f}%')
