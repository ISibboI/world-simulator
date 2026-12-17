import csv,sys,statistics as st
base='/home/agent/worktrees/issue-284/agent-scratch/runs/'
def load(p):
    d={}
    with open(p) as f:
        r=csv.DictReader(f)
        for row in r: d[row['cell']]=row
    return d
def fl(x):
    try: return float(x)
    except: return float('nan')
for t in sys.argv[1:]:
    tt=f"{int(t):05d}"
    print("t",t)
    for s in range(8):
        a=load(f"{base}ref-early/seed-{s}/cells_{tt}.csv"); b=load(f"{base}ham-early/seed-{s}/cells_{tt}.csv")
        n=0;same=0;dm=[];dh=[];dthick=[];clsdiff=0;bot=[]
        for c in a:
            ra,rb=a[c],b[c]
            if ra['cls']!=rb['cls']: clsdiff+=1
            if ra['cls']=='0' and rb['cls']=='0':
                n+=1
                ma,mb=fl(ra['moho_t']),fl(rb['moho_t'])
                if ra['layer_parts']==rb['layer_parts'] and ra['thick']==rb['thick']: same+=1
                if ma==ma and mb==mb: dm.append(mb-ma)
                dh.append(fl(rb['heat_flow'])-fl(ra['heat_flow']))
                dthick.append(fl(rb['thick'])-fl(ra['thick']))
        nz=[x for x in dm if abs(x)>0.05]
        print(f" s{s}: cont {n}, identical columns {same/n:.3f}, cls differ {clsdiff}, dMoho mean {st.mean(dm):+.2f} median {st.median(dm):+.2f} | nonzero {len(nz)} mean {st.mean(nz) if nz else 0:+.2f} up {sum(x>0 for x in nz)}  | dthick mean {st.mean(dthick):+.4f} km | dHF {st.mean(dh):+.3f}")
