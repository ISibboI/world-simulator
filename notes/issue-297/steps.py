import re,sys
ANSI=re.compile(r"\x1b\[[0-9;]*m")
keys=["time","substeps","rotation","deformation","sheet_rms","sheet_max","lag_correlation","lag_ratio","iterations","residual","weak"]
fk=["plate","samples","viscosity","thickness","continental","force_over_drag","strain_rate"]
t0=float(sys.argv[2]) if len(sys.argv)>2 else 0; t1=float(sys.argv[3]) if len(sys.argv)>3 else 1e9
fast={}
for l in open(sys.argv[1],errors="replace"):
    l=ANSI.sub("",l)
    if "Fastest weak sample" in l:
        d=dict(re.findall(r"(\w+)=([^ ]+)",l)); fast=d
    if "Tectonic step" in l:
        d=dict(re.findall(r"(\w+)=([^ ]+)",l))
        t=float(d["time"])
        if t0<=t<=t1:
            print(f"{t:6.0f} sub {int(d['substeps']):6d} rot {float(d['rotation']):9.0f} def {float(d['deformation']):9.0f} rms {float(d.get('sheet_rms',0)):8.1f} corr {float(d.get('lag_correlation',0)):6.2f} ratio {float(d.get('lag_ratio',0)):7.2f} it {d.get('iterations')} res {float(d.get('residual',0)):.1e}")
