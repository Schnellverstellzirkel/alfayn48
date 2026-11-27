#check @List.finRange
#check @List.mem_finRange
#check @List.mem_filterMap
#check @Nat.div_le_iff_le_mul_add_pred
#check @Nat.le_div_iff_mul_le
example (x w q : Nat) (hw : 0 < w) (h : (x + (w - 1)) / w ≤ q) : x ≤ q * w := by
  have := (Nat.div_le_iff_le_mul_add_pred hw).mp h
  rw [Nat.mul_comm] at this
  omega
