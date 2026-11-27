/-! Exit values of a table (MATH.md Proposition 35).
States are numbered so that every move and every spawn goes to a larger number. States below `N` are inside the
table, states from `N` on are exits. `g` is the backup of a fixed policy: additive, monotone, and it reads only
later states. Two value functions of the same policy that differ only by their exit values differ, inside, by the
policy's own average of the exit difference. -/

/-- The difference of two values of one policy satisfies the policy's backup with no reward. -/
theorem exit_diff (g : (Nat → Int) → Nat → Int) (N : Nat)
    (hadd : ∀ v w n, g (fun m => v m + w m) n = g v n + g w n)
    (X Y : Nat → Int) (hX : ∀ n, n < N → X n = g X n) (hY : ∀ n, n < N → Y n = g Y n) :
    ∀ n, n < N → X n - Y n = g (fun m => X m - Y m) n := by
  intro n hn
  have h1 := hX n hn
  have h2 := hY n hn
  have h4 : (fun m => (X m - Y m) + Y m) = X := by
    funext m; omega
  have h3 : g (fun m => (X m - Y m) + Y m) n = g (fun m => X m - Y m) n + g Y n :=
    hadd (fun m => X m - Y m) Y n
  rw [h4] at h3
  omega

/-- A function that satisfies the backup with no reward stays above the lowest exit value: if the policy's backup
is monotone and keeps constants, and the exit difference is at least `e` at every exit, it is at least `e` inside. -/
theorem exit_lower (g : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → g v n ≤ g w n)
    (hconst : ∀ c n, g (fun _ => c) n = c)
    (e : Int) (D : Nat → Int) (hD : ∀ n, n < N → D n = g D n) (hb : ∀ n, N ≤ n → e ≤ D n) : ∀ n, e ≤ D n := by
  have key : ∀ k n, N ≤ n + k → e ≤ D n := by
    intro k
    induction k with
    | zero => intro n h; exact hb n (by omega)
    | succ k ih =>
      intro n h
      by_cases hn : N ≤ n
      · exact hb n hn
      · have hlt : n < N := by omega
        have h1 := hD n hlt
        have h3 := mono (fun _ => e) D n (fun m hm => ih m (by omega))
        have h4 := hconst e n
        omega
  intro n
  exact key N n (by omega)

/-- The same from above. -/
theorem exit_upper (g : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → g v n ≤ g w n)
    (hconst : ∀ c n, g (fun _ => c) n = c)
    (e : Int) (D : Nat → Int) (hD : ∀ n, n < N → D n = g D n) (hb : ∀ n, N ≤ n → D n ≤ e) : ∀ n, D n ≤ e := by
  have key : ∀ k n, N ≤ n + k → D n ≤ e := by
    intro k
    induction k with
    | zero => intro n h; exact hb n (by omega)
    | succ k ih =>
      intro n h
      by_cases hn : N ≤ n
      · exact hb n hn
      · have hlt : n < N := by omega
        have h1 := hD n hlt
        have h3 := mono D (fun _ => e) n (fun m hm => ih m (by omega))
        have h4 := hconst e n
        omega
  intro n
  exact key N n (by omega)

/-- The gain of the table policy over the network policy, in the real game, from a state inside the table.
`T` = table value (table policy, exits valued by the network), `Rt` = real value of the table policy (same policy,
exits valued by the real value of what follows), `Nn` = value of the network policy with the network's exit values,
`Rn` = real value of the network policy. The gain is the modelled gain plus the difference of the two exit errors. -/
theorem gain_split (T Rt Nn Rn : Int) : Rt - Rn = (T - Nn) + (Rt - T) - (Rn - Nn) := by omega

/-- If the table is at least as good as the network in the model, the network's value is exact at the exits of the
network policy, and it is too high by at most `e` at the exits of the table policy, the table loses at most `e`. -/
theorem gain_lower (T Rt Nn Rn e : Int) (h1 : Nn ≤ T) (h2 : Rn = Nn) (h3 : -e ≤ Rt - T) : -e ≤ Rt - Rn := by omega

#print axioms exit_diff
#print axioms exit_lower
#print axioms exit_upper
#print axioms gain_split
#print axioms gain_lower
