/-
Rule plus exceptions (MATH.md Lemma 151, Lean agent, 2026-11-24). Core Lean only.

A finite-horizon game with chance. `acts s` lists the legal moves of a state (empty: the game is over, worth 0).
`succ s a` lists the chance outcomes of move a as (weight, next state). Values are natural numbers (probabilities
scaled to a common denominator), so a chance node is the weighted sum of its outcomes, without division.
`V n s` is the exact value with n moves left. `Vp π n s` is the value of the player π.

`good π n s` says: on every state that π reaches from s within n moves, the move of π is exact.
Theorem `exact_iff`: with positive weights and legal moves, π plays exactly as well as the full table from s
if and only if `good π n s`. So a player 'rule outside a table, table inside' is exact if and only if the table
holds every state it reaches where the rule's move loses value; and no smaller table is exact, since leaving out
one such reached state makes the value strictly smaller.
-/

section
variable {S A : Type}

def sumv (f : S → Nat) : List (Nat × S) → Nat
  | [] => 0
  | (w, t) :: l => w * f t + sumv f l

def lmax : List Nat → Nat
  | [] => 0
  | x :: l => max x (lmax l)

theorem le_lmax {x : Nat} : ∀ {l : List Nat}, x ∈ l → x ≤ lmax l
  | [], h => nomatch h
  | y :: l, h => by
    cases h with
    | head => exact Nat.le_max_left _ _
    | tail _ h => exact Nat.le_trans (le_lmax h) (Nat.le_max_right _ _)

theorem sumv_congr (f g : S → Nat) : ∀ (l : List (Nat × S)), (∀ p ∈ l, f p.2 = g p.2) → sumv f l = sumv g l
  | [], _ => rfl
  | (w, t) :: l, h => by
    simp only [sumv]
    rw [h (w, t) (List.Mem.head _), sumv_congr f g l (fun p hp => h p (List.Mem.tail _ hp))]

theorem sumv_mono (f g : S → Nat) : ∀ (l : List (Nat × S)), (∀ p ∈ l, f p.2 ≤ g p.2) → sumv f l ≤ sumv g l
  | [], _ => Nat.le_refl _
  | (w, t) :: l, h => by
    simp only [sumv]
    exact Nat.add_le_add (Nat.mul_le_mul_left w (h (w, t) (List.Mem.head _)))
      (sumv_mono f g l (fun p hp => h p (List.Mem.tail _ hp)))

theorem sumv_strict (f g : S → Nat) : ∀ (l : List (Nat × S)), (∀ p ∈ l, f p.2 ≤ g p.2) →
    (∃ p ∈ l, 0 < p.1 ∧ f p.2 < g p.2) → sumv f l < sumv g l
  | [], _, ⟨_, hp, _⟩ => nomatch hp
  | (w, t) :: l, h, ⟨p, hp, hw, hlt⟩ => by
    simp only [sumv]
    have hrest := sumv_mono f g l (fun q hq => h q (List.Mem.tail _ hq))
    have ht := h (w, t) (List.Mem.head _)
    cases hp with
    | head =>
      have : w * f t < w * g t := Nat.mul_lt_mul_of_pos_left hlt hw
      omega
    | tail _ hp' =>
      have := sumv_strict f g l (fun q hq => h q (List.Mem.tail _ hq)) ⟨p, hp', hw, hlt⟩
      have : w * f t ≤ w * g t := Nat.mul_le_mul_left w ht
      omega

variable (acts : S → List A) (succ : S → A → List (Nat × S))

def V : Nat → S → Nat
  | 0, _ => 0
  | n + 1, s => lmax ((acts s).map fun a => sumv (V n) (succ s a))

def Vp (π : S → A) : Nat → S → Nat
  | 0, _ => 0
  | n + 1, s => if acts s = [] then 0 else sumv (Vp π n) (succ s (π s))

def good (π : S → A) : Nat → S → Prop
  | 0, _ => True
  | n + 1, s => acts s ≠ [] → sumv (V acts succ n) (succ s (π s)) = V acts succ (n + 1) s ∧
      ∀ p ∈ succ s (π s), good π n p.2

