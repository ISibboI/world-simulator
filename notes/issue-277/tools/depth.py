import csv,glob,sys
bins=[0,0.25,0.5,0.613,0.8,1.0]
for r in ['main','up']:
    acc=[[0,0] for _ in bins[1:]]
    for f in glob.glob(f'agent-scratch/runs/{r}/seed-*/cells_00[5-9]00.csv')+glob.glob(f'agent-scratch/runs/{r}/seed-*/cells_01000.csv'):
        for x in csv.DictReader(open(f)):
            if x['cls']!='0': continue
            m=float(x['thick'])*float(x['dens'])
            top=0
            for p in x['layer_parts'].split(';'):
                sh,fe,_,_=map(float,p.split(':'))
                a,b=top,top+sh
                for i in range(len(bins)-1):
                    o=max(0,min(b,bins[i+1])-max(a,bins[i]))
                    acc[i][0]+=m*o*fe; acc[i][1]+=m*o
                top=b
    print(r,' '.join(f'{bins[i]:.2f}-{bins[i+1]:.2f}:{acc[i][0]/acc[i][1]:.3f}' for i in range(len(acc))))
