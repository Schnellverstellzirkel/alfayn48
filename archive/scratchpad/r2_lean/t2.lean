import Std
#check Rat
#check Std.HashMap
example (a b : Rat) (h : a ≤ b) : a ≤ b := h
#check @Rat.mul_le_mul_of_nonneg_left
#check @Rat.add_le_add
