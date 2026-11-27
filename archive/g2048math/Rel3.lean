import Relabel
/-!
Rel3.lean: the st11j lookup through blku::rel3 plays the real game up to the move that merges two 1024 tiles
(MATH.md Lemma 146).

The code. src/bin/luck.rs (line 549) reads the table st11j on b3 = blku::rel3(b) and plays the advised direction on the
real board b. rel3 takes a board with exactly three tiles of 2048 and more, all different, and writes them as 16384,
8192 and 4096 (exponents 14, 13, 12), keeping every other cell. With UMASKRELTOP=14 the board holds a 16384, and rel3
returns None on 16384 8192 4096, so the parked sets in play are {16384, 8192, 2048} and {16384, 4096, 2048}.

The model. A board is a map from the cells 0 to 15 (row-major) to exponents, 0 for an empty cell, as the nibbles of
the u64 board. A move slides each of its four lines with Relabel.lean's `slide` and pads with empty cells.

What it certifies.
- `mv_rel`: if phi keeps every exponent up to 10, sends the exponents 11 and more to 11 and more, one to one, then
  phi commutes with the move d on every board where no line of d, read after dropping its empty cells, holds two equal
  neighbours of exponent 10 or more (`Calm`). On a rel3 board the parked tiles are all different, so this is: no line
  of d holds two 1024 tiles that become neighbours once the empty cells are dropped.
- `legal_rel`: on such a board, d is legal on b exactly when it is legal on phi(b).
- `play_rel`: along any game of moves and spawns of 2 or 4 in which every move is calm on the board it is played on,
  the game on phi(b) is phi of the game on b, board for board.
- `rel3_141311`, `rel3_141211`: for the two parked sets in play there is such a phi that agrees with rel3 on the board
  (a swap of 11 and 12, and a cycle 11 to 12 to 13 to 11).
So the advised move is the table's move of the real game, and the table's game is the real game, until the first
move that is not calm. That move merges two 1024 tiles into a 2048, which in the real game sits beside a parked 2048
and in the table's game beside a 4096. Core Lean only.
-/

/-- the four cells of the line of j under the move d, in the order the tiles slide toward, and the place of j -/
def lineOf (d j : Nat) : List Nat :=
  match d with
  | 0 => [4 * (j / 4), 4 * (j / 4) + 1, 4 * (j / 4) + 2, 4 * (j / 4) + 3]
  | 1 => [4 * (j / 4) + 3, 4 * (j / 4) + 2, 4 * (j / 4) + 1, 4 * (j / 4)]
  | 2 => [j % 4, j % 4 + 4, j % 4 + 8, j % 4 + 12]
  | _ => [j % 4 + 12, j % 4 + 8, j % 4 + 4, j % 4]

def posOf (d j : Nat) : Nat :=
  match d with
  | 0 => j % 4
  | 1 => 3 - j % 4
  | 2 => j / 4
  | _ => 3 - j / 4

def pad (l : List Nat) : List Nat := l ++ List.replicate (4 - l.length) 0

def mv (d : Nat) (b : Nat → Nat) : Nat → Nat :=
  fun j => if j < 16 then (pad (slide ((lineOf d j).map b))).getD (posOf d j) 0 else b j

/-- the move d merges nothing of exponent 10 or more: no line holds two such equal neighbours -/
def Calm (d : Nat) (b : Nat → Nat) : Prop :=
  ∀ j, j < 16 → ∀ a, AdjPair a (compact ((lineOf d j).map b)) → a + 1 < 11

/-- a relabelling of the parked tiles -/
structure Park (φ : Nat → Nat) : Prop where
  zero : ∀ a, φ a = 0 ↔ a = 0
  low : ∀ a, a < 11 → φ a = a
  big : ∀ a, 11 ≤ a → 11 ≤ φ a
  inj : ∀ a b, 11 ≤ a → 11 ≤ b → φ a = φ b → a = b

