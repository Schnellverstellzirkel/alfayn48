import sys
for path in sys.argv[1:]:
    s = open(path).read()
    old = "None => { csc[10].fetch_add(1, Relaxed); umasks.iter().enumerate().filter(|(l2, _)| *l2 > li && am.um >> l2 & 1 == 0).find_map(|(l2, um)| um.advise(b, |d| t.mv(b, d).0).map(|x| (l2, x))) } } } }"
    new = "None => { csc[10].fetch_add(1, Relaxed); Some((li, [true; 4])) } } } }"
    o2 = "    // best value is above 0. Elsewhere the I-th table gives no advice: the remaining tables and the search decide, as G2048_MASKKEEP.\n"
    n2 = "    // best value is above 0. Elsewhere the search decides over every legal move, at the table's depth (the table's mask is not read;\n    // the boards where it allows every legal move are played as without the store, and no lower table is asked in its place).\n"
    for a, b in [(old, new), (o2, n2)]:
        assert s.count(a) == 1, (path, a[:60]); s = s.replace(a, b)
    open(path, 'w').write(s)
print("ok")
