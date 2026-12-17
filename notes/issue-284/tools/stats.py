import itertools,random,statistics as st
D={
'Moho cont (log)':[-43.3,-32.8,50.8,-34.8,63.5,76.8,-42.7,271],
'felsic melt':[-1.61,-1.19,0.545,-0.953,0.365,0.557,-3.96,4.19],
'HF cont (log)':[-1.83,-3.32,0.95,-0.683,3.15,3.48,-2.55,9.02],
'bottom HP':[-0.154,-0.0873,-0.0118,-0.0422,-0.022,0.13,-0.058,0.297],
'top/bottom':[1.09,0.223,0.342,0.76,0.122,-1,-0.195,-1.79],
'bottom felsic':[-0.14,-0.106,0.002,-0.0035,-0.004,0.123,-0.0618,0.314],
'HF other (dumps)':[-3.95,-7.41,-5.55,-6.62,-2.11,-1.70,-6.21,-5.96],
'cont cells %':[0.30,1.71,-2.20,-1.29,-6.13,-3.28,0.14,-9.34],
'Moho early 25-100':[7,-3.5,3.75,-5.75,-7.75,-1.25,-2.5,-1.5],
}
def wilcoxon_p(d):
    d=[x for x in d if x!=0]; n=len(d)
    ranks=sorted(range(n),key=lambda i:abs(d[i])); r=[0]*n
    for k,i in enumerate(ranks): r[i]=k+1
    W=sum(r[i] for i in range(n) if d[i]>0)
    tot=0;ext=0
    for signs in itertools.product([0,1],repeat=n):
        w=sum(r[i] for i in range(n) if signs[i]); tot+=1
        if abs(w-n*(n+1)/4)>=abs(W-n*(n+1)/4)-1e-9: ext+=1
    return ext/tot
def hl(d):
    w=[(d[i]+d[j])/2 for i in range(len(d)) for j in range(i,len(d))]; return st.median(w)
random.seed(1)
for k,d in D.items():
    bs=sorted(st.mean(random.choices(d,k=len(d))) for _ in range(20000))
    bm=sorted(st.median(random.choices(d,k=len(d))) for _ in range(20000))
    loo=[st.mean(d[:i]+d[i+1:]) for i in range(len(d))]
    print(f"{k:20s} mean {st.mean(d):+.3g} [boot95 {bs[500]:+.3g},{bs[19500]:+.3g}] median {st.median(d):+.3g} HL {hl(d):+.3g} sd {st.stdev(d):.3g} sign {sum(x>0 for x in d)}/8 up  Wilcoxon p {wilcoxon_p(d):.3f}  mean w/o s7 {st.mean(d[:7]):+.3g}  LOO range [{min(loo):+.3g},{max(loo):+.3g}]")
