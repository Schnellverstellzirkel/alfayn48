import numpy as np
def fsym(b, k):
    b=np.uint64(b) if not isinstance(b,np.ndarray) else b
    if k & 4:
        a = (b & np.uint64(0xF0F00F0FF0F00F0F)) | ((b & np.uint64(0x0000F0F00000F0F0)) << np.uint64(12)) | ((b & np.uint64(0x0F0F00000F0F0000)) >> np.uint64(12))
        b = (a & np.uint64(0xFF00FF0000FF00FF)) | ((a & np.uint64(0x00FF00FF00000000)) >> np.uint64(24)) | ((a & np.uint64(0x00000000FF00FF00)) << np.uint64(24))
    if k & 1: b = ((b & np.uint64(0xF000F000F000F000)) >> np.uint64(12)) | ((b & np.uint64(0x0F000F000F000F00)) >> np.uint64(4)) | ((b & np.uint64(0x00F000F000F000F0)) << np.uint64(4)) | ((b & np.uint64(0x000F000F000F000F)) << np.uint64(12))
    if k & 2: b = (b >> np.uint64(48)) | ((b >> np.uint64(16)) & np.uint64(0xFFFF0000)) | ((b << np.uint64(16)) & np.uint64(0xFFFF00000000)) | (b << np.uint64(48))
    return b
def canon(x):
    c=x.copy()
    for k in range(1,8): c=np.minimum(c,fsym(x,k))
    return c
