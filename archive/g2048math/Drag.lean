/-! The move away from the large tiles drags them, and the row lock.

One line of four cells, written from the side the tiles move to. 0 is an empty cell, a positive value v is the
tile 2^v. A move drops the empty cells, merges equal neighbours from the wall side (each tile at most once) and
pads with empty cells.

`drag`: if the far cell of the line holds a tile and the move changes the line at all, the far cell is empty
after the move. For a move down, the far cell of a column is its top cell. So on a board whose top row is full,
every move down that changes a column takes the tile of that column out of the top row. This is why the area
under a full row of large tiles is a game with three moves.

`row_lock`: a line of four tiles with no two equal neighbours does not change under a move to either side.
So a full row of different tiles over an empty row has no legal move among left, right and up.

`valve`: a move to one side never increases the number of the cell a tile stands in... stated here as: the line
after the move has its empty cells on the far side only (nothing travels away from the wall). -/

def compress (l : List Nat) : List Nat := l.filter (· != 0)

def merge : List Nat → List Nat
  | a :: b :: t => if a = b then (a + 1) :: merge t else a :: merge (b :: t)
  | l => l

def slide (l : List Nat) : List Nat :=
  let m := merge (compress l)
  m ++ List.replicate (l.length - m.length) 0

def line (a b c d : Nat) : List Nat := [a, b, c, d]

/-- no tile after an empty cell -/
def packed : List Nat → Bool
  | a :: b :: t => (a != 0 || b == 0) && packed (b :: t)
  | _ => true

/-- a check over every line of four cells with values under 18 -/
def all4 (p : Nat → Nat → Nat → Nat → Bool) : Bool :=
  (List.range 18).all fun a => (List.range 18).all fun b => (List.range 18).all fun c => (List.range 18).all fun d => p a b c d

theorem all4_spec {p : Nat → Nat → Nat → Nat → Bool} (h : all4 p = true) :
    ∀ a < 18, ∀ b < 18, ∀ c < 18, ∀ d < 18, p a b c d = true := by
  intro a ha b hb c hc d hd
  simp only [all4, List.all_eq_true, List.mem_range] at h
  exact h a ha b hb c hc d hd

/-! Symbolic facts on the move (2026-11-21, Lean agent). They prove the checks below for every value in place of
the compiled check, so the file rests on the standard axioms only. -/

theorem merge_nz : ∀ l : List Nat, (∀ x ∈ l, x ≠ 0) → ∀ x ∈ merge l, x ≠ 0
  | [], _ => by simp [merge]
  | [a], h => by simpa [merge] using h
  | a :: b :: t, h => by
    intro x hx
    have ht : ∀ y ∈ t, y ≠ 0 := fun y hy => h y (by simp [hy])
    have hbt : ∀ y ∈ b :: t, y ≠ 0 := fun y hy => h y (List.mem_cons_of_mem a hy)
    by_cases hab : a = b
    · rw [merge, if_pos hab] at hx
      rcases List.mem_cons.mp hx with e | hx
      · omega
      · exact merge_nz t ht x hx
    · rw [merge, if_neg hab] at hx
      rcases List.mem_cons.mp hx with e | hx
      · subst e; exact h x (by simp)
      · exact merge_nz (b :: t) hbt x hx
termination_by l => l.length

theorem merge_len : ∀ l : List Nat, (merge l).length ≤ l.length
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    have h1 := merge_len t
    have h2 := merge_len (b :: t)
    by_cases hab : a = b
    · rw [merge, if_pos hab]; simp; omega
    · rw [merge, if_neg hab]; simp at h2 ⊢; omega
termination_by l => l.length

/-- a merge pass that keeps the length merges nothing -/
theorem merge_len_eq : ∀ l : List Nat, (merge l).length = l.length → merge l = l
  | [], _ => by simp [merge]
  | [a], _ => by simp [merge]
  | a :: b :: t, h => by
    by_cases hab : a = b
    · rw [merge, if_pos hab] at h
      have := merge_len t
      simp at h; omega
    · rw [merge, if_neg hab] at h ⊢
      simp at h
      rw [merge_len_eq (b :: t) (by simpa using h)]
