#!/usr/bin/env python3
"""pairread.py CONTROL.out ARM.out [CONTROL.tr.zst ARM.tr.zst HI]: plain paired read; with traces, the pairs split by same board / mirror images / neither at band starts from HI."""
import sys, numpy as np
X, Y = np.loadtxt(sys.argv[1], ndmin=2), np.loadtxt(sys.argv[2], ndmin=2); n = min(len(X), len(Y)); d = Y[:n, 0] - X[:n, 0]
se = lambda v: 100 * v.std(ddof=1) / np.sqrt(len(v))
same = np.all(X[:n, :4] == Y[:n, :4], 1) & (X[:n, -1] == Y[:n, -1])
print(f"{n} pairs: control {int(X[:n, 0].sum())} wins, arm {int(Y[:n, 0].sum())}; another outcome in {int((d != 0).sum())} ({int((d > 0).sum())} up, {int((d < 0).sum())} down); plain {100 * d.mean():+.2f} +- {se(d):.2f}; same game columns in {int(same.sum())}")
