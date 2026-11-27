//! 2048 on a 64-bit board: 16 cells of 4 bits, each the exponent of the tile (0 = empty, 1 = 2, 2 = 4, ...).
//! Cell (r, c) sits at bits 4*(4*r + c). Moves use per-row lookup tables (65,536 rows), as in nneonneo's 2048-ai.
//! Exponents saturate at 15 (32768) in the table; the 65536 tile needs 16, handled by `MAX_EXP` below.

pub type Board = u64;

pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const UP: usize = 2;
pub const DOWN: usize = 3;

pub struct Tables {
    pub row_left: Vec<u16>,
    pub row_right: Vec<u16>,
    pub col_up: Vec<u64>,
    pub col_down: Vec<u64>,
    /// score gained by sliding this row left (sum of merged tile values); same for right on the reversed row
    pub score_left: Vec<u32>,
    pub score_right: Vec<u32>,
}

fn reverse_row(r: u16) -> u16 {
    (r >> 12) | ((r >> 4) & 0x00F0) | ((r << 4) & 0x0F00) | (r << 12)
}

/// Spread a 16-bit row into a column of a 64-bit board (row cell k -> bits 16*k).
pub fn unpack_col(r: u16) -> u64 {
    let t = r as u64;
    (t | (t << 12) | (t << 24) | (t << 36)) & 0x000F_000F_000F_000F
}

/// Slide one row left. Returns the new row and the merge score.
pub fn slide_left(row: u16) -> (u16, u32) {
    let mut cells = [0u8; 4];
    for (i, c) in cells.iter_mut().enumerate() {
        *c = ((row >> (4 * i)) & 0xF) as u8;
    }
    let mut out = [0u8; 4];
    let mut n = 0;
    let mut score = 0u32;
    let mut pending = 0u8;
    for &c in cells.iter() {
        if c == 0 {
            continue;
        }
        if pending != 0 && pending == c && c != 15 {
            out[n] = c + 1;
            score += 1 << (c + 1);
            n += 1;
            pending = 0;
        } else {
            if pending != 0 {
                out[n] = pending;
                n += 1;
            }
            pending = c;
        }
    }
    if pending != 0 {
        out[n] = pending;
    }
    let mut r = 0u16;
    for (i, &c) in out.iter().enumerate() {
        r |= (c as u16) << (4 * i);
    }
    (r, score)
}

impl Tables {
    pub fn new() -> Self {
        let mut t = Tables {
            row_left: vec![0; 65536],
            row_right: vec![0; 65536],
            col_up: vec![0; 65536],
            col_down: vec![0; 65536],
            score_left: vec![0; 65536],
            score_right: vec![0; 65536],
        };
        for row in 0..65536u32 {
            let row = row as u16;
            let (l, s) = slide_left(row);
            let rev = reverse_row(row);
            let (rl, rs) = slide_left(rev);
            let right = reverse_row(rl);
            // store xor-deltas so a move is board ^ (delta << shift)
            t.row_left[row as usize] = row ^ l;
            t.row_right[row as usize] = row ^ right;
            t.col_up[row as usize] = unpack_col(row) ^ unpack_col(l);
            t.col_down[row as usize] = unpack_col(row) ^ unpack_col(right);
            t.score_left[row as usize] = s;
            t.score_right[row as usize] = rs;
        }
        t
    }
}

pub fn transpose(x: Board) -> Board {
    let a1 = x & 0xF0F0_0F0F_F0F0_0F0F;
    let a2 = x & 0x0000_F0F0_0000_F0F0;
    let a3 = x & 0x0F0F_0000_0F0F_0000;
    let a = a1 | (a2 << 12) | (a3 >> 12);
    let b1 = a & 0xFF00_FF00_00FF_00FF;
    let b2 = a & 0x00FF_00FF_0000_0000;
    let b3 = a & 0x0000_0000_FF00_FF00;
    b1 | (b2 >> 24) | (b3 << 24)
}

impl Tables {
    /// Returns (new board, score). new == board means the move is illegal.
    #[inline(always)]
    pub fn mv(&self, b: Board, dir: usize) -> (Board, u32) {
        let mut r = b;
        let mut s = 0u32;
        match dir {
            LEFT | RIGHT => {
                let (tab, sc) = if dir == LEFT { (&self.row_left, &self.score_left) } else { (&self.row_right, &self.score_right) };
                for i in 0..4 {
                    let row = ((b >> (16 * i)) & 0xFFFF) as usize;
                    r ^= (tab[row] as u64) << (16 * i);
                    s += sc[row];
                }
            }
            _ => {
                let t = transpose(b);
                let (tab, sc) = if dir == UP { (&self.col_up, &self.score_left) } else { (&self.col_down, &self.score_right) };
                for i in 0..4 {
                    let row = ((t >> (16 * i)) & 0xFFFF) as usize;
                    r ^= tab[row] << (4 * i);
                    s += sc[row];
                }
            }
        }
        (r, s)
    }
}

