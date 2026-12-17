import math, sys
R=8.314; K=273.15; kappa=1e-6; rho=3300; g=9.81; Myr=3.15576e13
def erf(x): return math.erf(x)
def c(Tp, age, E=300e3, V=5e-6, W=100, r=1.0, gamma=0.4e-3, zmax=410e3, dry_on=True, wet_off=50e3, water=1.0, Tref=1350):
    zdry=62e3*max(Tp-1120,0)/(1350-1120)
    zwd=zdry+wet_off
    n=2000; dz=zmax/n; fl=0
    for i in range(n):
        z=(i+0.5)*dz
        Tad=Tp+gamma*z
        T=10+(Tad-10)*erf(z/(2*math.sqrt(kappa*max(age,1e-3)*Myr)))
        P=rho*g*z
        # dry-law fluidity relative (arbitrary units)
        f=math.exp(-(E+P*V)/(R*(T+K)))
        if dry_on:
            C = 0.0 if z<zdry else (min(1,(z-zdry)/wet_off) if z<zwd else 1.0)
        else: C=1.0
        C*=water
        f*= 1+(W-1)*C**r
        fl+=f*dz
    return 1/fl
def mean_c(Tp, **kw):
    # area-weighted mean coefficient over the triangular age distribution (area ∝ 1 − t/180 Myr),
    # 18 bins, as the code (`column_drag`)
    ages=[(b+0.5)*10 for b in range(18)]; w=[1-a/180 for a in ages]
    return sum(wi*c(Tp,a,**kw) for a,wi in zip(ages,w))/sum(w)
for kw in [dict(), dict(W=10), dict(W=500), dict(E=140e3), dict(E=480e3), dict(V=2e-6), dict(V=11e-6), dict(dry_on=False), dict(r=1.2), dict(gamma=0.3e-3)]:
    ref=mean_c(1350,**kw)
    out=[f"{mean_c(T,**kw)/ref:.3f}" for T in (1250,1450,1550,1650)]
    ages=[f"{c(1350,a,**kw)/ref:.2f}" for a in (5,25,60,100)]
    print(kw, "T 1250/1450/1550/1650:", out, " age 5/25/60/100 @1350:", ages)
print("--- keel ratio c(keel)/c(ocean mean) at 1350, steady cold column of thickness L")
def c_keel(Tp, L, V=5e-6, E=300e3, zmax=410e3, gamma=0.4e-3):
    n=2000; dz=zmax/n; fl=0
    for i in range(n):
        z=(i+0.5)*dz; Tad=Tp+gamma*z
        T = 10+(Tad-10)*z/L if z<L else Tad
        f=math.exp(-(E+rho*g*z*V)/(R*(T+K)))*100
        fl+=f*dz
    return 1/fl
for V in (2e-6,5e-6,11e-6):
    ref=mean_c(1350,V=V)
    print(V, [f"{L/1e3:.0f}km {c_keel(1350,L,V=V)/ref:.2f}" for L in (150e3,200e3,250e3)], "keel T-factor 1550:", f"{c_keel(1550,200e3,V=V)/c_keel(1350,200e3,V=V):.3f}")
print("--- water fraction (rel. today) at 1550:", [f"{w}: {mean_c(1550,water=w)/mean_c(1350):.3f}" for w in (1,0.5,0.2,0.1)])
print("--- Tp table", [f"{T}: {mean_c(T)/mean_c(1350):.3f}" for T in (1300,1400,1450,1500,1550,1600,1650,1700)])
import math as m
print("drag-on (Arrhenius 300) ", [f"{T}: {m.exp(300e3/R*(1/(T+K)-1/(1350+K))):.3f}" for T in (1450,1550,1650)])
