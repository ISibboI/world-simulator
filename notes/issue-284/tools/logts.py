import re,statistics as st,sys
base='/home/agent/worktrees/issue-284/agent-scratch/runs/'
P={'HFother':r"continental [\d.]+ mW/m², other ([\d.]+) mW/m²",'lossOce':r"loss oceanic ([\d.]+) TW",'lossCont':r"continental ([\d.]+) TW, Urey",'oage':r"mean ocean age +([\d.]+) Myr",'cont':r"\| continental +([\d.]+)%",'speed':r"mean speed +([\d.]+) cm/yr",'Tp':r"T_p ([\d.]+) °C"}
def ser(run,s):
    out={};cur=None
    for line in open(f"{base}{run}/seed-{s}/log.txt"):
        m=re.search(r"t = +([\d.]+) Myr \| continental",line)
        if m: cur=float(m.group(1)); out[cur]={}
        if cur is None: continue
        for k,p in P.items():
            if k not in out[cur]:
                mm=re.search(p,line)
                if mm: out[cur][k]=float(mm.group(1))
    return out
a,b=sys.argv[1],sys.argv[2]
A={s:ser(a,s) for s in range(8)};B={s:ser(b,s) for s in range(8)}
ts=sorted(A[0])
for k in P:
    print(k)
    for t in ts:
        d=[B[s][t].get(k,float('nan'))-A[s][t].get(k,float('nan')) for s in range(8) if t in B[s]]
        if len(d)<8 or any(x!=x for x in d): continue
        print(f"  t{t:g}: ref {st.mean(A[s][t][k] for s in range(8)):.3g} d mean {st.mean(d):+.3g} neg {sum(x<0 for x in d)}/8  per-seed {' '.join(f'{x:+.2g}' for x in d)}")
