import csv,re,statistics as st
base='/home/agent/worktrees/issue-284/agent-scratch/runs/'
def dump(run,s,t):
    hf_o=[];hf_c=[];age=[];cont=0;n=0
    with open(f"{base}{run}/seed-{s}/cells_{t:05d}.csv") as f:
        for r in csv.DictReader(f):
            n+=1
            h=float(r['heat_flow'])
            if r['cls']=='0': cont+=1; hf_c.append(h)
            else:
                hf_o.append(h)
                try: age.append(float(r['floor_age']))
                except: pass
    return st.mean(hf_o)*1e3, st.mean(hf_c)*1e3, 100*cont/n, st.mean(age) if age else float('nan')
def logvals(run,s):
    out={}
    cur=None
    for line in open(f"{base}{run}/seed-{s}/log.txt"):
        m=re.search(r"t = +([\d.]+) Myr \| continental.*mean ocean age +([\d.]+) Myr",line)
        if m: cur=float(m.group(1)); out[cur]={'oage':float(m.group(2))}
    return out
res={}
for run in ['ref','ham']:
    for s in range(8):
        vals=[dump(run,s,t) for t in range(500,1001,100)]
        lv=logvals(run,s)
        oage=st.mean(lv[t]['oage'] for t in range(500,1001,100) if t in lv)
        res[(run,s)]=[st.mean(v[i] for v in vals) for i in range(4)]+[oage]
names=['HF other','HF cont','cont cells %','floor_age dump','mean ocean age log']
for i,nm in enumerate(names):
    r=[res[('ref',s)][i] for s in range(8)]; h=[res[('ham',s)][i] for s in range(8)]
    print(f"{nm:20s} ref {' '.join(f'{x:7.2f}' for x in r)}\n{'':20s} ham {' '.join(f'{x:7.2f}' for x in h)}\n{'':20s} d   {' '.join(f'{b-a:+7.2f}' for a,b in zip(r,h))}  mean {st.mean(h)-st.mean(r):+.2f}")
