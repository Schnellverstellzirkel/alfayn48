# architecture agent 2026-11-25: G2048_U6LOG=DIR[:I], real-play boards in the range of --umask table I (default 3, uni6x in the
# live conf) written as 16-byte records for the data agent, play unchanged
import sys
p = f"{sys.argv[1]}/src/bin/luck.rs"; s = open(p).read()
def rep(a, b):
    global s
    assert s.count(a) == 1, a[:80]; s = s.replace(a, b)
a = """    let blist: Option<usize> = std::env::var("G2048_BLIST").ok().map(|v| v.parse().expect("G2048_BLIST=I (a --umask table)"));\n"""
rep(a, a + """    // G2048_U6LOG=DIR[:I] (architecture agent 2026-11-25, a diagnostic, play unchanged): every played board that --umask table I
    // (default 3, uni6x in the live conf) can locate is a 16-byte record, appended at the end of its game to DIR/u6_SEED_FIRST_PID.bin:
    // u64 board, u8 the table's mask over the four moves (bit d: move d is in its set; 0: in its range but no entry), u8 the move
    // played (0 left .. 3 down as in t.mv, 9 none), u8 the --srclog source code, u8 the table that gave the move (9 none), u32 the
    // game number. Little endian, the records of one game in move order, games in the order they end.
    let u6log: Option<(std::sync::Mutex<std::fs::File>, usize)> = std::env::var("G2048_U6LOG").ok().filter(|v| !v.is_empty()).map(|v| {   // empty: off
        let (d, i) = match v.rsplit_once(':') { Some((d, i)) if i.parse::<usize>().is_ok() => (d.to_string(), i.parse::<usize>().unwrap()), _ => (v.clone(), 3) };
        assert!(i < umasks.len(), "G2048_U6LOG: no --umask table {i}"); assert!(arms.is_empty(), "G2048_U6LOG: not with --arms"); std::fs::create_dir_all(&d).unwrap();
        let p = format!("{d}/u6_{seed}_{first}_{}.bin", std::process::id()); eprintln!("G2048_U6LOG: table {i} into {p}");
        (std::sync::Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&p).unwrap()), i) });
""")
a = "let mut tm = 0u64; let mut tr: Vec<u64> = Vec::new();"
rep(a, a + " let mut u6r: Vec<u8> = Vec::new();")
a = """            if trace.is_some() { tr.push(b); if tracex { tr.push(x); } }
            score += rr as u64; moves += 1;"""
rep(a, """            if let Some((_, li)) = &u6log { let um = &umasks[*li]; if um.t.locate(b).is_some() {
                let m = um.advise(b, |d| t.mv(b, d).0).map_or(0u8, |m| (0..4).fold(0u8, |a, d| a | ((m[d] as u8) << d)));
                let d = (0..4).find(|&d| t.mv(b, d).0 == x).unwrap_or(9) as u8;
                let c: u8 = if shd { 8 } else if ulz { 9 } else if pm.is_none() { 0 } else if eh { 6 } else if ffr { 5 } else if fum { if ufz { 1 } else if uch { 2 } else { 3 } } else if urh { 4 } else { 7 };
                u6r.extend_from_slice(&b.to_le_bytes()); u6r.extend_from_slice(&[m, d, c, uli]); u6r.extend_from_slice(&(g as u32).to_le_bytes()); } }
""" + a)
a = "        if trace.is_some() && tracex { tr.push(b); }\n"
rep(a, a + "        if let Some((f, _)) = &u6log { if !u6r.is_empty() { use std::io::Write; f.lock().unwrap().write_all(&u6r).unwrap(); } }\n")
open(p, "w").write(s); print("patched")
