/-! Greedy TD fixed points (MATH.md Lemma 23).
One decision node. `Q` is the learned value of each move, `Qpi` the real value of playing the move and then
following the player's own policy, `Qs` the value of the move under best play. -/

/-- If the chosen move is greedy for `Q`, its learned value is the real value of the player's own play,
and the learned value of move `b` is at most `u` under its best-play value, then the player loses at most `u`
against `b`. -/
theorem greedy_regret (Q Qpi Qs : Nat → Int) (a b : Nat) (u : Int)
    (hg : Q b ≤ Q a) (hon : Q a = Qpi a) (hu : Qs b ≤ Q b + u) : Qs b ≤ Qpi a + u := by
  omega

/-- Optimism: if no move is valued under its best-play value, the greedy move is as good as every move. -/
theorem greedy_opt (Q Qpi Qs : Nat → Int) (a : Nat)
    (hg : ∀ b, Q b ≤ Q a) (hon : Q a = Qpi a) (hopt : ∀ b, Qs b ≤ Q b) : ∀ b, Qs b ≤ Qpi a := by
  intro b; have h1 := hg b; have h2 := hopt b; omega

/-- A fixed point that is not optimal: best-play values (10, 5), learned values (3, 5).
The greedy move is move 1, its learned value is right, and move 0 is never tried. -/
def Qs0 : Nat → Int := fun i => if i = 0 then 10 else 5
def Q0 : Nat → Int := fun i => if i = 0 then 3 else 5
theorem fixed_not_opt : (∀ b, Q0 b ≤ Q0 1) ∧ Q0 1 = Qs0 1 ∧ Qs0 1 < Qs0 0 := by
  refine ⟨?_, by decide, by decide⟩
  intro b; unfold Q0; split <;> decide

#print axioms greedy_regret
#print axioms greedy_opt
#print axioms fixed_not_opt
