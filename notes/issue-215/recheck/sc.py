"""Supercontinent / largest plate metrics from cell dumps. usage: sc.py RUNDIR OUT.tsv"""
import sys, os, glob, csv, math
from collections import Counter
run, out = sys.argv[1], sys.argv[2]
def load_mesh(p):
    xyz, nb = [], []
    with open(p) as f:
        next(f)
        for line in f:
            c, x, y, z, n = line.rstrip().split(',')
            xyz.append((float(x), float(y), float(z))); nb.append([int(v) for v in n.split(';')])
    return xyz, nb
def components(mask, nb):
    seen = [False]*len(mask); comps = []
    for s in range(len(mask)):
        if mask[s] and not seen[s]:
            st=[s]; seen[s]=True; members=[]
            while st:
                c=st.pop(); members.append(c)
                for n in nb[c]:
                    if mask[n] and not seen[n]: seen[n]=True; st.append(n)
            comps.append(members)
    comps.sort(key=len, reverse=True); return comps
rows=[]
for sd in sorted(glob.glob(os.path.join(run,'seed-*'))):
    seed=int(sd.rsplit('-',1)[1]); xyz,nb=load_mesh(os.path.join(sd,'mesh.csv')); N=len(xyz)
    for cf in sorted(glob.glob(os.path.join(sd,'cells_*.csv'))):
        t=int(cf[-9:-4])
        plate=[0]*N; cls=[0]*N; thick=[0.0]*N; elev=[0.0]*N
        with open(cf) as f:
            r=csv.reader(f); h=next(r); ip,ic,it,ie=h.index('plate'),h.index('cls'),h.index('thick'),h.index('elev')
            for row in r:
                i=int(row[0]); plate[i]=int(row[ip]); cls[i]=int(row[ic]); thick[i]=float(row[it]); elev[i]=float(row[ie])
        pc=Counter(plate); (lp,ln),=pc.most_common(1)
        cont=[c==0 for c in cls]; nc=sum(cont)
        comps=components(cont,nb)
        # also land (elev>0) components
        core=[cont[i] and all(cont[n] for n in nb[i]) for i in range(N)]; ncore=sum(core); kc=components(core,nb)
        thk=[cont[i] and thick[i]>=30000 for i in range(N)]; nthk=sum(thk); tc=components(thk,nb)
        land=[e>0 for e in elev]; nl=sum(land); lcomps=components(land,nb)
        sx=sum(xyz[i][0] for i in range(N) if cont[i]); sy=sum(xyz[i][1] for i in range(N) if cont[i]); sz=sum(xyz[i][2] for i in range(N) if cont[i])
        R=math.sqrt(sx*sx+sy*sy+sz*sz)/max(nc,1)
        # continental share on largest plate, and largest share of continental crust on any one plate
        cp=Counter(plate[i] for i in range(N) if cont[i])
        rows.append(dict(seed=seed,t=t,nplates=len(pc),largest_plate=ln/N,
            plates_gt1=sum(1 for v in pc.values() if v>0.01*N),
            cont_frac=nc/N, largest_cont_share=len(comps[0])/nc if nc else 0,
            second_cont_share=len(comps[1])/nc if len(comps)>1 else 0,
            n_cont_gt1pct=sum(1 for c in comps if len(c)>0.01*nc),
            R=R, largest_plate_cont=cp.get(lp,0)/max(nc,1), max_cont_on_plate=cp.most_common(1)[0][1]/max(nc,1),
            core_frac=ncore/max(nc,1), largest_core_share=len(kc[0])/max(ncore,1) if kc else 0,
            thick_frac=nthk/max(nc,1), largest_thick_share=len(tc[0])/max(nthk,1) if tc else 0,
            land_frac=nl/N, largest_land_share=len(lcomps[0])/nl if nl else 0))
with open(out,'w') as f:
    k=list(rows[0].keys()); f.write('\t'.join(k)+'\n')
    for r in rows: f.write('\t'.join(f'{r[x]:.4f}' if isinstance(r[x],float) else str(r[x]) for x in k)+'\n')
