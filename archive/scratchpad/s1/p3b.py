p='src/board.rs'; s=open(p).read()
anchor="pub fn empty_mask"
new='''/// What `Tables::mv4` needs from an afterstate `a`: a spawn changes one row and one column of the board, so the other
/// three lines of every moved board are those of `a`. dw[d][j] = the xor-delta of direction d on all lines but line j
/// (row j for left and right, column j for up and down), sw[d][j] = half of their merge score.
pub struct Spawned { a: Board, ta: Board, dw: [[u64; 4]; 4], sw: [[u32; 4]; 4] }
impl Tables {
    #[inline(always)] pub fn spawned(&self, a: Board) -> Spawned {
        let ta = transpose(a);
        let (mut dw, mut sw) = ([[0u64; 4]; 4], [[0u32; 4]; 4]);
        for d in 0..4 {
            let t = if d < 2 { a } else { ta }; let tab: &[u32; 65536] = if d & 1 == 0 { &self.pk_left } else { &self.pk_right };
            let e = [tab[(t & 0xFFFF) as usize], tab[((t >> 16) & 0xFFFF) as usize], tab[((t >> 32) & 0xFFFF) as usize], tab[(t >> 48) as usize]];
            let full = (e[0] & 0xFFFF) as u64 | ((e[1] & 0xFFFF) as u64) << 16 | ((e[2] & 0xFFFF) as u64) << 32 | ((e[3] & 0xFFFF) as u64) << 48;
            let st = (e[0] >> 16) + (e[1] >> 16) + (e[2] >> 16) + (e[3] >> 16);
            for j in 0..4 {
                let rest = full & !(0xFFFFu64 << (16 * j));
                dw[d][j] = if d < 2 { rest } else { transpose(rest) };
                sw[d][j] = st - (e[j] >> 16);
            }
        }
        Spawned { a, ta, dw, sw }
    }
    /// the four moves (left, right, up, down) of the board `a | tile << 4*i`, cell i of `a` being empty: the same
    /// boards and scores as `mv(a | tile << 4*i, d)`, with one table read per move instead of four
    #[inline(always)] pub fn mv4(&self, p: &Spawned, i: usize, tile: u64) -> ([Board; 4], [u32; 4]) {
        let (r, c) = (i >> 2, i & 3); let s = p.a | tile << (4 * i);
        let ra = ((((p.a >> (16 * r)) & 0xFFFF) | tile << (4 * c)) & 0xFFFF) as usize;    // row r of the board
        let rt = ((((p.ta >> (16 * c)) & 0xFFFF) | tile << (4 * r)) & 0xFFFF) as usize;   // column c of the board
        let e = [self.pk_left[ra], self.pk_right[ra], self.pk_left[rt], self.pk_right[rt]];
        let x = [s ^ p.dw[0][r] ^ ((e[0] & 0xFFFF) as u64) << (16 * r), s ^ p.dw[1][r] ^ ((e[1] & 0xFFFF) as u64) << (16 * r),
                 s ^ p.dw[2][c] ^ unpack_col(e[2] as u16) << (4 * c), s ^ p.dw[3][c] ^ unpack_col(e[3] as u16) << (4 * c)];
        (x, [2 * (p.sw[0][r] + (e[0] >> 16)), 2 * (p.sw[1][r] + (e[1] >> 16)), 2 * (p.sw[2][c] + (e[2] >> 16)), 2 * (p.sw[3][c] + (e[3] >> 16))])
    }
}

'''
assert anchor in s; s=s.replace(anchor,new+anchor,1)
old='''    #[test]
    fn mv_matches_ref() {'''
new='''    #[test]
    fn mv4_matches_ref() {
        let t = Tables::new(); let mut r = Rng(11);
        for k in 0..300_000u64 {
            let mut a = r.next(); if k % 3 != 0 { a &= r.next(); } if k % 5 == 0 { a &= r.next(); }
            let p = t.spawned(a);
            for i in 0..16 { if (a >> (4 * i)) & 0xF != 0 { continue; }
                for tile in [1u64, 2] { let (x, sc) = t.mv4(&p, i, tile);
                    for d in 0..4 { assert_eq!((x[d], sc[d]), t.mv_ref(a | tile << (4 * i), d), "board {a:016x} cell {i} tile {tile} dir {d}"); } } }
        }
    }
    #[test]
    fn mv_matches_ref() {'''
assert old in s; s=s.replace(old,new,1); open(p,'w').write(s)
p='src/search.rs'; s=open(p).read()
old='''        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for tile in [1u64, 2u64] {
                let s = a | (tile << (4 * i)); let n0 = n;
                for d in 0..4 {
                    let (x, r) = self.t.mv(s, d);
                    if x == s { continue; }
                    rs[n] = r as f32;'''
new='''        let sp = self.t.spawned(a);
        for i in 0..16 {
            if (a >> (4 * i)) & 0xF != 0 { continue; }
            for tile in [1u64, 2u64] {
                let s = a | (tile << (4 * i)); let n0 = n;
                let (x4, r4) = self.t.mv4(&sp, i, tile);
                for d in 0..4 {
                    let (x, r) = (x4[d], r4[d]);
                    debug_assert_eq!((x, r), self.t.mv_ref(s, d));
                    if x == s { continue; }
                    rs[n] = r as f32;'''
assert old in s; s=s.replace(old,new,1); open(p,'w').write(s)
