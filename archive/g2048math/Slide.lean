/-! Which lines of the board a move can change (the sliding squeeze, MATH.md).
Same definitions as Move.lean. A row is a list of tile values, 0 = empty, a move goes toward the head. -/

def compress (l : List Nat) : List Nat := l.filter (· != 0)

def merge : List Nat → List Nat
  | a :: b :: t => if a = b then (a + b) :: merge t else a :: merge (b :: t)
  | l => l
termination_by l => l.length

def slide (l : List Nat) : List Nat :=
  let m := merge (compress l)
  m ++ List.replicate (l.length - m.length) 0

def slideRight (l : List Nat) : List Nat := (slide l.reverse).reverse

/-- no two neighbours are equal -/
def Diff : List Nat → Prop
  | a :: b :: t => a ≠ b ∧ Diff (b :: t)
  | _ => True

theorem merge_length : ∀ l : List Nat, (merge l).length ≤ l.length
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    have h1 := merge_length t
    have h2 := merge_length (b :: t)
    by_cases h : a = b
    · simp [merge, h]; omega
    · simp [merge, h]; simp at h2; omega
termination_by l => l.length

theorem merge_diff : ∀ l : List Nat, Diff l → merge l = l
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    intro h
    have ih := merge_diff (b :: t) h.2
    simp [merge, h.1, ih]
termination_by l => l.length

/-- a merge that keeps the length changes nothing -/
theorem merge_same : ∀ l : List Nat, (merge l).length = l.length → merge l = l
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    intro h
    have h1 := merge_length t
    by_cases hab : a = b
    · simp [merge, hab] at h; omega
    · simp [merge, hab] at h
      have ih := merge_same (b :: t) (by simpa using h)
      simp [merge, hab, ih]
termination_by l => l.length

theorem compress_full : ∀ l : List Nat, (∀ x ∈ l, x ≠ 0) → compress l = l
  | [] => by simp [compress]
  | a :: t => by
    intro h
    have ha : a ≠ 0 := h a (by simp)
    have ih := compress_full t (fun x hx => h x (by simp [hx]))
    simp [compress] at ih ⊢
    exact ⟨ha, ih⟩

theorem compress_length : ∀ l : List Nat, (compress l).length ≤ l.length
  | [] => by simp [compress]
  | a :: t => by
    have ih := compress_length t
    by_cases ha : a = 0
    · simp [compress, ha] at ih ⊢; omega
    · simp [compress, ha] at ih ⊢; omega

/-- a compress that keeps the length changes nothing -/
theorem compress_same : ∀ l : List Nat, (compress l).length = l.length → compress l = l
  | [] => by simp [compress]
  | a :: t => by
    intro h
    have h1 := compress_length t
    by_cases ha : a = 0
    · simp [compress, ha] at h h1; omega
    · simp [compress, ha] at h h1 ⊢
      have ih := compress_same t (by simpa [compress] using h)
      simpa [compress] using ih

/-- 1. A full line whose neighbours are all different does not change under a move along it. -/
theorem slide_fixed (l : List Nat) (hz : ∀ x ∈ l, x ≠ 0) (hd : Diff l) : slide l = l := by
  simp [slide, compress_full l hz, merge_diff l hd]

theorem diff_append_singleton : ∀ (l : List Nat) (a : Nat), Diff l → (∀ x ∈ l.getLast?, x ≠ a) → Diff (l ++ [a])
  | [], a => by simp [Diff]
  | [b], a => by intro _ h; simp [Diff]; exact h b (by simp)
  | b :: c :: t, a => by
    intro h hl
    have ih := diff_append_singleton (c :: t) a h.2 (by simpa using hl)
    exact ⟨h.1, ih⟩

theorem diff_reverse : ∀ l : List Nat, Diff l → Diff l.reverse
  | [] => by simp [Diff]
  | [a] => by simp [Diff]
  | a :: b :: t => by
    intro h
    have ih := diff_reverse (b :: t) h.2
    have : (a :: b :: t).reverse = (b :: t).reverse ++ [a] := by simp
    rw [this]
    apply diff_append_singleton _ _ ih
    intro x hx
    simp at hx
    rw [← hx]; exact fun e => h.1 e.symm

