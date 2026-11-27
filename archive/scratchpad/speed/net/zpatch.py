import sys
d = sys.argv[1]; p = d + '/src/repr_zread.rs'; s = open(p).read()
def rep(a, b, n=1):
    global s
    assert s.count(a) == n, (a[:90], s.count(a)); s = s.replace(a, b)
rep("pub struct BlockZ { zk: File, zo: File, nbytes: usize, nblk: usize, dl: usize, dd: std::sync::OnceLock<Option<crate::repr_zdict::DDict>> }",
"""pub struct BlockZ { zk: File, zo: File, nbytes: usize, nblk: usize, dl: usize, dd: std::sync::OnceLock<Option<crate::repr_zdict::DDict>>, uid: u64 }
/// G2048_ZCACHE=N (architecture agent, 2026-11-24): a direct-mapped cache of N decoded blocks per thread (N a power of two, 0 = off),
/// keyed by (layer, block). A hit skips the two preads and the decode; the block's bytes are those the decode gives, so the mask is the same.
const ZCB: usize = ZK_BLOCK / 8 + ZK_BLOCK / 2;
fn zcache_n() -> usize { static V: std::sync::OnceLock<usize> = std::sync::OnceLock::new(); *V.get_or_init(|| std::env::var("G2048_ZCACHE").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) }
static ZUID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
pub static ZLOOK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static ZHIT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static ZEMPTY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
thread_local! { static ZC: RefCell<(Vec<u64>, Vec<u32>, Vec<u8>)> = RefCell::new((Vec::new(), Vec::new(), Vec::new())); }
pub fn zreport() -> String { use std::sync::atomic::Ordering::Relaxed; format!("block reads: {} lookups that decode or hit, {} cache hits, {} lookups of an empty block (G2048_ZCACHE={})", ZLOOK.load(Relaxed), ZHIT.load(Relaxed), ZEMPTY.load(Relaxed), zcache_n()) }""")
rep("let b = BlockZ { zk, zo, nbytes, nblk, dl, dd: std::sync::OnceLock::new() };", "let b = BlockZ { zk, zo, nbytes, nblk, dl, dd: std::sync::OnceLock::new(), uid: ZUID.fetch_add(1, std::sync::atomic::Ordering::Relaxed) };")
rep("""        let mut o = [0u8; 16]; self.zo.read_exact_at(&mut o, (8 * q) as u64).unwrap();""", """        let nc = zcache_n();
        if nc > 0 { let key = self.uid << 40 | q as u64; let h = (key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 40) as usize & (nc - 1);
            let hit = ZC.with(|z| { let (k, l, d) = &mut *z.borrow_mut(); if k.is_empty() { k.resize(nc, 0); l.resize(nc, 0); d.resize(nc * ZCB, 0); }
                if k[h] == key { ZHIT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); Some(Self::pick(&d[h * ZCB..h * ZCB + l[h] as usize], r, bl)) } else { None } });
            if let Some(v) = hit { return v; }
            let mut o = [0u8; 16]; self.zo.read_exact_at(&mut o, (8 * q) as u64).unwrap();
            let (a, b) = (u64::from_le_bytes(o[..8].try_into().unwrap()), u64::from_le_bytes(o[8..].try_into().unwrap())); if a == b { ZEMPTY.fetch_add(1, std::sync::atomic::Ordering::Relaxed); return 0; }
            ZLOOK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            return BUF.with(|bf| { let (raw, comp) = &mut *bf.borrow_mut(); let n = (b - a) as usize; if comp.len() < n { comp.resize(n, 0); }
                self.zk.read_exact_at(&mut comp[..n], a).unwrap();
                let m = match self.ddict() { None => crate::zs::decompress(&comp[..n], &mut raw[..]), Some(d) => d.decompress(&comp[..n], &mut raw[..]) };
                assert!(m <= ZCB, "a decoded block longer than {ZCB} bytes");
                ZC.with(|z| { let (k, l, d) = &mut *z.borrow_mut(); k[h] = key; l[h] = m as u32; d[h * ZCB..h * ZCB + m].copy_from_slice(&raw[..m]); });
                Self::pick(&raw[..m], r, bl) }); }
        let mut o = [0u8; 16]; self.zo.read_exact_at(&mut o, (8 * q) as u64).unwrap();""")
rep("""            let p = bl + before / 2; assert!(p < m); (raw[p] >> (4 * (before & 1))) & 15 })
    }""", """            let p = bl + before / 2; assert!(p < m); (raw[p] >> (4 * (before & 1))) & 15 })
    }
    /// the mask of state r of a decoded block (raw = the m decoded bytes): the same steps as the end of read
    #[inline] fn pick(raw: &[u8], r: usize, bl: usize) -> u8 { let m = raw.len();
        if raw[r / 8] >> (r % 8) & 1 == 0 { return 0; }
        let mut before = (raw[r / 8] & ((1u8 << (r % 8)) - 1)).count_ones() as usize; for j in 0..r / 8 { before += raw[j].count_ones() as usize; }
        let p = bl + before / 2; assert!(p < m); (raw[p] >> (4 * (before & 1))) & 15 }""")
open(p, 'w').write(s)
p = d + '/src/bin/luck.rs'; s = open(p).read()
a = '      println!("luck | memory: VmHWM {} kB, VmRSS {} kB, RssAnon {} kB, RssFile {} kB", f("VmHWM:"), f("VmRSS:"), f("RssAnon:"), f("RssFile:"));'
assert s.count(a) == 1; s = s.replace(a, a + '\n      if std::env::var("G2048_ZCACHE").is_ok() { println!("luck | {}", g2048::repr_zread::zreport()); }')
open(p, 'w').write(s); print('ok')