termination_by l => l.length

theorem compress_len (l : List Nat) : (compress l).length ≤ l.length := by
  simp [compress]; exact List.length_filter_le _ _

theorem compress_nz (l : List Nat) : ∀ x ∈ compress l, x ≠ 0 := by
  intro x hx; simp [compress] at hx; exact hx.2

theorem packed_cons (x : Nat) (hx : x ≠ 0) (r : List Nat) : packed (x :: r) = packed r := by
  cases r with
  | nil => rfl
  | cons b t => simp [packed, hx]

theorem packed_zeros : ∀ k : Nat, packed (List.replicate k 0) = true
  | 0 => rfl
  | 1 => rfl
  | k + 2 => by
    have := packed_zeros (k + 1)
    simp only [List.replicate_succ] at this ⊢
    simp [packed, this]

theorem packed_app : ∀ m : List Nat, (∀ x ∈ m, x ≠ 0) → ∀ k, packed (m ++ List.replicate k 0) = true
  | [], _, k => by simpa using packed_zeros k
  | x :: m, h, k => by
    rw [List.cons_append, packed_cons x (h x (by simp))]
    exact packed_app m (fun y hy => h y (by simp [hy])) k

theorem slide_len (l : List Nat) : (slide l).length = l.length := by
  have h1 := merge_len (compress l)
  have h2 := compress_len l
  simp [slide]; omega

theorem valve_sym (l : List Nat) : packed (slide l) = true :=
  packed_app _ (merge_nz _ (compress_nz l)) _

theorem all4_of {p : Nat → Nat → Nat → Nat → Bool} (h : ∀ a b c d, p a b c d = true) : all4 p = true := by
  simp [all4, h]

