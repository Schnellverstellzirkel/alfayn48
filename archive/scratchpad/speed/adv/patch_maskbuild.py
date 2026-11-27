# architecture agent 2026-11-25: chainstore maskbuild OUT FILE: a mask store (code m4) straight from data's (u64 canonical board, u8 mask) records
import sys
p = f"{sys.argv[1]}/src/bin/chainstore.rs"; s = open(p).read()
a = '''        "build" => { let o = opts(&a[5..]);'''
assert s.count(a) == 1
s = s.replace(a, '''        // maskbuild OUT FILE (architecture agent 2026-11-25): a mask store (code m4: 4-bit mask as the value mask/15, 28-bit fingerprint, one
        // scale) from 9-byte little-endian records (u64 canonical board, u8 mask of allowed moves in that board's frame, 1 to 14)
        "maskbuild" => { let t0 = Instant::now(); let raw = std::fs::read(&a[3]).unwrap(); assert!(raw.len() % 9 == 0, "{}: not 9-byte records", a[3]);
            let keep: Vec<(u64, f32)> = raw.chunks_exact(9).map(|r| { let m = r[8]; assert!(m >= 1 && m <= 14, "mask {m}"); (u64::from_le_bytes(r[0..8].try_into().unwrap()), m as f32 / 15.0) }).collect(); drop(raw);
            let n0 = keep.len(); let st = ChainStore::build(0, 8, 8, 4, vec![ScaleIn { present: true, keep, bag: Vec::new() }]); st.save(&a[2]).unwrap();
            let (kb, _, n) = st.bytes(); assert!(n == n0, "{n0} records, {n} boards: a key twice");
            for (k, m) in std::fs::read(&a[3]).unwrap().chunks_exact(9).take(1000).map(|r| (u64::from_le_bytes(r[0..8].try_into().unwrap()), r[8])) { assert!((st.sc[0].get(k).unwrap() * 15.0).round() as u8 == m, "read back"); }
            println!("mask store {}: {n} boards, {kb} bytes ({:.3} a board), first 1000 read back; built in {:.1} s", a[2], kb as f64 / n as f64, t0.elapsed().as_secs_f64()); }
''' + a)
open(p, "w").write(s); print("patched")
