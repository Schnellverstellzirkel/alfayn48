import sys,json,urllib.request,urllib.parse,time
for q in sys.argv[1:]:
    if q.startswith('DOI:') or q.startswith('ARXIV:'):
        u="https://api.semanticscholar.org/graph/v1/paper/"+urllib.parse.quote(q)+"?fields=title,year,externalIds,openAccessPdf,abstract,venue"
    else:
        u="https://api.semanticscholar.org/graph/v1/paper/search?limit=10&fields=title,year,externalIds,openAccessPdf,venue&query="+urllib.parse.quote(q)
    for attempt in range(3):
        try:
            d=json.load(urllib.request.urlopen(u,timeout=30))
            break
        except Exception as e:
            d={'error':str(e)}; time.sleep(4)
    print("### S2:",q)
    items=d.get('data',[d]) if 'error' not in d else []
    if 'error' in d: print('  FAIL',d['error'])
    for i in items:
        print(' -',i.get('year'),'|',(i.get('title') or '')[:110],'|',i.get('venue','')[:40],'|',i.get('externalIds'),'|',(i.get('openAccessPdf') or {}).get('url'))
        if i.get('abstract') and len(items)==1: print('   ABS:',i['abstract'][:1500])
    time.sleep(3)
