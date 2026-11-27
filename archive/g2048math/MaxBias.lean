/-! Maximization bias of the greedy TD target (Lemma 12).
A noise scenario s has a natural weight w_s and a vector v_s of move values (true value plus that scenario's error).
TD's target averages max_a v_s(a) over scenarios. That average is at least the average of any single move, so it is
at least the max over moves of the averaged values. When the errors average to zero, the target is at least the
true max: greedy TD targets can only overestimate. -/

def lmax : List Int → Int
  | [] => 0
  | [a] => a
  | a :: b :: t => max a (lmax (b :: t))

theorem lmax_ge : ∀ (l : List Int) (i : Nat) (h : i < l.length), l[i] ≤ lmax l
  | [], _, h => by simp at h
  | [a], 0, _ => by simp [lmax]
  | [a], i + 1, h => by simp at h
  | a :: b :: t, 0, _ => by simp [lmax]; omega
  | a :: b :: t, i + 1, h => by
    have ih := lmax_ge (b :: t) i (by simp at h ⊢; omega)
    simp only [lmax, List.getElem_cons_succ]
    omega

/-- weighted sum over scenarios of the max over moves -/
def sumMax : List (Nat × List Int) → Int
  | [] => 0
  | (w, v) :: t => (w : Int) * lmax v + sumMax t

/-- weighted sum over scenarios of the value of move i -/
def sumAt (i : Nat) : List (Nat × List Int) → Int
  | [] => 0
  | (w, v) :: t => (w : Int) * v.getD i 0 + sumAt i t

theorem sumAt_le_sumMax (i : Nat) : ∀ (S : List (Nat × List Int)),
    (∀ p ∈ S, i < p.2.length) → sumAt i S ≤ sumMax S
  | [], _ => by simp [sumAt, sumMax]
  | (w, v) :: t, h => by
    have hi : i < v.length := h (w, v) (by simp)
    have ih := sumAt_le_sumMax i t (fun p hp => h p (by simp [hp]))
    have hg : v.getD i 0 ≤ lmax v := by
      have e : v.getD i 0 = v[i] := by simp [List.getD, hi]
      rw [e]; exact lmax_ge v i hi
    have hw : (0 : Int) ≤ (w : Int) := Int.natCast_nonneg w
    have := Int.mul_le_mul_of_nonneg_left hg hw
    simp only [sumAt, sumMax]
    omega

/-- the target sumMax is at least the max over moves of the averaged move values (all scaled by the total weight) -/
theorem max_of_avg_le_avg_of_max (S : List (Nat × List Int)) (n : Nat)
    (h : ∀ p ∈ S, p.2.length = n) (hn : 0 < n) :
    lmax ((List.range n).map (fun i => sumAt i S)) ≤ sumMax S := by
  have key : ∀ (l : List Int), l ≠ [] → (∀ x ∈ l, x ≤ sumMax S) → lmax l ≤ sumMax S := by
    intro l
    induction l with
    | nil => intro h; exact absurd rfl h
    | cons a t ih =>
      intro _ hx
      cases t with
      | nil => simp [lmax]; exact hx a (by simp)
      | cons b u =>
        have h1 := hx a (by simp)
        have h2 := ih (by simp) (fun x hx' => hx x (by simp [hx']))
        simp only [lmax]; omega
  apply key
  · simp; omega
  · intro x hx
    simp at hx
    obtain ⟨i, hi, rfl⟩ := hx
    exact sumAt_le_sumMax i S (fun p hp => by rw [h p hp]; exact hi)

#print axioms max_of_avg_le_avg_of_max
