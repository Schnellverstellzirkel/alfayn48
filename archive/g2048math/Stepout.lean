import Corner
import Symm
/-!
Stepout.lean: when the 16384 can come back to its corner after a down move (MATH.md Lemma 142; journal 2026-11-21,
networks agent 12:10 and 13:42; THEORY 11.20).

Setting. The board of Survive.lean, turned so that the 16384 (value B) sits in the corner, cell 0, with the chain
along the top row. The corner column is column 0: cells 0, 4, 8, 12, rows 0 to 3. A down move that changes column 0
puts the 16384 at some row j of column 0 with j at least 1. All facts below hold while the tile sum is below 2B
(32768 for B = 16384): then the board holds only one tile of value B. Near the 32768 merge the tile sum is about
32,350, so this is the case on the boards of the journal.

What it certifies.
1. Blocked for good (`blocked_game`). Say the corner column holds a tile above the 16384 (a spawn in a cell the down
   move emptied does this). Then along any sequence of left, up and down moves and spawns, in any order and of any
   length, there is still a tile above the 16384 in the corner column, so the 16384 never reaches the corner
   (`never_back`). Only a right move can clear the column.
2. A right move never brings anything into the corner column (`right_col`): each cell of column 0 keeps its tile
   or becomes empty. So a right move cannot put the 16384 in the corner either, and to clear a blocking tile the
   right move must change that tile's row.
3. The next move (`next_back`). With the 16384 at row j of column 0 (j at least 1), the 16384 is in the corner after
   the next move exactly when that move is up and the cells above it in column 0 are empty.
So the 16384 is back in the corner after one move only if the spawn after the down move missed the cells it left
and the player then plays up. With m such cells among e empty cells, that spawn misses them with probability
1 - m/e (the spawn rule, not a theorem here). Once a spawn hits them, the return needs a right move that empties
every blocking cell, and a right move shifts the rows above the 16384, the chain row included. Core Lean only.
-/

/-! List facts for the move of Move.lean (values, 0 = empty). -/

theorem mcc (a b : Nat) (t : List Nat) :
    merge (a :: b :: t) = if a = b then (a + b) :: merge t else a :: merge (b :: t) := by
  rw [merge]

theorem merge_split (B : Nat) : ∀ P Q : List Nat, (∀ x ∈ P, x ≠ B) → (∀ x ∈ Q, x ≠ B) →
    merge (P ++ B :: Q) = merge P ++ B :: merge Q
  | [], [], _, _ => by simp [merge]
  | [], y :: Q, _, hq => by
    have hy : B ≠ y := fun e => hq y (by simp) e.symm
    rw [List.nil_append, mcc, if_neg hy]; simp [merge]
  | [x], Q, hp, hq => by
    have hx : x ≠ B := hp x (by simp)
    have h0 := merge_split B [] Q (by simp) hq
    simp only [List.nil_append] at h0
    rw [List.singleton_append, mcc, if_neg hx, h0]; simp [merge]
  | x :: y :: P, Q, hp, hq => by
    have hyp : ∀ z ∈ y :: P, z ≠ B := fun z hz => hp z (List.mem_cons_of_mem x hz)
    have hP : ∀ z ∈ P, z ≠ B := fun z hz => hp z (by simp [hz])
    rw [List.cons_append, List.cons_append]
    by_cases hxy : x = y
    · rw [mcc, mcc, if_pos hxy, if_pos hxy, merge_split B P Q hP hq]; simp
    · have ih := merge_split B (y :: P) Q hyp hq
      rw [List.cons_append] at ih
      rw [mcc, mcc, if_neg hxy, if_neg hxy, ih]; simp
termination_by P => P.length

theorem compress_split (B : Nat) (hB : B ≠ 0) (L1 L2 : List Nat) :
    compress (L1 ++ B :: L2) = compress L1 ++ B :: compress L2 := by
  simp [compress, List.filter_append, hB]

theorem mem_compress (L : List Nat) (x : Nat) (h : x ∈ compress L) : x ∈ L := by
  simp [compress] at h; exact h.1

theorem compress_ne (L : List Nat) (h : ∃ x ∈ L, x ≠ 0) : compress L ≠ [] := by
  obtain ⟨x, hx, h0⟩ := h
  intro e
  have : x ∈ compress L := by simp [compress]; exact ⟨hx, h0⟩
  rw [e] at this; simp at this

theorem merge_ne : ∀ l : List Nat, l ≠ [] → merge l ≠ []
  | [], h => absurd rfl h
  | [a], _ => by simp [merge]
  | a :: b :: t, _ => by
    by_cases hab : a = b
    · rw [merge, if_pos hab]; simp
    · rw [merge, if_neg hab]; simp

theorem getD_app_len (A R : List Nat) (x : Nat) : (A ++ x :: R).getD A.length 0 = x := by
  induction A with
  | nil => rfl
  | cons a A ih => simpa using ih

theorem getD_app_lt (A R : List Nat) (k : Nat) (h : k < A.length) : (A ++ R).getD k 0 = A.getD k 0 := by
  simp [List.getD_eq_getElem?_getD, List.getElem?_append_left h]

theorem getD_le_sum : ∀ (l : List Nat) (k : Nat), l.getD k 0 ≤ l.sum
  | [], k => by simp
  | x :: t, 0 => by simp
  | x :: t, k + 1 => by have := getD_le_sum t k; simp only [List.getD_cons_succ, List.sum_cons]; omega

/-- two different cells hold at most the sum of the line -/
theorem two_le_sum : ∀ (l : List Nat) (p q : Nat), p ≠ q → l.getD p 0 + l.getD q 0 ≤ l.sum
  | [], p, q, _ => by simp
  | x :: t, 0, 0, h => absurd rfl h
  | x :: t, 0, q + 1, _ => by
    have := getD_le_sum t q; simp only [List.getD_cons_succ, List.getD_cons_zero, List.sum_cons]; omega
  | x :: t, p + 1, 0, _ => by
    have := getD_le_sum t p; simp only [List.getD_cons_succ, List.getD_cons_zero, List.sum_cons]; omega
  | x :: t, p + 1, q + 1, h => by
    have := two_le_sum t p q (by omega); simp only [List.getD_cons_succ, List.sum_cons]; omega

