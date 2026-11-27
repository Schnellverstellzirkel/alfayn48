import Survive
/-!
Corner.lean: a corner taken by a small tile is frozen under the two corner moves (MATH.md Lemma 139, THEORY 11.20,
journal 2026-11-21 12:10).

What it certifies. THEORY 11.20 and the networks agent's reading of 12:10: when a move slides the 16384 out of its
corner and a spawn lands in the corner, "the 16384 cannot come back", and the step-out costs 58 points of survival.
This file makes the mechanism exact on the real 4x4 board (the model of Survive.lean). Let the corner (cell 0) hold a
tile s, and let its two neighbours (cell 1 on the edge row, cell 4 on the edge column) hold tiles larger than s, for
example the 8192 of the chain and the 16384 that stepped out. Then
1. a move left or up keeps s in the corner and keeps both neighbours larger than s (`left_keeps`, `up_keeps`);
2. a spawn never touches the three cells (`spawn_keeps`);
3. so along any sequence of left moves, up moves and spawns, the corner holds s for ever (`corner_frozen`). The
   16384 is never in the corner again, and the corner tile never grows, so the corner cell is lost to the game.
Only a move right or down can free the corner, and those are the moves the corner formation avoids. So a step-out
followed by a spawn in the corner turns the formation into a game on 15 cells, or forces the moves the tables refuse.
Core Lean only.
-/

/-- the front of a line with a tile at the front is that tile or its double -/
theorem front_ge (a b c d : Nat) (ha : a ≠ 0) : a ≤ g (slide [a, b, c, d]) 0 := by
  have hc : compress [a, b, c, d] = a :: compress [b, c, d] := by simp [compress, ha]
  have hm : ∀ t : List Nat, a ≤ g (merge (a :: t) ++ List.replicate (4 - (merge (a :: t)).length) 0) 0 := by
    intro t
    match t with
    | [] => simp [merge, g]
    | y :: t' =>
      by_cases hy : a = y
      · subst hy; simp [merge, g]
      · simp [merge, hy, g]
  simp only [slide, hc, List.length_cons, List.length_nil]
  exact hm _

/-- the front of a line keeps its tile when the second tile is a different tile -/
theorem front_eq (a b c d : Nat) (ha : a ≠ 0) (hb : b ≠ 0) (hab : a ≠ b) : g (slide [a, b, c, d]) 0 = a := by
  have hc : compress [a, b, c, d] = a :: b :: compress [c, d] := by simp [compress, ha, hb]
  simp only [slide, hc, List.length_cons, List.length_nil]
  simp [merge, hab, g]

/-- and the second cell then holds the second tile or its double -/
theorem second_ge (a b c d : Nat) (ha : a ≠ 0) (hb : b ≠ 0) (hab : a ≠ b) : b ≤ g (slide [a, b, c, d]) 1 := by
  have hc : compress [a, b, c, d] = a :: b :: compress [c, d] := by simp [compress, ha, hb]
  have hm : ∀ t : List Nat, b ≤ g (merge (a :: b :: t) ++ List.replicate (4 - (merge (a :: b :: t)).length) 0) 1 := by
    intro t
    match t with
    | [] => simp [merge, hab, g]
    | y :: t' =>
      by_cases hy : b = y
      · subst hy; simp [merge, hab, g]
      · simp [merge, hab, hy, g]
  simp only [slide, hc, List.length_cons, List.length_nil]
  exact hm _

/-- the corner holds s, and the two cells next to it hold larger tiles -/
def Frozen (s : Nat) (b : List Nat) : Prop := g b 0 = s ∧ s < g b 1 ∧ s < g b 4

theorem left_keeps (s : Nat) (hs : s ≠ 0) (b : List Nat) (hb : b.length = 16) (h : Frozen s b) :
    Frozen s (mv 0 b) := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    obtain ⟨h0, h1, h4⟩ := h
    simp only [g, List.getD_cons_zero, List.getD_cons_succ] at h0 h1 h4
    subst h0
    have e0 := front_eq a0 a1 a2 a3 hs (by omega) (by omega)
    have e1 := second_ge a0 a1 a2 a3 hs (by omega) (by omega)
    have e4 := front_ge a4 a5 a6 a7 (by omega)
    refine ⟨?_, ?_, ?_⟩ <;> simp only [mv, mvL, g, List.getD_cons_zero, List.getD_cons_succ] <;>
      simp only [g] at e0 e1 e4 <;> omega