theorem Park.inj_all {φ : Nat → Nat} (h : Park φ) (a b : Nat) (e : φ a = φ b) : a = b := by
  by_cases ha : a < 11
  · by_cases hb : b < 11
    · rw [h.low a ha, h.low b hb] at e; exact e
    · have := h.big b (by omega); rw [h.low a ha] at e; omega
  · by_cases hb : b < 11
    · have := h.big a (by omega); rw [h.low b hb] at e; omega
    · exact h.inj a b (by omega) (by omega) e

theorem pad_map (φ : Nat → Nat) (h0 : φ 0 = 0) (l : List Nat) : pad (l.map φ) = (pad l).map φ := by
  simp [pad, List.map_replicate, h0]

theorem getD_map0 (φ : Nat → Nat) (h0 : φ 0 = 0) (l : List Nat) (k : Nat) :
    (l.map φ).getD k 0 = φ (l.getD k 0) := by
  simp only [List.getD_eq_getElem?_getD, List.getElem?_map]
  cases l[k]? <;> simp [h0]

/-- phi commutes with a calm move -/
theorem mv_rel (φ : Nat → Nat) (hφ : Park φ) (d : Nat) (b : Nat → Nat) (hc : Calm d b) :
    (fun j => φ (mv d b j)) = mv d (fun j => φ (b j)) := by
  funext j
  have h0 : φ 0 = 0 := (hφ.zero 0).mpr rfl
  unfold mv
  by_cases hj : j < 16
  · rw [if_pos hj, if_pos hj]
    have e : (lineOf d j).map (fun j => φ (b j)) = ((lineOf d j).map b).map φ := by rw [List.map_map]; rfl
    rw [e, slide_small φ 11 hφ.zero hφ.low hφ.big hφ.inj _ (hc j hj), pad_map φ h0, getD_map0 φ h0]
  · rw [if_neg hj, if_neg hj]

/-- a calm move is legal on b exactly when it is legal on phi(b) -/
theorem legal_rel (φ : Nat → Nat) (hφ : Park φ) (d : Nat) (b : Nat → Nat) (hc : Calm d b) :
    mv d b ≠ b ↔ mv d (fun j => φ (b j)) ≠ (fun j => φ (b j)) := by
  rw [← mv_rel φ hφ d b hc]
  constructor
  · intro h e
    apply h
    funext j
    exact hφ.inj_all _ _ (congrFun e j)
  · intro h e
    apply h
    rw [e]

/-- a turn: the move d, then a spawn of v on the cell j if it is empty -/
def turn (b : Nat → Nat) (st : Nat × Nat × Nat) : Nat → Nat :=
  fun k => if k = st.2.1 ∧ mv st.1 b st.2.1 = 0 then st.2.2 else mv st.1 b k

def play (b : Nat → Nat) : List (Nat × Nat × Nat) → Nat → Nat
  | [] => b
  | st :: l => play (turn b st) l

/-- every move of the game is calm on the board it is played on -/
def CalmPlay : (Nat → Nat) → List (Nat × Nat × Nat) → Prop
  | _, [] => True
  | b, st :: l => Calm st.1 b ∧ CalmPlay (turn b st) l

