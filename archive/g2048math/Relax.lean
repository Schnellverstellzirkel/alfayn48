/-! Relax.lean: the inert blocks (MATH.md Lemma 122). The board as counts: c e = number of tiles 2^e.
If the tiles 2^G and above are pairwise distinct, they take part in no merge until two tiles 2^(G-1) merge
(the goal merge), and no 32768 appears before the goal merge. Core Lean only. -/

def mergeC (c : Nat → Nat) (e : Nat) : Nat → Nat := fun x => if x = e then c x - 2 else if x = e + 1 then c x + 1 else c x
def spawnC (c : Nat → Nat) (s : Nat) : Nat → Nat := fun x => if x = s then c x + 1 else c x
def BigDistinct (G : Nat) (c : Nat → Nat) : Prop := ∀ x, G ≤ x → c x ≤ 1

/-- two equal tiles on a board with distinct big tiles are small -/
theorem merge_is_small {G e : Nat} {c : Nat → Nat} (h : BigDistinct G c) (h2 : 2 ≤ c e) : e < G := by
  rcases Nat.lt_or_ge e G with hlt | hge
  · exact hlt
  · have := h e hge; omega

/-- every merge is a quiet one (result below 2^G) or the goal merge (result 2^G) -/
theorem merge_dichotomy {G e : Nat} {c : Nat → Nat} (h : BigDistinct G c) (h2 : 2 ≤ c e) : e + 1 < G ∨ e + 1 = G := by
  have := merge_is_small h h2; omega

theorem small_merge_keeps {G e : Nat} {c : Nat → Nat} (h : BigDistinct G c) (he : e + 1 < G) : BigDistinct G (mergeC c e) := by
  intro x hx
  have h1 : x ≠ e := by omega
  have h2 : x ≠ e + 1 := by omega
  show (if x = e then c x - 2 else if x = e + 1 then c x + 1 else c x) ≤ 1
  rw [ite_eq_right h1, ite_eq_right h2]; exact h x hx

theorem spawn_keeps {G s : Nat} {c : Nat → Nat} (h : BigDistinct G c) (hs : s < G) : BigDistinct G (spawnC c s) := by
  intro x hx
  have h1 : x ≠ s := by omega
  show (if x = s then c x + 1 else c x) ≤ 1
  rw [ite_eq_right h1]; exact h x hx

/-- a run with no goal merge: spawns of small tiles and merges whose result is below 2^G -/
inductive Quiet (G : Nat) : (Nat → Nat) → (Nat → Nat) → Prop
  | start (c : Nat → Nat) : Quiet G c c
  | byS (c d : Nat → Nat) (s : Nat) : Quiet G c d → s < G → Quiet G c (spawnC d s)
  | byM (c d : Nat → Nat) (e : Nat) : Quiet G c d → 2 ≤ d e → e + 1 < G → Quiet G c (mergeC d e)

/-- the big tiles stay distinct along a quiet run: they are inert blocks -/
theorem quiet_keeps {G : Nat} {c d : Nat → Nat} (q : Quiet G c d) (h : BigDistinct G c) : BigDistinct G d := by
  induction q with
  | start => exact h
  | byS d s _ hs ih => exact spawn_keeps ih hs
  | byM d e _ _ he ih => exact small_merge_keeps ih he

/-- the count of every big tile is unchanged along a quiet run -/
theorem quiet_blocks {G : Nat} {c d : Nat → Nat} (q : Quiet G c d) (x : Nat) (hx : G ≤ x) : d x = c x := by
  induction q with
  | start => rfl
  | byS d s _ hs ih =>
    have h1 : x ≠ s := by omega
    show (if x = s then d x + 1 else d x) = c x
    rw [ite_eq_right h1]; exact ih
  | byM d e _ _ he ih =>
    have h1 : x ≠ e := by omega
    have h2 : x ≠ e + 1 := by omega
    show (if x = e then d x - 2 else if x = e + 1 then d x + 1 else d x) = c x
    rw [ite_eq_right h1, ite_eq_right h2]; exact ih

/-- no 32768 (exponent 15) before the goal merge -/
theorem quiet_no_top {G : Nat} {c d : Nat → Nat} (q : Quiet G c d) (hG : G ≤ 15) (h0 : c 15 = 0) : d 15 = 0 := by
  rw [quiet_blocks q 15 hG]; exact h0

/-- on a quiet run every later merge is again quiet or the goal merge: the game is the blocks game until the goal -/
theorem quiet_then_dichotomy {G e : Nat} {c d : Nat → Nat} (q : Quiet G c d) (h : BigDistinct G c) (h2 : 2 ≤ d e) :
    e + 1 < G ∨ e + 1 = G := merge_dichotomy (quiet_keeps q h) h2

/-- the goal of level G needs the goal of every lower level G' whose chain is distinct too: a second tile
2^(G-1) cannot be made on a quiet run of level G' when G' < G -/
theorem lower_goal_first {G G' : Nat} {c d : Nat → Nat} (q : Quiet G' c d) (h : BigDistinct G' c) (hl : G' < G) :
    d (G - 1) ≤ 1 := quiet_keeps q h (G - 1) (by omega)
