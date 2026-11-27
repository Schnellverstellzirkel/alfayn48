import json,sys
d=json.load(open(sys.argv[1]))
for w in d.get('results',[]):
    print(w.get('publication_year'), '|', (w.get('title') or '')[:140], '|', w.get('doi') or (w.get('primary_location') or {}).get('landing_page_url'))
