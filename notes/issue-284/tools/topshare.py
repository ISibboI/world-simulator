import csv,statistics as st,sys
base='/home/agent/worktrees/issue-284/agent-scratch/runs/'
def m(run,s,t):
    top=all_=tb=bb=0;tt=bt=0
    with open(f"{base}{run}/seed-{s}/cells_{t:05d}.csv") as f:
        for x in csv.DictReader(f):
            if x['cls']!='0' or not x['layer_heat']: continue
            h=float(x['thick']); sh=[float(p.split(':')[0]) for p in x['layer_parts'].split(';')]
            pr=[float(v) for v in x['layer_heat'].split(';')]
            heat=[p*s_*h for p,s_ in zip(pr,sh)]
            top+=heat[0]; all_+=sum(heat)
            if len(heat)>1: tb+=heat[0]; tt+=sh[0]*h; bb+=heat[-1]; bt+=sh[-1]*h
    return top/all_, (tb/tt)/(bb/bt)
for t in map(int,sys.argv[1:]):
    d1=[];d2=[]
    for s in range(8):
        a=m('ref-early',s,t);b=m('ham-early',s,t); d1.append(b[0]-a[0]); d2.append(b[1]-a[1])
    print(f"t{t}: d top share {' '.join(f'{x:+.4f}' for x in d1)} mean {st.mean(d1):+.4f}; d top/bottom {' '.join(f'{x:+.3f}' for x in d2)} mean {st.mean(d2):+.3f}")
