import Symm
/-!
SurvSym.lean: the survival value is the same on a board and on its mirror and transpose (MATH.md Lemma 143).

`surv n a` of Survive.lean is the exact survival value that survive.rs computes (Lemma 138). Here:
`surv n (refl a) = surv n a` and `surv n (tr a) = surv n a` for every board a of 16 cells and every n. The mirror
and the transpose generate the 8 symmetries of the square, so the value is the same on all 8 images of a board.
What it certifies: a memo or a table of survival values may be keyed by one canonical image of each board, which
stores up to 8 times fewer boards, and a search may merge the 8 images. Core Lean only.

The proof is generic: a board map s with a cell map c and a direction map, such that s commutes with the moves,
with the spawns and with the cell reads, and c permutes the 16 cells.
-/

theorem mx_comm (x y : Rat) : mx x y = mx y x := by unfold mx; grind

theorem mx4 (a b c d : Rat) : mx (mx (mx c d) a) b = mx (mx (mx a b) c) d := by unfold mx; grind

theorem rsum_perm {l l' : List Rat} (h : l.Perm l') : rsum l = rsum l' := by
  induction h with
  | nil => rfl
  | cons x _ ih => simp only [rsum, ih]
  | swap x y l => simp only [rsum]; grind
  | trans _ _ ih1 ih2 => exact ih1.trans ih2

/-- the generic step: a board map s that commutes with spawns and cell reads, under which best is invariant,
keeps the survival value -/
theorem surv_sym (s : List Nat → List Nat) (c : Nat → Nat)
    (hlen : ∀ b : List Nat, b.length = 16 → (s b).length = 16)
    (hget : ∀ b : List Nat, b.length = 16 → ∀ j, j < 16 → (s b).getD j 1 = b.getD (c j) 1)
    (hset : ∀ b : List Nat, b.length = 16 → ∀ j, j < 16 → ∀ v, (s b).set j v = s (b.set (c j) v))
    (hperm : ((List.range 16).map c).Perm (List.range 16))
    (hbest : ∀ f : List Nat → Rat, (∀ x : List Nat, x.length = 16 → f (s x) = f x) →
      ∀ b : List Nat, b.length = 16 → best f (s b) = best f b) :
    ∀ n (a : List Nat), a.length = 16 → surv n (s a) = surv n a
  | 0, a, _ => by simp [surv]
  | n + 1, a, ha => by
    have ih := surv_sym s c hlen hget hset hperm hbest n
    have hE : empties (s a) = (List.range 16).filter (fun j => a.getD (c j) 1 == 0) := by
      unfold empties
      apply List.filter_congr
      intro j hj
      rw [hget a ha j (List.mem_range.mp hj)]
    have hP : ((empties (s a)).map c).Perm (empties a) := by
      rw [hE]; unfold empties
      have e : ((List.range 16).map c).filter (fun j => a.getD j 1 == 0)
          = ((List.range 16).filter (fun j => a.getD (c j) 1 == 0)).map c := by
        rw [List.filter_map]; rfl
      rw [← e]
      exact hperm.filter _
    have hl : (empties (s a)).length = (empties a).length := by
      rw [← hP.length_eq, List.length_map]
    have hF : (empties (s a)).map
        (fun j => 9/10 * best (surv n) ((s a).set j 2) + 1/10 * best (surv n) ((s a).set j 4))
        = ((empties (s a)).map c).map
        (fun j => 9/10 * best (surv n) (a.set j 2) + 1/10 * best (surv n) (a.set j 4)) := by
      rw [List.map_map]
      apply List.map_congr_left
      intro j hj
      have hj16 : j < 16 := by
        rw [hE] at hj; exact List.mem_range.mp (List.mem_filter.mp hj).1
      simp only [Function.comp]
      rw [hset a ha j hj16 2, hset a ha j hj16 4,
        hbest _ ih _ (by rw [List.length_set]; exact ha), hbest _ ih _ (by rw [List.length_set]; exact ha)]
    have he : empties (s a) = [] ↔ empties a = [] := by
      rw [← List.length_eq_zero_iff, ← List.length_eq_zero_iff, hl]
    rw [surv, surv]
    by_cases h : empties a = []
    · rw [if_pos (he.mpr h), if_pos h]
    · rw [if_neg (mt he.mp h), if_neg h, hF, rsum_perm (hP.map _), hl]

/-! The mirror. -/

theorem rcell_lt (j : Nat) (hj : j < 16) : rcell j < 16 := by unfold rcell; omega
theorem rcell_rcell (j : Nat) (hj : j < 16) : rcell (rcell j) = j := by unfold rcell; omega