theorem slideRight_fixed (l : List Nat) (hz : ∀ x ∈ l, x ≠ 0) (hd : Diff l) : slideRight l = l := by
  have := slide_fixed l.reverse (by simpa using hz) (diff_reverse l hd)
  simp [slideRight, this]

/-- 2. The cell the move goes toward is a wall when its tile differs from the first tile behind it:
the tile stays and the rest of the line moves as a shorter line of its own. -/
theorem slide_cons (a : Nat) (t : List Nat) (ha : a ≠ 0) (h : ∀ b ∈ (compress t).head?, a ≠ b) :
    slide (a :: t) = a :: slide t := by
  have hc : compress (a :: t) = a :: compress t := by simp [compress, ha]
  have hl := merge_length (compress t)
  have hl2 := compress_length t
  cases hct : compress t with
  | nil => simp [slide, hc, hct, merge]
  | cons b u =>
    have hab : a ≠ b := h b (by simp [hct])
    have hl' : (merge (b :: u)).length ≤ t.length := by rw [hct] at hl hl2; omega
    simp [slide, hc, hct, merge, hab]

/-- 3. A move that changes a line leaves an empty cell at the far end of the line. -/
theorem slide_last (l : List Nat) (h : slide l ≠ l) : (slide l).getLast? = some 0 := by
  have h1 := merge_length (compress l)
  have h2 := compress_length l
  by_cases hk : (merge (compress l)).length = l.length
  · have hc : compress l = l := compress_same l (by omega)
    rw [hc] at hk
    have hm := merge_same l hk
    exact absurd (by simp [slide, hc, hm]) h
  · have hpos : 0 < l.length - (merge (compress l)).length := by omega
    obtain ⟨k, hk'⟩ : ∃ k, l.length - (merge (compress l)).length = k + 1 := ⟨_, (Nat.succ_pred_eq_of_pos hpos).symm⟩
    simp only [slide, hk', List.replicate_succ']
    rw [← List.append_assoc]
    simp

/-- so a move away from a full line either changes nothing in a column or empties the cell of that line -/
theorem slide_last_full (l : List Nat) (x : Nat) (hx : l.getLast? = some x) (hx0 : x ≠ 0) (h : slide l ≠ l) :
    (slide l).getLast? ≠ l.getLast? := by
  rw [slide_last l h, hx]; intro e; simp at e; exact hx0 e.symm

/-! The move away from a full line: where the empty cells end up. -/

theorem compress_pos (l : List Nat) : ∀ x ∈ compress l, x ≠ 0 := by
  intro x hx; simp [compress] at hx; exact hx.2

theorem merge_pos : ∀ l : List Nat, (∀ x ∈ l, x ≠ 0) → ∀ x ∈ merge l, x ≠ 0
  | [] => by simp [merge]
  | [a] => by simp [merge]
  | a :: b :: t => by
    intro h x hx
    have ha : a ≠ 0 := h a (by simp)
    have hb : b ≠ 0 := h b (by simp)
    have ht : ∀ y ∈ t, y ≠ 0 := fun y hy => h y (by simp [hy])
    have hbt : ∀ y ∈ b :: t, y ≠ 0 := fun y hy => h y (List.mem_cons_of_mem a hy)
    by_cases hab : a = b
    · simp [merge, hab] at hx
      rcases hx with hx | hx
      · omega
      · exact merge_pos t ht x hx
    · simp [merge, hab] at hx
      rcases hx with hx | hx
      · omega
      · exact merge_pos (b :: t) hbt x hx
termination_by l => l.length

