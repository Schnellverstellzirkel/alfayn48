example (a b c : Rat) (h : a + b = 1) : c * a + c * b = c := by grind
example (a b c : Rat) (hc : c ≠ 0) : (a * c + b * c) / c = a + b := by grind
example (a b : Rat) (h : a ≤ b) (h2 : 0 ≤ a) : a * a ≤ b * b := by grind
