/-
Split.lean: a table split by the tile sum (MATH.md Lemma 104). Core Lean only.
A row after the slide is a list of tiles. The merge pass joins equal neighbours once, from the front.
-/
def sumL : List Nat → Nat
  | [] => 0
  | x :: xs => x + sumL xs

def mergeRow : List Nat → List Nat
  | a :: b :: rest => if a = b then (a + b) :: mergeRow rest else a :: mergeRow (b :: rest)
  | l => l

/-- number of merges of the pass -/
def merges : List Nat → Nat
  | a :: b :: rest => if a = b then 1 + merges rest else merges (b :: rest)
  | _ => 0

/-- the merge pass keeps the tile sum -/
theorem mergeRow_sum (l : List Nat) : sumL (mergeRow l) = sumL l := by
  induction l using mergeRow.induct with
  | case1 a rest ih => simp [mergeRow, sumL, ih]; omega
  | case2 a b rest h ih => simp [mergeRow, h, sumL] at *; omega
  | case3 l h => cases l with
    | nil => rfl
    | cons a t => cases t with
      | nil => rfl
      | cons b r => exact absurd rfl (h a b r)

/-- each merge removes one tile: tiles after + merges = tiles before -/
theorem mergeRow_len (l : List Nat) : (mergeRow l).length + merges l = l.length := by
  induction l using mergeRow.induct with
  | case1 a rest ih => simp [mergeRow, merges]; omega
  | case2 a b rest h ih => simp [mergeRow, merges, h] at *; omega
  | case3 l h => cases l with
    | nil => rfl
    | cons a t => cases t with
      | nil => rfl
      | cons b r => exact absurd rfl (h a b r)

/-- the slide: drop the empty cells -/
def compact : List Nat → List Nat
  | [] => []
  | x :: xs => if x = 0 then compact xs else x :: compact xs

/-- the slide keeps the tile sum -/
theorem compact_sum (l : List Nat) : sumL (compact l) = sumL l := by
  induction l with
  | nil => rfl
  | cons a t ih => by_cases h : a = 0 <;> simp [compact, h, sumL, ih]

/-- a row move (slide, then merge) keeps the tile sum -/
theorem move_sum (l : List Nat) : sumL (mergeRow (compact l)) = sumL l := by
  rw [mergeRow_sum, compact_sum]

/-- the table of a board under the split by tile sum: mx = exponent of the largest tile, s = tile sum, S = the split -/
def stageSum (S mx s : Nat) : Nat := if mx ≥ 14 then (if mx = 14 ∧ s ≥ S then 2 else 1) else 0

/-- the table of a board under the split by empty cells -/
def stageEmpty (K mx ne : Nat) : Nat := if mx ≥ 14 then (if ne ≤ K then 2 else 1) else 0

/-- two afterstates of one board have the same tile sum. If they also have the same largest tile they read the same
    table under the split by tile sum, whatever their numbers of empty cells. -/
theorem sum_split_safe (S mx1 mx2 s1 s2 : Nat) (hs : s1 = s2) (hm : mx1 = mx2) : stageSum S mx1 s1 = stageSum S mx2 s2 := by
  subst hs; subst hm; rfl

/-- under the split by empty cells two afterstates with the same largest tile can read different tables:
    one more merge is one more empty cell (mergeRow_len) -/
theorem empty_split_differs : stageEmpty 3 14 3 ≠ stageEmpty 3 14 4 := by decide

/-- a level offset c on one table flips the order of two afterstates that read different tables as soon as c is larger
    than their value gap -/
theorem empty_split_flip (v1 v2 c : Int) (hc : c > v1 - v2) : v1 - c < v2 := by omega

/-- when both afterstates read the same table, an offset on that table keeps the order -/
theorem same_table_keep (v1 v2 c : Int) (h : v1 > v2) : v1 + c > v2 + c := by omega

/-- more: any increasing change of unit of one table (here a positive scale k and an offset c) keeps the order of two
    afterstates that both read it. So the band table can hold another quantity than the other tables. -/
theorem same_table_scale (v1 v2 k c : Int) (h : v1 > v2) (hk : k > 0) : k * v1 + c > k * v2 + c := by
  have : k * v1 > k * v2 := Int.mul_lt_mul_of_pos_left h hk
  omega
