import json,sys,urllib.request,urllib.parse
seen=set()
for q in sys.argv[1:]:
    u='https://cir.nii.ac.jp/opensearch/all?'+urllib.parse.urlencode({'q':q,'format':'json','count':'100'})
    req=urllib.request.Request(u,headers={'User-Agent':'Mozilla/5.0'})
    try: d=json.load(urllib.request.urlopen(req,timeout=40))
    except Exception as e: print('ERR',q,e); continue
    items=d.get('items',[])
    print('###',q,d.get('opensearch:totalResults'))
    for it in items:
        if it.get('@id') in seen: continue
        seen.add(it.get('@id'))
        cr=it.get('dc:creator')
        print('-',it.get('prism:publicationDate'),'|',it.get('title'),'|',cr,'|',it.get('prism:publicationName'),'|',it.get('prism:startingPage'),'|',it.get('@id'),'|',[ (x.get('@id') if isinstance(x,dict) else x) for x in (it.get('dc:source') or it.get('rdfs:seeAlso') or [])] if not isinstance(it.get('dc:source'),str) else it.get('dc:source'))
