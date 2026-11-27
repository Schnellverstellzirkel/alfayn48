import json,sys,urllib.request,urllib.parse
def get(u):
    req=urllib.request.Request(u,headers={'User-Agent':'research-reader/1.0 (mailto:none@example.com)'})
    return json.load(urllib.request.urlopen(req,timeout=40))
seen=set()
for q in sys.argv[1:]:
    u='https://api.openalex.org/works?search='+urllib.parse.quote(q)+'&per-page=25'
    try: d=get(u)
    except Exception as e:
        print('ERR',q,e); continue
    print('### ',q,d['meta']['count'])
    for w in d['results']:
        if w['id'] in seen: continue
        seen.add(w['id'])
        t=w.get('title') or ''
        au=', '.join(a['author']['display_name'] for a in w['authorships'][:5])
        oa=w.get('open_access',{})
        src=((w.get('primary_location') or {}).get('source') or {}).get('display_name')
        print('-',w.get('publication_year'),'|',t,'|',au,'|',src,'|',w.get('doi'),'| OA:',oa.get('oa_url'))
        inv=w.get('abstract_inverted_index')
        if inv and '--abs' in sys.argv:
            ws=sorted((p,t) for t,ps in inv.items() for p in ps)
            print('    ABS:',' '.join(t for p,t in ws))
