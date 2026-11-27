import os
def patch(path, reps):
    s = open(path).read()
    for old, new, cnt in reps:
        assert s.count(old) == cnt, (path, old[:70], s.count(old))
        s = s.replace(old, new)
    open(path + '.new', 'w').write(s); os.replace(path + '.new', path)
patch('kernels/td.cu', [
("""    // Late tables. Table 1 is the open late table. It also takes every board with a tile above the 2^STAGE_EXP.
""", """    // Late tables. Table 1 is the open late table. It also takes every board with a tile above the 2^STAGE_EXP, tight
    // or not (since 2026-11-10 19:00; before that a tight board with a 32768 used the last table). The other late
    // tables then hold only boards from before the 32768, which is what G2048_ENDWIN needs.
""", 1),
("""    if (mx < STAGE_EXP) return 0;
#if defined(SUMSPLIT)
""", """    if (mx < STAGE_EXP) return 0;
    if (mx > STAGE_EXP) return 1;
#if defined(SUMSPLIT)
""", 1)])
patch('src/net.rs', [
("""                    if k > 0 { 1 + k }
                    else if self.tight >= 0 &&""", """                    if mx > 14 { 1 }
                    else if k > 0 { 1 + k }
                    else if self.tight >= 0 &&""", 1)])
patch('src/bin/splitcheck.rs', [
("""                else if band > 0 { 1 + band } else if tight >= 0 && ne <= tight { ns - 1 } else { 1 };""",
 """                else if mx > 14 { 1 } else if band > 0 { 1 + band } else if tight >= 0 && ne <= tight { ns - 1 } else { 1 };""", 1)])
print('patched')
