import re,statistics as st,sys
L=open(sys.argv[1]).read().split('\n')
rows=[l for l in L if l.startswith('PROBE k')]
pats={'gap':r'\| gap (\S+)','coast':r'coast (\S+)','inland':r'inland (\S+)','range trop':r'range trop (\S+)','range 25-40':r' sub (\S+) mid','range 40-60 interior':r'sub \S+ mid (\S+) \|','annual 25-40':r'annual sub (\S+)','annual 40-60 int':r'annual sub \S+ mid (\S+)',
 'land coldest>=18':r'coldest>=18 (\S+)','land coldest<-3':r'coldest<-3 (\S+)','land warmest<10':r'warmest<10 (\S+)','global':r'global (\S+)','into land W/m2':r'into land (\S+)','residual':r'residual (\S+)'}
g=lambda l,p: float(re.search(p,l).group(1))
n=len(rows)//2
k0=[rows[2*i] for i in range(n)]; k1=[rows[2*i+1] for i in range(n)]
for name,p in pats.items():
    a=[g(l,p) for l in k0]; b=[g(l,p) for l in k1]; d=[y-x for x,y in zip(a,b)]
    print(f"{name:22} k=0 {st.mean(a):9.3f}  k=13 {st.mean(b):9.3f}  diff {st.mean(d):+8.3f} [{min(d):+.3f}, {max(d):+.3f}]")
