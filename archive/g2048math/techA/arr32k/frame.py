# frame.py: uni8q's frame (solve A's list): the arrangements of tiles of 256 and more of the 956 boards of listA_uni8q.bin, up to the
# 8 turns. inframe(boards) -> bool array (the arrangement is listed). Used to keep only probe boards that solve A can value.
import numpy as np, sys
sys.path.insert(0,'/mnt/steamlibrary/g2048math/techA/arr32k')
from arr_sym import canon
L='/tmp/claude-1000/-home-amipo-workspace-Glass-of-water/484e8e8f-ae65-4f43-b943-8a27764187b9/scratchpad/opt3/listA_uni8q.bin'
SH=np.arange(16,dtype=np.uint64)*np.uint64(4)
def arrangement(b, g=8):
    b=np.asarray(b,dtype=np.uint64); c=(b[:,None]>>SH)&np.uint64(15); c=np.where(c>=g,c,np.uint64(0))
    return (c<<SH).sum(1).astype(np.uint64) if False else np.bitwise_or.reduce(c<<SH,axis=1)
_ARR=None
def listed():
    global _ARR
    if _ARR is None: _ARR=np.unique(canon(arrangement(np.fromfile(L,'<u8'))))
    return _ARR
def inframe(b):
    a=canon(arrangement(b)); s=listed(); i=np.minimum(np.searchsorted(s,a),len(s)-1); return s[i]==a
