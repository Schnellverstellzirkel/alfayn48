/-! Lemma 66 (the price of a win). A policy from a given board has an expected score S made before the win and a
probability p of the win. A player who is paid K per win picks a policy that maximizes S + K * p. If x is best at
the price K and y is best at a higher price K', then y wins at least as often as x. Probabilities are integers
here (counts out of a common denominator). -/

theorem price_mono (Sx px Sy py K K' : Int) (hK : K < K')
    (hx : Sy + K * py ≤ Sx + K * px)        -- x is at least as good as y at the price K
    (hy : Sx + K' * px ≤ Sy + K' * py) :    -- y is at least as good as x at the price K'
    px ≤ py := by
  have h : (K' - K) * px ≤ (K' - K) * py := by
    rw [Int.sub_mul, Int.sub_mul]; omega
  exact Int.le_of_mul_le_mul_left h (by omega)

/-- and the score made before the win goes the other way: the higher price buys wins with score -/
theorem price_score (Sx px Sy py K K' : Int) (hK : K < K') (hK0 : 0 ≤ K)
    (hx : Sy + K * py ≤ Sx + K * px) (hy : Sx + K' * px ≤ Sy + K' * py) : Sy ≤ Sx := by
  have hp : px ≤ py := price_mono Sx px Sy py K K' hK hx hy
  have h : K * px ≤ K * py := Int.mul_le_mul_of_nonneg_left hp hK0
  omega

/-- what a score player gives up: it prefers x to y although y wins more often exactly when the extra score of x
is at least C times the lost probability, C = the score a win is worth to it -/
theorem score_player_trade (Sx px Sy py C : Int) :
    (Sy + C * py ≤ Sx + C * px) ↔ (C * (py - px) ≤ Sx - Sy) := by
  rw [Int.mul_sub]; omega
