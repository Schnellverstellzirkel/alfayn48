/-
Lemma 120 (MATH.md): the rounding of a float32 update.

A weight sits on a grid of spacing u (the spacing of the floats at its size). A step d = k u + r with 0 <= r < u
falls between the grid points k u and (k + 1) u. Core Lean only.
-/

/-- Stochastic rounding keeps the mean. The step (k + 1) u taken with the chance r / u and the step k u with the
chance 1 - r / u: with the chances written as the weights r and u - r (total u), the weighted sum is u d. -/
theorem sround_mean (k r u : Int) : r * ((k + 1) * u) + (u - r) * (k * u) = u * (k * u + r) := by
  grind

/-- round-to-nearest on the grid: floor((d + u / 2) / u) u -/
def nearest (u d : Int) : Int := ((2 * d + u) / (2 * u)) * u

/-- A step below half a spacing is lost. -/
theorem nearest_small (u r : Int) (h0 : 0 ≤ r) (h : 2 * r < u) : nearest u r = 0 := by
  have h1 : (2 * r + u) / (2 * u) = 0 := Int.ediv_eq_zero_of_lt (by omega) (by omega)
  simp [nearest, h1]

/-- A step on the grid is kept. -/
theorem nearest_grid (u m : Int) (hu : 0 < u) : nearest u (m * u) = m * u := by
  have h2 : (2 * u) ≠ 0 := by omega
  have e : 2 * (m * u) + u = u + m * (2 * u) := by grind
  have h1 : (2 * (m * u) + u) / (2 * u) = m := by
    rw [e, Int.add_mul_ediv_right _ _ h2, Int.ediv_eq_zero_of_lt (by omega) (by omega)]; omega
  simp [nearest, h1]

/-- The reversal. n small positive steps r and one large negative step of m spacings: round-to-nearest keeps only
the negative step, whatever n is. When n r = m u the intended net change is zero and the real one is -m u. -/
theorem skew_reversal (u r m n : Int) (h0 : 0 ≤ r) (h : 2 * r < u) (hu : 0 < u) :
    n * nearest u r + nearest u ((-m) * u) = -(m * u) := by
  rw [nearest_small u r h0 h, nearest_grid u (-m) hu]; grind

/-- the sum of f 0, ..., f (n-1) -/
def sumTo (f : Nat → Int) : Nat → Int
  | 0 => 0
  | n + 1 => sumTo f n + f n

/-- A constant bias per update acts as a reward per move: a return over T moves with the rewards r t + c is the
return with the rewards r t plus c T. So a rounding bias b per update at rate a moves the fixed point of TD by
(b / a) times the number of moves that are left. -/
theorem bias_is_reward (r : Nat → Int) (c : Int) (T : Nat) :
    sumTo (fun t => r t + c) T = sumTo r T + c * T := by
  induction T with
  | zero => simp [sumTo]
  | succ n ih => simp only [sumTo, ih]; grind
