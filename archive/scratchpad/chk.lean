#check @BitVec.eq_of_getLsbD_eq
#check @BitVec.getLsbD_or
#check @BitVec.getLsbD_xor
#check @BitVec.getLsbD_and
#check @BitVec.getLsbD_not
#check @BitVec.getLsbD_shiftLeft
#check @BitVec.getLsbD_ushiftRight
#check @BitVec.getLsbD_ofNat
#check @Nat.testBit_eq_false_of_lt
#check @BitVec.getLsbD_zero
example : True := by
  have : (15 : Nat).testBit 3 = true := by decide
  trivial