theorem getLast_zero (m : List Nat) (k : Nat) : (m ++ List.replicate (k + 1) 0).getLast? = some 0 := by
  rw [List.replicate_succ', ← List.append_assoc, List.getLast?_append]; simp

theorem drag_sym (a b c d : Nat) (h0 : d ≠ 0) (hch : slide (line a b c d) ≠ line a b c d) :
    (slide (line a b c d)).getLast? = some 0 := by
  have hs : slide (line a b c d) = merge (compress (line a b c d))
      ++ List.replicate (4 - (merge (compress (line a b c d))).length) 0 := rfl
  have hm := merge_len (compress (line a b c d))
  have hc : (compress (line a b c d)).length ≤ 4 := compress_len (line a b c d)
  by_cases hlt : (merge (compress (line a b c d))).length < 4
  · rw [hs]
    obtain ⟨k, hk⟩ : ∃ k, 4 - (merge (compress (line a b c d))).length = k + 1 := ⟨3 - (merge (compress (line a b c d))).length, by omega⟩
    rw [hk]; exact getLast_zero _ k
  · exfalso
    have h4 : (compress (line a b c d)).length = 4 := by omega
    have z : ∀ l : List Nat, compress (0 :: l) = compress l := by intro l; simp [compress]
    have cl : ∀ (x : Nat) (l : List Nat), (compress (x :: l)).length ≤ (compress l).length + 1 := by
      intro x l; by_cases hx : x = 0 <;> simp [compress, hx]
    have hcl : compress (line a b c d) = line a b c d := by
      have ha : a ≠ 0 := by
        intro e; subst e
        have h1 : (compress [b, c, d]).length ≤ 3 := compress_len _
        have e1 : compress (line 0 b c d) = compress [b, c, d] := z _
        rw [e1] at h4; omega
      have hb : b ≠ 0 := by
        intro e; subst e
        have h1 : (compress [c, d]).length ≤ 2 := compress_len _
        have h2 := cl a [0, c, d]
        have e1 : compress [0, c, d] = compress [c, d] := z _
        have e2 : compress (line a 0 c d) = compress [a, 0, c, d] := rfl
        rw [e2] at h4; rw [e1] at h2; omega
      have hc' : c ≠ 0 := by
        intro e; subst e
        have h1 : (compress [d]).length ≤ 1 := compress_len _
        have h2 := cl a [b, 0, d]
        have h3 := cl b [0, d]
        have e1 : compress [0, d] = compress [d] := z _
        have e2 : compress (line a b 0 d) = compress [a, b, 0, d] := rfl
        rw [e2] at h4; rw [e1] at h3; omega
      simp [compress, line, ha, hb, hc', h0]
    have hme := merge_len_eq (compress (line a b c d)) (by omega)
    apply hch
    rw [hs, hme, hcl]; simp [line]

theorem row_lock_sym (a b c d : Nat) (a0 : a ≠ 0) (b0 : b ≠ 0) (c0 : c ≠ 0) (d0 : d ≠ 0) (hab : a ≠ b) (hbc : b ≠ c)
    (hcd : c ≠ d) : slide (line a b c d) = line a b c d ∧ slide (line d c b a) = line d c b a := by
  have hc1 : compress (line a b c d) = [a, b, c, d] := by simp [compress, line, a0, b0, c0, d0]
  have hc2 : compress (line d c b a) = [d, c, b, a] := by simp [compress, line, a0, b0, c0, d0]
  have hm1 : merge [a, b, c, d] = [a, b, c, d] := by
    rw [merge, if_neg hab, merge, if_neg hbc, merge, if_neg hcd]; simp [merge]
  have hm2 : merge [d, c, b, a] = [d, c, b, a] := by
    rw [merge, if_neg (Ne.symm hcd), merge, if_neg (Ne.symm hbc), merge, if_neg (Ne.symm hab)]; simp [merge]
  constructor
  · show merge (compress _) ++ _ = _; rw [hc1, hm1]; rfl
  · show merge (compress _) ++ _ = _; rw [hc2, hm2]; rfl

theorem drag_check : all4 (fun a b c d =>
    d == 0 || slide (line a b c d) == line a b c d || (slide (line a b c d)).getLast? == some 0) = true := by
  apply all4_of; intro a b c d
  by_cases h0 : d = 0
  · simp [h0]
  · by_cases hch : slide (line a b c d) = line a b c d
    · simp [hch]
    · simp [drag_sym a b c d h0 hch]

/-- The far cell holds a tile and the move changes the line: the far cell is empty afterwards. -/
theorem drag (a b c d : Nat) (ha : a < 18) (hb : b < 18) (hc : c < 18) (hd : d < 18)
    (h0 : d ≠ 0) (hch : slide (line a b c d) ≠ line a b c d) :
    (slide (line a b c d)).getLast? = some 0 := by
  have h := all4_spec drag_check a ha b hb c hc d hd
  simp only [Bool.or_eq_true, beq_iff_eq] at h
  rcases h with (h | h) | h
  · exact absurd h h0
  · exact absurd h hch
  · exact h

theorem row_lock_check : all4 (fun a b c d =>
    a == 0 || b == 0 || c == 0 || d == 0 || a == b || b == c || c == d ||
    (slide (line a b c d) == line a b c d && slide (line d c b a) == line d c b a)) = true := by
  apply all4_of; intro a b c d
  by_cases a0 : a = 0
  · simp [a0]
  by_cases b0 : b = 0
  · simp [b0]
  by_cases c0 : c = 0
  · simp [c0]
  by_cases d0 : d = 0
  · simp [d0]
  by_cases hab : a = b
  · simp [hab]
  by_cases hbc : b = c
  · simp [hbc]
  by_cases hcd : c = d
  · simp [hcd]
  have h := row_lock_sym a b c d a0 b0 c0 d0 hab hbc hcd
  simp [h.1, h.2]

/-- Four tiles, no two equal neighbours: the line does not change under a move to either side. -/
theorem row_lock (a b c d : Nat) (ha : a < 18) (hb : b < 18) (hc : c < 18) (hd : d < 18)
    (a0 : a ≠ 0) (b0 : b ≠ 0) (c0 : c ≠ 0) (d0 : d ≠ 0) (hab : a ≠ b) (hbc : b ≠ c) (hcd : c ≠ d) :
    slide (line a b c d) = line a b c d ∧ slide (line d c b a) = line d c b a := by
  have h := all4_spec row_lock_check a ha b hb c hc d hd
  simp only [Bool.or_eq_true, Bool.and_eq_true, beq_iff_eq] at h
  rcases h with ((((((h | h) | h) | h) | h) | h) | h) | h
  · exact absurd h a0
  · exact absurd h b0
  · exact absurd h c0
  · exact absurd h d0
  · exact absurd h hab
  · exact absurd h hbc
  · exact absurd h hcd
  · exact h

theorem valve_check : all4 (fun a b c d => packed (slide (line a b c d)) && (slide (line a b c d)).length == 4) = true := by
  apply all4_of; intro a b c d
  simp [valve_sym, slide_len, line]

/-- After a move the tiles stand against the wall with no gap, and the line still has four cells. -/
theorem valve (a b c d : Nat) (ha : a < 18) (hb : b < 18) (hc : c < 18) (hd : d < 18) :
    packed (slide (line a b c d)) = true ∧ (slide (line a b c d)).length = 4 := by
  have h := all4_spec valve_check a ha b hb c hc d hd
  simp only [Bool.and_eq_true, beq_iff_eq] at h
  exact h

/-! The carry. A move takes tiles off the board only by merging two equal tiles of one line that have nothing but
empty cells between them. `tiles` counts the tiles of a line, `pair` says that such a pair exists. -/

def tiles (l : List Nat) : Nat := (l.filter (· != 0)).length

def pairIn : List Nat → Bool
  | a :: b :: t => a == b || pairIn (b :: t)
  | _ => false

def pair (l : List Nat) : Bool := pairIn (compress l)

theorem pairIn_false : ∀ l : List Nat, pairIn l = false → merge l = l
  | [], _ => by simp [merge]
  | [a], _ => by simp [merge]
  | a :: b :: t, h => by
    simp only [pairIn, Bool.or_eq_false_iff, beq_eq_false_iff_ne, ne_eq] at h
    rw [merge, if_neg h.1, pairIn_false (b :: t) h.2]
termination_by l => l.length

theorem pairIn_true : ∀ l : List Nat, pairIn l = true → (merge l).length < l.length
  | [], h => by simp [pairIn] at h
  | [a], h => by simp [pairIn] at h
  | a :: b :: t, h => by
    by_cases hab : a = b
    · rw [merge, if_pos hab]; have := merge_len t; simp; omega
    · have h2 : pairIn (b :: t) = true := by simpa [pairIn, hab] using h
      rw [merge, if_neg hab]; have := pairIn_true (b :: t) h2; simp at this ⊢; omega
termination_by l => l.length

theorem tiles_slide (l : List Nat) : tiles (slide l) = (merge (compress l)).length := by
  have hnz := merge_nz _ (compress_nz l)
  simp only [tiles, slide, List.filter_append]
  have e1 : (merge (compress l)).filter (· != 0) = merge (compress l) := by
    apply List.filter_eq_self.mpr; intro x hx; simpa using hnz x hx
  have e2 : (List.replicate (l.length - (merge (compress l)).length) 0).filter (· != 0) = [] := by
    simp [List.filter_eq_nil_iff]
  rw [e1, e2]; simp

theorem carry_sym (l : List Nat) :
    (pair l = false → tiles (slide l) = tiles l) ∧ (pair l = true → tiles (slide l) < tiles l) := by
  rw [tiles_slide]
  have ht : tiles l = (compress l).length := rfl
  rw [ht]
  exact ⟨fun h => by rw [pairIn_false _ h], fun h => pairIn_true _ h⟩

theorem carry_check : all4 (fun a b c d =>
    (pair (line a b c d) || tiles (slide (line a b c d)) == tiles (line a b c d)) &&
    (!pair (line a b c d) || tiles (slide (line a b c d)) < tiles (line a b c d))) = true := by
  apply all4_of; intro a b c d
  have h := carry_sym (line a b c d)
  cases hp : pair (line a b c d)
  · simp [h.1 hp]
  · simp [h.2 hp]

/-- Without a pair the move keeps every tile of the line; with a pair it removes at least one. -/
theorem carry (a b c d : Nat) (ha : a < 18) (hb : b < 18) (hc : c < 18) (hd : d < 18) :
    (pair (line a b c d) = false → tiles (slide (line a b c d)) = tiles (line a b c d)) ∧
    (pair (line a b c d) = true → tiles (slide (line a b c d)) < tiles (line a b c d)) := by
  have h := all4_spec carry_check a ha b hb c hc d hd
  simp only [Bool.and_eq_true, Bool.or_eq_true, beq_iff_eq, Bool.not_eq_true', decide_eq_true_eq] at h
  constructor
  · intro hp
    rcases h.1 with h1 | h1
    · rw [hp] at h1; exact absurd h1 (by decide)
    · exact h1
  · intro hp
    rcases h.2 with h2 | h2
    · rw [hp] at h2; exact absurd h2 (by decide)
    · exact h2

/-! The row lock on a strip of two rows. Upper row a b c d (against the large tiles), lower row empty. A move to
the left or to the right acts on each row, a move up acts on each column written from the top. If the upper row
holds four tiles with no two equal neighbours, none of the three moves changes the board. -/

theorem col_sym (a : Nat) : slide [a, 0] = [a, 0] := by
  by_cases h : a = 0
  · subst h; rfl
  · show merge (compress _) ++ _ = _
    have : compress [a, 0] = [a] := by simp [compress, h]
    rw [this]; rfl

theorem col_check : (List.range 18).all (fun a => slide [a, 0] == [a, 0]) = true := by
  simp [col_sym]

theorem col_keep (a : Nat) (ha : a < 18) : slide [a, 0] = [a, 0] := by
  have h := col_check
  simp only [List.all_eq_true, List.mem_range, beq_iff_eq] at h
  exact h a ha

theorem empty_row : slide (line 0 0 0 0) = line 0 0 0 0 := by decide

/-- The board of the strip as (upper row, lower row); the three moves as maps on it. -/
def moveLeft (u l : List Nat) : List Nat × List Nat := (slide u, slide l)

theorem strip_lock (a b c d : Nat) (ha : a < 18) (hb : b < 18) (hc : c < 18) (hd : d < 18)
    (a0 : a ≠ 0) (b0 : b ≠ 0) (c0 : c ≠ 0) (d0 : d ≠ 0) (hab : a ≠ b) (hbc : b ≠ c) (hcd : c ≠ d) :
    -- left and right (the row read from the other side) leave both rows as they are
    moveLeft (line a b c d) (line 0 0 0 0) = (line a b c d, line 0 0 0 0) ∧
    moveLeft (line d c b a) (line 0 0 0 0) = (line d c b a, line 0 0 0 0) ∧
    -- up leaves every column as it is
    slide [a, 0] = [a, 0] ∧ slide [b, 0] = [b, 0] ∧ slide [c, 0] = [c, 0] ∧ slide [d, 0] = [d, 0] := by
  have h := row_lock a b c d ha hb hc hd a0 b0 c0 d0 hab hbc hcd
  refine ⟨?_, ?_, col_keep a ha, col_keep b hb, col_keep c hc, col_keep d hd⟩
  · simp only [moveLeft, h.1, empty_row]
  · simp only [moveLeft, h.2, empty_row]
