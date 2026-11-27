# techniques agent D: the board (u64) of a label index, from the trace
import numpy as np
class Boards:
    def __init__(self, path):
        self.d = np.fromfile(path, dtype='<u8'); z = np.flatnonzero(self.d == 0)
        self.s = np.concatenate(([0], z[:-1] + 1)); lens = (z - self.s + 1) // 2
        self.off = np.concatenate(([0], np.cumsum(lens)[:-1]))
    def __getitem__(self, j):
        j = np.asarray(j); g = np.searchsorted(self.off, j, 'right') - 1
        return self.d[self.s[g] + 2 * (j - self.off[g])]
