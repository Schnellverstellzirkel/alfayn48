/-
Lemma 117 (MATH.md): the luck-adjusted outcome of a game.

A game is a path: board s 0, the player's afterstate x 0, a spawn, board s 1, afterstate x 1, ... , board s T (the end).
U is any number given to a board after a spawn, and Ubar is the exact mean of U over the spawns of an afterstate.
The luck of spawn t is U (s (t+1)) - Ubar (x t). Along the path only the numbers matter, so below `U t` stands for
U (s t) and `Ubar t` for Ubar (x t). Core Lean only.
-/

/-- the sum of f 0, ..., f (n-1) -/
def sumTo (f : Nat → Int) : Nat → Int
  | 0 => 0
  | n + 1 => sumTo f n + f n

/-- The outcome minus the lucks of the game is: the value at the start, plus the error of U at the end, plus the
one-step errors of U along the path (the mean over the spawns minus the value of the board the player moved from). -/
theorem luck_identity (U Ubar : Nat → Int) (Z : Int) (T : Nat) :
    Z - sumTo (fun t => U (t + 1) - Ubar t) T = U 0 + (Z - U T) + sumTo (fun t => Ubar t - U t) T := by
  induction T with
  | zero => simp only [sumTo]; omega
  | succ n ih => simp only [sumTo]; omega

/-- a sum of zeros -/
theorem sumTo_zero (f : Nat → Int) (T : Nat) (h : ∀ t, t < T → f t = 0) : sumTo f T = 0 := by
  induction T with
  | zero => rfl
  | succ n ih =>
    have h1 : sumTo f n = 0 := ih (fun t ht => h t (Nat.lt_succ_of_lt ht))
    have h2 : f n = 0 := h n (Nat.lt_succ_self n)
    simp only [sumTo]; omega

/-- If U is the true chance of the player (it is right at the end, and the board value equals the mean over the
spawns of the move the player takes), the adjusted outcome is the same number for every game: no variance at all. -/
theorem luck_exact (U Ubar : Nat → Int) (Z : Int) (T : Nat)
    (hend : Z = U T) (hstep : ∀ t, t < T → Ubar t = U t) :
    Z - sumTo (fun t => U (t + 1) - Ubar t) T = U 0 := by
  have h := luck_identity U Ubar Z T
  have h0 : sumTo (fun t => Ubar t - U t) T = 0 :=
    sumTo_zero _ T (fun t ht => by have := hstep t ht; show Ubar t - U t = 0; omega)
  omega

/-- The adjusted outcomes of two games differ only by the errors of U: the lucks themselves cancel. -/
theorem luck_diff (U U' Ubar Ubar' : Nat → Int) (Z Z' : Int) (T T' : Nat) (hstart : U 0 = U' 0) :
    (Z - sumTo (fun t => U (t + 1) - Ubar t) T) - (Z' - sumTo (fun t => U' (t + 1) - Ubar' t) T')
      = ((Z - U T) + sumTo (fun t => Ubar t - U t) T) - ((Z' - U' T') + sumTo (fun t => Ubar' t - U' t) T') := by
  have h := luck_identity U Ubar Z T
  have h' := luck_identity U' Ubar' Z' T'
  omega

/-- weighted sums over the spawns: (weight, value) pairs -/
def wsum : List (Int × Int) → Int
  | [] => 0
  | (w, _) :: l => w + wsum l
def wusum : List (Int × Int) → Int
  | [] => 0
  | (w, u) :: l => w * u + wusum l
/-- the weighted sum of W * u - S over the spawns, for any numbers W and S -/
def wdev (W S : Int) : List (Int × Int) → Int
  | [] => 0
  | (w, u) :: l => w * (W * u - S) + wdev W S l

theorem wdev_eq (W S : Int) (l : List (Int × Int)) : wdev W S l = W * wusum l - S * wsum l := by
  induction l with
  | nil => simp [wdev, wusum, wsum]
  | cons p l ih =>
    obtain ⟨w, u⟩ := p
    simp only [wdev, wusum, wsum, ih]
    rw [Int.mul_sub, Int.mul_add, Int.mul_add, Int.mul_left_comm w W u, Int.mul_comm w S]
    omega

/-- One spawn has mean luck zero, for any U: with spawn weights w (total W) and values u, the weighted sum of
u - (mean of u) is zero. Written without division: sum of w (W u - sum of w u) = 0. -/
theorem luck_mean_zero (l : List (Int × Int)) : wdev (wsum l) (wusum l) l = 0 := by
  rw [wdev_eq, Int.mul_comm]; omega

/-- A weight that is fixed before the spawn keeps the mean at zero (the band weights of the estimate). -/
theorem luck_mean_zero_scaled (b : Int) (l : List (Int × Int)) : b * wdev (wsum l) (wusum l) l = 0 := by
  rw [luck_mean_zero]; simp
