# Compares run arms (directories with seed-*/log.txt): per arm the steps, the runs stopped at
# the speed limit, the steps with a fast plate rotation, the fastest deformation of the sheet,
# substeps, and the planet's state at the end. `python3 arms.py [--per-seed] ARM...`
import re,sys
from pathlib import Path
ANSI=re.compile(r"\x1b\[[0-9;]*m")
def q(v,p): return sorted(v)[int(p*(len(v)-1))] if v else float("nan")
per_seed="--per-seed" in sys.argv
arms=[a for a in sys.argv[1:] if not a.startswith("--")]
print("%-22s %5s %6s %5s | rotation cm/yr: med   p99    max  >50 >100 >300 | deformation: med   p90    p99    max | substeps mean max | cg mean | speed cm/yr  plates  land%%"%("arm","seeds","steps","stops"))
for arm in arms:
    tot=dict(rot=[],de=[],sub=[],it=[],speed=[],plates=[],land=[]); stops=[]; seeds=0
    for s in sorted(Path(arm).glob("seed-*"),key=lambda p:int(p.name.split("-")[1])):
        try: lines=open(s/"log.txt",errors="replace")
        except OSError: continue
        seeds+=1
        rot=[];de=[];sub=[];it=[];speed=[];plates=[];land=[]
        indiag=False; stopped=None
        for l in lines:
            if "DIAG303 begin" in l: indiag=True
            elif "DIAG303 end" in l: indiag=False
            if indiag: continue
            if "Tectonic step (fastest" in l:
                k=dict(re.findall(r"(\w+)=([^ ]+)",ANSI.sub("",l)))
                if float(k["time"])<5: continue
                rot.append(float(k["rotation"])); de.append(float(k["deformation"])); sub.append(int(k["substeps"])); it.append(int(k["iterations"]))
            elif "plate motion ran away" in l:
                m=re.search(r"t = ([0-9.]+) Myr.*rotation\s+([0-9.]+) cm/yr",ANSI.sub("",l).replace("\n"," "))
                stopped=m.group(1) if m else "?"
            elif "| mean speed" in l:
                l=ANSI.sub("",l)
                m=re.search(r"t =\s+([0-9.]+) Myr.*land\s+([0-9.]+)%.*mean speed\s+([0-9.]+) cm/yr \| (\d+) plates",l)
                if m and float(m.group(1))>=50: land.append(float(m.group(2))); speed.append(float(m.group(3))); plates.append(int(m.group(4)))
        if stopped is None and (s/"exit").exists() and (s/"exit").read_text().strip() not in ("0",""):
            stopped="exit "+(s/"exit").read_text().strip()
        if stopped: stops.append("%s@%s"%(s.name.split("-")[1],stopped))
        if per_seed and rot:
            print("  %-20s %5s %6d %5s |                %5.1f %6.1f %7.1f %4d %4d %4d |             %6.1f %6.1f %7.1f %7.1f | %8.1f %4d | %7.0f | %6.1f %6.1f %6.1f"%(s.name,"",len(rot),stopped or "",q(rot,.5),q(rot,.99),max(rot),sum(r>50 for r in rot),sum(r>100 for r in rot),sum(r>300 for r in rot),q(de,.5),q(de,.9),q(de,.99),max(de),sum(sub)/len(sub),max(sub),sum(it)/len(it),sum(speed)/max(1,len(speed)),sum(plates)/max(1,len(plates)),sum(land)/max(1,len(land))))
        for k,v in (("rot",rot),("de",de),("sub",sub),("it",it),("speed",speed),("plates",plates),("land",land)): tot[k]+=v
    r,d,sb,it=tot["rot"],tot["de"],tot["sub"],tot["it"]
    if not r: print("%-22s no steps"%arm); continue
    print("%-22s %5d %6d %5d |                %5.1f %6.1f %7.1f %4d %4d %4d |             %6.1f %6.1f %7.1f %7.1f | %8.1f %4d | %7.0f | %6.1f %6.1f %6.1f   %s"%(Path(arm).name,seeds,len(r),len(stops),q(r,.5),q(r,.99),max(r),sum(x>50 for x in r),sum(x>100 for x in r),sum(x>300 for x in r),q(d,.5),q(d,.9),q(d,.99),max(d),sum(sb)/len(sb),max(sb),sum(it)/len(it),sum(tot["speed"])/max(1,len(tot["speed"])),sum(tot["plates"])/max(1,len(tot["plates"])),sum(tot["land"])/max(1,len(tot["land"]))," ".join(stops)))
