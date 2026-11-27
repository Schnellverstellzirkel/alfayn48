import numpy as np
def altf(O):
    """O: (N,16) boards in the frame, cell order. ALT: the far row (cells 12 to 15) is a b a b, a != b, both in 1..3.
    ALT2: row 2 (cells 8 to 11) is also c d c d with c != d, both in 1..5."""
    r3 = O[:, 12:16]; r2 = O[:, 8:12]
    a3 = (r3[:, 0] == r3[:, 2]) & (r3[:, 1] == r3[:, 3]) & (r3[:, 0] != r3[:, 1]) & (r3 > 0).all(1) & (r3 <= 3).all(1)
    a2 = (r2[:, 0] == r2[:, 2]) & (r2[:, 1] == r2[:, 3]) & (r2[:, 0] != r2[:, 1]) & (r2 > 0).all(1) & (r2 <= 5).all(1)
    # softer: far row has no equal neighbours, all 1..3, and no vertical pair with row 2
    nopair3 = (r3[:, 1:] != r3[:, :-1]).all(1) & (r3 > 0).all(1) & (r3 <= 3).all(1) & (r3 != r2).all(1)
    return a3, a3 & a2, nopair3
