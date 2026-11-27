//! cslab (architecture agent, 2026-11-24): the chain store module with the few repo functions its tools use, for fast builds beside the union
pub mod chainstore;
pub mod board;
pub mod blkt { #[inline(always)] pub fn fsym(mut b: u64, k: usize) -> u64 {
    if k & 4 != 0 { let a = (b & 0xF0F00F0FF0F00F0F) | ((b & 0x0000F0F00000F0F0) << 12) | ((b & 0x0F0F00000F0F0000) >> 12);
        b = (a & 0xFF00FF0000FF00FF) | ((a & 0x00FF00FF00000000) >> 24) | ((a & 0x00000000FF00FF00) << 24); }
    if k & 1 != 0 { b = ((b & 0xF000F000F000F000) >> 12) | ((b & 0x0F000F000F000F00) >> 4) | ((b & 0x00F000F000F000F0) << 4) | ((b & 0x000F000F000F000F) << 12); }
    if k & 2 != 0 { b = (b >> 48) | ((b >> 16) & 0xFFFF0000) | ((b << 16) & 0xFFFF00000000) | (b << 48); }
    b } }
pub mod blku { pub fn doubled_t(b: u64, v: u64, target: u64) -> bool { let mut cnt = [0u8; 16]; for i in 0..16 { cnt[((b >> (4 * i)) & 15) as usize] += 1; }
    let t = target as usize; (v as usize..t).any(|w| cnt[w] == 2 && (w + 1..t).all(|u| cnt[u] == 1)) } }
