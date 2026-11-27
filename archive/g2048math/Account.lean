/-! Loss accounting (MATH.md Lemma 34).
States are numbered so that every move and every spawn goes to a larger number. `f` is the best-move backup,
`g` is the backup of a fixed policy. `g` is additive (an average over spawns after a fixed move).
`V` is the value of best play, `W` the value of the policy. The loss `V - W` is itself the value, under the
policy, of a game that pays the gap `f V n - g V n` at every state the policy visits. -/

/-- The loss of a policy satisfies the policy's own backup with the gap as the reward. -/
theorem loss_eq (f g : (Nat → Int) → Nat → Int) (N : Nat)
    (hadd : ∀ v w n, g (fun m => v m + w m) n = g v n + g w n)
    (V W : Nat → Int) (hV : ∀ n, n < N → V n = f V n) (hW : ∀ n, n < N → W n = g W n) :
    ∀ n, n < N → V n - W n = (f V n - g V n) + g (fun m => V m - W m) n := by
  intro n hn
  have h1 := hV n hn
  have h2 := hW n hn
  have h4 : (fun m => (V m - W m) + W m) = V := by
    funext m; omega
  have h3 : g (fun m => (V m - W m) + W m) n = g (fun m => V m - W m) n + g W n :=
    hadd (fun m => V m - W m) W n
  rw [h4] at h3
  omega

/-- A backup that reads only later states has one solution for given rewards and given final values.
So the loss is the only function that satisfies `loss_eq`: it can be computed by the same pass as a value. -/
theorem backup_unique (g : (Nat → Int) → Nat → Int) (N : Nat)
    (later : ∀ v w n, (∀ m, n < m → v m = w m) → g v n = g w n)
    (c D E : Nat → Int) (hD : ∀ n, n < N → D n = c n + g D n) (hE : ∀ n, n < N → E n = c n + g E n)
    (hb : ∀ n, N ≤ n → D n = E n) : ∀ n, D n = E n := by
  have key : ∀ k n, N ≤ n + k → D n = E n := by
    intro k
    induction k with
    | zero => intro n h; exact hb n (by omega)
    | succ k ih =>
      intro n h
      by_cases hn : N ≤ n
      · exact hb n hn
      · have hlt : n < N := by omega
        have h1 := hD n hlt
        have h2 := hE n hlt
        have h3 := later D E n (fun m hm => ih m (by omega))
        omega
  intro n
  exact key N n (by omega)

/-- If every gap is at most `d` at the states where the policy leaves the best move and 0 elsewhere, and `T n`
bounds the number of such states left on any play from `n` (it satisfies the policy backup with reward 1 there,
as an upper bound), then the loss is at most `d * T`. Stated for a general nonnegative reward: a function that is
at least its own backup with reward `c` is above the loss. -/
theorem loss_le (g : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → g v n ≤ g w n)
    (c D U : Nat → Int) (hD : ∀ n, n < N → D n = c n + g D n) (hU : ∀ n, n < N → c n + g U n ≤ U n)
    (hb : ∀ n, N ≤ n → D n ≤ U n) : ∀ n, D n ≤ U n := by
  have key : ∀ k n, N ≤ n + k → D n ≤ U n := by
    intro k
    induction k with
    | zero => intro n h; exact hb n (by omega)
    | succ k ih =>
      intro n h
      by_cases hn : N ≤ n
      · exact hb n hn
      · have hlt : n < N := by omega
        have h1 := hD n hlt
        have h2 := hU n hlt
        have h3 := mono D U n (fun m hm => ih m (by omega))
        omega
  intro n
  exact key N n (by omega)

/-- Telescoping along one played game: the last value minus the first is the sum of the steps. The program
splits every step into a gap (the move), a spawn step, or an exit jump, so the identity holds game by game. -/
def steps (a : Nat → Int) : Nat → Int
  | 0 => 0
  | t + 1 => steps a t + (a (t + 1) - a t)

theorem telescope (a : Nat → Int) : ∀ t, a t - a 0 = steps a t := by
  intro t
  induction t with
  | zero => simp [steps]
  | succ t ih => simp only [steps]; omega

#print axioms loss_eq
#print axioms backup_unique
#print axioms loss_le
#print axioms telescope
