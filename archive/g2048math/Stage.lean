/-
Training the first stage against a frozen last stage (MATH.md Lemmas 83 and 84). Core Lean only.
The path of the player: afterstate i has the value V i and the move after it pays r i. The first stage is the
afterstates 0 .. n - 1. Afterstate n is the entry of the last stage.
-/
def sumTo (f : Nat → Int) : Nat → Int
  | 0 => 0
  | n + 1 => sumTo f n + f n

/-- Lemma 83. At the fixed point of TD on the first stage, the value of the first afterstate is the rewards before
the entry plus the value of the entry. Nothing after the entry is read. -/
theorem tdfix_prefix (V r : Nat → Int) (n : Nat) (h : ∀ i, i < n → V i = r i + V (i + 1)) :
    V 0 = sumTo r n + V n := by
  induction n with
  | zero => simp [sumTo]
  | succ n ih =>
      have h1 := ih (fun i hi => h i (Nat.lt_succ_of_lt hi))
      have h2 := h n (Nat.lt_succ_self n)
      simp only [sumTo]; omega

/-- The last stage changes by d at the entry. The fixed point of the first stage changes by d on every afterstate
of a path that reaches the entry, however far from the entry. -/
theorem stale_shift (V V' r : Nat → Int) (n : Nat) (d : Int)
    (h : ∀ i, i < n → V i = r i + V (i + 1)) (h' : ∀ i, i < n → V' i = r i + V' (i + 1)) (hd : V' n = V n + d) :
    ∀ k, k ≤ n → V' (n - k) = V (n - k) + d := by
  intro k
  induction k with
  | zero => intro _; simpa using hd
  | succ k ih =>
      intro hk
      have e := ih (Nat.le_of_succ_le hk)
      have i_lt : n - (k + 1) < n := by omega
      have a := h (n - (k + 1)) i_lt
      have b := h' (n - (k + 1)) i_lt
      have s : n - (k + 1) + 1 = n - k := by omega
      rw [s] at a b
      omega

/-- A path that ends before the entry does not read the last stage: the two fixed points agree on it. -/
theorem dead_same (V V' r : Nat → Int) (m : Nat)
    (h : ∀ i, i < m → V i = r i + V (i + 1)) (h' : ∀ i, i < m → V' i = r i + V' (i + 1)) (hd : V' m = V m) :
    V' 0 = V 0 := by
  have a := tdfix_prefix V r m h
  have b := tdfix_prefix V' r m h'
  omega

/-- Lemma 84, a stale first stage at the crossing. Move 1 enters the last stage (reward r1, new value L + d). Move 2
stays in the first stage: its stale value is E and its true value is E + d, because its path reaches the last stage
later (stale_shift). Staying is better by a with 0 < a ≤ d. The stale player crosses and the consistent player stays. -/
theorem stale_rush (r1 r2 L E d a : Int) (ha : a = (r2 + (E + d)) - (r1 + (L + d))) (h0 : 0 < a) (h1 : a ≤ d) :
    r1 + (L + d) ≥ r2 + E ∧ ¬ (r1 + (L + d) ≥ r2 + (E + d)) := by omega

/-- The same with a last stage that got worse by d: the stale player stays although crossing is better by a ≤ d. -/
theorem stale_delay (r1 r2 L E d a : Int) (ha : a = (r1 + (L - d)) - (r2 + (E - d))) (h0 : 0 < a) (h1 : a < d) :
    ¬ (r1 + (L - d) ≥ r2 + E) ∧ r1 + (L - d) ≥ r2 + (E - d) := by omega

/-- The loss of the stale player at one crossing is at most the change d of the last stage. -/
theorem stale_loss_le (r1 r2 L E d : Int) (hc : r1 + (L + d) ≥ r2 + E) :
    (r2 + (E + d)) - (r1 + (L + d)) ≤ d := by omega