pub fn empty_mask(b: Board) -> u16 {
    let mut m = 0u16;
    for i in 0..16 {
        if (b >> (4 * i)) & 0xF == 0 {
            m |= 1 << i;
        }
    }
    m
}

/// Count of empty cells, branch-free on the nibbles.
#[inline(always)]
pub fn count_empty(b: Board) -> u32 {
    let mut x = b;
    x |= (x >> 2) & 0x3333_3333_3333_3333;
    x |= x >> 1;
    x = !x & 0x1111_1111_1111_1111;
    x.count_ones()
}

/// Fast RNG (wyrand).
pub struct Rng(pub u64);
impl Rng {
    #[inline(always)]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0xa076_1d64_78bd_642f);
        let t = (self.0 as u128).wrapping_mul((self.0 ^ 0xe703_7ed1_a0b4_28db) as u128);
        ((t >> 64) ^ t) as u64
    }
    #[inline(always)]
    pub fn below(&mut self, n: u32) -> u32 {
        (((self.next() >> 32) * n as u64) >> 32) as u32
    }
}

/// Put a 2 (90%) or a 4 (10%) on a random empty cell.
#[inline(always)]
pub fn spawn(b: Board, rng: &mut Rng) -> Board {
    let mut x = b;
    x |= (x >> 2) & 0x3333_3333_3333_3333;
    x |= x >> 1;
    let mut empties = !x & 0x1111_1111_1111_1111;
    let n = empties.count_ones();
    if n == 0 {
        return b;
    }
    let r = rng.next();
    let mut k = (((r >> 32) * n as u64) >> 32) as u32;
    while k > 0 {
        empties &= empties - 1;
        k -= 1;
    }
    let tile = if (r & 0xFFFF) < 6554 { 2u64 } else { 1u64 };
    b | (tile << empties.trailing_zeros())
}

pub fn max_exp(b: Board) -> u32 {
    (0..16).map(|i| ((b >> (4 * i)) & 0xF) as u32).max().unwrap()
}

pub fn new_game(rng: &mut Rng) -> Board {
    spawn(spawn(0, rng), rng)
}

pub fn show(b: Board) -> String {
    let mut s = String::new();
    for r in 0..4 {
        for c in 0..4 {
            let e = (b >> (4 * (4 * r + c))) & 0xF;
            let v = if e == 0 { 0 } else { 1u32 << e };
            s += &format!("{:>6}", v);
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn from(rows: [[u32; 4]; 4]) -> Board {
        let mut b = 0u64;
        for r in 0..4 {
            for c in 0..4 {
                let v = rows[r][c];
                let e = if v == 0 { 0 } else { v.trailing_zeros() as u64 };
                b |= e << (4 * (4 * r + c));
            }
        }
        b
    }
    #[test]
    fn moves() {
        let t = Tables::new();
        let b = from([[2, 2, 4, 0], [0, 0, 0, 2], [4, 0, 4, 8], [2, 4, 8, 16]]);
        let (l, s) = t.mv(b, LEFT);
        assert_eq!(l, from([[4, 4, 0, 0], [2, 0, 0, 0], [8, 8, 0, 0], [2, 4, 8, 16]]));
        assert_eq!(s, 4 + 8);
        let (r, _) = t.mv(b, RIGHT);
        assert_eq!(r, from([[0, 0, 4, 4], [0, 0, 0, 2], [0, 0, 8, 8], [2, 4, 8, 16]]));
        let (u, su) = t.mv(b, UP);
        assert_eq!(u, from([[2, 2, 8, 2], [4, 4, 8, 8], [2, 0, 0, 16], [0, 0, 0, 0]]));
        assert_eq!(su, 8);
        let (d, _) = t.mv(b, DOWN);
        assert_eq!(d, from([[0, 0, 0, 0], [2, 0, 0, 2], [4, 2, 8, 8], [2, 4, 8, 16]]));
        assert_eq!(count_empty(b), 5);
        assert_eq!(transpose(transpose(b)), b);
    }
}

/// True if some move would merge two 32768 tiles (exponent 15) into a 65536. The move tables saturate at 15,
/// so this is checked separately: reaching this board counts as reaching 65536.
pub fn can_make_65536(b: Board) -> bool {
    let t = transpose(b);
    for x in [b, t] {
        for r in 0..4 {
            let row = (x >> (16 * r)) & 0xFFFF;
            let mut prev = 0u64;
            for c in 0..4 {
                let e = (row >> (4 * c)) & 0xF;
                if e == 0 { continue; }
                if e == 15 && prev == 15 { return true; }
                prev = e;
            }
        }
    }
    false
}
