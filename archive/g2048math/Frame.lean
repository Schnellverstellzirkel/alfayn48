/-! Frame.lean: the tables of real play do not amplify the error of the exit values (MATH.md Lemma 125).
Values are integers (points). Core Lean only. -/

/-- the max of two values moves by at most the largest move of its arguments -/
theorem max_nonexp (a b a' b' e : Int) (ha : a - a' ≤ e ∧ a' - a ≤ e) (hb : b - b' ≤ e ∧ b' - b ≤ e) :
    max a b - max a' b' ≤ e ∧ max a' b' - max a b ≤ e := by
  simp only [Int.max_def]
  split <;> split <;> omega

/-- one spawn (a 2 with weight 9, a 4 with weight 1): ten times the mean moves by at most ten times e -/
theorem spawn_nonexp (a b a' b' e : Int) (ha : a - a' ≤ e ∧ a' - a ≤ e) (hb : b - b' ≤ e ∧ b' - b ≤ e) :
    (9 * a + b) - (9 * a' + b') ≤ 10 * e ∧ (9 * a' + b') - (9 * a + b) ≤ 10 * e := by omega

/-- a sum over the empty cells: n values that each move by at most e move the sum by at most n e -/
theorem sum_nonexp (e : Int) : ∀ (l l' : List Int), l.length = l'.length →
    (∀ i (h : i < l.length) (h' : i < l'.length), l[i] - l'[i] ≤ e ∧ l'[i] - l[i] ≤ e) →
    l.sum - l'.sum ≤ l.length * e ∧ l'.sum - l.sum ≤ l.length * e
  | [], [], _, _ => by simp
  | [], _ :: _, h, _ => by simp at h
  | _ :: _, [], h, _ => by simp at h
  | x :: l, y :: l', h, hall => by
    have hlen : l.length = l'.length := by simpa using h
    have h0 := hall 0 (by simp) (by simp)
    have ih := sum_nonexp e l l' hlen (fun i hi hi' => by
      have := hall (i + 1) (by simp; omega) (by simp; omega)
      simpa using this)
    simp only [List.getElem_cons_zero] at h0
    simp only [List.sum_cons, List.length_cons]
    have hm : ((l.length + 1 : Nat) : Int) * e = (l.length : Int) * e + e := by
      rw [Int.natCast_add, Int.add_mul]; simp
    omega

/-- a move that leaves the frame: reward plus exit value. The value moves exactly as the exit value does. -/
theorem exit_nonexp (r u u' e : Int) (h : u - u' ≤ e ∧ u' - u ≤ e) : (r + u) - (r + u') ≤ e ∧ (r + u') - (r + u) ≤ e := by omega

/-- the backup keeps the order: larger values below give a larger max -/
theorem max_mono (a b a' b' : Int) (ha : a ≤ a') (hb : b ≤ b') : max a b ≤ max a' b' := by
  simp only [Int.max_def]
  split <;> split <;> omega

/-- more allowed moves never lower the value: the max over the inside moves is at most the max with an exit added -/
theorem lazy_le_eager (inside exit : Int) : inside ≤ max inside exit := by
  simp only [Int.max_def]
  split <;> omega

/-- a dead board is worth 0 under any exit values -/
theorem dead_nonexp (e : Int) (he : 0 ≤ e) : (0 : Int) - 0 ≤ e ∧ (0 : Int) - 0 ≤ e := by omega
