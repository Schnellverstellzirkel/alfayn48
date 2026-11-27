import sys,re,html
d=open(sys.argv[1],errors='replace').read()
d=re.sub(r'(?is)<(script|style)[^>]*>.*?</\1>','',d)
d=re.sub(r'(?i)<(br|/p|/div|/li|/h\d|/tr)[^>]*>','\n',d)
d=re.sub(r'<[^>]+>','',d)
d=html.unescape(d)
d=re.sub(r'[ \t]+',' ',d)
d=re.sub(r'\n\s*\n+','\n',d)
sys.stdout.write(d)
