-- Lemma 56: the error of a value function along one played game is the sum of its one-step errors
-- plus its error at the end of the stretch. No expectation, no assumption on V.
-- v t = value of the afterstate at step t, r t = reward of the move from step t to step t+1.

/-- score made on steps t, t+1, ..., t+n-1 -/
def ret (r : Nat → Int) (t : Nat) : Nat → Int
  | 0 => 0
  | n + 1 => r t + ret r (t + 1) n

/-- sum of the one-step errors V(t) - (r(t) + V(t+1)) on the same steps -/
def tdsum (v r : Nat → Int) (t : Nat) : Nat → Int
  | 0 => 0
  | n + 1 => (v t - (r t + v (t + 1))) + tdsum v r (t + 1) n

theorem telescope (v r : Nat → Int) (n : Nat) : ∀ t, v t - ret r t n = tdsum v r t n + v (t + n) := by
  induction n with
  | zero => intro t; simp [ret, tdsum]
  | succ n ih =>
    intro t
    have h := ih (t + 1)
    have e : t + 1 + n = t + (n + 1) := by omega
    rw [e] at h
    simp only [ret, tdsum]
    omega

/-- split at an exit step m ≤ n: error over n steps = error inside the first m steps + error from the exit on -/
theorem ret_split (r : Nat → Int) (m k : Nat) : ∀ t, ret r t (m + k) = ret r t m + ret r (t + m) k := by
  induction m with
  | zero => intro t; simp [ret]
  | succ m ih =>
    intro t
    have h := ih (t + 1)
    have e1 : m + 1 + k = (m + k) + 1 := by omega
    have e2 : t + 1 + m = t + (m + 1) := by omega
    rw [e1]; rw [e2] at h
    simp only [ret]
    omega

theorem exit_split (v r : Nat → Int) (m k t : Nat) :
    v t - ret r t (m + k) = (v t - ret r t m - v (t + m)) + (v (t + m) - ret r (t + m) k) := by
  rw [ret_split]; omega

/-- if every one-step error on the stretch is at most d in absolute value, the error at the start is within
    n * d of the error at the end -/
theorem tdsum_bound (v r : Nat → Int) (d : Int) (n : Nat) :
    ∀ t, (∀ i, i < n → v (t + i) - (r (t + i) + v (t + i + 1)) ≤ d) → tdsum v r t n ≤ n * d := by
  induction n with
  | zero => intro t _; simp [tdsum]
  | succ n ih =>
    intro t h
    have h0 := h 0 (by omega)
    have hs : ∀ i, i < n → v (t + 1 + i) - (r (t + 1 + i) + v (t + 1 + i + 1)) ≤ d := by
      intro i hi
      have := h (i + 1) (by omega)
      have e : t + (i + 1) = t + 1 + i := by omega
      rw [e] at this; exact this
    have := ih (t + 1) hs
    simp only [tdsum]
    simp at h0
    have e : ((n + 1 : Nat) : Int) * d = (n : Int) * d + d := by
      rw [Int.natCast_succ, Int.add_mul, Int.one_mul]
    rw [e]; omega

#print axioms telescope
#print axioms exit_split
#print axioms tdsum_bound
