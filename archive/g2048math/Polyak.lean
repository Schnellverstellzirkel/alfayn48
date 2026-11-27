/-
The average of the iterates of a learner at a constant rate (MATH.md Lemma 82).
Core only. The rate is 1/m, written without division: m (w (t+1) - w t) = c t - w t.
-/

/-- f 0 + f 1 + ... + f (K - 1) -/
def sumTo (f : Nat → Int) : Nat → Int
  | 0 => 0
  | K + 1 => sumTo f K + f K

/-- Telescoping: m times the total move of the weight is the sum of the targets minus the sum of the iterates.
So (average of the iterates) = (average of the targets) - m (w K - w 0) / K. -/
theorem iter_avg (m : Int) (w c : Nat → Int) (h : ∀ t, m * (w (t + 1) - w t) = c t - w t) :
    ∀ K, m * (w K - w 0) = sumTo c K - sumTo w K
  | 0 => by simp [sumTo]
  | K + 1 => by
      have h1 := iter_avg m w c h K
      have h2 := h K
      simp only [sumTo]
      grind

/-- With targets c t = v + e t (a fixed value v plus noise e): the sum of the errors of the iterates is the sum of
the noise minus m times the move of the weight. The average of K iterates has the error of the plain mean of K
targets, plus an end term that falls as m / K. -/
theorem iter_avg_err (m v : Int) (w e : Nat → Int) (h : ∀ t, m * (w (t + 1) - w t) = (v + e t) - w t) :
    ∀ K, sumTo (fun t => w t - v) K = sumTo e K - m * (w K - w 0)
  | 0 => by simp [sumTo]
  | K + 1 => by
      have h1 := iter_avg_err m v w e h K
      have h2 := h K
      simp only [sumTo]
      grind

/-- A single iterate keeps a share (m - 1) / m of its old error and takes a share 1 / m of the newest noise:
m (w (t+1) - v) = (m - 1) (w t - v) + e t. The newest target never has less weight than 1 / m in one iterate. -/
theorem iter_step (m v : Int) (w e : Nat → Int) (h : ∀ t, m * (w (t + 1) - w t) = (v + e t) - w t) (t : Nat) :
    m * (w (t + 1) - v) = (m - 1) * (w t - v) + e t := by
  have := h t
  grind

/-- TD in place of a fixed target: the target of step t is r t + u t, where u t is the value of the next afterstate
read from the same weights. If the next value moves with the weight (u t = w t + d t: the two afterstates share the
weight), the weight cancels and the step does not depend on w: m (w (t+1) - w t) = r t + d t (Lemma 74). The sum of
the iterates then says nothing about the level. Only the part of the target that does not share the weight anchors. -/
theorem td_shared (m : Int) (w r d : Nat → Int) (h : ∀ t, m * (w (t + 1) - w t) = r t + (w t + d t) - w t) :
    ∀ K, m * (w K - w 0) = sumTo (fun t => r t + d t) K
  | 0 => by simp [sumTo]
  | K + 1 => by
      have h1 := td_shared m w r d h K
      have h2 := h K
      simp only [sumTo]
      grind
