/-
Mix.lean: a weight mix of two networks of one architecture (MATH.md Lemma 105). Core Lean only.
A network value is the sum of the weights that a board reads. Two networks of one architecture read the same cells,
so a board reads the list a in network A and the list b, of the same length, in network B.
-/
def sumL : List Int → Int
  | [] => 0
  | x :: xs => x + sumL xs

/-- the weights that a board reads in the mixed file p A + q B -/
def mixL (p q : Int) : List Int → List Int → List Int
  | a :: as, b :: bs => (p * a + q * b) :: mixL p q as bs
  | _, _ => []

/-- the value of the mixed weights is the mix of the two values -/
theorem mix_value (p q : Int) : ∀ (a b : List Int), a.length = b.length →
    sumL (mixL p q a b) = p * sumL a + q * sumL b := by
  intro a
  induction a with
  | nil => intro b h; cases b with
    | nil => simp [mixL, sumL]
    | cons y ys => simp at h
  | cons x xs ih => intro b h; cases b with
    | nil => simp at h
    | cons y ys =>
      have hl : xs.length = ys.length := by simpa using h
      simp only [mixL, sumL, ih ys hl, Int.mul_add]; omega

/-- the margin of the mix between two moves is the mix of the two margins -/
theorem mix_margin (p q a1 a2 b1 b2 : Int) :
    (p * a1 + q * b1) - (p * a2 + q * b2) = p * (a1 - a2) + q * (b1 - b2) := by
  rw [Int.mul_sub, Int.mul_sub]; omega

/-- where the two networks agree on the better move, every mix with weights of 0 or more agrees too -/
theorem mix_agree (p q a1 a2 b1 b2 : Int) (hp : 0 ≤ p) (hq : 0 ≤ q) (ha : a2 ≤ a1) (hb : b2 ≤ b1) :
    p * a2 + q * b2 ≤ p * a1 + q * b1 := by
  have h1 := Int.mul_le_mul_of_nonneg_left ha hp
  have h2 := Int.mul_le_mul_of_nonneg_left hb hq
  omega

/-- where they disagree the larger weighted margin wins, whatever network is right -/
theorem mix_flip (p q a1 a2 b1 b2 : Int) (h : p * (a1 - a2) < q * (b2 - b1)) :
    p * a1 + q * b1 < p * a2 + q * b2 := by
  rw [Int.mul_sub, Int.mul_sub] at h; omega

/-- a mix of 9 to 1 follows B against A as soon as the margin of B is more than 9 times the margin of A -/
theorem mix_flip_tenth (a1 a2 b1 b2 : Int) (h : 9 * (a1 - a2) < b2 - b1) : 9 * a1 + b1 < 9 * a2 + b2 := by omega

/-- the margin of B that turns a mix: with weights p for A and q for B and a margin m of A, B needs more than p m / q -/
theorem mix_threshold (p q m g : Int) (h : p * m < q * g) (a2 b1 : Int) :
    p * (a2 + m) + q * b1 < p * a2 + q * (b1 + g) := by
  rw [Int.mul_add, Int.mul_add]; omega

/- Two boards X and Y, two moves on each, move 1 is the right one on both, and a wrong move costs 1 game.
   A is right on X by a margin of 1 and wrong on Y by 10. B is right on Y by 1 and wrong on X by 10.
   Each network loses one board. The even mix is wrong on both boards. -/
def wrong (m1 m2 : Int) : Nat := if m1 < m2 then 1 else 0
def aX : Int × Int := (1, 0)
def aY : Int × Int := (0, 10)
def bX : Int × Int := (0, 10)
def bY : Int × Int := (1, 0)
def lossOf (x y : Int × Int) : Nat := wrong x.1 x.2 + wrong y.1 y.2
def mixP (u v : Int × Int) : Int × Int := (u.1 + v.1, u.2 + v.2)

theorem mix_below_both : lossOf aX aY = 1 ∧ lossOf bX bY = 1 ∧ lossOf (mixP aX bX) (mixP aY bY) = 2 := by decide

/-- an average of saves of one run: the saves share the sign of the margin on the path, so the mix keeps it
    (mix_agree with n saves, written for a list) -/
theorem avg_keeps_sign : ∀ (m : List Int), (∀ x ∈ m, 0 ≤ x) → 0 ≤ sumL m := by
  intro m
  induction m with
  | nil => intro _; simp [sumL]
  | cons x xs ih =>
    intro h
    have hx : 0 ≤ x := h x (by simp)
    have hr : 0 ≤ sumL xs := ih (fun y hy => h y (by simp [hy]))
    simp only [sumL]; omega
