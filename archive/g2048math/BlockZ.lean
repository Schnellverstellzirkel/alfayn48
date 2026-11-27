/-!
BlockZ.lean: the block form of a masked-table layer reads the same mask as the old sparse form (MATH.md Lemma 147;
data agent, 2026-11-21; src/blkl.rs `write_sparse_z`, `ZLayer::read`; src/repr_zread.rs `BlockZ::read`;
src/bin/repr_zconv.rs).

Model. A layer is a list mk of 4-bit masks (0 = no advice), one per state. The bit of state t is set when mk[t] is
not 0 (and is 0 past the end: the writer pads the last byte with zeros). A byte of the bitmap is the list of its 8
bits, low bit first. Rust's count_ones is the number of set bits of a byte, and `byte & ((1 << m) - 1)` keeps its m
low bits (the list take m). Nibbles are packed two per byte, low first (`a | b << 4` = a + 16 b for a, b < 16), and
`(byte >> 4 * (k & 1)) & 15` is (byte / 16^(k % 2)) % 16. The zstd round trip is not modelled: the converter asserts
it frame by frame.

Old read (ZLayer::read): the bit of i, then k = cnt[i / 4096] + the popcount of the bitmap bytes from the start of the
block of i to the byte of i + the popcount of the low i mod 8 bits of that byte, then nibble k of the nibble stream.
New read (BlockZ::read): q = i / 4096, r = i mod 4096; the bit r of the block's bitmap, before = the popcount of the
block's bytes before byte r / 8 + the low r mod 8 bits of that byte, then nibble `before` of the block's nibbles,
which sit after the bl bytes of the bitmap in the frame.

What it certifies (`old_read_eq`, `new_read_eq`, `conv_nibbles`, `frame_read`): for every layer whose masks are
below 16 and every state index i, both reads return mk[i] (0 past the end), and the converter's nibbles of block q,
taken from the global nibble stream from position cnt[q], are exactly the masks of the set states of block q.
Core Lean only.
-/

def bit (mk : List Nat) (t : Nat) : Bool := mk.getD t 0 != 0

def NZ (l : List Nat) : List Nat := l.filter (· != 0)
def nzc (l : List Nat) : Nat := (NZ l).length

