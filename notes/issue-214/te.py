import math
k=2.5; Ta=1330.0
def T(z,L,A0,D):
    qm=(k*Ta - A0*D*D*(1-math.exp(-L/D)))/L
    return qm*z/k + A0*D*D/k*(1-math.exp(-z/D))
def iso(Tt,L,A0,D):
    lo,hi=0.0,L
    for _ in range(60):
        m=(lo+hi)/2
        if T(m,L,A0,D)<Tt: lo=m
        else: hi=m
    return lo
def te(L,h,A0=1e-6,D=10e3,Tc=400,Tm=700):
    hc=min(iso(Tc,L,A0,D),h)
    hm=max(iso(Tm,L,A0,D)-h,0)
    return (hc**3+hm**3)**(1/3)
for A0 in (0.0,1e-6,2e-6):
  for (Tc,Tm) in ((400,700),(350,650)):
    ref=te(250e3,35e3,A0,10e3,Tc,Tm)
    print(f"A0={A0} Tc={Tc} Tm={Tm} Te_ref={ref/1e3:.0f}km qs_craton={(k*Ta-A0*1e8*(1))/250e3*1e3+A0*1e4*1e3:.0f}mW")
    row=[]
    for L in (60,80,100,125,150,175,200,225,250):
        row.append(f"{L}:{te(L*1e3,35e3,A0,10e3,Tc,Tm)/ref:.2f}")
    print("  h35 ", " ".join(row))
    row=[]
    for L in (60,100,150,250):
        row.append(f"{L}: h22 {te(L*1e3,22e3,A0,10e3,Tc,Tm)/ref:.2f} h50 {te(L*1e3,50e3,A0,10e3,Tc,Tm)/ref:.2f} h70 {te(L*1e3,70e3,A0,10e3,Tc,Tm)/ref:.2f}")
    print("  ", " | ".join(row))
    # ocean: L plate 100-125 km, crust 7 km basalt (strong like mantle)
    for L in (60,95,125):
        print(f"   ocean L{L}: z{Tm}={iso(Tm,L*1e3,0,1e4)/1e3:.0f} km -> {iso(Tm,L*1e3,0,1e4)/ref:.2f}")

# --- The model as implemented (linear geotherm, one scale with the ocean) ---
# Reference: oceanic lithosphere of the plate-model thickness (100 Myr, full thermal term):
# no crust to speak of, so its elastic thickness is the depth of the 700 °C isotherm.
PLATE=110e3; L0=60e3; LC=250e3
def te_lin(L,h,Tc=400,Tm=700):
    hc=min(L*Tc/Ta,h); hm=max(L*Tm/Ta-h,0)
    return (hc**3+hm**3)**(1/3)
ref=PLATE*700/Ta
print(f"\nimplemented: Te_ref (100 Myr ocean) = {ref/1e3:.1f} km")
for keel in (0.0,0.5,1.0):
    Lss=PLATE+keel*(LC-PLATE)
    row=[]
    for d in (1.0,0.75,0.5,0.25,0.1,0.0):
        L=Lss-(Lss-L0)*d
        row.append(f"d{d}:{min(1,te_lin(L,35e3)/ref):.2f}")
    print(f"  keel {keel}: "+" ".join(row))
for age in (2,5,11,25,50,100):
    print(f"  ocean {age} Myr: {min(1,(age/100)**0.5):.2f}")
