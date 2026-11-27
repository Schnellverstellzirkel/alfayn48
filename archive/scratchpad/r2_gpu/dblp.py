import sys,json,urllib.request,urllib.parse
for q in sys.argv[1:]:
    u="https://dblp.org/search/publ/api?format=json&h=12&q="+urllib.parse.quote(q)
    try:
        d=json.load(urllib.request.urlopen(u,timeout=25))
        hits=d['result']['hits'].get('hit',[])
        print("### DBLP:",q,len(hits))
        for h in hits:
            i=h['info']
            a=i.get('authors',{}).get('author',[])
            if isinstance(a,dict): a=[a]
            print(' -',i.get('year'),'|',i.get('title'),'|',', '.join(x['text'] for x in a)[:80],'|',i.get('venue'),'|',i.get('ee'))
    except Exception as e:
        print("### DBLP FAIL",q,e)