/-- the set states in [a, b) -/
def countR (mk : List Nat) (a b : Nat) : Nat := ((List.range' a (b - a)).filter (bit mk)).length

def byte (mk : List Nat) (j : Nat) : List Bool := (List.range' (8 * j) 8).map (bit mk)
def popcnt (l : List Bool) : Nat := (l.filter id).length

/-- the popcounts of the bytes a, a + 1, ..., a + n - 1 -/
def bsum (mk : List Nat) (a n : Nat) : Nat := ((List.range' a n).map (fun j => popcnt (byte mk j))).sum

/-- nibbles two per byte, low first -/
def packN : List Nat → List Nat
  | [] => []
  | [a] => [a]
  | a :: b :: t => (a + 16 * b) :: packN t

def nibAt (P : List Nat) (k : Nat) : Nat := ((packN P).getD (k / 2) 0 / 16 ^ (k % 2)) % 16

/-! The pieces. -/

theorem nibAt_eq : ∀ (P : List Nat), (∀ x ∈ P, x < 16) → ∀ k, nibAt P k = P.getD k 0
  | [], _, k => by simp [nibAt, packN]
  | [a], h, k => by
    have ha := h a (by simp)
    unfold nibAt; simp only [packN]
    match k with
    | 0 => simp <;> omega
    | 1 => simp <;> omega
    | k + 2 => simp
  | a :: b :: t, h, k => by
    have ha := h a (by simp); have hb := h b (by simp)
    have ih := nibAt_eq t (fun x hx => h x (by simp [hx]))
    unfold nibAt at ih ⊢; simp only [packN]
    match k with
    | 0 => simp <;> omega
    | 1 => simp <;> omega
    | k + 2 =>
      have e1 : (k + 2) / 2 = k / 2 + 1 := by omega
      have e2 : (k + 2) % 2 = k % 2 := by omega
      rw [e1, e2]; simp only [List.getD_cons_succ]; rw [ih k]; try simp

theorem NZ_append (l1 l2 : List Nat) : NZ (l1 ++ l2) = NZ l1 ++ NZ l2 := by simp [NZ, List.filter_append]

/-- the key step: the rank of a set state among the set states picks its own mask -/
theorem key : ∀ (l : List Nat) (i : Nat), l.getD i 0 ≠ 0 → (NZ l).getD (nzc (l.take i)) 0 = l.getD i 0
  | [], i, h => by simp at h
  | x :: t, 0, h => by
    simp at h; simp [NZ, nzc, h]
  | x :: t, i + 1, h => by
    have ih := key t i (by simpa using h)
    by_cases hx : x = 0
    · simp [NZ, nzc, hx] at ih ⊢; exact ih
    · simp [NZ, nzc, hx] at ih ⊢; exact ih

theorem countR_succ (mk : List Nat) (a n : Nat) :
    countR mk a (a + (n + 1)) = (if bit mk a then 1 else 0) + countR mk (a + 1) (a + 1 + n) := by
  unfold countR
  rw [show a + (n + 1) - a = n + 1 by omega, show a + 1 + n - (a + 1) = n by omega, List.range'_succ]
  by_cases h : bit mk a <;> simp [h, List.filter_cons] <;> omega

theorem countR_zero (mk : List Nat) (a : Nat) : countR mk a a = 0 := by simp [countR]

/-- the set states in [a, a + n) are the nonzero masks of the n masks from a -/
theorem countR_nzc : ∀ (n : Nat) (mk : List Nat) (a : Nat), countR mk a (a + n) = nzc ((mk.drop a).take n)
  | 0, mk, a => by simp [countR, nzc, NZ]
  | n + 1, mk, a => by
    rw [countR_succ, countR_nzc n mk (a + 1)]
    cases h : mk.drop a with
    | nil =>
      have hl : mk.length ≤ a := List.drop_eq_nil_iff.mp h
      have hb : bit mk a = false := by simp [bit, List.getD_eq_getElem?_getD, List.getElem?_eq_none hl]
      have hd : mk.drop (a + 1) = [] := List.drop_eq_nil_iff.mpr (by omega)
      simp [hb, hd, nzc, NZ]
    | cons x rest =>
      have hd : mk.drop (a + 1) = rest := by
        rw [← List.drop_drop, h]; rfl
      have hx : mk.getD a 0 = x := by
        have : (mk.drop a).getD 0 0 = mk.getD a 0 := by simp [List.getD_eq_getElem?_getD]
        rw [← this, h]; rfl
      have hbx : bit mk a = (x != 0) := by unfold bit; rw [hx]
      rw [hd, hbx]
      by_cases hx0 : x = 0
      · simp [hx0, nzc, NZ]
      · simp [hx0, nzc, NZ]; omega

theorem countR_add (mk : List Nat) (a b c : Nat) (hab : a ≤ b) (hbc : b ≤ c) :
    countR mk a b + countR mk b c = countR mk a c := by
  unfold countR
  have e : List.range' a (c - a) = List.range' a (b - a) ++ List.range' b (c - b) := by
    have h := (List.range'_append_1 (s := a) (m := b - a) (n := c - b))
    rw [show a + (b - a) = b by omega, show b - a + (c - b) = c - a by omega] at h
    exact h.symm
  rw [e, List.filter_append, List.length_append]

theorem take_range' : ∀ (s n m : Nat), (List.range' s n).take m = List.range' s (min m n)
  | s, 0, m => by simp
  | s, n + 1, 0 => by simp
  | s, n + 1, m + 1 => by
    rw [List.range'_succ, List.take_succ_cons, take_range' (s + 1) n m]
    rw [show min (m + 1) (n + 1) = min m n + 1 by omega, List.range'_succ]

theorem popcnt_take (mk : List Nat) (j m : Nat) (hm : m ≤ 8) :
    popcnt ((byte mk j).take m) = countR mk (8 * j) (8 * j + m) := by
  unfold popcnt byte countR
  rw [← List.map_take, take_range', show min m 8 = m by omega, show 8 * j + m - 8 * j = m by omega]
  simp [List.filter_map, Function.comp_def]

theorem popcnt_byte (mk : List Nat) (j : Nat) : popcnt (byte mk j) = countR mk (8 * j) (8 * j + 8) := by
  have := popcnt_take mk j 8 (by omega)
  rw [← this, List.take_of_length_le (by simp [byte])]

theorem bsum_eq : ∀ (n : Nat) (mk : List Nat) (a : Nat), bsum mk a n = countR mk (8 * a) (8 * (a + n))
  | 0, mk, a => by simp [bsum, countR_zero]
  | n + 1, mk, a => by
    have ih := bsum_eq n mk (a + 1)
    unfold bsum at ih ⊢
    rw [List.range'_succ, List.map_cons, List.sum_cons, ih, popcnt_byte,
      show 8 * (a + 1) = 8 * a + 8 by omega, show 8 * (a + 1 + n) = 8 * (a + (n + 1)) by omega]
    exact countR_add mk _ _ _ (by omega) (by omega)

theorem byte_bit (mk : List Nat) (i : Nat) : (byte mk (i / 8)).getD (i % 8) false = bit mk i := by
  unfold byte
  rw [List.getD_eq_getElem?_getD, List.getElem?_map, List.getElem?_range' (by omega)]
  simp; congr 1; omega

/-! The two reads. -/

/-- cnt[q] of write_sparse_z: the states with advice before the block q -/
def cntq (mk : List Nat) (q : Nat) : Nat := nzc (mk.take (4096 * q))

/-- ZLayer::read: inside one 16 KB chunk the block start and the byte of i differ by i / 8 - 512 (i / 4096) bytes -/
def oldRead (mk : List Nat) (i : Nat) : Nat :=
  if (byte mk (i / 8)).getD (i % 8) false then
    nibAt (NZ mk) (cntq mk (i / 4096) + bsum mk (512 * (i / 4096)) (i / 8 - 512 * (i / 4096))
      + popcnt ((byte mk (i / 8)).take (i % 8)))
  else 0

/-- the masks of block q -/
def blockList (mk : List Nat) (q : Nat) : List Nat := (mk.drop (4096 * q)).take 4096

/-- BlockZ::read, with the frame's nibbles as the converter builds them (`conv_nibbles`) -/
def newRead (mk : List Nat) (i : Nat) : Nat :=
  if (byte mk (512 * (i / 4096) + i % 4096 / 8)).getD (i % 4096 % 8) false then
    nibAt (NZ (blockList mk (i / 4096)))
      (bsum mk (512 * (i / 4096)) (i % 4096 / 8) + popcnt ((byte mk (512 * (i / 4096) + i % 4096 / 8)).take (i % 4096 % 8)))
  else 0

theorem chunk_offsets (i : Nat) : (i / 8) % 16384 - (512 * (i / 4096)) % 16384 = i / 8 - 512 * (i / 4096) := by omega

theorem bit_ne (mk : List Nat) (i : Nat) (h : bit mk i = true) : mk.getD i 0 ≠ 0 := by
  simp [bit] at h; exact h

theorem not_bit (mk : List Nat) (i : Nat) (h : ¬ bit mk i = true) : mk.getD i 0 = 0 := by
  simp [bit] at h; exact h

theorem old_read_eq (mk : List Nat) (hm : ∀ x ∈ mk, x < 16) (i : Nat) : oldRead mk i = mk.getD i 0 := by
  unfold oldRead
  rw [byte_bit]
  by_cases hb : bit mk i = true
  · rw [if_pos hb, nibAt_eq (NZ mk) (fun x hx => hm x (by unfold NZ at hx; exact (List.mem_filter.mp hx).1))]
    have h1 := bsum_eq (i / 8 - 512 * (i / 4096)) mk (512 * (i / 4096))
    have h2 := popcnt_take mk (i / 8) (i % 8) (by omega)
    have h3 : 8 * (i / 8) + i % 8 = i := by omega
    have h4 : 8 * (512 * (i / 4096) + (i / 8 - 512 * (i / 4096))) = 8 * (i / 8) := by omega
    rw [h1, h2, h4, h3, Nat.add_assoc, countR_add mk _ _ _ (by omega) (by omega)]
    have h5 := countR_nzc (4096 * (i / 4096)) mk 0
    have h6 := countR_nzc i mk 0
    simp only [Nat.zero_add, List.drop_zero] at h5 h6
    unfold cntq
    rw [← h5, show 8 * (512 * (i / 4096)) = 4096 * (i / 4096) by omega,
      countR_add mk _ _ _ (by omega) (by omega), h6]
    exact key mk i (bit_ne mk i hb)
  · rw [if_neg hb]; exact (not_bit mk i hb).symm

theorem new_read_eq (mk : List Nat) (hm : ∀ x ∈ mk, x < 16) (i : Nat) : newRead mk i = mk.getD i 0 := by
  unfold newRead
  have hq : 8 * (512 * (i / 4096) + i % 4096 / 8) + i % 4096 % 8 = i := by omega
  have hbit : (byte mk (512 * (i / 4096) + i % 4096 / 8)).getD (i % 4096 % 8) false = bit mk i := by
    have := byte_bit mk i
    rw [show i / 8 = 512 * (i / 4096) + i % 4096 / 8 by omega, show i % 8 = i % 4096 % 8 by omega] at this
    exact this
  rw [hbit]
  by_cases hb : bit mk i = true
  · rw [if_pos hb, nibAt_eq (NZ (blockList mk (i / 4096))) (fun x hx => hm x (by unfold NZ blockList at hx; exact List.mem_of_mem_drop (List.mem_of_mem_take (List.mem_filter.mp hx).1)))]
    have h1 := bsum_eq (i % 4096 / 8) mk (512 * (i / 4096))
    have h2 := popcnt_take mk (512 * (i / 4096) + i % 4096 / 8) (i % 4096 % 8) (by omega)
    rw [h1, h2, hq, show 8 * (512 * (i / 4096) + i % 4096 / 8) = 8 * (512 * (i / 4096) + i % 4096 / 8) from rfl,
      countR_add mk _ _ _ (by omega) (by omega)]
    have h5 := countR_nzc (i % 4096) mk (4096 * (i / 4096))
    rw [show 4096 * (i / 4096) + i % 4096 = i by omega] at h5
    rw [show 8 * (512 * (i / 4096)) = 4096 * (i / 4096) by omega, h5]
    have hk := key (blockList mk (i / 4096)) (i % 4096)
    have hg : (blockList mk (i / 4096)).getD (i % 4096) 0 = mk.getD i 0 := by
      unfold blockList
      simp only [List.getD_eq_getElem?_getD, List.getElem?_take, List.getElem?_drop]
      rw [if_pos (by omega), show 4096 * (i / 4096) + i % 4096 = i by omega]
    have ht : (blockList mk (i / 4096)).take (i % 4096) = (mk.drop (4096 * (i / 4096))).take (i % 4096) := by
      unfold blockList; rw [List.take_take, show min (i % 4096) 4096 = i % 4096 by omega]
    rw [← ht, ← hg]
    exact hk (by rw [hg]; exact bit_ne mk i hb)
  · rw [if_neg hb]; exact (not_bit mk i hb).symm

/-- the converter: the nibbles of block q, read from the global nibble stream from position cnt[q], are the masks of
the set states of block q -/
theorem conv_nibbles (mk : List Nat) (q : Nat) :
    ((NZ mk).drop (cntq mk q)).take (nzc (blockList mk q)) = NZ (blockList mk q) := by
  have hN : NZ mk = NZ (mk.take (4096 * q)) ++ (NZ (blockList mk q) ++ NZ ((mk.drop (4096 * q)).drop 4096)) := by
    rw [← NZ_append, ← NZ_append]; congr 1; unfold blockList; rw [List.take_append_drop, List.take_append_drop]
  unfold cntq nzc
  rw [hN, List.drop_left, List.take_left]

/-- the frame: the nibbles start right after the bl bytes of the block's bitmap -/
theorem frame_read (Bq P : List Nat) (p : Nat) : (Bq ++ P).getD (Bq.length + p) 0 = P.getD p 0 := by
  simp [List.getD_eq_getElem?_getD, List.getElem?_append_right]

#print axioms old_read_eq
#print axioms new_read_eq
#print axioms conv_nibbles
#print axioms frame_read
