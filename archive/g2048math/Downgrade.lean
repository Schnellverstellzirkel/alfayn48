/-! Downgrading is exact. One 2048 move on one line, as in Frozen.lean: drop the empty cells (0), then merge
equal neighbours from the wall side, each tile at most once. Values are exponents (tile 2^v).
`dg m` lowers every exponent above m by one (it halves every tile above 2^m).
`downgrade_move`: on a line with no 2^m tile, where no tile above 2^m appears twice, the move commutes with
`dg m` and gives the same points. Unlike `move_map` in Frozen.lean the relabelling is not injective on all
values (`dg m m = dg m (m+1)`), only on the values of the line, and that is enough. -/

def merge : List Nat → List Nat × Nat
  | a :: b :: t =>
    if a = b then ((a + 1) :: (merge t).1, (merge t).2 + 2 ^ (a + 1))
    else (a :: (merge (b :: t)).1, (merge (b :: t)).2)
  | l => (l, 0)

def Ok (φ : Nat → Nat) : List Nat → Prop
  | a :: b :: t => (a = b → φ a = a ∧ φ (a + 1) = a + 1) ∧ Ok φ (b :: t)
  | _ => True

theorem ok_tail (φ : Nat → Nat) (x : Nat) (t : List Nat) (h : Ok φ (x :: t)) : Ok φ t := by
  match t, h with
  | [], _ => trivial
  | [_], _ => trivial
  | b :: c :: u, h => exact h.2

/-- `merge_map` of Frozen.lean with injectivity asked only on the values of the line. -/
theorem merge_map_on (φ : Nat → Nat) :
    ∀ l : List Nat, (∀ a, a ∈ l → ∀ b, b ∈ l → φ a = φ b → a = b) → Ok φ l →
      merge (l.map φ) = ((merge l).1.map φ, (merge l).2)
  | [], _, _ => by simp [merge]
  | [a], _, _ => by simp [merge]
  | a :: b :: t, inj, h => by
    have h1 := h.1
    have h2 : Ok φ (b :: t) := h.2
    by_cases e : a = b
    · subst e
      have ⟨f1, f2⟩ := h1 rfl
      have injt : ∀ x, x ∈ t → ∀ y, y ∈ t → φ x = φ y → x = y :=
        fun x hx y hy q => inj x (by simp [hx]) y (by simp [hy]) q
      have iht := merge_map_on φ t injt (ok_tail φ a t h2)
      simp [merge, iht, f1, f2]
    · have ne : φ a ≠ φ b := fun q => e (inj a (by simp) b (by simp) q)
      have injb : ∀ x, x ∈ b :: t → ∀ y, y ∈ b :: t → φ x = φ y → x = y :=
        fun x hx y hy q => inj x (List.mem_cons_of_mem a hx) y (List.mem_cons_of_mem a hy) q
      have ihb := merge_map_on φ (b :: t) injb h2
      simp only [List.map_cons] at ihb ⊢
      simp [merge, ne, e, ihb]

theorem filter_map_on (φ : Nat → Nat) (z : φ 0 = 0) :
    ∀ l : List Nat, (∀ x, x ∈ l → φ x = 0 → x = 0) → (l.map φ).filter (· ≠ 0) = (l.filter (· ≠ 0)).map φ
  | [], _ => rfl
  | x :: t, h => by
    have ih := filter_map_on φ z t (fun y hy => h y (List.mem_cons_of_mem x hy))
    by_cases hx : x = 0
    · subst hx; simp only [List.map_cons, List.filter_cons, z]; simpa using ih
    · have : φ x ≠ 0 := fun q => hx (h x (by simp) q)
      simp only [List.map_cons, List.filter_cons]; simp only [ne_eq, decide_not] at ih ⊢; simp [hx, this, ih]

/-- lower every exponent above m by one -/
def dg (m v : Nat) : Nat := if v ≤ m then v else v - 1

theorem dg_inj (m a b : Nat) (ha : a ≠ m) (hb : b ≠ m) (h : dg m a = dg m b) : a = b := by
  unfold dg at h; split at h <;> split at h <;> omega

theorem dg_zero (m x : Nat) (hm : 0 < m) (h : dg m x = 0) : x = 0 := by
  unfold dg at h; split at h <;> omega

/-- no 2^m tile and no tile above 2^m twice: every merge is between tiles below 2^m -/
theorem ok_dg (m : Nat) : ∀ c : List Nat, (∀ x, x ∈ c → x ≠ m) → (∀ v, m < v → c.count v ≤ 1) → Ok (dg m) c
  | [], _, _ => trivial
  | [_], _, _ => trivial
  | a :: b :: t, nm, cnt => by
    refine ⟨?_, ok_dg m (b :: t) (fun x hx => nm x (List.mem_cons_of_mem a hx)) (fun v hv => ?_)⟩
    · intro e
      subst e
      have ham : a ≠ m := nm a (by simp)
      have : ¬ m < a := fun hv => by
        have := cnt a hv
        simp at this
      have hlt : a < m := by omega
      unfold dg; constructor <;> (split <;> omega)
    · have := cnt v hv
      rw [List.count_cons] at this
      omega

/-- Downgrading commutes with the move on one line and keeps the points. -/
theorem downgrade_move (m : Nat) (hm : 0 < m) (l : List Nat) (nm : ∀ x, x ∈ l → x ≠ m)
    (cnt : ∀ v, m < v → l.count v ≤ 1) :
    merge ((l.map (dg m)).filter (· ≠ 0)) =
      ((merge (l.filter (· ≠ 0))).1.map (dg m), (merge (l.filter (· ≠ 0))).2) := by
  have z : dg m 0 = 0 := by simp [dg]
  rw [filter_map_on (dg m) z l (fun x _ q => dg_zero m x hm q)]
  have sub : (l.filter (· ≠ 0)).Sublist l := List.filter_sublist
  have mem : ∀ x, x ∈ l.filter (· ≠ 0) → x ∈ l := fun x hx => (List.mem_filter.mp hx).1
  exact merge_map_on (dg m) _
    (fun a ha b hb q => dg_inj m a b (nm a (mem a ha)) (nm b (mem b hb)) q)
    (ok_dg m _ (fun x hx => nm x (mem x hx)) (fun v hv => Nat.le_trans (sub.count_le v) (cnt v hv)))

#print axioms downgrade_move