/-- a tile at the far end that differs from the tile before it does not merge -/
theorem merge_snoc : ∀ (l : List Nat) (T : Nat), (∀ b ∈ l.getLast?, b ≠ T) → merge (l ++ [T]) = merge l ++ [T]
  | [], T => by simp [merge]
  | [a], T => by
    intro h
    have : a ≠ T := h a (by simp)
    simp [merge, this]
  | a :: b :: t, T => by
    intro h
    by_cases hab : a = b
    · cases t with
      | nil => simp [merge, hab]
      | cons c u =>
        have ih := merge_snoc (c :: u) T (by simpa using h)
        simp [merge, hab] at ih ⊢
        exact ih
    · have ih := merge_snoc (b :: t) T (by simpa using h)
      simp [merge, hab] at ih ⊢
      exact ih
termination_by l => l.length

/-- 4. A line that ends with a tile T (the cell of the full row) under a move away from that row:
T does not merge, and every empty cell of the line after the move is behind T. -/
theorem slide_far (t : List Nat) (T : Nat) (hT : T ≠ 0) (h : ∀ b ∈ (compress t).getLast?, b ≠ T) :
    slide (t ++ [T]) = merge (compress t) ++ T :: List.replicate (t.length - (merge (compress t)).length) 0 := by
  have hc : compress (t ++ [T]) = compress t ++ [T] := by simp [compress, List.filter_append, hT]
  have hl := merge_length (compress t)
  have hl2 := compress_length t
  simp only [slide, hc, merge_snoc (compress t) T h]
  have : (t ++ [T]).length - (merge (compress t) ++ [T]).length = t.length - (merge (compress t)).length := by
    simp
  rw [this]; simp

/-- the part before T has no empty cell -/
theorem slide_far_pos (t : List Nat) : ∀ x ∈ merge (compress t), x ≠ 0 :=
  merge_pos (compress t) (compress_pos t)

/-! Stuck lines: a line that changes under neither move along it is empty, or full with all neighbours different. -/

theorem merge_fix_diff : ∀ l : List Nat, merge l = l → Diff l
  | [] => by simp [Diff]
  | [a] => by simp [Diff]
  | a :: b :: t => by
    intro h
    have h1 := merge_length t
    by_cases hab : a = b
    · have := congrArg List.length h
      simp [merge, hab] at this; omega
    · simp [merge, hab] at h
      exact ⟨hab, merge_fix_diff (b :: t) h⟩
termination_by l => l.length

theorem compress_append_zeros (m : List Nat) (k : Nat) (h : ∀ x ∈ m, x ≠ 0) :
    compress (m ++ List.replicate k 0) = m := by
  simp [compress, List.filter_append]
  exact h

/-- a line fixed by the move is its tiles followed by its empty cells -/
theorem slide_fix_shape (l : List Nat) (h : slide l = l) :
    l = merge (compress l) ++ List.replicate (l.length - (merge (compress l)).length) 0 := by
  have := h.symm; simpa [slide] using this

/-- a line fixed by the move that starts with an empty cell is empty -/
theorem slide_fix_head (l : List Nat) (h : slide l = l) (h0 : l.head? = some 0) : ∀ x ∈ l, x = 0 := by
  have hs := slide_fix_shape l h
  have hp := slide_far_pos l
  cases hm : merge (compress l) with
  | nil => rw [hm] at hs; rw [hs]; intro x hx; simp at hx; exact hx.2
  | cons a u =>
    rw [hm] at hs
    have ha : a ≠ 0 := hp a (by simp [hm])
    rw [hs] at h0; simp at h0; exact absurd h0 ha

/-- a full line fixed by the move has all neighbours different -/
theorem slide_fix_full (l : List Nat) (h : slide l = l) (hz : ∀ x ∈ l, x ≠ 0) : Diff l := by
  have hc := compress_full l hz
  have hs := slide_fix_shape l h
  rw [hc] at hs
  have : merge l = l := by
    cases hk : l.length - (merge l).length with
    | zero => rw [hk] at hs; simp at hs; exact hs.symm
    | succ k =>
      rw [hk] at hs
      have h0 : (0 : Nat) ∈ l := by rw [hs]; simp [List.replicate_succ]
      exact absurd rfl (hz 0 h0)
  exact merge_fix_diff l this