theorem turn_rel (φ : Nat → Nat) (hφ : Park φ) (b : Nat → Nat) (st : Nat × Nat × Nat) (hc : Calm st.1 b)
    (hv : st.2.2 < 11) : (fun k => φ (turn b st k)) = turn (fun j => φ (b j)) st := by
  have hm := mv_rel φ hφ st.1 b hc
  funext k
  unfold turn
  rw [← hm]
  have hz : (φ (mv st.1 b st.2.1) = 0) ↔ (mv st.1 b st.2.1 = 0) := hφ.zero _
  by_cases h : k = st.2.1 ∧ mv st.1 b st.2.1 = 0
  · rw [if_pos h, if_pos ⟨h.1, hz.mpr h.2⟩, hφ.low _ hv]
  · rw [if_neg h, if_neg (fun h' => h ⟨h'.1, hz.mp h'.2⟩)]

/-- the table's game is phi of the real game while every move is calm (spawns are 2 or 4: exponents 1 or 2) -/
theorem play_rel (φ : Nat → Nat) (hφ : Park φ) : ∀ (steps : List (Nat × Nat × Nat)) (b : Nat → Nat),
    (∀ st ∈ steps, st.2.2 < 11) → CalmPlay b steps →
    (fun k => φ (play b steps k)) = play (fun j => φ (b j)) steps
  | [], _, _, _ => rfl
  | st :: l, b, hv, hc => by
    have h1 := turn_rel φ hφ b st hc.1 (hv st (by simp))
    have ih := play_rel φ hφ l (turn b st) (fun x hx => hv x (by simp [hx])) hc.2
    show (fun k => φ (play (turn b st) l k)) = play (turn (fun j => φ (b j)) st) l
    rw [ih, h1]

/-! The two parked sets in play. -/

/-- {16384, 8192, 2048}: rel3 writes the 2048 as a 4096; phi swaps 11 and 12 -/
def sw (a : Nat) : Nat := if a = 11 then 12 else if a = 12 then 11 else a

/-- {16384, 4096, 2048}: rel3 writes the 4096 as an 8192 and the 2048 as a 4096; phi cycles 11 to 12 to 13 to 11 -/
def cy (a : Nat) : Nat := if a = 11 then 12 else if a = 12 then 13 else if a = 13 then 11 else a

theorem park_sw : Park sw := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro a; unfold sw; split <;> (try split) <;> omega
  · intro a ha; unfold sw; split <;> (try split) <;> omega
  · intro a ha; unfold sw; split <;> (try split) <;> omega
  · intro a b _ _ e; unfold sw at e
    repeat' (split at e)
    all_goals omega

theorem park_cy : Park cy := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · intro a; unfold cy; split <;> (try split) <;> (try split) <;> omega
  · intro a ha; unfold cy; split <;> (try split) <;> (try split) <;> omega
  · intro a ha; unfold cy; split <;> (try split) <;> (try split) <;> omega
  · intro a b _ _ e; unfold cy at e
    repeat' (split at e)
    all_goals omega

/-- rel3 as a cell map: exactly the parked cells change, the largest to 14, the next to 13, the smallest to 12 -/
theorem rel3_141311 (b : Nat → Nat) (hb : ∀ j, j < 16 → b j ≠ 12) :
    ∀ j, j < 16 → sw (b j) = (if b j = 11 then 12 else b j) := by
  intro j hj; unfold sw; have := hb j hj; split <;> (try split) <;> simp_all

theorem rel3_141211 (b : Nat → Nat) (hb : ∀ j, j < 16 → b j ≠ 13) :
    ∀ j, j < 16 → cy (b j) = (if b j = 12 then 13 else if b j = 11 then 12 else b j) := by
  intro j hj; unfold cy; have := hb j hj; split <;> (try split) <;> (try split) <;> simp_all

/-! The move that merges two 1024 tiles (MATH.md Lemma 146, the last step). -/

/-- a cell of the real board x and the same cell of the table's board y: relabelled, or the new 2048 in both -/
def R (φ : Nat → Nat) (x y : Nat) : Prop := y = φ x ∨ (x = 11 ∧ y = 11)

inductive F2 (φ : Nat → Nat) : List Nat → List Nat → Prop
  | nil : F2 φ [] []
  | cons {x y l l'} : R φ x y → F2 φ l l' → F2 φ (x :: l) (y :: l')

theorem F2_map (φ : Nat → Nat) : ∀ l : List Nat, F2 φ l (l.map φ)
  | [] => F2.nil
  | x :: l => F2.cons (Or.inl rfl) (F2_map φ l)

theorem adj_cons2 (a b x : Nat) (t : List Nat) (h : AdjPair x t) : AdjPair x (a :: b :: t) := by
  obtain ⟨l1, l2, e⟩ := h; exact ⟨a :: b :: l1, l2, by rw [e]; rfl⟩

theorem adj_cons1 (a x : Nat) (t : List Nat) (h : AdjPair x t) : AdjPair x (a :: t) := by
  obtain ⟨l1, l2, e⟩ := h; exact ⟨a :: l1, l2, by rw [e]; rfl⟩

theorem rmcc (a b : Nat) (t : List Nat) :
    merge (a :: b :: t) = if a = b then (a + 1) :: merge t else a :: merge (b :: t) := by
  rw [merge]

/-- the merge of a line whose equal neighbours are all 1024 or less -/
theorem merge_F2 (φ : Nat → Nat) (hφ : Park φ) : ∀ c : List Nat, (∀ x, AdjPair x c → x ≤ 10) →
    F2 φ (merge c) (merge (c.map φ))
  | [], _ => by simp [merge]; exact F2.nil
  | [a], _ => by simp [merge]; exact F2.cons (Or.inl rfl) F2.nil
  | a :: b :: t, h => by
    simp only [List.map_cons]
    by_cases hab : a = b
    · subst hab
      rw [rmcc, rmcc, if_pos rfl, if_pos rfl]
      have ha := h a ⟨[], t, rfl⟩
      refine F2.cons ?_ (merge_F2 φ hφ t (fun x hx => h x (adj_cons2 a a x t hx)))
      by_cases h10 : a = 10
      · right; subst h10; rw [hφ.low 10 (by omega)]; exact ⟨rfl, rfl⟩
      · left; rw [hφ.low a (by omega), hφ.low (a + 1) (by omega)]
    · have hab' : φ a ≠ φ b := fun e => hab (hφ.inj_all a b e)
      rw [rmcc, rmcc, if_neg hab, if_neg hab']
      have ih := merge_F2 φ hφ (b :: t) (fun x hx => h x (adj_cons1 a x (b :: t) hx))
      simp only [List.map_cons] at ih
      exact F2.cons (Or.inl rfl) ih
termination_by c => c.length

theorem F2_length {φ : Nat → Nat} : ∀ {l l' : List Nat}, F2 φ l l' → l.length = l'.length
  | _, _, F2.nil => rfl
  | _, _, F2.cons _ h => by simp [F2_length h]

theorem F2_pad (φ : Nat → Nat) (h0 : φ 0 = 0) {l l' : List Nat} (h : F2 φ l l') : F2 φ (pad l) (pad l') := by
  unfold pad
  rw [← F2_length h]
  generalize 4 - l.length = n
  induction h with
  | nil =>
    simp only [List.nil_append]
    induction n with
    | zero => exact F2.nil
    | succ n ih => exact F2.cons (Or.inl h0.symm) ih
  | cons hr _ ih => exact F2.cons hr ih

theorem F2_getD (φ : Nat → Nat) (h0 : φ 0 = 0) : ∀ {l l' : List Nat}, F2 φ l l' → ∀ k, R φ (l.getD k 0) (l'.getD k 0)
  | _, _, F2.nil, _ => by simp [R, h0]
  | _, _, F2.cons hr _, 0 => by simpa using hr
  | _, _, F2.cons _ h, k + 1 => by simpa using F2_getD φ h0 h k

/-- Every move with no equal neighbours above 1024 (two 1024s may merge): each cell of the table's board is the
relabelled real cell, or both hold a 2048 made by this move. -/
theorem split_cells (φ : Nat → Nat) (hφ : Park φ) (d : Nat) (b : Nat → Nat)
    (hw : ∀ j, j < 16 → ∀ a, AdjPair a (compact ((lineOf d j).map b)) → a ≤ 10) :
    ∀ j, R φ (mv d b j) (mv d (fun j => φ (b j)) j) := by
  intro j
  have h0 : φ 0 = 0 := (hφ.zero 0).mpr rfl
  unfold mv
  by_cases hj : j < 16
  · rw [if_pos hj, if_pos hj]
    have e : (lineOf d j).map (fun j => φ (b j)) = ((lineOf d j).map b).map φ := by rw [List.map_map]; rfl
    rw [e]
    unfold slide
    rw [compact_map φ hφ.zero]
    exact F2_getD φ h0 (F2_pad φ h0 (merge_F2 φ hφ _ (hw j hj))) _
  · rw [if_neg hj, if_neg hj]; exact Or.inl rfl

/-- So a cell where the table's board shows a 2048 holds a 2048 on the real board, unless the real cell holds the
tile that phi writes as 11 (12 for `sw`, 13 for `cy`); and a real 2048 shows in the table as a 2048 or as phi 11. -/
theorem split_2048 (φ : Nat → Nat) (hφ : Park φ) (d : Nat) (b : Nat → Nat)
    (hw : ∀ j, j < 16 → ∀ a, AdjPair a (compact ((lineOf d j).map b)) → a ≤ 10) (j : Nat) :
    (mv d (fun j => φ (b j)) j = 11 → mv d b j = 11 ∨ φ (mv d b j) = 11) ∧
    (mv d b j = 11 → mv d (fun j => φ (b j)) j = 11 ∨ mv d (fun j => φ (b j)) j = φ 11) := by
  have h := split_cells φ hφ d b hw j
  constructor
  · intro ht; rcases h with e | ⟨e, _⟩
    · right; rw [← e]; exact ht
    · left; exact e
  · intro hr; rcases h with e | ⟨_, e⟩
    · right; rw [e, hr]
    · left; exact e

/-! Values after a slide: no new value except a + 1 for a pair a. This closes Lemma 146. -/

theorem merge_mem : ∀ (c : List Nat) (x : Nat), x ∈ merge c → x ∈ c ∨ ∃ a, AdjPair a c ∧ x = a + 1
  | [], x, h => by simp [merge] at h
  | [a], x, h => by simp [merge] at h; left; simp [h]
  | a :: b :: t, x, h => by
    rw [rmcc] at h
    split at h
    · rename_i hab
      subst hab
      simp only [List.mem_cons] at h
      rcases h with rfl | h
      · right; exact ⟨a, ⟨[], t, rfl⟩, rfl⟩
      · rcases merge_mem t x h with h1 | ⟨a', hp, e⟩
        · left; simp [h1]
        · right; exact ⟨a', adj_cons2 _ _ _ _ hp, e⟩
    · simp only [List.mem_cons] at h
      rcases h with rfl | h
      · left; simp
      · rcases merge_mem (b :: t) x h with h1 | ⟨a', hp, e⟩
        · left; exact List.mem_cons_of_mem _ h1
        · right; exact ⟨a', adj_cons1 _ _ _ hp, e⟩
termination_by c => c.length

theorem getD_mem0 (l : List Nat) (k : Nat) : l.getD k 0 ∈ l ∨ l.getD k 0 = 0 := by
  rw [List.getD_eq_getElem?_getD]
  cases h : l[k]? with
  | none => right; rfl
  | some v => left; simp only [Option.getD_some]; exact List.mem_of_getElem? h

theorem lineOf_lt (d j : Nat) (hj : j < 16) : ∀ x ∈ lineOf d j, x < 16 := by
  intro x hx
  match d with
  | 0 => simp [lineOf] at hx; omega
  | 1 => simp [lineOf] at hx; omega
  | 2 => simp [lineOf] at hx; omega
  | _ + 3 => simp [lineOf] at hx; omega

/-- a value c above every merge of the move and absent from the board stays absent after the move -/
theorem mv_absent (d : Nat) (b : Nat → Nat) (c : Nat) (hc0 : c ≠ 0) (hb : ∀ j, j < 16 → b j ≠ c)
    (hw : ∀ j, j < 16 → ∀ a, AdjPair a (compact ((lineOf d j).map b)) → a + 1 ≠ c) :
    ∀ j, j < 16 → mv d b j ≠ c := by
  intro j hj e
  unfold mv at e
  rw [if_pos hj] at e
  rcases getD_mem0 (pad (slide ((lineOf d j).map b))) (posOf d j) with hm | hz
  · rw [e] at hm
    unfold pad at hm
    rcases List.mem_append.mp hm with hm | hm
    · unfold slide at hm
      rcases merge_mem _ c hm with hm | ⟨a, hp, ea⟩
      · have hm' : c ∈ (lineOf d j).map b := (List.mem_filter.mp hm).1
        obtain ⟨x, hx, ex⟩ := List.mem_map.mp hm'
        exact hb x (lineOf_lt d j hj x hx) ex
      · exact hw j hj a hp ea.symm
    · exact hc0 (List.eq_of_mem_replicate hm)
  · exact hc0 (e ▸ hz)

theorem sw_ne11 (x : Nat) (hx : x ≠ 12) : sw x ≠ 11 := by
  intro e; unfold sw at e
  by_cases h1 : x = 11
  · rw [if_pos h1] at e; omega
  · rw [if_neg h1] at e
    by_cases h2 : x = 12
    · exact hx h2
    · rw [if_neg h2] at e; exact h1 e

theorem cy_ne11 (x : Nat) (hx : x ≠ 13) : cy x ≠ 11 := by
  intro e; unfold cy at e
  by_cases h1 : x = 11
  · rw [if_pos h1] at e; omega
  · rw [if_neg h1] at e
    by_cases h2 : x = 12
    · rw [if_pos h2] at e; omega
    · rw [if_neg h2] at e
      by_cases h3 : x = 13
      · exact hx h3
      · rw [if_neg h3] at e; exact h1 e

/-- Lemma 146 closed, set {16384, 8192, 2048}: on the move that makes the 2048, a cell where the table sees a 2048
holds a 2048 on the real board, and a real 2048 shows in the table as a 2048 or as the relabelled parked 2048. -/
theorem split_sw (d : Nat) (b : Nat → Nat) (hb : ∀ j, j < 16 → b j ≠ 12)
    (hw : ∀ j, j < 16 → ∀ a, AdjPair a (compact ((lineOf d j).map b)) → a ≤ 10) (j : Nat) (hj : j < 16) :
    (mv d (fun j => sw (b j)) j = 11 → mv d b j = 11) ∧
    (mv d b j = 11 → mv d (fun j => sw (b j)) j = 11 ∨ mv d (fun j => sw (b j)) j = 12) := by
  have h := split_2048 sw park_sw d b hw j
  have hn := mv_absent d b 12 (by decide) hb (fun j hj a hp => by have := hw j hj a hp; omega) j hj
  constructor
  · intro ht
    rcases h.1 ht with e | e
    · exact e
    · exact absurd e (sw_ne11 _ hn)
  · intro hr; exact h.2 hr

/-- the same for the set {16384, 4096, 2048} -/
theorem split_cy (d : Nat) (b : Nat → Nat) (hb : ∀ j, j < 16 → b j ≠ 13)
    (hw : ∀ j, j < 16 → ∀ a, AdjPair a (compact ((lineOf d j).map b)) → a ≤ 10) (j : Nat) (hj : j < 16) :
    (mv d (fun j => cy (b j)) j = 11 → mv d b j = 11) ∧
    (mv d b j = 11 → mv d (fun j => cy (b j)) j = 11 ∨ mv d (fun j => cy (b j)) j = 12) := by
  have h := split_2048 cy park_cy d b hw j
  have hn := mv_absent d b 13 (by decide) hb (fun j hj a hp => by have := hw j hj a hp; omega) j hj
  constructor
  · intro ht
    rcases h.1 ht with e | e
    · exact e
    · exact absurd e (cy_ne11 _ hn)
  · intro hr; exact h.2 hr

#print axioms mv_rel
#print axioms legal_rel
#print axioms play_rel
#print axioms park_sw
#print axioms park_cy
#print axioms rel3_141311
#print axioms rel3_141211
#print axioms split_cells
#print axioms split_2048
#print axioms split_sw
#print axioms split_cy
