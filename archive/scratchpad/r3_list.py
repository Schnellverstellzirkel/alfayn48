import re,sys
s=open(sys.argv[1]).read()
ents=re.findall(r'<entry>(.*?)</entry>',s,flags=re.S)
print(len(ents))
for e in ents:
    i=re.search(r'<id>(.*?)</id>',e).group(1)
    t=re.sub(r'\s+',' ',re.search(r'<title>(.*?)</title>',e,flags=re.S).group(1))
    p=re.search(r'<published>(.*?)</published>',e).group(1)[:10]
    print(i.replace('http://arxiv.org/abs/',''),p,t[:150])