/-- the value of a legal move is at most the exact value -/
theorem q_le (n : Nat) (s : S) (a : A) (ha : a ∈ acts s) :
    sumv (V acts succ n) (succ s a) ≤ V acts succ (n + 1) s := by
  simp only [V]
  exact le_lmax (List.mem_map.2 ⟨a, ha, rfl⟩)

theorem V_nil (n : Nat) (s : S) (h : acts s = []) : V acts succ n s = 0 := by
  cases n with
  | zero => rfl
  | succ n => simp [V, h, lmax]

/-- no player beats the exact table -/
theorem vp_le (π : S → A) (legal : ∀ s, acts s ≠ [] → π s ∈ acts s) :
    ∀ n s, Vp acts succ π n s ≤ V acts succ n s
  | 0, _ => Nat.le_refl _
  | n + 1, s => by
    by_cases h : acts s = []
    · simp [Vp, h]
    · simp only [Vp, h, ite_false]
      exact Nat.le_trans (sumv_mono _ _ _ (fun p _ => vp_le π legal n p.2)) (q_le acts succ n s (π s) (legal s h))

/-- sufficiency: a player whose move is exact on every state it reaches plays exactly -/
theorem exact_of_good (π : S → A) : ∀ n s, good acts succ π n s → Vp acts succ π n s = V acts succ n s
  | 0, _, _ => rfl
  | n + 1, s, hg => by
    by_cases h : acts s = []
    · simp only [Vp, h, ite_true]; exact (V_nil acts succ _ s h).symm
    · simp only [Vp, h, ite_false]
      have ⟨hq, hs⟩ := hg h
      rw [sumv_congr _ _ _ (fun p hp => exact_of_good π n p.2 (hs p hp))]
      exact hq

/-- necessity: with positive weights, one reached state where the move loses value makes the player strictly worse -/
theorem lt_of_not_good (π : S → A) (legal : ∀ s, acts s ≠ [] → π s ∈ acts s)
    (pos : ∀ s a, ∀ p ∈ succ s a, 0 < p.1) :
    ∀ n s, ¬ good acts succ π n s → Vp acts succ π n s < V acts succ n s
  | 0, _, hg => absurd trivial hg
  | n + 1, s, hg => by
    by_cases h : acts s = []
    · exact absurd (fun h' => absurd h h') hg
    · simp only [Vp, h, ite_false]
      have hle := sumv_mono (Vp acts succ π n) (V acts succ n) (succ s (π s)) (fun p _ => vp_le acts succ π legal n p.2)
      have hq := q_le acts succ n s (π s) (legal s h)
      by_cases hall : ∀ p ∈ succ s (π s), good acts succ π n p.2
      · have hne : sumv (V acts succ n) (succ s (π s)) ≠ V acts succ (n + 1) s := fun he => hg (fun _ => ⟨he, hall⟩)
        omega
      · have ⟨p, hp, hpg⟩ : ∃ p ∈ succ s (π s), ¬ good acts succ π n p.2 :=
          Classical.byContradiction fun hn => hall fun p hp => Classical.byContradiction fun hpg => hn ⟨p, hp, hpg⟩
        have := sumv_strict (Vp acts succ π n) (V acts succ n) (succ s (π s))
          (fun q _ => vp_le acts succ π legal n q.2) ⟨p, hp, pos s (π s) p hp, lt_of_not_good π legal pos n p.2 hpg⟩
        omega

/-- Lemma 151: the player is exact from s if and only if its move is exact on every state it reaches -/
theorem exact_iff (π : S → A) (legal : ∀ s, acts s ≠ [] → π s ∈ acts s)
    (pos : ∀ s a, ∀ p ∈ succ s a, 0 < p.1) (n : Nat) (s : S) :
    Vp acts succ π n s = V acts succ n s ↔ good acts succ π n s :=
  ⟨fun he => Classical.byContradiction fun hg => Nat.lt_irrefl _ (he ▸ lt_of_not_good acts succ π legal pos n s hg),
   exact_of_good acts succ π n s⟩

end

#print axioms exact_iff
