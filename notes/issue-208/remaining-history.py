import math
ISO=[(0.3860,0.155125e-3),(0.0168,0.98485e-3),(0.4231,0.049475e-3),(0.1741,0.5543e-3)]
CR=[(0.3746,0.155125e-3),(0.0163,0.98485e-3),(0.4509,0.049475e-3),(0.1581,0.5543e-3)]
def f(t,iso=ISO): a=4000-t; return sum(s*math.exp(l*a) for s,l in iso)
def enrich(t):
    a=4000-t
    if a>=2800: return 0.465
    if a<=2000: return 1.0
    return 1-(1-0.465)*(a-2000)/800
C=5e27; SPM=3.15576e13
def run(law,T0=1573.6,t0=1000,t1=5000,Q0=45.6):
    T=T0; out={}
    # withheld at 1000 Myr = 7.03 TW = (1-e)*crust_f*K  -> K
    K=7.03/((1-enrich(1000))*f(1000,CR))
    for t in range(t0,t1):
        ex=(T-1350)/(1573.6-1350)
        mafic=4.9*f(t)/f(1000)*(7+16.75*max(ex,-0.3))/23.75   # mafic crust heat ~ thickness
        H=13*f(t)+(1-enrich(t))*f(t,CR)*K-mafic
        if law=='flat': Q=Q0
        elif law=='linear': Q=Q0*(T-10)/(T0-10)
        elif law=='korenaga': Q=Q0*((T-10)/(T0-10))**0.5   # weak
        elif law=='classical': Q=Q0*((T-10)/(T0-10))*math.exp(-(300e3/8.314)*(1/(T+273)-1/(T0+273))/3)
        if t%500==0: out[t]=(round(T),round(H,1),round(Q,1))
        T+=(H+10-Q)*1e12*SPM/C
    out[t1]=(round(T),)
    return out
for law in ['flat','korenaga','linear','classical']:
    print(law, run(law))
