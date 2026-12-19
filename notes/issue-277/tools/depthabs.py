import csv,glob,sys
bins=[0,0.25,0.5,0.613,0.8,1.0]
AREA=4*3.141592653589793*6.371e6**2/40962
for r in ['main','up']:
  for sel in ['all','fel>=0.5','fel<0.5']:
    mafic=[0]*5; tot=[0]*5; ncell=0; nd=0
    files=glob.glob(f'agent-scratch/runs/{r}/seed-*/cells_00[5-9]00.csv')+glob.glob(f'agent-scratch/runs/{r}/seed-*/cells_01000.csv')
    for f in files:
        nd+=1
        for x in csv.DictReader(open(f)):
            if x['cls']!='0': continue
            fb=float(x['felsic'])
            if sel=='fel>=0.5' and fb<0.5: continue
            if sel=='fel<0.5' and fb>=0.5: continue
            ncell+=1
            m=float(x['thick'])*float(x['dens'])*AREA/1e12
            top=0
            for p in x['layer_parts'].split(';'):
                sh,fe,_,_=map(float,p.split(':'))
                a,b=top,top+sh
                for i in range(5):
                    o=max(0,min(b,bins[i+1])-max(a,bins[i]))
                    mafic[i]+=m*o*(1-fe); tot[i]+=m*o
                top=b
    print(r,sel,'cells/dump %.0f'%(ncell/nd),'mafic 1e9Gt/dump',' '.join('%.3f'%(v/nd/1e9) for v in mafic),'| total',' '.join('%.3f'%(v/nd/1e9) for v in tot), '| felsic', ' '.join('%.3f'%(1-mafic[i]/tot[i]) for i in range(5)))
