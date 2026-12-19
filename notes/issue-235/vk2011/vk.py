import sys, math
rows=[]
for line in open(sys.argv[1]):
    t=line.split()
    # find first numeric after name: lon
    if len(t)<20: continue
    i=len(t)-18
    nums=[float(x.replace('−','-')) for x in t[i:]]
    lon,lat,speed,age,length,sed=nums[:6]
    ws=nums[6:10]; ns=nums[10:14]; fs=nums[14:18]
    rows.append((t[0],' '.join(t[1:i]),speed,age,length,ws,ns,fs))
A=sum(r[4]*1e3*r[2]*1e-3 for r in rows)  # m * m/yr = m2/yr
inp=sum(r[4]*1e3*r[5][0] for r in rows)*1e9/1e6 # Tg/Myr/m * m -> Tg/Myr ; *1e9 kg/Tg /1e6 yr
out=sum(r[4]*1e3*r[5][3] for r in rows)*1e9/1e6
print("zones",len(rows),"area km2/yr %.3f"%(A/1e6),"input %.3e kg/yr"%inp,"230km %.3e"%out,"eff %.3f"%(out/inp))
print("mean bound water per m2 %.3e"%(inp/A))
# plan rule at Tp=1420 (vK own) and Tp mapping 1350 -> scale
def rule(phi,Tp,ref):
    f=(Tp-10)/(ref-10)
    T7=10+(1622-132.5*math.log(max(phi,1))-10)*f
    return T7<750
for Tp,ref,label in [(1420,1420,'plan, vK Tp'),(1350,1420,'plan at model 1350'),(1421.5,1421.5,'today-mapping')]:
    num=sum(r[4]*r[5][0]*0.59*(1 if rule(r[2]*r[3],Tp,ref) else 0) for r in rows)
    den=sum(r[4]*r[5][0] for r in rows)
    print(label,"retained share %.2f"%(num/den))
# fit retained fraction vs ln phi
xs=[math.log(r[2]*r[3]) for r in rows]; ys=[r[5][3]/r[5][0] for r in rows]; w=[r[4]*r[5][0] for r in rows]
W=sum(w); mx=sum(a*b for a,b in zip(w,xs))/W; my=sum(a*b for a,b in zip(w,ys))/W
b=sum(a*(x-mx)*(y-my) for a,x,y in zip(w,xs,ys))/sum(a*(x-mx)**2 for a,x in zip(w,xs))
print("weighted fit retained = %.3f + %.3f ln(phi)"%(my-b*mx,b))
for r,x,y in sorted(zip(rows,xs,ys),key=lambda z:z[1]):
    pass
bins=[(0,300),(300,1000),(1000,3000),(3000,1e9)]
for lo,hi in bins:
    sel=[(r,y) for r,x,y in zip(rows,xs,ys) if lo<=math.exp(x)<hi]
    if sel:
        ww=sum(r[4]*r[5][0] for r,y in sel)
        print("phi %g-%g: n=%d retained %.2f"%(lo,hi,len(sel),sum(r[4]*r[5][0]*y for r,y in sel)/ww))
print("--- per zone sorted by phi: phi, T7(125km, vK fit), retained, deep(no sed)/input")
for r,x,y in sorted(zip(rows,xs,ys),key=lambda z:z[1]):
    print("%6.0f %5.0f %.2f %s"%(math.exp(x),1622-132.5*x,y,r[1]))
# bins by T7
for lo,hi in [(700,900),(600,700),(500,600),(400,500),(0,400)]:
    sel=[(r,y) for r,x,y in zip(rows,xs,ys) if lo<=1622-132.5*x<hi]
    if sel:
        ww=sum(r[4]*r[5][0] for r,y in sel)
        print("T7 %d-%d: n=%d retained %.2f"%(lo,hi,len(sel),sum(r[4]*r[5][0]*y for r,y in sel)/ww))