/-- the slide of a line that holds the tile B once: B sits right after the merged part before it -/
theorem slide_split (B : Nat) (hB : B ≠ 0) (L1 L2 : List Nat) (h1 : ∀ x ∈ L1, x ≠ B) (h2 : ∀ x ∈ L2, x ≠ B) :
    slide (L1 ++ B :: L2) = merge (compress L1) ++ B :: (merge (compress L2)
      ++ List.replicate ((L1 ++ B :: L2).length - (merge (compress L1) ++ B :: merge (compress L2)).length) 0) := by
  have e := merge_split B (compress L1) (compress L2) (fun x hx => h1 x (mem_compress _ _ hx))
    (fun x hx => h2 x (mem_compress _ _ hx))
  show merge (compress _) ++ _ = _
  rw [compress_split B hB, e]; simp

theorem merge_len' : ∀ l : List Nat, (merge l).length ≤ l.length := merge_length

/-! The three facts about the slide that the board needs. -/

theorem up_line (B : Nat) (hB : B ≠ 0) (L1 L2 : List Nat) (h1 : ∀ x ∈ L1, x ≠ B) (h2 : ∀ x ∈ L2, x ≠ B)
    (hne : ∃ x ∈ L1, x ≠ 0) (hl : L1.length + L2.length = 3) :
    ∃ i j, i < j ∧ j < 4 ∧ g (slide (L1 ++ B :: L2)) i ≠ 0 ∧ g (slide (L1 ++ B :: L2)) j = B := by
  rw [slide_split B hB L1 L2 h1 h2]
  have hm := merge_ne _ (compress_ne L1 hne)
  have hlen : (merge (compress L1)).length ≤ L1.length :=
    Nat.le_trans (merge_len' _) (compress_length L1)
  obtain ⟨y, ys, hy⟩ := List.exists_cons_of_ne_nil hm
  have hy0 : y ≠ 0 := merge_pos _ (compress_pos L1) y (by rw [hy]; simp)
  refine ⟨0, (merge (compress L1)).length, ?_, by omega, ?_, ?_⟩
  · rw [hy]; simp
  · simp only [g]; rw [hy]; simpa using hy0
  · simp only [g]; exact getD_app_len _ _ _

theorem down_line (B : Nat) (hB : B ≠ 0) (L1 L2 : List Nat) (h1 : ∀ x ∈ L1, x ≠ B) (h2 : ∀ x ∈ L2, x ≠ B)
    (hne : ∃ x ∈ L2, x ≠ 0) (hl : L1.length + L2.length = 3) :
    ∃ p q, p < q ∧ q < 4 ∧ g (slide (L1 ++ B :: L2)) p = B ∧ g (slide (L1 ++ B :: L2)) q ≠ 0 := by
  rw [slide_split B hB L1 L2 h1 h2]
  have hm := merge_ne _ (compress_ne L2 hne)
  have hlen1 : (merge (compress L1)).length ≤ L1.length :=
    Nat.le_trans (merge_len' _) (compress_length L1)
  have hlen2 : (merge (compress L2)).length ≤ L2.length :=
    Nat.le_trans (merge_len' _) (compress_length L2)
  obtain ⟨y, ys, hy⟩ := List.exists_cons_of_ne_nil hm
  have hy0 : y ≠ 0 := merge_pos _ (compress_pos L2) y (by rw [hy]; simp)
  have hpos : 1 ≤ (merge (compress L2)).length := by rw [hy]; simp
  refine ⟨(merge (compress L1)).length, (merge (compress L1)).length + 1, by omega, by omega, ?_, ?_⟩
  · simp only [g]; exact getD_app_len _ _ _
  · simp only [g]
    have : (merge (compress L1) ++ B :: (merge (compress L2) ++ List.replicate
        ((L1 ++ B :: L2).length - (merge (compress L1) ++ B :: merge (compress L2)).length) 0))
        = (merge (compress L1) ++ [B]) ++ (y :: (ys ++ List.replicate
        ((L1 ++ B :: L2).length - (merge (compress L1) ++ B :: merge (compress L2)).length) 0)) := by
      rw [hy]; simp
    rw [this]
    have hl2 : (merge (compress L1)).length + 1 = (merge (compress L1) ++ [B]).length := by simp
    rw [hl2, getD_app_len]; exact hy0

theorem front_line (B : Nat) (hB : B ≠ 0) (L2 : List Nat) (h2 : ∀ x ∈ L2, x ≠ B) :
    g (slide (B :: L2)) 0 = B := by
  have := slide_split B hB [] L2 (by simp) h2
  simp only [List.nil_append] at this
  rw [this]; simp [g, compress, merge]

theorem slide_front (l : List Nat) : g (slide l) 0 = (merge (compress l)).getD 0 0 := by
  show (merge (compress l) ++ List.replicate _ 0).getD 0 0 = _
  generalize merge (compress l) = m
  cases m with
  | nil => simp only [List.nil_append, List.length_nil, Nat.sub_zero]; generalize l.length = n; cases n <;> simp
  | cons => simp

theorem slide_zero_front (t : List Nat) : g (slide (0 :: t)) 0 = g (slide t) 0 := by
  rw [slide_front, slide_front]; simp [compress]

theorem front_nz (a : Nat) (ha : a ≠ 0) (t : List Nat) : g (slide (a :: t)) 0 ≠ 0 := by
  have hc : compress (a :: t) = a :: compress t := by simp [compress, ha]
  have hm := merge_ne (compress (a :: t)) (by rw [hc]; simp)
  obtain ⟨y, ys, hy⟩ := List.exists_cons_of_ne_nil hm
  have hy0 : y ≠ 0 := merge_pos _ (compress_pos _) y (by rw [hy]; simp)
  show (merge (compress (a :: t)) ++ _).getD 0 0 ≠ 0
  rw [hy]; simpa using hy0

/-- the far cell of a moved line of four keeps its tile or becomes empty -/
theorem far_cell (l : List Nat) (hl : l.length = 4) : g (slide l) 3 = 0 ∨ g (slide l) 3 = g l 3 := by
  have hs : slide l = merge (compress l) ++ List.replicate (l.length - (merge (compress l)).length) 0 := rfl
  have hm := merge_len' (compress l)
  have hc := compress_length l
  by_cases hlt : (merge (compress l)).length < 4
  · left
    rw [hs, hl]; simp only [g]
    rw [List.getD_eq_getElem?_getD, List.getElem?_append_right (by omega)]
    simp [List.getElem?_replicate]; split <;> rfl
  · right
    have h4 : (merge (compress l)).length = 4 := by omega
    have hc4 : (compress l).length = l.length := by omega
    have hcl : compress l = l := List.filter_eq_self.mpr (by
      intro x hx
      apply Classical.byContradiction; intro h
      have hlt := (List.length_filter_lt_length_iff_exists (p := (· != 0))).mpr ⟨x, hx, h⟩
      simp only [compress] at hc4; omega)
    -- a merge pass that keeps the length merges nothing
    have key : ∀ m : List Nat, (merge m).length = m.length → merge m = m := by
      intro m
      induction m using List.rec with
      | nil => intro; simp [merge]
      | cons a t ih => intro h; exact merge_len_eq_aux (a :: t) h
    rw [hs, key _ (by rw [h4, hcl, hl]), hcl, hl]; simp [g]
where
  merge_len_eq_aux : ∀ m : List Nat, (merge m).length = m.length → merge m = m
    | [], _ => by simp [merge]
    | [a], _ => by simp [merge]
    | a :: b :: t, h => by
      by_cases hab : a = b
      · rw [merge, if_pos hab] at h
        have := merge_length t
        simp at h; omega
      · rw [merge, if_neg hab] at h ⊢
        simp at h
        rw [merge_len_eq_aux (b :: t) (by simpa using h)]
  termination_by m => m.length

/-! The board. -/

/-- the 16384 (value B) at row j of the corner column, with a tile above it in that column -/
def Blocked (B : Nat) (b : List Nat) : Prop :=
  ∃ i j, i < j ∧ j < 4 ∧ g b (4 * i) ≠ 0 ∧ g b (4 * j) = B

def col (b : List Nat) : List Nat := [g b 0, g b 4, g b 8, g b 12]
def row (b : List Nat) (k : Nat) : List Nat := [g b (4 * k), g b (4 * k + 1), g b (4 * k + 2), g b (4 * k + 3)]

theorem g_col (b : List Nat) (k : Nat) (hk : k < 4) : g (col b) k = g b (4 * k) := by
  have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

theorem sum16 (b : List Nat) (hb : b.length = 16) :
    b.sum = g b 0 + g b 1 + g b 2 + g b 3 + g b 4 + g b 5 + g b 6 + g b 7 + g b 8 + g b 9 + g b 10 + g b 11
      + g b 12 + g b 13 + g b 14 + g b 15 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  simp [g]; omega

theorem col_sum (b : List Nat) (hb : b.length = 16) : (col b).sum ≤ b.sum := by
  rw [sum16 b hb]; simp [col]; omega

theorem row_sum (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) : (row b k).sum ≤ b.sum := by
  rw [sum16 b hb]
  have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> simp [row] <;> omega

/-- the column of the board after each move -/
theorem col_up (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) :
    g (mv 2 b) (4 * k) = g (slide (col b)) k := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

theorem col_down (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) :
    g (mv 3 b) (4 * k) = g (slide (col b).reverse) (3 - k) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

theorem col_left (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) :
    g (mv 0 b) (4 * k) = g (slide (row b k)) 0 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

theorem col_right (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) :
    g (mv 1 b) (4 * k) = g (slide (row b k).reverse) 3 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

/-- A right move never brings a tile into the corner column: each of its cells keeps its tile or becomes empty. -/
theorem right_col (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) :
    g (mv 1 b) (4 * k) = 0 ∨ g (mv 1 b) (4 * k) = g b (4 * k) := by
  rw [col_right b hb k hk]
  have h := far_cell (row b k).reverse (by simp [row])
  have e : g (row b k).reverse 3 = g b (4 * k) := rfl
  rw [e] at h; exact h

/-- with the tile sum below 2B and B on cell p, every other cell holds less than B -/
theorem others_lt (B : Nat) (l : List Nat) (hs : l.sum < 2 * B) (p q : Nat) (hp : l.getD p 0 = B) (hq : q ≠ p) :
    l.getD q 0 < B := by
  have := two_le_sum l p q (Ne.symm hq); omega

/-- a line of four with B on cell j and every other cell below B, cut at B -/
theorem cut4 (B : Nat) (l : List Nat) (hl : l.length = 4) (j : Nat) (hj : j < 4) (hB : g l j = B)
    (hu : ∀ k, k < 4 → k ≠ j → g l k < B) :
    ∃ L1 L2, l = L1 ++ B :: L2 ∧ L1.length = j ∧ L1.length + L2.length = 3 ∧
      (∀ x ∈ L1, x ≠ B) ∧ (∀ x ∈ L2, x ≠ B) ∧ (∀ k, k < j → g l k ∈ L1) ∧ (∀ k, j < k → k < 4 → g l k ∈ L2) := by
  match l, hl with
  | [x0, x1, x2, x3], _ =>
    have u0 := hu 0; have u1 := hu 1; have u2 := hu 2; have u3 := hu 3
    simp only [g, List.getD_cons_zero, List.getD_cons_succ] at hB u0 u1 u2 u3
    have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl
    · subst hB
      refine ⟨[], [x1, x2, x3], rfl, rfl, rfl, by simp, ?_, by intro k hk; omega, ?_⟩
      · intro x hx; simp at hx; rcases hx with rfl | rfl | rfl <;> omega
      · intro k h1 h2; have : k = 1 ∨ k = 2 ∨ k = 3 := by omega
        rcases this with rfl | rfl | rfl <;> simp [g]
    · subst hB
      refine ⟨[x0], [x2, x3], rfl, rfl, rfl, ?_, ?_, ?_, ?_⟩
      · intro x hx; simp at hx; subst hx; omega
      · intro x hx; simp at hx; rcases hx with rfl | rfl <;> omega
      · intro k hk; have : k = 0 := by omega
        subst this; simp [g]
      · intro k h1 h2; have : k = 2 ∨ k = 3 := by omega
        rcases this with rfl | rfl <;> simp [g]
    · subst hB
      refine ⟨[x0, x1], [x3], rfl, rfl, rfl, ?_, ?_, ?_, ?_⟩
      · intro x hx; simp at hx; rcases hx with rfl | rfl <;> omega
      · intro x hx; simp at hx; subst hx; omega
      · intro k hk; have : k = 0 ∨ k = 1 := by omega
        rcases this with rfl | rfl <;> simp [g]
      · intro k h1 h2; have : k = 3 := by omega
        subst this; simp [g]
    · subst hB
      refine ⟨[x0, x1, x2], [], rfl, rfl, rfl, ?_, by simp, ?_, by intro k h1 h2; omega⟩
      · intro x hx; simp at hx; rcases hx with rfl | rfl | rfl <;> omega
      · intro k hk; have : k = 0 ∨ k = 1 ∨ k = 2 := by omega
        rcases this with rfl | rfl | rfl <;> simp [g]

/-- the column of a blocked board, cut at the 16384 -/
theorem col_cut (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (hs : b.sum < 2 * B)
    (i j : Nat) (hij : i < j) (hj : j < 4) (hi : g b (4 * i) ≠ 0) (hjB : g b (4 * j) = B) :
    ∃ L1 L2, col b = L1 ++ B :: L2 ∧ L1.length = j ∧ L1.length + L2.length = 3 ∧
      (∀ x ∈ L1, x ≠ B) ∧ (∀ x ∈ L2, x ≠ B) ∧ (∃ x ∈ L1, x ≠ 0) := by
  have hcs := col_sum b hb
  have hu : ∀ k, k < 4 → k ≠ j → g (col b) k < B := by
    intro k hk hkj
    rw [g_col b k hk]
    exact others_lt B b hs (4 * j) (4 * k) hjB (by omega)
  obtain ⟨L1, L2, e, hl1, hl, h1, h2, hin, _⟩ :=
    cut4 B (col b) rfl j hj (by rw [g_col b j hj]; exact hjB) hu
  refine ⟨L1, L2, e, hl1, hl, h1, h2, g (col b) i, hin i hij, ?_⟩
  rw [g_col b i (by omega)]; exact hi

/-! The invariant: left, up and down keep a tile above the 16384 in the corner column. -/

theorem up_blocked (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (hs : b.sum < 2 * B)
    (h : Blocked B b) : Blocked B (mv 2 b) := by
  obtain ⟨i, j, hij, hj, hi, hjB⟩ := h
  obtain ⟨L1, L2, e, _, hl, h1, h2, hne⟩ := col_cut B hB b hb hs i j hij hj hi hjB
  obtain ⟨i', j', h', hj', hi', hjB'⟩ := up_line B hB L1 L2 h1 h2 hne hl
  refine ⟨i', j', h', hj', ?_, ?_⟩
  · rw [col_up b hb i' (by omega), e]; exact hi'
  · rw [col_up b hb j' hj', e]; exact hjB'

theorem down_blocked (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (hs : b.sum < 2 * B)
    (h : Blocked B b) : Blocked B (mv 3 b) := by
  obtain ⟨i, j, hij, hj, hi, hjB⟩ := h
  obtain ⟨L1, L2, e, _, hl, h1, h2, hne⟩ := col_cut B hB b hb hs i j hij hj hi hjB
  have er : (col b).reverse = L2.reverse ++ B :: L1.reverse := by rw [e]; simp
  obtain ⟨p, q, hpq, hq, hpB, hq0⟩ := down_line B hB L2.reverse L1.reverse
    (fun x hx => h2 x (List.mem_reverse.mp hx)) (fun x hx => h1 x (List.mem_reverse.mp hx))
    (by obtain ⟨x, hx, h0⟩ := hne; exact ⟨x, List.mem_reverse.mpr hx, h0⟩) (by simp; omega)
  refine ⟨3 - q, 3 - p, by omega, by omega, ?_, ?_⟩
  · rw [col_down b hb (3 - q) (by omega), er, (by omega : 3 - (3 - q) = q)]; exact hq0
  · rw [col_down b hb (3 - p) (by omega), er, (by omega : 3 - (3 - p) = p)]; exact hpB

theorem left_blocked (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (hs : b.sum < 2 * B)
    (h : Blocked B b) : Blocked B (mv 0 b) := by
  obtain ⟨i, j, hij, hj, hi, hjB⟩ := h
  refine ⟨i, j, hij, hj, ?_, ?_⟩
  · rw [col_left b hb i (by omega)]
    exact front_nz _ hi _
  · rw [col_left b hb j hj]
    have hrow : row b j = B :: [g b (4 * j + 1), g b (4 * j + 2), g b (4 * j + 3)] := by simp [row, hjB]
    rw [hrow]
    apply front_line B hB
    intro x hx
    simp at hx
    rcases hx with rfl | rfl | rfl
    · exact Nat.ne_of_lt (others_lt B b hs (4 * j) _ hjB (by omega))
    · exact Nat.ne_of_lt (others_lt B b hs (4 * j) _ hjB (by omega))
    · exact Nat.ne_of_lt (others_lt B b hs (4 * j) _ hjB (by omega))

theorem spawn_blocked (B : Nat) (hB : B ≠ 0) (b : List Nat) (j v : Nat) (hj : g b j = 0) (h : Blocked B b) :
    Blocked B (b.set j v) := by
  obtain ⟨i, k, hik, hk, hi, hkB⟩ := h
  have ji : j ≠ 4 * i := by intro e; subst e; exact hi hj
  have jk : j ≠ 4 * k := by intro e; subst e; rw [hj] at hkB; exact hB hkB.symm
  refine ⟨i, k, hik, hk, ?_, ?_⟩
  · simp only [g] at hi ⊢; rw [getD_set_ne _ _ _ _ ji]; exact hi
  · simp only [g] at hkB ⊢; rw [getD_set_ne _ _ _ _ jk]; exact hkB

/-! The tile sum along a game. -/

theorem slide4_sum (x0 x1 x2 x3 : Nat) :
    g (slide [x0, x1, x2, x3]) 0 + g (slide [x0, x1, x2, x3]) 1 + g (slide [x0, x1, x2, x3]) 2
      + g (slide [x0, x1, x2, x3]) 3 = x0 + x1 + x2 + x3 := by
  have h := slide_sum [x0, x1, x2, x3]
  rw [four (slide [x0, x1, x2, x3]) (by rw [slide_length]; rfl)] at h
  simp at h; omega

theorem mvL_sum (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) :
    (mvL [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]).sum
      = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15].sum := by
  have h0 := slide4_sum a0 a1 a2 a3; have h1 := slide4_sum a4 a5 a6 a7
  have h2 := slide4_sum a8 a9 a10 a11; have h3 := slide4_sum a12 a13 a14 a15
  simp only [mvL, List.sum_cons, List.sum_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  omega
theorem mvR_sum (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) :
    (mvR [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]).sum
      = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15].sum := by
  have h0 := slide4_sum a3 a2 a1 a0; have h1 := slide4_sum a7 a6 a5 a4
  have h2 := slide4_sum a11 a10 a9 a8; have h3 := slide4_sum a15 a14 a13 a12
  simp only [mvR, List.sum_cons, List.sum_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  omega
theorem mvU_sum (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) :
    (mvU [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]).sum
      = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15].sum := by
  have h0 := slide4_sum a0 a4 a8 a12; have h1 := slide4_sum a1 a5 a9 a13
  have h2 := slide4_sum a2 a6 a10 a14; have h3 := slide4_sum a3 a7 a11 a15
  simp only [mvU, List.sum_cons, List.sum_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  omega
theorem mvD_sum (a0 a1 a2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 : Nat) :
    (mvD [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15]).sum
      = [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15].sum := by
  have h0 := slide4_sum a12 a8 a4 a0; have h1 := slide4_sum a13 a9 a5 a1
  have h2 := slide4_sum a14 a10 a6 a2; have h3 := slide4_sum a15 a11 a7 a3
  simp only [mvD, List.sum_cons, List.sum_nil]
  generalize slide _ = r0 at *; generalize slide _ = r1 at *
  generalize slide _ = r2 at *; generalize slide _ = r3 at *
  omega

/-- a move keeps the tile sum -/
theorem mv_sum (d : Nat) (b : List Nat) (hb : b.length = 16) : (mv d b).sum = b.sum := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  match d with
  | 0 => exact mvL_sum _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _
  | 1 => exact mvR_sum _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _
  | 2 => exact mvU_sum _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _
  | _ + 3 => exact mvD_sum _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _

theorem set_sum : ∀ (l : List Nat) (j v : Nat), l.getD j 0 = 0 → l.sum ≤ (l.set j v).sum
  | [], _, _, _ => by simp
  | x :: t, 0, v, h => by simp at h; subst h; simp
  | x :: t, j + 1, v, h => by have := set_sum t j v (by simpa using h); simp; omega

theorem turn_sum (b : List Nat) (hb : b.length = 16) (st : Nat × Nat × Nat) : b.sum ≤ (turn b st).sum := by
  unfold turn
  split
  · rename_i hj; have := set_sum (mv st.1 b) st.2.1 st.2.2 hj; rw [mv_sum _ _ hb] at this; exact this
  · rw [mv_sum _ _ hb]; exact Nat.le_refl _

theorem play_sum : ∀ (steps : List (Nat × Nat × Nat)) (b : List Nat), b.length = 16 → b.sum ≤ (play b steps).sum
  | [], _, _ => Nat.le_refl _
  | st :: l, b, hb => Nat.le_trans (turn_sum b hb st) (play_sum l (turn b st) (turn_length b hb st))

/-- Blocked for good. Along any game of left, up and down moves (0, 2, 3) and spawns that ends below a tile sum of
2B, a tile above the 16384 in the corner column stays above it. -/
theorem blocked_game (B : Nat) (hB : B ≠ 0) : ∀ (steps : List (Nat × Nat × Nat)) (b : List Nat),
    b.length = 16 → (∀ st ∈ steps, st.1 = 0 ∨ st.1 = 2 ∨ st.1 = 3) → (play b steps).sum < 2 * B →
    Blocked B b → Blocked B (play b steps)
  | [], _, _, _, _, h => h
  | st :: l, b, hb, hd, hs, h => by
    have hsb : b.sum < 2 * B := Nat.lt_of_le_of_lt
      (Nat.le_trans (turn_sum b hb st) (play_sum l (turn b st) (turn_length b hb st))) hs
    have hm : Blocked B (mv st.1 b) := by
      rcases hd st (by simp) with e | e | e <;> rw [e]
      · exact left_blocked B hB b hb hsb h
      · exact up_blocked B hB b hb hsb h
      · exact down_blocked B hB b hb hsb h
    have ht : Blocked B (turn b st) := by
      unfold turn; split
      · rename_i hj; exact spawn_blocked B hB _ _ _ hj hm
      · exact hm
    exact blocked_game B hB l (turn b st) (turn_length b hb st) (fun x hx => hd x (by simp [hx])) hs ht

/-- So the 16384 never reaches the corner in such a game. -/
theorem never_back (B : Nat) (hB : B ≠ 0) (steps : List (Nat × Nat × Nat)) (b : List Nat) (hb : b.length = 16)
    (hd : ∀ st ∈ steps, st.1 = 0 ∨ st.1 = 2 ∨ st.1 = 3) (hs : (play b steps).sum < 2 * B) (h : Blocked B b) :
    g (play b steps) 0 ≠ B := by
  obtain ⟨i, j, hij, hj, _, hjB⟩ := blocked_game B hB steps b hb hd hs h
  have := others_lt B (play b steps) hs (4 * j) 0 hjB (by omega)
  simp only [g] at this ⊢; omega

/-! The next move. -/

/-- With the 16384 at row j of the corner column (j at least 1) and the tile sum below 2B, the 16384 is in the
corner after the move d exactly when d is up and the cells above it in the corner column are empty. -/
theorem next_back (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (hs : b.sum < 2 * B)
    (j : Nat) (hj1 : 1 ≤ j) (hj : j < 4) (hjB : g b (4 * j) = B) (d : Nat) (hd : d < 4) :
    g (mv d b) 0 = B ↔ (d = 2 ∧ ∀ i, i < j → g b (4 * i) = 0) := by
  have hlt0 : g b 0 < B := others_lt B b hs (4 * j) 0 hjB (by omega)
  constructor
  · intro h
    have : d = 0 ∨ d = 1 ∨ d = 2 ∨ d = 3 := by omega
    rcases this with rfl | rfl | rfl | rfl
    · -- left: the corner holds the front of the top row, made of tiles of that row only
      exfalso
      have h0 := col_left b hb 0 (by omega)
      simp only [Nat.mul_zero] at h0
      rw [h0] at h
      have hle : g (slide (row b 0)) 0 ≤ (row b 0).sum := by
        have := getD_le_sum (slide (row b 0)) 0; rw [slide_sum] at this; exact this
      have hr : (row b 0).sum + B ≤ b.sum := by
        rw [sum16 b hb]; have : j = 1 ∨ j = 2 ∨ j = 3 := by omega
        rcases this with rfl | rfl | rfl <;> simp [row] at hjB ⊢ <;> omega
      omega
    · exfalso
      rcases right_col b hb 0 (by omega) with e | e <;> simp only [Nat.mul_zero] at e <;> rw [e] at h <;> omega
    · refine ⟨rfl, ?_⟩
      intro i hi
      apply Classical.byContradiction
      intro hne
      have hbl := up_blocked B hB b hb hs ⟨i, j, hi, hj, hne, hjB⟩
      obtain ⟨i', j', hij', hj', _, hB'⟩ := hbl
      have hs' : (mv 2 b).sum < 2 * B := by rw [mv_sum _ _ hb]; exact hs
      have := others_lt B (mv 2 b) hs' (4 * j') 0 hB' (by omega)
      simp only [g] at this h; omega
    · exfalso
      have h0 := col_down b hb 0 (by omega)
      simp only [Nat.mul_zero] at h0
      rw [h0] at h
      have hf := far_cell (col b).reverse (by simp [col])
      have e : g (col b).reverse 3 = g b 0 := rfl
      rw [e] at hf
      rcases hf with e | e <;> rw [e] at h <;> omega
  · rintro ⟨rfl, hz⟩
    have h0 := col_up b hb 0 (by omega)
    simp only [Nat.mul_zero] at h0
    rw [h0]
    have hu : ∀ k, k < 4 → k ≠ j → g b (4 * k) ≠ B := fun k hk hkj =>
      Nat.ne_of_lt (others_lt B b hs (4 * j) (4 * k) hjB (by omega))
    have u8 : j ≠ 2 → g b 8 ≠ B := fun h => hu 2 (by omega) (Ne.symm h)
    have u12 : j ≠ 3 → g b 12 ≠ B := fun h => hu 3 (by omega) (Ne.symm h)
    have : j = 1 ∨ j = 2 ∨ j = 3 := by omega
    rcases this with rfl | rfl | rfl
    · have e : col b = 0 :: B :: [g b 8, g b 12] := by
        simp only [col]; rw [(hz 0 (by omega) : g b 0 = 0), (hjB : g b 4 = B)]
      rw [e, slide_zero_front]
      apply front_line B hB
      intro x hx; simp at hx; rcases hx with rfl | rfl
      · exact u8 (by omega)
      · exact u12 (by omega)
    · have e : col b = 0 :: 0 :: B :: [g b 12] := by
        simp only [col]
        rw [(hz 0 (by omega) : g b 0 = 0), (hz 1 (by omega) : g b 4 = 0), (hjB : g b 8 = B)]
      rw [e, slide_zero_front, slide_zero_front]
      apply front_line B hB
      intro x hx; simp at hx; subst hx; exact u12 (by omega)
    · have e : col b = 0 :: 0 :: 0 :: [B] := by
        simp only [col]
        rw [(hz 0 (by omega) : g b 0 = 0), (hz 1 (by omega) : g b 4 = 0), (hz 2 (by omega) : g b 8 = 0),
          (hjB : g b 12 = B)]
      rw [e, slide_zero_front, slide_zero_front, slide_zero_front]
      exact front_line B hB [] (by simp)

/-! The right move and a full row (MATH.md Lemma 144).

A row is free when it has no empty cell and no two equal neighbours, for example the chain row
[2, 8192, 4096, 2048] after a spawn of 2 in the corner. Then:
- left and right leave a free row exactly as it is (`right_keeps_free`, `left_keeps_free`);
- after a right move, the west cell of row k is occupied exactly when row k is free (`right_west_iff`);
- with the 16384 at row j of the corner column, the right move keeps it there exactly when row j is free, and
  otherwise pushes it out of the corner column (`right_keeps_B`, `right_pushes_B`);
- the right move leaves the 16384 in the corner column with every cell above it empty exactly when row j is free
  and no row above it is free (`right_clears`).
So with a free chain row above the 16384, a right move never clears the corner, and no left or right move changes
the chain row: only an up or a down move can. -/

def Free (x0 x1 x2 x3 : Nat) : Prop := x0 ≠ 0 ∧ x1 ≠ 0 ∧ x2 ≠ 0 ∧ x3 ≠ 0 ∧ x0 ≠ x1 ∧ x1 ≠ x2 ∧ x2 ≠ x3

theorem free_rev (x0 x1 x2 x3 : Nat) (h : Free x0 x1 x2 x3) : Free x3 x2 x1 x0 := by
  obtain ⟨h0, h1, h2, h3, h01, h12, h23⟩ := h
  exact ⟨h3, h2, h1, h0, Ne.symm h23, Ne.symm h12, Ne.symm h01⟩

theorem slide_free (x0 x1 x2 x3 : Nat) (h : Free x0 x1 x2 x3) : slide [x0, x1, x2, x3] = [x0, x1, x2, x3] := by
  obtain ⟨h0, h1, h2, h3, h01, h12, h23⟩ := h
  have hc : compress [x0, x1, x2, x3] = [x0, x1, x2, x3] := by simp [compress, h0, h1, h2, h3]
  have hm : merge [x0, x1, x2, x3] = [x0, x1, x2, x3] := by
    rw [mcc, if_neg h01, mcc, if_neg h12, mcc, if_neg h23]; simp [merge]
  show merge (compress _) ++ _ = _
  rw [hc, hm]; simp

theorem far_zero (l : List Nat) (h : (merge (compress l)).length < 4) : g (slide l) 3 = 0 := by
  show (merge (compress l) ++ List.replicate (l.length - (merge (compress l)).length) 0).getD 3 0 = 0
  rw [List.getD_eq_getElem?_getD, List.getElem?_append_right (by omega)]
  simp [List.getElem?_replicate]; split <;> rfl

theorem merge4_short (y0 y1 y2 y3 : Nat) (hp : y0 = y1 ∨ y1 = y2 ∨ y2 = y3) :
    (merge [y0, y1, y2, y3]).length < 4 := by
  by_cases e0 : y0 = y1
  · rw [mcc, if_pos e0]; have := merge_length [y2, y3]
    simp only [List.length_cons, List.length_nil] at this ⊢; omega
  · rw [mcc, if_neg e0]
    by_cases e1 : y1 = y2
    · rw [mcc, if_pos e1]; have := merge_length [y3]
      simp only [List.length_cons, List.length_nil] at this ⊢; omega
    · rw [mcc, if_neg e1]
      have e2 : y2 = y3 := by omega
      rw [mcc, if_pos e2]; simp [merge]

/-- the far cell of a moved line of four is occupied exactly when the line is free -/
theorem far_free (y0 y1 y2 y3 : Nat) : g (slide [y0, y1, y2, y3]) 3 ≠ 0 ↔ Free y0 y1 y2 y3 := by
  constructor
  · intro hne
    apply Classical.byContradiction
    intro hf
    apply hne
    apply far_zero
    have hm := merge_length (compress [y0, y1, y2, y3])
    by_cases hz : y0 = 0 ∨ y1 = 0 ∨ y2 = 0 ∨ y3 = 0
    · have h0mem : (0 : Nat) ∈ [y0, y1, y2, y3] := by rcases hz with h | h | h | h <;> simp [h]
      have hlt := (List.length_filter_lt_length_iff_exists (p := (· != 0)) (l := [y0, y1, y2, y3])).mpr
        ⟨0, h0mem, by decide⟩
      exact Nat.lt_of_le_of_lt hm hlt
    · have n0 : y0 ≠ 0 := fun e => hz (Or.inl e)
      have n1 : y1 ≠ 0 := fun e => hz (Or.inr (Or.inl e))
      have n2 : y2 ≠ 0 := fun e => hz (Or.inr (Or.inr (Or.inl e)))
      have n3 : y3 ≠ 0 := fun e => hz (Or.inr (Or.inr (Or.inr e)))
      have hc : compress [y0, y1, y2, y3] = [y0, y1, y2, y3] := by simp [compress, n0, n1, n2, n3]
      have hp : y0 = y1 ∨ y1 = y2 ∨ y2 = y3 := by unfold Free at hf; omega
      rw [hc]; exact merge4_short y0 y1 y2 y3 hp
  · intro h
    rw [slide_free _ _ _ _ h]
    simpa [g] using h.2.2.2.1

theorem row_right (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) (c : Nat) (hc : c < 4) :
    g (mv 1 b) (4 * k + c) = g (slide [g b (4 * k + 3), g b (4 * k + 2), g b (4 * k + 1), g b (4 * k)]) (3 - c) := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have k4 : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  have c4 : c = 0 ∨ c = 1 ∨ c = 2 ∨ c = 3 := by omega
  rcases k4 with rfl | rfl | rfl | rfl <;> rcases c4 with rfl | rfl | rfl | rfl <;> rfl

theorem row_left (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) (c : Nat) (hc : c < 4) :
    g (mv 0 b) (4 * k + c) = g (slide [g b (4 * k), g b (4 * k + 1), g b (4 * k + 2), g b (4 * k + 3)]) c := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have k4 : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
  have c4 : c = 0 ∨ c = 1 ∨ c = 2 ∨ c = 3 := by omega
  rcases k4 with rfl | rfl | rfl | rfl <;> rcases c4 with rfl | rfl | rfl | rfl <;> rfl

/-- left and right leave a free row as it is -/
theorem right_keeps_free (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4)
    (h : Free (g b (4 * k)) (g b (4 * k + 1)) (g b (4 * k + 2)) (g b (4 * k + 3))) (c : Nat) (hc : c < 4) :
    g (mv 1 b) (4 * k + c) = g b (4 * k + c) := by
  rw [row_right b hb k hk c hc, slide_free _ _ _ _ (free_rev _ _ _ _ h)]
  have : c = 0 ∨ c = 1 ∨ c = 2 ∨ c = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

theorem left_keeps_free (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4)
    (h : Free (g b (4 * k)) (g b (4 * k + 1)) (g b (4 * k + 2)) (g b (4 * k + 3))) (c : Nat) (hc : c < 4) :
    g (mv 0 b) (4 * k + c) = g b (4 * k + c) := by
  rw [row_left b hb k hk c hc, slide_free _ _ _ _ h]
  have : c = 0 ∨ c = 1 ∨ c = 2 ∨ c = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl <;> rfl

/-- after a right move the west cell of row k is occupied exactly when row k is free -/
theorem right_west_iff (b : List Nat) (hb : b.length = 16) (k : Nat) (hk : k < 4) :
    g (mv 1 b) (4 * k) ≠ 0 ↔ Free (g b (4 * k)) (g b (4 * k + 1)) (g b (4 * k + 2)) (g b (4 * k + 3)) := by
  have e := row_right b hb k hk 0 (by omega)
  simp only [Nat.add_zero] at e
  rw [e, far_free]
  exact ⟨free_rev _ _ _ _, free_rev _ _ _ _⟩

/-- the right move keeps the 16384 at row j of the corner column exactly when row j is free -/
theorem right_keeps_B (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (j : Nat) (hj : j < 4)
    (hjB : g b (4 * j) = B) :
    g (mv 1 b) (4 * j) = B ↔ Free (g b (4 * j)) (g b (4 * j + 1)) (g b (4 * j + 2)) (g b (4 * j + 3)) := by
  rw [← right_west_iff b hb j hj]
  constructor
  · intro h e; rw [e] at h; exact hB h.symm
  · intro h
    rcases right_col b hb j hj with e | e
    · exact absurd e h
    · rw [e, hjB]

/-- otherwise the right move pushes the 16384 out of the corner column -/
theorem right_pushes_B (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (hs : b.sum < 2 * B)
    (j : Nat) (hj : j < 4) (hjB : g b (4 * j) = B)
    (hf : ¬ Free (g b (4 * j)) (g b (4 * j + 1)) (g b (4 * j + 2)) (g b (4 * j + 3))) :
    ∀ i, i < 4 → g (mv 1 b) (4 * i) ≠ B := by
  intro i hi e
  by_cases hij : i = j
  · subst hij; exact hf ((right_keeps_B B hB b hb i hi hjB).mp e)
  · rcases right_col b hb i hi with z | z
    · rw [z] at e; exact hB e.symm
    · rw [z] at e
      have := others_lt B b hs (4 * j) (4 * i) hjB (by omega)
      simp only [g] at e this; omega

/-- The right move leaves the 16384 in the corner column with every cell above it empty exactly when its own row is
free and no row above it is free. With a free chain row (row 0) above the 16384, it never does. -/
theorem right_clears (B : Nat) (hB : B ≠ 0) (b : List Nat) (hb : b.length = 16) (j : Nat) (hj : j < 4)
    (hjB : g b (4 * j) = B) :
    (g (mv 1 b) (4 * j) = B ∧ ∀ i, i < j → g (mv 1 b) (4 * i) = 0) ↔
      (Free (g b (4 * j)) (g b (4 * j + 1)) (g b (4 * j + 2)) (g b (4 * j + 3)) ∧
        ∀ i, i < j → ¬ Free (g b (4 * i)) (g b (4 * i + 1)) (g b (4 * i + 2)) (g b (4 * i + 3))) := by
  rw [right_keeps_B B hB b hb j hj hjB]
  apply and_congr Iff.rfl
  apply forall_congr'; intro i
  constructor
  · intro h hi hfree
    exact (right_west_iff b hb i (by omega)).mpr hfree (h hi)
  · intro h hi
    apply Classical.byContradiction
    intro hne
    exact h hi ((right_west_iff b hb i (by omega)).mp hne)

/-- The exits of an occupied corner (MATH.md Lemma 145). If cell 0 holds a tile, the move d empties it exactly when
d is right and the top row is not free, or d is down and the corner column is not free. Left and up never empty it.
No condition on the tile sum. -/
theorem corner_exit (b : List Nat) (hb : b.length = 16) (h0 : g b 0 ≠ 0) (d : Nat) (hd : d < 4) :
    g (mv d b) 0 = 0 ↔ (d = 1 ∧ ¬ Free (g b 0) (g b 1) (g b 2) (g b 3)) ∨
      (d = 3 ∧ ¬ Free (g b 0) (g b 4) (g b 8) (g b 12)) := by
  have : d = 0 ∨ d = 1 ∨ d = 2 ∨ d = 3 := by omega
  rcases this with rfl | rfl | rfl | rfl
  · have e := col_left b hb 0 (by omega)
    simp only [Nat.mul_zero] at e
    rw [e]
    have hr : row b 0 = g b 0 :: [g b 1, g b 2, g b 3] := rfl
    rw [hr]
    simp only [show ¬ ((0 : Nat) = 1) from by decide, show ¬ ((0 : Nat) = 3) from by decide, false_and, or_false,
      iff_false]
    exact front_nz _ h0 _
  · have e := right_west_iff b hb 0 (by omega)
    simp only [Nat.mul_zero, Nat.zero_add] at e
    constructor
    · intro hz; left; exact ⟨rfl, fun hf => e.mpr hf hz⟩
    · rintro (⟨_, hf⟩ | ⟨h, _⟩)
      · exact Classical.byContradiction fun hne => hf (e.mp hne)
      · exact absurd h (by decide)
  · have e := col_up b hb 0 (by omega)
    simp only [Nat.mul_zero] at e
    rw [e]
    have hc : col b = g b 0 :: [g b 4, g b 8, g b 12] := rfl
    rw [hc]
    simp only [show ¬ ((2 : Nat) = 1) from by decide, show ¬ ((2 : Nat) = 3) from by decide, false_and, or_false,
      iff_false]
    exact front_nz _ h0 _
  · have e := col_down b hb 0 (by omega)
    simp only [Nat.mul_zero] at e
    have hc : (col b).reverse = [g b 12, g b 8, g b 4, g b 0] := rfl
    rw [e, hc]
    have hf := far_free (g b 12) (g b 8) (g b 4) (g b 0)
    constructor
    · intro hz; right; exact ⟨rfl, fun h => hf.mpr (free_rev _ _ _ _ h) hz⟩
    · rintro (⟨h, _⟩ | ⟨_, hn⟩)
      · exact absurd h (by decide)
      · exact Classical.byContradiction fun hne => hn (free_rev _ _ _ _ (hf.mp hne))

#print axioms blocked_game
#print axioms never_back
#print axioms right_col
#print axioms next_back
#print axioms right_keeps_free
#print axioms left_keeps_free
#print axioms right_west_iff
#print axioms right_pushes_B
#print axioms right_clears
#print axioms corner_exit
