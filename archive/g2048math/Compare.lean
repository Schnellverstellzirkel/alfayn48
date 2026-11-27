/-! Comparison principle on a game that only moves forward (MATH.md Proposition 24).
States are numbered so that every move and every spawn goes to a larger number (the tile sum grows, Lemma 5).
`f v n` is the one-step backup of state `n` from the values `v` of later states (a maximum over moves of
averages over spawns, or the same with the move fixed by a policy). All such backups are monotone. -/

/-- If `W` is at most its own backup, `V` is at least its own backup, and `W ≤ V` on the final states,
then `W ≤ V` everywhere. -/
theorem dag_compare (f : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → f v n ≤ f w n)
    (V W : Nat → Int) (hV : ∀ n, n < N → f V n ≤ V n) (hW : ∀ n, n < N → W n ≤ f W n)
    (hb : ∀ n, N ≤ n → W n ≤ V n) : ∀ n, W n ≤ V n := by
  have key : ∀ k n, N ≤ n + k → W n ≤ V n := by
    intro k
    induction k with
    | zero => intro n h; exact hb n (by omega)
    | succ k ih =>
      intro n h
      by_cases hn : N ≤ n
      · exact hb n hn
      · have hlt : n < N := by omega
        have h1 := hW n hlt
        have h2 := mono W V n (fun m hm => ih m (by omega))
        have h3 := hV n hlt
        omega
  intro n
  exact key N n (by omega)

/-- Two backups, one above the other (for example best move against a fixed move): the fixed point of the
larger backup is above the fixed point of the smaller one. -/
theorem compare_ops (f g : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → f v n ≤ f w n)
    (hfg : ∀ v n, g v n ≤ f v n)
    (V W : Nat → Int) (hV : ∀ n, n < N → V n = f V n) (hW : ∀ n, n < N → W n = g W n)
    (hb : ∀ n, N ≤ n → W n ≤ V n) : ∀ n, W n ≤ V n := by
  apply dag_compare f N mono V W
  · intro n hn; have := hV n hn; omega
  · intro n hn; have h1 := hW n hn; have h2 := hfg W n; omega
  · exact hb

#print axioms dag_compare
#print axioms compare_ops
