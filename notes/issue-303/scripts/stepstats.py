# Statistics of the per-step debug line: rotation and deformation maxima.
import re,sys
ANSI=re.compile(r"\x1b\[[0-9;]*m")
def q(v,p): return sorted(v)[int(p*(len(v)-1))]
for f in sys.argv[1:]:
    rot=[];de=[];sub=[];cyc=[];it=[];sl=[]
    indiag=False
    for l in open(f,errors="replace"):
        if "DIAG303 begin" in l: indiag=True
        if "DIAG303 end" in l: indiag=False
        if indiag or "Tectonic step" not in l: continue
        k=dict(re.findall(r"(\w+)=([^ ]+)",ANSI.sub("",l)))
        if float(k["time"])<5: continue
        rot.append(float(k["rotation"])); de.append(float(k["deformation"])); sub.append(int(k["substeps"])); cyc.append(int(k["last_transport_cycles"])); it.append(int(k["iterations"]))
        if "slivers" in k: sl.append(int(k["slivers"]))
    if not rot: print(f,"no steps"); continue
    slv = (" slivers/step %.1f"%((sl[-1]-sl[0])/max(1,len(sl)-1))) if sl else ""
    print("%-50s n=%4d rot med %5.1f p99 %6.1f max %7.1f >100:%2d | def med %6.1f p90 %6.1f p99 %7.1f max %7.1f | substeps mean %.1f max %d | cycles max %d | cg mean %.0f%s"%(f[-50:],len(rot),q(rot,.5),q(rot,.99),max(rot),sum(r>100 for r in rot),q(de,.5),q(de,.9),q(de,.99),max(de),sum(sub)/len(sub),max(sub),max(cyc),sum(it)/len(it),slv))