theorem refl_get (b : List Nat) (hb : b.length = 16) (j : Nat) (hj : j < 16) :
    (refl b).getD j 1 = b.getD (rcell j) 1 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 ∨ j = 10 ∨ j = 11 ∨
      j = 12 ∨ j = 13 ∨ j = 14 ∨ j = 15 := by omega
  rcases this with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

theorem refl_set' (b : List Nat) (hb : b.length = 16) (j : Nat) (hj : j < 16) (v : Nat) :
    (refl b).set j v = refl (b.set (rcell j) v) := by
  rw [refl_set b hb (rcell j) v (rcell_lt j hj), rcell_rcell j hj]

theorem refl_inj (x y : List Nat) (hx : x.length = 16) (hy : y.length = 16) (h : refl x = refl y) : x = y := by
  rw [← refl_refl x hx, ← refl_refl y hy, h]

theorem tr_inj (x y : List Nat) (hx : x.length = 16) (hy : y.length = 16) (h : tr x = tr y) : x = y := by
  rw [← tr_tr x hx, ← tr_tr y hy, h]

/-- the value of one move is carried over by a board map s that is one to one -/
theorem move_val (s : List Nat → List Nat) (f : List Nat → Rat) (b m : List Nat)
    (hinj : s m = s b → m = b) (hf : f (s m) = f m) :
    (if s m ≠ s b then f (s m) else 0) = (if m ≠ b then f m else 0) := by
  by_cases h : m = b
  · subst h; simp
  · have h' : s m ≠ s b := fun e => h (hinj e)
    rw [if_pos h', if_pos h, hf]

theorem best_refl (f : List Nat → Rat) (hf : ∀ x : List Nat, x.length = 16 → f (refl x) = f x)
    (b : List Nat) (hb : b.length = 16) : best f (refl b) = best f b := by
  have v : ∀ d, (if refl (mv d b) ≠ refl b then f (refl (mv d b)) else 0) = (if mv d b ≠ b then f (mv d b) else 0) :=
    fun d => move_val refl f b (mv d b) (refl_inj _ _ (mv_length d b hb) hb) (hf _ (mv_length d b hb))
  unfold best
  simp only [← refl_left b hb, ← refl_right b hb, ← refl_up b hb, ← refl_down b hb, v]
  rw [mx_comm (if mv 1 b ≠ b then f (mv 1 b) else 0)]

theorem surv_refl (n : Nat) (a : List Nat) (ha : a.length = 16) : surv n (refl a) = surv n a :=
  surv_sym refl rcell refl_length refl_get refl_set' (by decide) best_refl n a ha

/-! The transpose. -/

theorem tcell_lt (j : Nat) (hj : j < 16) : tcell j < 16 := by unfold tcell; omega
theorem tcell_tcell (j : Nat) (hj : j < 16) : tcell (tcell j) = j := by unfold tcell; omega

theorem tr_get (b : List Nat) (hb : b.length = 16) (j : Nat) (hj : j < 16) :
    (tr b).getD j 1 = b.getD (tcell j) 1 := by
  obtain ⟨a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, rfl⟩ := cells b hb
  have : j = 0 ∨ j = 1 ∨ j = 2 ∨ j = 3 ∨ j = 4 ∨ j = 5 ∨ j = 6 ∨ j = 7 ∨ j = 8 ∨ j = 9 ∨ j = 10 ∨ j = 11 ∨
      j = 12 ∨ j = 13 ∨ j = 14 ∨ j = 15 := by omega
  rcases this with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

theorem tr_set' (b : List Nat) (hb : b.length = 16) (j : Nat) (hj : j < 16) (v : Nat) :
    (tr b).set j v = tr (b.set (tcell j) v) := by
  rw [tr_set b hb (tcell j) v (tcell_lt j hj), tcell_tcell j hj]

theorem best_tr (f : List Nat → Rat) (hf : ∀ x : List Nat, x.length = 16 → f (tr x) = f x)
    (b : List Nat) (hb : b.length = 16) : best f (tr b) = best f b := by
  have v : ∀ d, (if tr (mv d b) ≠ tr b then f (tr (mv d b)) else 0) = (if mv d b ≠ b then f (mv d b) else 0) :=
    fun d => move_val tr f b (mv d b) (tr_inj _ _ (mv_length d b hb) hb) (hf _ (mv_length d b hb))
  unfold best
  simp only [← tr_left b hb, ← tr_right b hb, ← tr_up b hb, ← tr_down b hb, v]
  apply mx4

theorem surv_tr (n : Nat) (a : List Nat) (ha : a.length = 16) : surv n (tr a) = surv n a :=
  surv_sym tr tcell tr_length tr_get tr_set' (by decide) best_tr n a ha

#print axioms surv_refl
#print axioms surv_tr
