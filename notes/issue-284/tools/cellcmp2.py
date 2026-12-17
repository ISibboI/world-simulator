import csv,sys,statistics as st
base='/home/agent/worktrees/issue-284/agent-scratch/runs/'
def load(p):
    with open(p) as f: return {r['cell']:r for r in csv.DictReader(f)}
def fl(x):
    try: return float(x)
    except: return float('nan')
for t in sys.argv[1:]:
    tt=f"{int(t):05d}"; allm=[]
    for s in range(8):
        a=load(f"{base}ref-early/seed-{s}/cells_{tt}.csv"); b=load(f"{base}ham-early/seed-{s}/cells_{tt}.csv")
        dm=[];dl=[];du=[];db=[]
        for c in a:
            ra,rb=a[c],b[c]
            if ra['cls']=='0' and rb['cls']=='0' and abs(fl(ra['thick'])-fl(rb['thick']))<1 and abs(fl(ra['felsic'])-fl(rb['felsic']))<1e-3 and ra['layer_parts']!=rb['layer_parts']:
                dm.append(fl(rb['moho_t'])-fl(ra['moho_t'])); dl.append(fl(rb['layers'])-fl(ra['layers']))
                du.append(fl(rb['upper_share'])-fl(ra['upper_share'])); db.append(fl(rb['bottom_share'])-fl(ra['bottom_share']))
        if dm:
            allm+= [st.mean(dm)]
            print(f"t{t} s{s}: same-column-different-layering cells {len(dm)}: dMoho mean {st.mean(dm):+.2f} K (sd {st.pstdev(dm):.2f}, up {sum(x>0 for x in dm)}/{len(dm)}) dlayers {st.mean(dl):+.3f} d upper_share {st.mean(du):+.4f} d bottom_share {st.mean(db):+.4f}")
    print(" mean over seeds", st.mean(allm))
