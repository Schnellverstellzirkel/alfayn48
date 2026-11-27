import Corner
/-!
RowEnd.lean: a full edge row without a pair only grows in place (THEORY 9.96, journal 2026-11-25).

What it certifies. Tech A's failure study of the base trace: 547 of 951 losses die holding 16384 8192 4096 2048 1024 512,
and the arrival shape decides a lot. Shape 1 (2048 on the row end r0c3, 1024 512 under the row) wins 85.4%; shape 2
(512 on r0c3, 1024 2048 on r1c1 r1c2) wins 76.0%; shape 3 (a 2 on r0c3, the 2048 on r2c3) wins 57.9%. Both bad shapes
come from one move at the 31744 stage: a Down that merges a pair in column 3 and drops the 2048 from r0c3 to r1c3,
after which a spawn lands on r0c3 (tech A, drop23.txt). This file proves on the real 4x4 board why that spawn is
permanent. Let the edge row (cells 0 to 3) be full with no two equal neighbours, as 16384 8192 4096 s is. Then
1. a move left or right leaves the row as it is (`left_row`, `right_row`);
2. a move up leaves each cell of the row as it is or doubles it (`up_row`); a cell doubles only by merging with the
   first tile below it in its column;
3. a spawn never lands in the row (it is full);
4. so along any game of left, right and up moves and spawns in which the row stays full without a pair (that is,
   before the cascade into the row starts), every cell k of the row holds its first tile times a power of two
   (`row_doubles`). The tile s on the row end never leaves, never shrinks and is never replaced: no other tile ever
   stands on r0c3. The 2048 that the Down dropped can come back only by merging into s once s has grown to 2048 in
   place, one doubling at a time, each from a tile of the same value on r1c3. And the 4096 on r0c2 can then be
   doubled only from r1c2, so the chain has to turn down at column 2 (shape 2 does exactly that).
Only a move down can free the row end, and a move down also drops the 16384 unless column 0 is full. That is why the
wins from shapes 2 and 3 in the trace all go through a late Down that takes the 16384 out of its corner.
Core Lean only.
-/

/-- the edge row (cells 0 to 3) is full and has no two equal neighbours -/
def RowFull (b : List Nat) : Prop :=
  g b 0 ≠ 0 ∧ g b 1 ≠ 0 ∧ g b 2 ≠ 0 ∧ g b 3 ≠ 0 ∧ g b 0 ≠ g b 1 ∧ g b 1 ≠ g b 2 ∧ g b 2 ≠ g b 3

/-- a full line of four without a pair does not move -/
theorem slide_full (a b c d : Nat) (ha : a ≠ 0) (hb : b ≠ 0) (hc : c ≠ 0) (hd : d ≠ 0)
    (h1 : a ≠ b) (h2 : b ≠ c) (h3 : c ≠ d) : slide [a, b, c, d] = [a, b, c, d] := by
  have hcp : compress [a, b, c, d] = [a, b, c, d] := by simp [compress, ha, hb, hc, hd]
  have hm : merge [a, b, c, d] = [a, b, c, d] := by simp [merge, h1, h2, h3]
  simp only [slide, hcp, hm, List.length_cons, List.length_nil]
  rfl

/-- the front of a line with a tile at the front is that tile or its double -/
theorem front_two (a b c d : Nat) (ha : a ≠ 0) :
    g (slide [a, b, c, d]) 0 = a ∨ g (slide [a, b, c, d]) 0 = a + a := by
  have hc : compress [a, b, c, d] = a :: compress [b, c, d] := by simp [compress, ha]
  have hm : ∀ t : List Nat, g (merge (a :: t) ++ List.replicate (4 - (merge (a :: t)).length) 0) 0 = a ∨
      g (merge (a :: t) ++ List.replicate (4 - (merge (a :: t)).length) 0) 0 = a + a := by
    intro t
    match t with
    | [] => simp [merge, g]
    | y :: t' =>
      by_cases hy : a = y
      · subst hy; simp [merge, g]
      · simp [merge, hy, g]
  simp only [slide, hc, List.length_cons, List.length_nil]
  exact hm _

theorem left_row (b : List Nat) (hb : b.length = 16) (h : RowFull b) :
    ∀ k, k < 4 → g (mv 0 b) k = g b k := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    obtain ⟨h0, h1, h2, h3, e1, e2, e3⟩ := h
    simp only [g, List.getD_cons_zero, List.getD_cons_succ] at h0 h1 h2 h3 e1 e2 e3
    have s := slide_full a0 a1 a2 a3 h0 h1 h2 h3 e1 e2 e3
    intro k hk
    have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl <;> simp [mv, mvL, g, s]

theorem right_row (b : List Nat) (hb : b.length = 16) (h : RowFull b) :
    ∀ k, k < 4 → g (mv 1 b) k = g b k := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    obtain ⟨h0, h1, h2, h3, e1, e2, e3⟩ := h
    simp only [g, List.getD_cons_zero, List.getD_cons_succ] at h0 h1 h2 h3 e1 e2 e3
    have s := slide_full a3 a2 a1 a0 h3 h2 h1 h0 (Ne.symm e3) (Ne.symm e2) (Ne.symm e1)
    intro k hk
    have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl <;> simp [mv, mvR, g, s]

