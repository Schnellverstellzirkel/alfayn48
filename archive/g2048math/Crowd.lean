/-! Crowded ticks of a build (MATH.md Lemma 50). `pcf` is the popcount with a fuel argument, so the kernel can run it.
Half-sums below 2^8 = 256 are the ticks of the last rung (free tiles below 512). -/
def pcf : Nat → Nat → Nat
  | 0, _ => 0
  | f + 1, n => n % 2 + pcf f (n / 2)

def crowded (m k : Nat) : Nat := ((List.range (2 ^ m)).filter (fun x => decide (k ≤ pcf m x))).length

set_option maxRecDepth 100000 in
theorem crowded_8 : crowded 8 5 = 93 ∧ crowded 8 6 = 37 ∧ crowded 8 7 = 9 ∧ crowded 8 8 = 1 := by decide
set_option maxRecDepth 100000 in
theorem crowded_7 : crowded 7 5 = 29 ∧ crowded 7 6 = 8 ∧ crowded 7 7 = 1 := by decide
#print axioms crowded_8
