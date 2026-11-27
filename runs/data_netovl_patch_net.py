import sys
p = sys.argv[1]; s = open(p).read()
def rep(a, b, n=1):
    global s
    assert s.count(a) == n, (a[:80], s.count(a)); s = s.replace(a, b)

# 1. the overlay of G2048_NETOVL (header only) and the test of its base
rep("""const W_HEAD: usize = 4096;""", """const W_HEAD: usize = 4096;
/// G2048_NETOVL=FILE (data agent, src/repr_netovl.rs, off by default): the weights of the overlay's base file read as
/// base + overlay, bit for bit the derived file. Only the header stays in memory; the records are read when a shared
/// copy is made or a private load is patched. A shared copy of base + overlay is its own copy (the overlay's checksum
/// is in its name and header), so the folded copy, clones and the GPU upload all carry the overlay.
fn w_ovl() -> Option<&'static (String, crate::repr_netovl::Ovl)> {
    static O: std::sync::OnceLock<Option<(String, crate::repr_netovl::Ovl)>> = std::sync::OnceLock::new();
    O.get_or_init(|| { let p = std::env::var("G2048_NETOVL").ok().filter(|s| !s.is_empty() && s != "0")?;
        let o = crate::repr_netovl::Ovl::head(&p).unwrap_or_else(|e| panic!("G2048_NETOVL: {e}"));
        eprintln!("G2048_NETOVL: {p} (overlay sum {:016x}) on the base {}", o.file_sum, o.name); Some((p, o)) }).as_ref()
}
/// the overlay for the weights of `src`: Some when G2048_NETOVL is set and its base is this file (canonical path)
fn w_ovl_for(src: &str) -> Option<&'static (String, crate::repr_netovl::Ovl)> {
    let o = w_ovl()?; let c = std::fs::canonicalize(src).ok()?.to_string_lossy().into_owned();
    if c == o.1.name { Some(o) } else { eprintln!("G2048_NETOVL: not applied to {src} (the base is {})", o.1.name); None }
}
/// the records of the overlay, read for one use
fn w_ovl_records(o: &(String, crate::repr_netovl::Ovl)) -> crate::repr_netovl::Ovl {
    let r = crate::repr_netovl::Ovl::read(&o.0).unwrap_or_else(|e| panic!("G2048_NETOVL: {e}"));
    assert_eq!(r.file_sum, o.1.file_sum, "G2048_NETOVL: {} changed while the run used it", o.0); r
}""")

# 2. private loads: patch the buffer
rep("""            match Self::map_copy(path, 63) { Ok(w) => return w, Err(e) => eprintln!("shared network: {e}; the weights are read into private memory") }
        }
        W::from(load_f32(path))""", """            match Self::map_copy(path, 63) { Ok(w) => return w, Err(e) => eprintln!("shared network: {e}; the weights are read into private memory") }
        }
        let mut v = load_f32(path);
        if let Some(o) = w_ovl_for(path) {
            assert_eq!(w_checksum(unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, 4 * v.len()) }), o.1.base_sum, "G2048_NETOVL: {path} is not the overlay's base");
            w_ovl_records(o).apply(&mut v, 63, |_| true); eprintln!("G2048_NETOVL: applied to the private weights of {path}");
        }
        W::from(v)""")
rep("""            match Self::map_copy(path, 63) { Ok(w) => return w, Err(e) => eprintln!("shared network: {e}; the weights are read into private memory") }
        }
        W::from(load_f32_tables(path, tl, tables))""", """            match Self::map_copy(path, 63) { Ok(w) => return w, Err(e) => eprintln!("shared network: {e}; the weights are read into private memory") }
        }
        let mut v = load_f32_tables(path, tl, tables);
        if let Some(o) = w_ovl_for(path) {
            // only some tables are loaded, so the base is checked by its size; the tables left out stay zero
            assert_eq!(std::fs::metadata(path).map(|m| m.len()).ok(), Some(o.1.base_len), "G2048_NETOVL: {path} is not the overlay's base");
            let bl = crate::repr_netovl::BLK;
            w_ovl_records(o).apply(&mut v, 63, |k| tables.contains(&(k * bl / tl))); eprintln!("G2048_NETOVL: applied to tables {tables:?} of {path} (private)");
        }
        W::from(v)""")

