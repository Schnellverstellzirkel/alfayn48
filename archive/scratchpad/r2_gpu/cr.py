import sys,json,urllib.request,urllib.parse,time
for q in sys.argv[1:]:
    u="https://api.crossref.org/works?rows=8&select=title,author,issued,DOI,container-title&query="+urllib.parse.quote(q)
    try:
        req=urllib.request.Request(u,headers={'User-Agent':'research-script/1.0 (mailto:none@example.com)'})
        d=json.load(urllib.request.urlopen(req,timeout=30))
        print("### CR:",q)
        for i in d['message']['items']:
            a=', '.join((x.get('family') or '') for x in i.get('author',[]))[:70]
            y=i.get('issued',{}).get('date-parts',[[None]])[0][0]
            print(' -',y,'|',(i.get('title') or [''])[0][:120],'|',a,'|',(i.get('container-title') or [''])[0][:50],'| https://doi.org/'+i['DOI'])
    except Exception as e:
        print("### CR FAIL",q,e)
    time.sleep(1)