theorem up_keeps (s : Nat) (hs : s ≠ 0) (b : List Nat) (hb : b.length = 16) (h : Frozen s b) :
    Frozen s (mv 2 b) := by
  match b, hb with
  | [a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15], _ =>
    obtain ⟨h0, h1, h4⟩ := h
    simp only [g, List.getD_cons_zero, List.getD_cons_succ] at h0 h1 h4
    subst h0
    have e0 := front_eq a0 a4 a8 a12 hs (by omega) (by omega)
    have e4 := second_ge a0 a4 a8 a12 hs (by omega) (by omega)
    have e1 := front_ge a1 a5 a9 a13 (by omega)
    refine ⟨?_, ?_, ?_⟩ <;> simp only [mv, mvU, g, List.getD_cons_zero, List.getD_cons_succ] <;>
      simp only [g] at e0 e1 e4 <;> omega

theorem getD_set_ne (l : List Nat) (j k v : Nat) (h : j ≠ k) : (l.set j v).getD k 0 = l.getD k 0 := by
  simp [List.getD_eq_getElem?_getD, List.getElem?_set_ne h]

/-- a spawn goes to an empty cell, so it leaves the corner and its two neighbours alone -/
theorem spawn_keeps (s : Nat) (hs : s ≠ 0) (b : List Nat) (j v : Nat) (hj : g b j = 0) (h : Frozen s b) :
    Frozen s (b.set j v) := by
  obtain ⟨h0, h1, h4⟩ := h
  have j0 : j ≠ 0 := by intro e; subst e; omega
  have j1 : j ≠ 1 := by intro e; subst e; omega
  have j4 : j ≠ 4 := by intro e; subst e; omega
  refine ⟨?_, ?_, ?_⟩ <;> simp only [g, getD_set_ne _ _ _ _ j0, getD_set_ne _ _ _ _ j1, getD_set_ne _ _ _ _ j4] <;>
    simp only [g] at h0 h1 h4 <;> omega

/-- one turn: a move (0 = left, 2 = up), then a spawn of v on the cell j when that cell is empty -/
def turn (b : List Nat) (step : Nat × Nat × Nat) : List Nat :=
  if g (mv step.1 b) step.2.1 = 0 then (mv step.1 b).set step.2.1 step.2.2 else mv step.1 b

/-- a game of such turns -/
def play (b : List Nat) : List (Nat × Nat × Nat) → List Nat
  | [] => b
  | st :: l => play (turn b st) l

theorem turn_length (b : List Nat) (hb : b.length = 16) (st : Nat × Nat × Nat) : (turn b st).length = 16 := by
  unfold turn; split <;> simp [mv_length _ _ hb]

/-- Along any game of left moves, up moves and spawns, a frozen corner stays frozen: the corner holds s for ever,
whatever the spawns and whatever the order of the two moves. -/
theorem corner_frozen (s : Nat) (hs : s ≠ 0) : ∀ (steps : List (Nat × Nat × Nat)) (b : List Nat),
    b.length = 16 → (∀ st ∈ steps, st.1 = 0 ∨ st.1 = 2) → Frozen s b → Frozen s (play b steps)
  | [], _, _, _, h => h
  | st :: l, b, hb, hd, h => by
    have hm : Frozen s (mv st.1 b) := by
      rcases hd st (by simp) with e | e
      · rw [e]; exact left_keeps s hs b hb h
      · rw [e]; exact up_keeps s hs b hb h
    have ht : Frozen s (turn b st) := by
      unfold turn; split
      · rename_i hj; exact spawn_keeps s hs _ _ _ hj hm
      · exact hm
    exact corner_frozen s hs l (turn b st) (turn_length b hb st) (fun x hx => hd x (by simp [hx])) ht

/-- In particular the corner never holds the 16384 again (nor any tile other than s). -/
theorem corner_never_back (s B : Nat) (hs : s ≠ 0) (hB : B ≠ s) (steps : List (Nat × Nat × Nat)) (b : List Nat)
    (hb : b.length = 16) (hd : ∀ st ∈ steps, st.1 = 0 ∨ st.1 = 2) (h : Frozen s b) : g (play b steps) 0 ≠ B := by
  have := (corner_frozen s hs steps b hb hd h).1
  omega

-- the step-out board of THEORY 11.20 in a small version: a 2 in the corner, the 8192 beside it, the 16384 below it
#eval play [2, 8192, 4096, 2048, 16384, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0] [(2, 5, 2), (0, 7, 2), (2, 6, 4), (0, 3, 2)]

#print axioms corner_frozen
#print axioms corner_never_back
