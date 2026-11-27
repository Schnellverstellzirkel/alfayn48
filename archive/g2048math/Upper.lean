/-
Lemma 116 (MATH.md): the survival upper bound.

B is one step of best play: (B f) b = the largest, over the legal moves, of the mean of f over the spawns (0 on a dead
board, 1 on a board with a 32768). Only one property of B is used: it keeps the order. `top` is the function that is
1 everywhere, and S(., d) = B applied d times to top is the largest chance to make d more moves.
Values are integers here (a chance times a common denominator). Core Lean only.
-/

/-- f is below g on every board -/
def Le {X : Type} (f g : X → Int) : Prop := ∀ x, f x ≤ g x

/-- B applied d times -/
def iter {X : Type} (B : (X → Int) → (X → Int)) : Nat → (X → Int) → (X → Int)
  | 0, f => f
  | d + 1, f => B (iter B d f)

/-- Any W that one step of best play does not lower (the win chance of any player is such a W), and that is below
top, is below S(., d) for every d. -/
theorem upper_bound {X : Type} (B : (X → Int) → (X → Int))
    (mono : ∀ f g, Le f g → Le (B f) (B g)) (W top : X → Int)
    (hstep : Le W (B W)) (htop : Le W top) : ∀ d, Le W (iter B d top)
  | 0 => htop
  | d + 1 => fun x =>
      Int.le_trans (hstep x) (mono W (iter B d top) (upper_bound B mono W top hstep htop d) x)

/-- The bound gets tighter with the depth: S(., d + 1) is below S(., d) when one step does not raise top. -/
theorem bound_tightens {X : Type} (B : (X → Int) → (X → Int))
    (mono : ∀ f g, Le f g → Le (B f) (B g)) (top : X → Int) (h : Le (B top) top) :
    ∀ d, Le (iter B (d + 1) top) (iter B d top)
  | 0 => h
  | d + 1 => mono _ _ (bound_tightens B mono top h d)

/-- So the bound at any depth is below the bound at any smaller depth. -/
theorem bound_antitone {X : Type} (B : (X → Int) → (X → Int))
    (mono : ∀ f g, Le f g → Le (B f) (B g)) (top : X → Int) (h : Le (B top) top) (d : Nat) :
    ∀ k, Le (iter B (d + k) top) (iter B d top)
  | 0 => fun _ => Int.le_refl _
  | k + 1 => fun x =>
      Int.le_trans (bound_tightens B mono top h (d + k) x) (bound_antitone B mono top h d k x)

/-- A player that follows a fixed rule has a win chance W with W = B' W for its own step B', and B' is below the
best step B. Then W is below S(., d) too. -/
theorem upper_bound_policy {X : Type} (B B' : (X → Int) → (X → Int))
    (mono : ∀ f g, Le f g → Le (B f) (B g)) (below : ∀ f, Le (B' f) (B f)) (W top : X → Int)
    (hfix : ∀ x, W x = B' W x) (htop : Le W top) : ∀ d, Le W (iter B d top) :=
  upper_bound B mono W top (fun x => by rw [hfix x]; exact below W x) htop

/-
The reward potential (MATH.md, Lemma 116b). F(tile 2^e) = (e - 1) 2^e. A merge of two tiles 2^e into one 2^(e+1) pays
2^(e+1) points, and that is exactly the change of F. Written for e = k + 1.
-/
theorem merge_potential (k : Nat) :
    (k + 1) * 2 ^ (k + 2) = 2 * (k * 2 ^ (k + 1)) + 2 ^ (k + 2) := by
  have h : 2 ^ (k + 2) = 2 * 2 ^ (k + 1) := by rw [Nat.pow_succ, Nat.mul_comm]
  rw [h, Nat.add_mul, Nat.one_mul, Nat.mul_left_comm k 2 (2 ^ (k + 1))]

/-- the spawned tiles: a 2 has potential 0 and a 4 has potential 4, so the score of a game is F(last board) minus
4 per spawned 4 (and F of the first board counts the same way). -/
theorem spawn_potential : (1 - 1) * 2 ^ 1 = 0 ∧ (2 - 1) * 2 ^ 2 = 4 := by decide
