/-! Optimal backups and exits, unlabeled obstacles, popcount sum, additive value classes
(MATH.md Lemmas 47 to 52). Core Lean only. -/

/-- States are numbered so that every move and spawn goes to a larger number; states from `N` on are exits.
`g` is the optimal backup (max over moves of the average over spawns): monotone, reads only later states.
Two solutions with ordered exit values are ordered inside. -/
theorem opt_mono (g : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → g v n ≤ g w n)
    (U V : Nat → Int) (hU : ∀ n, n < N → U n = g U n) (hV : ∀ n, n < N → V n = g V n)
    (hb : ∀ n, N ≤ n → V n ≤ U n) : ∀ n, V n ≤ U n := by
  have key : ∀ k n, N ≤ n + k → V n ≤ U n := by
    intro k
    induction k with
    | zero => intro n h; exact hb n (by omega)
    | succ k ih =>
      intro n h
      by_cases hn : N ≤ n
      · exact hb n hn
      · have hlt : n < N := by omega
        have h1 := hU n hlt
        have h2 := hV n hlt
        have h3 := mono V U n (fun m hm => ih m (by omega))
        omega
  intro n
  exact key N n (by omega)

/-- The optimal table value moves by at most the largest exit error (in each direction). -/
theorem opt_exit_bound (g : (Nat → Int) → Nat → Int) (N : Nat)
    (mono : ∀ v w n, (∀ m, n < m → v m ≤ w m) → g v n ≤ g w n)
    (shift : ∀ v c n, g (fun m => v m + c) n = g v n + c)
    (U V : Nat → Int) (hU : ∀ n, n < N → U n = g U n) (hV : ∀ n, n < N → V n = g V n)
    (e : Int) (hb : ∀ n, N ≤ n → U n ≤ V n + e) : ∀ n, U n ≤ V n + e := by
  have hW : ∀ n, n < N → (fun m => V m + e) n = g (fun m => V m + e) n := by
    intro n hn
    have := shift V e n
    have := hV n hn
    simp only; omega
  exact opt_mono g N mono (fun m => V m + e) U hW hU hb

/-! Unlabeled obstacles -/
def Ok (φ : Nat → Nat) : List Nat → Prop
  | a :: b :: t => (a = b → φ a = a ∧ φ (a + 1) = a + 1) ∧ Ok φ (b :: t)
  | _ => True

/-- every pair of equal neighbours on the line is below `G` -/
def PairsBelow (G : Nat) : List Nat → Prop
  | a :: b :: t => (a = b → a < G) ∧ PairsBelow G (b :: t)
  | _ => True

/-- If a relabelling fixes every value up to `G` and only tiles below `G` can merge on the line, the condition of
`move_map` (Frozen.lean) holds: the move commutes with the relabelling. -/
theorem ok_of_fix (φ : Nat → Nat) (G : Nat) (fix : ∀ a, a ≤ G → φ a = a) :
    ∀ l : List Nat, PairsBelow G l → Ok φ l
  | [], _ => trivial
  | [_], _ => trivial
  | a :: b :: t, h => by
    refine ⟨fun e => ?_, ok_of_fix φ G fix (b :: t) h.2⟩
    have := h.1 e
    exact ⟨fix a (by omega), fix (a + 1) (by omega)⟩

/-! Popcount sum -/
def pc : Nat → Nat
  | 0 => 0
  | n+1 => (n+1) % 2 + pc ((n+1) / 2)
decreasing_by omega

theorem pc_eq (n : Nat) : pc n = n % 2 + pc (n / 2) := by
  cases n with
  | zero => simp [pc]
  | succ m => rw [pc]

theorem pc_two_mul_add (a x : Nat) (hx : x < 2) : pc (2 * a + x) = x + pc a := by
  rw [pc_eq]
  have h1 : (2 * a + x) % 2 = x := by omega
  have h2 : (2 * a + x) / 2 = a := by omega
  rw [h1, h2]

/-- sum of the popcounts of 0 .. n-1 -/
def spc : Nat → Nat
  | 0 => 0
  | n + 1 => pc n + spc n

theorem spc_double (n : Nat) : spc (2 * n) = 2 * spc n + n := by
  induction n with
  | zero => simp [spc]
  | succ n ih =>
    have e : 2 * (n + 1) = (2 * n + 1) + 1 := by omega
    have a1 := pc_two_mul_add n 1 (by omega)
    have a0 := pc_two_mul_add n 0 (by omega)
    rw [e]
    simp only [spc]
    simp only [Nat.add_zero] at a0
    omega

/-- The popcounts of all numbers below 2^m add up to m 2^(m-1): the mean is m/2. -/
theorem spc_pow (m : Nat) : 2 * spc (2 ^ m) = m * 2 ^ m := by
  induction m with
  | zero => simp [spc, pc]
  | succ m ih =>
    have h1 : 2 ^ (m + 1) = 2 * 2 ^ m := by rw [Nat.pow_succ, Nat.mul_comm]
    have h2 := spc_double (2 ^ m)
    have h3 : (m + 1) * (2 * 2 ^ m) = 2 * (m * 2 ^ m) + 2 * 2 ^ m := by
      rw [Nat.succ_mul, Nat.mul_left_comm]
    rw [h1, h2, h3]
    omega

/-! An additive value has no interaction between its parts -/
/-- If a value is a sum of a function of part `x` and a function of part `y`, every mixed difference is zero.
So a board value whose mixed difference is not zero is outside the class. -/
theorem additive_no_interaction {α β : Type} (g : α → Int) (h : β → Int) (a b : α) (c d : β) :
    (g a + h c) - (g a + h d) - (g b + h c) + (g b + h d) = 0 := by omega

/-- Three parts covered by two tuples (x with y, y with z): the mixed difference in x and z is zero. -/
theorem additive_chain {α β γ : Type} (p : α → β → Int) (q : β → γ → Int) (a a' : α) (y : β) (c c' : γ) :
    (p a y + q y c) - (p a y + q y c') - (p a' y + q y c) + (p a' y + q y c') = 0 := by omega

#print axioms opt_exit_bound
#print axioms ok_of_fix
#print axioms spc_pow
#print axioms additive_chain
