import re, sys, statistics as st, os
def parse(path):
    d={'pco2':[], 'climate':{}, 'temp0':None}
    for line in open(path, errors='replace'):
        m=re.search(r'planet: carbon: pCO₂ ([\d.]+) bar', line) or re.search(r'    carbon: pCO₂ ([\d.]+) bar', line)
        if m: d['pco2'].append(float(m.group(1)))
        m=re.search(r'climate: mean ([-\d.]+) °C, permanent ice ([\d.]+)% .* time=([\d.]+)', line)
        if m: d['climate'][float(m.group(3))]=(float(m.group(1)), float(m.group(2)))
        m=re.search(r'temperature global +([-\d.]+) °C', line)
        if m and d['temp0'] is None: d['temp0']=float(m.group(1))
        m=re.search(r'closure residual ([-\d.e+]+) mol \(([-\d.e+]+) of', line)
        if m: d['resid']=float(m.group(2))
        m=re.search(r'lost so far ([\d.e+]+) kg', line)
        if m: d['water_lost']=float(m.group(1))
        m=re.search(r'ocean volume ([\d.e+]+) km³', line)
        if m: d.setdefault('ocean',[]).append(float(m.group(1)))
        m=re.search(r'stratospheric H₂O ([\d.e+-]+)', line)
        if m: d['strat_max']=max(d.get('strat_max',0), float(m.group(1)))
        m=re.search(r'alteration depth (\d+) m', line)
        if m: d.setdefault('depth',[]).append(float(m.group(1)))
        m=re.search(r'exogenic ([\d.]+), sediment carbonate ([\d.]+), altered sea floor ([\d.]+)', line)
        if m: d.setdefault('res',[]).append((float(m.group(1)),float(m.group(2)),float(m.group(3))))
        m=re.search(r'land +([\d.]+)% \|', line)
        if m: d.setdefault('land',[]).append(float(m.group(1)))
    return d
def summary(dirn):
    rows=[]
    for s in range(8):
        p=f'{dirn}/seed-{s}/log.txt'
        if not os.path.exists(p): continue
        d=parse(p); sec=open(f'{dirn}/seed-{s}/seconds').read().strip() if os.path.exists(f'{dirn}/seed-{s}/seconds') else '?'
        c=d['climate']; late=[v for t,v in c.items() if 200<=t<=1000]
        pc=d['pco2']
        def at(t): return pc[t] if t < len(pc) else float('nan')
        # time to fall below 1 bar
        t1=next((i for i,v in enumerate(pc) if v<1.0), None)
        rows.append(dict(seed=s, p0=pc[0], T0=d['temp0'], p10=at(10), p50=at(50), p100=at(100), p200=at(200), p1000=at(min(1000,len(pc)-1)),
            t1bar=t1, Tlate=st.mean(v[0] for v in late), ice=st.mean(v[1] for v in late), Tmin=min(v[0] for v in c.values()), Tmax=max(v[0] for v in c.values()),
            resid=d.get('resid'), water=d.get('water_lost'), strat=d.get('strat_max'), ocean_end=d['ocean'][-1], landlate=st.mean(d['land'][4:]) if len(d.get('land',[]))>4 else None,
            depth0=d['depth'][0], depth100=d['depth'][100], alt100=d['res'][1][2], alt1000=d['res'][-1][2], carb1000=d['res'][-1][1], sec=sec))
    return rows
for dirn in sys.argv[1:]:
    rows=summary(dirn)
    print('==',dirn)
    keys=list(rows[0].keys())
    print(' '.join(keys))
    for r in rows: print(' '.join(f'{r[k]:.4g}' if isinstance(r[k],float) else str(r[k]) for k in keys))
    print('mean', ' '.join(f'{st.mean(r[k] for r in rows):.4g}' if isinstance(rows[0][k],float) else '-' for k in keys))