theorem diff_of_reverse (l : List Nat) (h : Diff l.reverse) : Diff l := by
  have := diff_reverse l.reverse h; simpa using this

/-- 5. A line that changes under neither move along it is empty, or full with all neighbours different. -/
theorem stuck_line (l : List Nat) (h1 : slide l = l) (h2 : slideRight l = l) :
    (∀ x ∈ l, x = 0) ∨ ((∀ x ∈ l, x ≠ 0) ∧ Diff l) := by
  have h2' : slide l.reverse = l.reverse := by
    have := congrArg List.reverse h2; simpa [slideRight] using this
  by_cases h0 : (0 : Nat) ∈ l
  · left
    -- l has an empty cell, so its shape ends with an empty cell, so the reversed line starts with one
    have hs := slide_fix_shape l h1
    have hp := slide_far_pos l
    have hk : l.length - (merge (compress l)).length ≠ 0 := by
      intro hk0
      rw [hk0] at hs; simp at hs
      rw [hs] at h0; exact hp 0 h0 rfl
    obtain ⟨k, hk'⟩ : ∃ k, l.length - (merge (compress l)).length = k + 1 := ⟨_, (Nat.succ_pred_eq_of_pos (Nat.pos_of_ne_zero hk)).symm⟩
    have hhead : l.reverse.head? = some 0 := by
      rw [hs, hk']; simp [List.replicate_succ]
      cases k <;> simp [List.replicate_succ]
    have hall := slide_fix_head l.reverse h2' hhead
    intro x hx; exact hall x (by simpa using hx)
  · have hz : ∀ x ∈ l, x ≠ 0 := fun x hx hx0 => h0 (hx0 ▸ hx)
    exact Or.inr ⟨hz, slide_fix_full l h1 hz⟩

#print axioms slide_fixed
#print axioms slideRight_fixed
#print axioms slide_cons
#print axioms slide_last_full
#print axioms slide_far
#print axioms slide_far_pos
#print axioms stuck_line
#eval (slide [16, 8, 4, 2], slide [16, 0, 2, 2], slide [16, 2, 0, 2], slide [16, 8, 4, 4], slide [2, 0, 4, 16], slide [2, 2, 4, 16])

/-! The forced collapse (MATH.md, Proposition 29). Lines are written from the side the move goes to. -/

/-- the goal tile next to the small wall, the big wall behind: one move merges the goal tile and the small wall,
and the product does not merge again in the same move -/
theorem collapse_gba (b x : Nat) (hb : b ≠ 0) (hx : x ≠ b + b) : slide [b, b, b + b, x] = [b + b, b + b, x, 0] := by
  by_cases h0 : x = 0
  · subst h0; simp [slide, compress, merge, hb]
  · have h1 : ¬ (b + b = x) := fun e => hx e.symm
    simp [slide, compress, merge, hb, h0, h1]

/-- the big wall first, then the goal tile and the small wall -/
theorem collapse_abg (b x : Nat) (hb : b ≠ 0) : slide [b + b, b, b, x] = [b + b, b + b, x, 0] := by
  by_cases h0 : x = 0
  · subst h0; simp [slide, compress, merge, hb]
  · simp [slide, compress, merge, hb, h0]

/-- two equal tiles at the head merge, whatever follows -/
theorem collapse_head (a x s : Nat) (ha : a ≠ 0) : (slide [a, a, x, s]).head? = some (a + a) := by
  by_cases hx : x = 0 <;> by_cases hs : s = 0 <;> simp [slide, compress, merge, ha, hx, hs]

/-- the top row after the last wall has merged into it: three moves make the next tile -/
theorem collapse_top (b c d : Nat) (hb : b ≠ 0) (hc : c = b + b) (hd : d = c + c) :
    slide (slide (slide [d, c, b, b])) = [d + d, 0, 0, 0] := by
  have c0 : c ≠ 0 := by omega
  have d0 : d ≠ 0 := by omega
  have dc : ¬ (d = c) := by omega
  have cb : ¬ (c = b) := by omega
  have e1 : slide [d, c, b, b] = [d, c, c, 0] := by
    simp [slide, compress, merge, hb, c0, d0, dc, cb]; omega
  have e2 : slide [d, c, c, 0] = [d, d, 0, 0] := by
    simp [slide, compress, merge, c0, d0, dc]; omega
  have e3 : slide [d, d, 0, 0] = [d + d, 0, 0, 0] := by
    simp [slide, compress, merge, d0]
  rw [e1, e2, e3]

/-- the goal tile under the small wall: a move toward the top row merges them and leaves the top tile alone -/
theorem collapse_below (t b x : Nat) (ht : t ≠ 0) (hb : b ≠ 0) (htb : t ≠ b) : slide [t, b, b, x] = [t, b + b, x, 0] := by
  by_cases h0 : x = 0
  · subst h0; simp [slide, compress, merge, ht, hb, htb]
  · simp [slide, compress, merge, ht, hb, htb, h0]

/-! A wall splits its line (MATH.md, Lemma 30). A wall is a tile that no other tile of the line equals. -/

theorem merge_head (a : Nat) (l : List Nat) (h : ∀ b ∈ l.head?, b ≠ a) : merge (a :: l) = a :: merge l := by
  cases l with
  | nil => simp [merge]
  | cons c u =>
    have : ¬ (a = c) := fun e => h c (by simp) e.symm
    simp [merge, this]

theorem merge_wall : ∀ (l1 : List Nat) (a : Nat) (l2 : List Nat), a ∉ l1 → (∀ b ∈ l2.head?, b ≠ a) →
    merge (l1 ++ a :: l2) = merge l1 ++ a :: merge l2
  | [], a, l2 => by
    intro _ h2
    simp [merge, merge_head a l2 h2]
  | [x], a, l2 => by
    intro h1 h2
    have hxa : ¬ (x = a) := fun e => h1 (by simp [e])
    simp [merge, hxa, merge_head a l2 h2]
  | x :: y :: t, a, l2 => by
    intro h1 h2
    by_cases hxy : x = y
    · have ih := merge_wall t a l2 (fun m => h1 (by simp [m])) h2
      simp [merge, hxy, ih]
    · have ih := merge_wall (y :: t) a l2 (fun m => h1 (List.mem_cons_of_mem x m)) h2
      simp [merge, hxy] at ih ⊢
      exact ih
termination_by l1 => l1.length

/-- the tiles of a line after a move, in order, are the merge of the tiles before the move -/
theorem compress_slide (l : List Nat) : compress (slide l) = merge (compress l) := by
  simp only [slide]
  exact compress_append_zeros _ _ (merge_pos (compress l) (compress_pos l))

/-- a wall stays, keeps every tile on its side, and each side moves as a line of its own -/
theorem wall_splits (l1 l2 : List Nat) (a : Nat) (ha : a ≠ 0) (h1 : a ∉ l1) (h2 : a ∉ l2) :
    compress (slide (l1 ++ a :: l2)) = compress (slide l1) ++ a :: compress (slide l2) := by
  rw [compress_slide, compress_slide, compress_slide]
  have hc : compress (l1 ++ a :: l2) = compress l1 ++ a :: compress l2 := by
    simp [compress, List.filter_append, ha]
  rw [hc]
  apply merge_wall
  · intro m; exact h1 (List.mem_filter.mp m).1
  · intro b hb e
    have : b ∈ compress l2 := List.mem_of_mem_head? hb
    exact h2 (e ▸ (List.mem_filter.mp this).1)

#print axioms collapse_gba
#print axioms collapse_abg
#print axioms collapse_head
#print axioms collapse_top
#print axioms collapse_below
#print axioms wall_splits
