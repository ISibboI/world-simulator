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
            age=float(row[ix['age']])
            if age<500: continue
            b=t-age; hy='hyb' if float(row[ix['felsic']])>0.2 else 'maf'
            bb='initial(<=0)' if b<=0 else ('0-200' if b<200 else '>200')
            if b < -180.5: bb='older than any ocean'
            c[(hy,row[ix['path']],bb)]+=1
for k,v in sorted(c.items(), key=lambda kv:-kv[1]): print(k,v)
