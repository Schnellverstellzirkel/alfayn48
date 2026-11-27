/-! Expectimax cannot amplify leaf errors, and cannot remove a uniform bias.
Values are integers (scaled scores); a chance node weights its children by natural numbers.
Max: if two lists differ pointwise by at most e, their maxima differ by at most e.
Weighted sum: if children differ by at most e, weighted sums with total weight W differ by at most W e.
Bias: adding the same constant c to every leaf adds c to every max node and W c to every weighted sum,
so a uniform bias passes through the search unchanged (after normalising by W). -/

def lmax : List Int → Int
  | [] => 0
  | [a] => a
  | a :: b :: t => max a (lmax (b :: t))

theorem lmax_close : ∀ (a b : List Int) (e : Int), a.length = b.length →
    (∀ i (h1 : i < a.length) (h2 : i < b.length), a[i] - b[i] ≤ e ∧ b[i] - a[i] ≤ e) →
    0 ≤ e → lmax a - lmax b ≤ e ∧ lmax b - lmax a ≤ e
  | [], [], e, _, _, he => by simp [lmax]; omega
  | [x], [y], e, _, h, _ => by
    have := h 0 (by simp) (by simp); simp [lmax] at this ⊢; omega
  | x :: x2 :: xs, y :: y2 :: ys, e, hl, h, he => by
    have h0 := h 0 (by simp) (by simp)
    simp at h0
    have ih := lmax_close (x2 :: xs) (y2 :: ys) e (by simp at hl ⊢; omega)
      (fun i h1 h2 => by
        have := h (i + 1) (by simp at h1 ⊢; omega) (by simp at h2 ⊢; omega)
        simpa using this) he
    simp only [lmax]
    constructor <;> omega
  | [], _ :: _, _, hl, _, _ => by simp at hl
  | _ :: _, [], _, hl, _, _ => by simp at hl
  | [_], _ :: _ :: _, _, hl, _, _ => by simp at hl
  | _ :: _ :: _, [_], _, hl, _, _ => by simp at hl

def wsum : List (Nat × Int) → Int
  | [] => 0
  | (w, v) :: t => (w : Int) * v + wsum t

def wtot : List (Nat × Int) → Int
  | [] => 0
  | (w, _) :: t => (w : Int) + wtot t

/-- same weights, children within e of each other -/
def closeW : List (Nat × Int) → List (Nat × Int) → Int → Prop
  | [], [], _ => True
  | (w, x) :: t, (w', y) :: s, e => w = w' ∧ x - y ≤ e ∧ y - x ≤ e ∧ closeW t s e
  | _, _, _ => False

/-- two chance nodes with the same weights whose children differ by at most e -/
theorem wsum_close : ∀ (a b : List (Nat × Int)) (e : Int), 0 ≤ e → closeW a b e →
    wsum a - wsum b ≤ wtot a * e ∧ wsum b - wsum a ≤ wtot a * e
  | [], [], _, _, _ => by simp [wsum, wtot]
  | (w, x) :: t, (w', y) :: s, e, he, h => by
    obtain ⟨hw, h1, h2, ht⟩ := h
    subst hw
    have ih := wsum_close t s e he ht
    simp only [wsum, wtot]
    have hw0 : (0 : Int) ≤ (w : Int) := Int.natCast_nonneg w
    have m1 : (w : Int) * x - (w : Int) * y ≤ (w : Int) * e := by
      rw [← Int.mul_sub]; exact Int.mul_le_mul_of_nonneg_left h1 hw0
    have m2 : (w : Int) * y - (w : Int) * x ≤ (w : Int) * e := by
      rw [← Int.mul_sub]; exact Int.mul_le_mul_of_nonneg_left h2 hw0
    rw [Int.add_mul]
    constructor <;> omega
  | [], _ :: _, _, _, h => by simp [closeW] at h
  | _ :: _, [], _, _, h => by simp [closeW] at h

/-- a uniform shift c of all children shifts the max by exactly c -/
theorem lmax_shift : ∀ (a : List Int) (c : Int), a ≠ [] → lmax (a.map (· + c)) = lmax a + c
  | [], _, h => absurd rfl h
  | [x], c, _ => by simp [lmax]
  | x :: y :: t, c, _ => by
    have ih := lmax_shift (y :: t) c (by simp)
    simp only [List.map] at ih ⊢
    simp only [lmax, ih]
    omega

/-- a uniform shift c of all children shifts the weighted sum by exactly (total weight) c -/
theorem wsum_shift : ∀ (a : List (Nat × Int)) (c : Int),
    wsum (a.map (fun p => (p.1, p.2 + c))) = wsum a + wtot a * c
  | [], _ => by simp [wsum, wtot]
  | (w, x) :: t, c => by
    have ih := wsum_shift t c
    simp only [List.map, wsum, wtot] at ih ⊢
    rw [ih, Int.mul_add, Int.add_mul]; omega

#print axioms lmax_close
#print axioms wsum_close
#print axioms lmax_shift
#print axioms wsum_shift