# 3. the copy of base + overlay has its own name
rep("""        Ok(format!("{dir}/{base}.{key:016x}.{}", if sh == 63 { "plain".to_string() } else { format!("fold{sh}") }))""",
    """        let ov = w_ovl_for(src).map_or(String::new(), |o| format!("ovl{:016x}.", o.1.file_sum));
        Ok(format!("{dir}/{base}.{key:016x}.{ov}{}", if sh == 63 { "plain".to_string() } else { format!("fold{sh}") }))""")

# 4. its header holds the overlay's checksum
rep("""        let mut h = [0u8; 72];
        let mut f = match std::fs::File::open(cp) { Ok(f) => f, Err(_) => return Ok(false) };
        if f.read_exact(&mut h).is_err() { return Ok(false); }
        let g = |k: usize| u64::from_le_bytes(h[8 * k..8 * k + 8].try_into().unwrap());
        let st = w_stat(src)?;
        if &h[0..8] != W_MAGIC || g(1) != sh as u64 || g(2) != st[0] || f.metadata()?.len() != W_HEAD as u64 + st[0] { return Ok(false); }""",
    """        let mut h = [0u8; 80];
        let mut f = match std::fs::File::open(cp) { Ok(f) => f, Err(_) => return Ok(false) };
        if f.read_exact(&mut h).is_err() { return Ok(false); }
        let g = |k: usize| u64::from_le_bytes(h[8 * k..8 * k + 8].try_into().unwrap());
        let st = w_stat(src)?;
        if &h[0..8] != W_MAGIC || g(1) != sh as u64 || g(2) != st[0] || f.metadata()?.len() != W_HEAD as u64 + st[0] { return Ok(false); }
        if let Some(o) = w_ovl_for(src) { if g(9) != o.1.file_sum { return Ok(false); } }""")

# 5. make the copy: the overlay goes on each block in file order, before the relabelling
rep("""        let mut buf = vec![0u8; blk]; let mut out = vec![0u8; blk]; let mut hs = Vec::new(); let mut left = st[0] as usize;
        while left > 0 {
            let k = left.min(blk); fi.read_exact(&mut buf[..k])?; hs.push(w_block_hash(&buf[..k]));""",
    """        let mut buf = vec![0u8; blk]; let mut out = vec![0u8; blk]; let mut hs = Vec::new(); let mut left = st[0] as usize;
        let ovl = w_ovl_for(src).map(|o| (o, w_ovl_records(o)));
        if let Some((_, r)) = &ovl { if r.base_len != st[0] { return Err(std::io::Error::other(format!("G2048_NETOVL: {src} is not the overlay's base (size)"))); } }
        while left > 0 {
            let k = left.min(blk); fi.read_exact(&mut buf[..k])?; hs.push(w_block_hash(&buf[..k]));
            if let Some((_, r)) = &ovl { if let Some(rec) = r.rec(hs.len() - 1) {
                assert_eq!(k, blk, "G2048_NETOVL: a record on a partial block");
                rec.apply(unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut f32, 1 << 24) }, 63); } }""")
rep("""        let sum = hs.iter().fold(0x2048_5EED_u64 ^ st[0], |h, &x| w_mix(h ^ x));
        let mut f = fo.into_inner().map_err(|e| e.into_error())?;
        let mut h = [0u8; 72]; h[0..8].copy_from_slice(W_MAGIC);
        for (k, v) in [sh as u64, st[0], st[1], st[2], st[3], st[4], sum].iter().enumerate() { h[8 * (k + 1)..8 * (k + 2)].copy_from_slice(&v.to_le_bytes()); }""",
    """        let sum = hs.iter().fold(0x2048_5EED_u64 ^ st[0], |h, &x| w_mix(h ^ x));
        if let Some((_, r)) = &ovl { if sum != r.base_sum { let _ = std::fs::remove_file(&tmp); return Err(std::io::Error::other(format!("G2048_NETOVL: {src} is not the overlay's base (checksum)"))); } }
        let mut f = fo.into_inner().map_err(|e| e.into_error())?;
        let mut h = [0u8; 80]; h[0..8].copy_from_slice(W_MAGIC);
        let osum = ovl.as_ref().map_or(0, |(o, _)| o.1.file_sum);
        for (k, v) in [sh as u64, st[0], st[1], st[2], st[3], st[4], sum, 0, osum].iter().enumerate() { h[8 * (k + 1)..8 * (k + 2)].copy_from_slice(&v.to_le_bytes()); }""")
open(p, 'w').write(s)
print("patched", p)
