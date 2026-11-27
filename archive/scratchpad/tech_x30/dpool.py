# 30720 frame states where the frozen value is low and a down move would move column 3 only (the 16384, 8192, 4096 stay)
import pickle, sys, collections, numpy as np
sys.path.insert(0,'.'); from solve import V
R=pickle.load(open('reg3.pkl','rb'))
def col_still(s,c): a,b=s[c],s[c+4]; up=[6,7,8][c]; return a!=0 and b!=0 and a!=b and a!=up
out=[]; byv=collections.Counter()
for gi,g in enumerate(R):
    for t,(s,d) in enumerate(g['steps']):
        v=V(s)
        if v<0.6 and all(col_still(s,c) for c in range(3)) and (s[3]==0 or s[7]==0 or s[3]==s[7]):
            out.append((gi,t,s,d,v,g['won'],g['ended'])); break
print(len(out), "games with such a state; played:", collections.Counter(o[3] for o in out), "won", sum(o[5] for o in out), "died in frame", sum(o[6]=='dead' for o in out))
print("frozen value:", np.percentile([o[4] for o in out],[10,50,90]))
pickle.dump(out,open('dpool.pkl','wb'))
