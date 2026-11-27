/-! Lemma 65 (the death price). A search with the value function V + c and dead boards worth D + c takes the
same decisions as the search with V and D, at every depth. So a constant error c of the value function acts in a
search exactly like a price c on death, and at depth 0 (no search) it does nothing.

The model: afterstates A, boards B. `moves b` = the rewards and afterstates of the legal moves of board b (empty
list = dead board). `spawns a` = the boards after the spawn with integer weights that add up to W for every
afterstate (in 2048, W = 10 * 360360 and the weight of a cell and a tile is W * (0.9 or 0.1) / (empty cells)).
`sval d a` = W^d times the search value of afterstate a with d more moves. -/

def wsum {β : Type} (g : β → Int) : List (Nat × β) → Int
  | [] => 0
  | (w, b) :: t => (w : Int) * g b + wsum g t

def wtot {β : Type} : List (Nat × β) → Int
  | [] => 0
  | (w, _) :: t => (w : Int) + wtot t

theorem wsum_shift {β : Type} (g : β → Int) (k : Int) (l : List (Nat × β)) :
    wsum (fun b => g b + k) l = wsum g l + k * wtot l := by
  induction l with
  | nil => simp [wsum, wtot]
  | cons h t ih =>
    obtain ⟨w, b⟩ := h
    simp only [wsum, wtot, ih, Int.mul_add, Int.mul_comm k, Int.add_mul]
    omega

def maxl (x : Int) : List Int → Int
  | [] => x
  | y :: ys => maxl (max x y) ys

theorem maxl_shift (k : Int) : ∀ (l : List Int) (x : Int), maxl (x + k) (l.map (· + k)) = maxl x l + k
  | [], _ => rfl
  | y :: ys, x => by
    simp only [List.map, maxl]
    have h : max (x + k) (y + k) = max x y + k := by omega
    rw [h]; exact maxl_shift k ys (max x y)

/-- value of a board: the best move, or `dead` when there is none -/
def bestOf (dead : Int) : List Int → Int
  | [] => dead
  | x :: xs => maxl x xs

theorem bestOf_shift (k dead : Int) (l : List Int) : bestOf (dead + k) (l.map (· + k)) = bestOf dead l + k := by
  cases l with
  | nil => rfl
  | cons x xs => exact maxl_shift k xs x

structure Game (A B : Type) where
  moves : B → List (Int × A)
  spawns : A → List (Nat × B)
  W : Nat
  tot : ∀ a, wtot (spawns a) = (W : Int)

def sval {A B : Type} (G : Game A B) (V : A → Int) (D : Int) : Nat → A → Int
  | 0, a => V a
  | d + 1, a => wsum (fun b => bestOf (D * (G.W : Int) ^ d)
      ((G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G V D d ra.2))) (G.spawns a)

/-- the shift goes through every depth -/
theorem gauge {A B : Type} (G : Game A B) (V : A → Int) (D c : Int) :
    ∀ (d : Nat) (a : A), sval G (fun x => V x + c) (D + c) d a = sval G V D d a + c * (G.W : Int) ^ d := by
  intro d
  induction d with
  | zero => intro a; simp [sval]
  | succ d ih =>
    intro a
    have hb : ∀ b : B, bestOf ((D + c) * (G.W : Int) ^ d)
          ((G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G (fun x => V x + c) (D + c) d ra.2))
        = bestOf (D * (G.W : Int) ^ d) ((G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G V D d ra.2))
          + c * (G.W : Int) ^ d := by
      intro b
      have h1 : (G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G (fun x => V x + c) (D + c) d ra.2)
          = ((G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G V D d ra.2)).map (· + c * (G.W : Int) ^ d) := by
        rw [List.map_map]
        apply List.map_congr_left
        intro ra _
        simp only [Function.comp, ih]
        omega
      rw [h1, Int.add_mul, bestOf_shift]
    simp only [sval]
    rw [show (fun b => bestOf ((D + c) * (G.W : Int) ^ d)
          ((G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G (fun x => V x + c) (D + c) d ra.2)))
        = (fun b => bestOf (D * (G.W : Int) ^ d) ((G.moves b).map (fun ra => ra.1 * (G.W : Int) ^ d + sval G V D d ra.2))
          + c * (G.W : Int) ^ d) from funext hb]
    rw [wsum_shift, G.tot a, Int.pow_succ, Int.mul_assoc]

/-- two moves of one board are ranked the same way by both searches -/
theorem gauge_order {A B : Type} (G : Game A B) (V : A → Int) (D c : Int) (d : Nat) (r1 r2 : Int) (a1 a2 : A) :
    (r1 * (G.W : Int) ^ d + sval G (fun x => V x + c) (D + c) d a1 ≤ r2 * (G.W : Int) ^ d + sval G (fun x => V x + c) (D + c) d a2)
    ↔ (r1 * (G.W : Int) ^ d + sval G V D d a1 ≤ r2 * (G.W : Int) ^ d + sval G V D d a2) := by
  rw [gauge, gauge]; omega

/-- the death price: the search with V + c and dead boards worth 0 is the search with V and dead boards worth -c -/
theorem death_price {A B : Type} (G : Game A B) (V : A → Int) (c : Int) (d : Nat) (a : A) :
    sval G (fun x => V x + c) 0 d a = sval G V (-c) d a + c * (G.W : Int) ^ d := by
  have h := gauge G V (-c) c d a
  rw [Int.add_left_neg] at h
  exact h

/-- with no search (depth 0) a shift changes no ranking: the death value does not enter -/
theorem gauge_depth0 {A B : Type} (G : Game A B) (V : A → Int) (D D' c : Int) (a : A) :
    sval G (fun x => V x + c) D' 0 a = sval G V D 0 a + c := by simp [sval]
