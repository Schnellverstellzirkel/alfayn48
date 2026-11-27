//! repr_frames (data agent, 2026-11-21): one mask per tile threshold g for all the frames of the player.
//! Tb::norm computes, for each frame, the 16-bit mask of the cells holding 2^g or more, then walks the candidate
//! placements of that mask. THE player has 55 frames but only three thresholds (g = 7, 8, 9) and asks Tb::norm about
//! three times per move over all of them. FrameIndex computes the three masks once and lists, for each mask, the
//! frames (in their order) that have a candidate placement with it. A frame missing from the list has an empty
//! candidate list for the board's mask, so its Tb::norm returns None: the frames listed are exactly the frames whose
//! norm can be Some, in the same order, and norm_at(k, b) is Tb::norm(b) of frame k.
use crate::tb::Tb;
use std::collections::HashMap;

pub struct FrameIndex { gs: Vec<u64>, of_g: Vec<usize>, start: Vec<Vec<u32>>, flat: Vec<Vec<u16>> }
#[inline(always)] fn mask(b: u64, g: u64, spread: &[u16; 256]) -> u16 {
    let add = (16 - g) * 0x0101010101010101;
    let e = (b & 0x0F0F0F0F0F0F0F0F) + add; let o = ((b >> 4) & 0x0F0F0F0F0F0F0F0F) + add;
    let ge = (((e >> 4) & 0x0101010101010101).wrapping_mul(0x0102040810204080) >> 56) as usize;
    let go = (((o >> 4) & 0x0101010101010101).wrapping_mul(0x0102040810204080) >> 56) as usize;
    spread[ge] | spread[go] << 1 }
thread_local! { static BUF: std::cell::RefCell<Vec<u16>> = std::cell::RefCell::new(Vec::with_capacity(64)); }
static SPREAD: std::sync::OnceLock<[u16; 256]> = std::sync::OnceLock::new();
fn spread() -> &'static [u16; 256] { SPREAD.get_or_init(|| { let mut s = [0u16; 256]; for v in 0..256usize { let mut o = 0u16; for i in 0..8 { if v >> i & 1 != 0 { o |= 1 << (2 * i); } } s[v] = o; } s }) }
impl FrameIndex {
    pub fn new<'a>(tbs: impl Iterator<Item = &'a Tb>) -> FrameIndex {
        let mut gs: Vec<u64> = Vec::new(); let mut of_g = Vec::new(); let mut lists: Vec<HashMap<u16, Vec<u16>>> = Vec::new();
        for (k, tb) in tbs.enumerate() { assert!(tb.spread == *spread());
            let gi = match gs.iter().position(|&g| g == tb.g) { Some(i) => i, None => { gs.push(tb.g); lists.push(HashMap::new()); gs.len() - 1 } }; of_g.push(gi);
            for (m, c) in tb.cand.iter().enumerate() { if !c.is_empty() { lists[gi].entry(m as u16).or_default().push(k as u16); } } }
        // dense form: per threshold, the offsets of the 65,536 masks into one flat list of frame indices
        let (mut start, mut flat) = (Vec::new(), Vec::new());
        for l in &lists { let mut st = Vec::with_capacity(65537); let mut fl: Vec<u16> = Vec::new();
            for m in 0..65536usize { st.push(fl.len() as u32); if let Some(v) = l.get(&(m as u16)) { fl.extend_from_slice(v); } } st.push(fl.len() as u32); start.push(st); flat.push(fl); }
        FrameIndex { gs, of_g, start, flat }
    }
    /// the frames (indices in the order given to new) whose Tb::norm(b) may be Some, in increasing order
    #[inline] pub fn frames(&self, b: u64, out: &mut Vec<u16>) { out.clear(); let sp = spread();
        for (gi, &g) in self.gs.iter().enumerate() { let m = mask(b, g, sp) as usize; let (st, fl) = (&self.start[gi], &self.flat[gi]);
            let (x, y) = (st[m] as usize, st[m + 1] as usize); if y > x { out.extend_from_slice(&fl[x..y]); } }
        if self.gs.len() > 1 { out.sort_unstable(); } }
    /// the first frame, in order, whose Tb::norm(b) is Some: the same as tbs.iter().position(|t| t.norm(b).is_some())
    #[inline] pub fn first(&self, tbs: &[&Tb], b: u64) -> Option<(usize, (usize, u64, usize))> { BUF.with(|v| { let mut v = v.borrow_mut(); self.frames(b, &mut v);
        v.iter().find_map(|&k| tbs[k as usize].norm(b).map(|r| (k as usize, r))) }) }
    pub fn n_g(&self) -> usize { self.gs.len() }
    pub fn g_of(&self, k: usize) -> u64 { self.gs[self.of_g[k]] }
}
