import csv,statistics as st,sys
def q(v,p): v=sorted(v); return v[min(len(v)-1,int(p*(len(v)-1)+0.5))]
for fn in sys.argv[1:]:
    rows=list(csv.DictReader(open(fn),delimiter='\t'))
    print('==',fn)
    lp=[float(r['largest_plate']) for r in rows if int(r['t'])>=100]
    print(f"largest plate t>=100: median {st.median(lp):.3f} p10 {q(lp,.1):.3f} p90 {q(lp,.9):.3f} max {max(lp):.3f} mean {st.mean(lp):.3f}; share of samples >0.30: {sum(x>0.3 for x in lp)/len(lp):.2f}")
    mc=[float(r['max_cont_on_plate']) for r in rows if int(r['t'])>=100]
    print(f"max continental share on one plate: median {st.median(mc):.2f} p90 {q(mc,.9):.2f} max {max(mc):.2f}")
    for key in ['largest_core_share','largest_cont_share','largest_thick_share']:
        v=[float(r[key]) for r in rows if int(r['t'])>=100]
        print(f"{key}: median {st.median(v):.2f}; samples >=0.9: {sum(x>=0.9 for x in v)/len(v):.2f}; <0.7: {sum(x<0.7 for x in v)/len(v):.2f}")
    seeds=sorted(set(int(r['seed']) for r in rows))
    allep=[];periods=[];disp=[]
    for s in seeds:
        d=sorted((int(r['t']),float(r['largest_core_share']),float(r['R'])) for r in rows if int(r['seed'])==s)
        # episodes assembled: core share >=0.9 ; ends when <0.75
        eps=[];state=False
        for t,c,R in d:
            if not state and c>=0.9: state=True; start=t
            elif state and c<0.75: state=False; eps.append((start,t))
        if state: eps.append((start,None))
        # R extrema with hysteresis 0.15
        ext=[];mode=None;cur=d[0]
        for t,c,R in d:
            if mode is None:
                if R-cur[2]>=0.15: mode='up'; cur=(t,c,R)
                elif cur[2]-R>=0.15: mode='down'; cur=(t,c,R)
                elif R<cur[2]: cur=(t,c,R)
            elif mode=='up':
                if R>=cur[2]: cur=(t,c,R)
                elif cur[2]-R>=0.15: ext.append(('max',cur[0],cur[2])); mode='down'; cur=(t,c,R)
            else:
                if R<=cur[2]: cur=(t,c,R)
                elif R-cur[2]>=0.15: ext.append(('min',cur[0],cur[2])); mode='up'; cur=(t,c,R)
        maxima=[e for e in ext if e[0]=='max']
        for a,b in zip(maxima,maxima[1:]): periods.append(b[1]-a[1])
        for i,e in enumerate(ext):
            if e[0]=='max' and i+1<len(ext): disp.append((ext[i+1][1]-e[1], e[2]-ext[i+1][2]))
        print(f" seed {s}: assembled episodes {eps}; R extrema {[(e[0],e[1],round(e[2],2)) for e in ext]}")
        allep+=eps
    print(" R max-to-max periods:",periods, " max->min (Myr, dR):",disp)
