import sys, re
p = sys.argv[1] + '/src/fastgpu.rs'; s = open(p).read()
def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:100]); s = s.replace(old, new)
head_old = '''            for (pi, part) in all.chunks(chunk).enumerate() { let n = part.len();
                if n > cap { cu.free(db); cu.free(dv); if dfz != 0 { cu.free(dfz); dfz = 0; } cap = n.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
                if anyfz && dfz == 0 { dfz = cu.alloc(cap * 8)?; }
                if let Some((nr, _)) = resident { cu.upload(db, &part[..nr])?; if anyfz { cu.upload(dfz, &fzv[..nr])?; } }
                else { cu.upload(db, part)?; if anyfz { cu.upload(dfz, &fzv[pi * chunk..pi * chunk + n])?; } } lap!(1);'''
a = s.index(head_old); b = s.index('cu.download(dv, &mut v[done..done + n])?; lap!(6); done += n;', a)
body = s[a + len(head_old):b] + 'cu.download(dv, &mut v[done..done + n])?; lap!(6); done += n;'
body = re.sub(r'\bdb\b', 'dbp', body); body = re.sub(r'\bdv\b', 'dvp', body); body = re.sub(r'\bdfz\b', 'dfzp', body)
assert 'dfzp = ' not in body and 'dbp = ' not in body, 'an assignment inside the part loop'
head_new = '''            // G2048_LEV 128 (architecture agent, 2026-11-24): db, dfz and dv hold the whole list and each part works at its offset
            // (dbp, dfzp, dvp), so the children made on the card can sit in any part and dv keeps every value for d2_comb
            { let nt = all.len(); if nt > cap { cu.free(db); cu.free(dv); if dfz != 0 { cu.free(dfz); dfz = 0; } cap = nt.next_power_of_two(); db = cu.alloc(cap * 8)?; dv = cu.alloc(cap * 4)?; }
              if anyfz && dfz == 0 { dfz = cu.alloc(cap * 8)?; } }
            for (pi, part) in all.chunks(chunk).enumerate() { let n = part.len(); let _ = pi;
                let (dbp, dvp, dfzp) = (db + 8 * done as u64, dv + 4 * done as u64, if dfz != 0 { dfz + 8 * done as u64 } else { 0 });
                // the entries of this part that the host holds (the children made on the card are already in db and dfz)
                let hk = match resident { Some((nr, _)) => nr.saturating_sub(done).min(n), None => n };
                if hk > 0 { cu.upload(dbp, &part[..hk])?; if anyfz { cu.upload(dfzp, &fzv[done..done + hk])?; } } lap!(1);'''
s = s[:a] + head_new + body + s[b + len('cu.download(dv, &mut v[done..done + n])?; lap!(6); done += n;'):]
rep('''                    let cand: usize = match resident { Some((nr, ce)) => part[..nr].iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum::<usize>() + 8 * ce,''',
    '''                    let cand: usize = match resident { Some((nr, ce)) => part[..hk].iter().map(|&a| 8 * crate::board::count_empty(a) as usize).sum::<usize>() + if done + n > nr { 8 * ce } else { 0 },''')
rep('''if lev() & 512 != 0 && lev() & 256 != 0 && nc > 0 && nc <= 1 << 20 && n1 + nc <= chunk {''', '''if lev() & 512 != 0 && lev() & 256 != 0 && nc > 0 && nc <= 1 << 20 {''')
rep('''else if lev() & 256 != 0 && n1 + nc > 0 && n1 + nc <= chunk { let nt = n1 + nc;''', '''else if lev() & 256 != 0 && n1 + nc > 0 { let nt = n1 + nc;''')
rep('''                if !all.is_empty() && all.len() <= chunk { let (n2i, n1i) = (n2 as i32, n1 as i32);''', '''                if !all.is_empty() { let (n2i, n1i) = (n2 as i32, n1 as i32);''')
open(p, 'w').write(s); print('part offsets ok')