theorem up_row (b : List Nat) (hb : b.length = 16) (h : RowFull b) :
    ∀ k, k < 4 → g (mv 2 b) k = g b k ∨ g (mv 2 b) k = g b k + g b k := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    obtain ⟨h0, h1, h2, h3, _, _, _⟩ := h
    simp only [g, List.getD_cons_zero, List.getD_cons_succ] at h0 h1 h2 h3
    intro k hk
    have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl
    · have := front_two a0 a4 a8 a12 h0; simp only [mv, mvU, g, List.getD_cons_zero] at this ⊢; exact this
    · have := front_two a1 a5 a9 a13 h1; simp only [mv, mvU, g, List.getD_cons_zero, List.getD_cons_succ] at this ⊢; exact this
    · have := front_two a2 a6 a10 a14 h2; simp only [mv, mvU, g, List.getD_cons_zero, List.getD_cons_succ] at this ⊢; exact this
    · have := front_two a3 a7 a11 a15 h3; simp only [mv, mvU, g, List.getD_cons_zero, List.getD_cons_succ] at this ⊢; exact this

/-- one move left, right or up: each cell of the row keeps its tile times 1 or 2 -/
theorem move_row (b : List Nat) (hb : b.length = 16) (h : RowFull b) (d : Nat) (hd : d = 0 ∨ d = 1 ∨ d = 2) :
    ∀ k, k < 4 → ∃ n, g (mv d b) k = g b k * 2 ^ n := by
  intro k hk
  rcases hd with rfl | rfl | rfl
  · exact ⟨0, by rw [left_row b hb h k hk]; simp⟩
  · exact ⟨0, by rw [right_row b hb h k hk]; simp⟩
  · rcases up_row b hb h k hk with e | e
    · exact ⟨0, by rw [e]; simp⟩
    · exact ⟨1, by rw [e]; omega⟩

/-- every board of the game keeps the row full without a pair -/
def AllFull : List Nat → List (Nat × Nat × Nat) → Prop
  | b, [] => RowFull b
  | b, st :: l => RowFull b ∧ AllFull (turn b st) l

/-- one turn (a move left, right or up, then a spawn on an empty cell): each cell of the row keeps its tile times a
power of two; the spawn cannot land in the row because the row stays full -/
theorem turn_row (b : List Nat) (hb : b.length = 16) (h : RowFull b) (st : Nat × Nat × Nat)
    (hd : st.1 = 0 ∨ st.1 = 1 ∨ st.1 = 2) : ∀ k, k < 4 → ∃ n, g (turn b st) k = g b k * 2 ^ n := by
  intro k hk
  obtain ⟨n, hn⟩ := move_row b hb h st.1 hd k hk
  have hk0 : g b k ≠ 0 := by
    obtain ⟨h0, h1, h2, h3, _⟩ := h
    have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl <;> assumption
  refine ⟨n, ?_⟩
  unfold turn; split
  · rename_i hj
    have hne : st.2.1 ≠ k := by
      intro e; rw [e, hn] at hj
      have : 0 < 2 ^ n := Nat.two_pow_pos n
      have : 0 < g b k := Nat.pos_of_ne_zero hk0
      have := Nat.mul_pos ‹0 < g b k› ‹0 < 2 ^ n›
      omega
    simp only [g, getD_set_ne _ _ _ _ hne]; simp only [g] at hn; exact hn
  · exact hn

/-- Along any game of left, right and up moves and spawns that keeps the row full without a pair, each cell of the
row holds its first tile times a power of two. In particular the tile on the row end is never replaced. -/
theorem row_doubles : ∀ (steps : List (Nat × Nat × Nat)) (b : List Nat), b.length = 16 →
    (∀ st ∈ steps, st.1 = 0 ∨ st.1 = 1 ∨ st.1 = 2) → AllFull b steps →
    ∀ k, k < 4 → ∃ n, g (play b steps) k = g b k * 2 ^ n
  | [], _, _, _, _ => fun k _ => ⟨0, by simp [play]⟩
  | st :: l, b, hb, hd, h => by
    intro k hk
    obtain ⟨hf, hl⟩ := h
    obtain ⟨m, hm⟩ := turn_row b hb hf st (hd st (by simp)) k hk
    obtain ⟨n, hn⟩ := row_doubles l (turn b st) (turn_length b hb st) (fun x hx => hd x (by simp [hx])) hl k hk
    refine ⟨m + n, ?_⟩
    simp only [play]; rw [hn, hm, Nat.pow_add, Nat.mul_assoc]

/-- The row end holds a tile 2 after the drop: it is never 0 and never any tile but 2 times a power of two. -/
theorem row_end_kept (steps : List (Nat × Nat × Nat)) (b : List Nat) (hb : b.length = 16)
    (hd : ∀ st ∈ steps, st.1 = 0 ∨ st.1 = 1 ∨ st.1 = 2) (h : AllFull b steps) :
    ∃ n, g (play b steps) 3 = g b 3 * 2 ^ n := row_doubles steps b hb hd h 3 (by decide)

-- the drop of game 93 (tech A): 16384 8192 4096 2048 / 512 256 128 64 / 8 16 32 4 / 2 2 4 4. Down drops the 2048,
-- the only empty cell left is the row end, so the spawn lands there; then up, left and right leave the 2 where it is.
#eval mv 3 [16384, 8192, 4096, 2048, 512, 256, 128, 64, 8, 16, 32, 4, 2, 2, 4, 4]
#eval play [16384, 8192, 4096, 2, 512, 256, 128, 2048, 8, 16, 32, 64, 2, 2, 4, 8] [(2, 15, 2), (0, 14, 2), (1, 12, 4)]

#print axioms row_doubles
#print axioms row_end_kept
