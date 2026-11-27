/-!
Prune.lean: the cache key of the pruned search is exact (MATH.md Lemma 140, src/search.rs `fchance`, `pkey`).

What it certifies. With --cprob c (0.05 in the headline player) a chance node whose path probability is below c is
searched only one more ply. So the value of a node depends on its path probability, and the transposition table of
the fast path must key it by more than (board, depth). `pkey` keys a node, by its depth after its own cut, as
- depth 1 or 2: the depth alone;
- depth 3: the depth and two bits, whether a child after a 2 and a child after a 4 falls under the cut;
- depth 4 to 7: the path probability itself; depth 8 and more: not stored.
This file proves that the first two rules are exact: two calls with the same board and the same key get the same
value (`key_cut`, `key1`, `key2`, `key3`). The third rule is exact by definition. So the table never returns a
value computed for a different search, and the fast path computes the pruned expectimax that it defines.

The model is the recursion of `fchance` with every ingredient abstract: boards of any type, any spawns with any
weights, any rule for the probability of a child (`step a t p`, t the spawned tile; in the code an f32 product, and
the key bit is computed with the same expression), any value of a node of depth 1 (`flast`), and any way to take the
best over the moves (`bestOf`). Core Lean only.
-/

section
variable {B P : Type}

/-- The pruned search. `cut p`: the path probability p is under the cutoff. `sp a`: the spawns of the afterstate a,
as (weight, tile, board). `step a t p`: the path probability of the child after tile t. `leaf1 a`: the value of a
node of depth 1. `leaf0 a`: a node of depth 0. `bestOf f s`: the best over the moves of the board s when an
afterstate x is worth f x. -/
def Vc (cut : P → Prop) [DecidablePred cut] (sp : B → List (Rat × Bool × B)) (step : B → Bool → P → P)
    (leaf0 leaf1 : B → Rat) (bestOf : (B → Rat) → B → Rat) : Nat → B → P → Rat
  | 0, a, _ => leaf0 a
  | 1, a, _ => leaf1 a
  | d + 2, a, p =>
    if cut p then leaf1 a else
    ((sp a).map (fun e => e.1 * bestOf (fun x => Vc cut sp step leaf0 leaf1 bestOf (d + 1) x (step a e.2.1 p)) e.2.2)).sum

variable (cut : P → Prop) [DecidablePred cut] (sp : B → List (Rat × Bool × B)) (step : B → Bool → P → P)
  (leaf0 leaf1 : B → Rat) (bestOf : (B → Rat) → B → Rat)

/-- a node under the cut is a node of depth 1: its key is 1 -/
theorem key_cut (d : Nat) (a : B) (p : P) (h : cut p) :
    Vc cut sp step leaf0 leaf1 bestOf (d + 2) a p = Vc cut sp step leaf0 leaf1 bestOf 1 a p := by
  simp [Vc, h]

/-- depth 1: the path probability plays no part -/
theorem key1 (a : B) (p p' : P) :
    Vc cut sp step leaf0 leaf1 bestOf 1 a p = Vc cut sp step leaf0 leaf1 bestOf 1 a p' := rfl

/-- depth 2 after its own cut: the path probability plays no part (the children of depth 1 are never cut) -/
theorem key2 (a : B) (p p' : P) (h : ¬ cut p) (h' : ¬ cut p') :
    Vc cut sp step leaf0 leaf1 bestOf 2 a p = Vc cut sp step leaf0 leaf1 bestOf 2 a p' := by
  simp only [Vc, h, h', ↓reduceIte]

/-- depth 3 after its own cut: only the two cut bits of the children matter -/
theorem key3 (a : B) (p p' : P) (h : ¬ cut p) (h' : ¬ cut p')
    (b2 : cut (step a false p) ↔ cut (step a false p')) (b4 : cut (step a true p) ↔ cut (step a true p')) :
    Vc cut sp step leaf0 leaf1 bestOf 3 a p = Vc cut sp step leaf0 leaf1 bestOf 3 a p' := by
  have child : ∀ t : Bool, (fun x => Vc cut sp step leaf0 leaf1 bestOf 2 x (step a t p))
      = (fun x => Vc cut sp step leaf0 leaf1 bestOf 2 x (step a t p')) := by
    intro t
    funext x
    have bt : cut (step a t p) ↔ cut (step a t p') := by cases t <;> assumption
    by_cases hc : cut (step a t p)
    · have hc' : cut (step a t p') := bt.mp hc
      rw [key_cut cut sp step leaf0 leaf1 bestOf 0 x _ hc, key_cut cut sp step leaf0 leaf1 bestOf 0 x _ hc']
      rfl
    · have hc' : ¬ cut (step a t p') := fun z => hc (bt.mpr z)
      exact key2 cut sp step leaf0 leaf1 bestOf x _ _ hc hc'
  have hv : ∀ e : Rat × Bool × B,
      e.1 * bestOf (fun x => Vc cut sp step leaf0 leaf1 bestOf 2 x (step a e.2.1 p)) e.2.2
        = e.1 * bestOf (fun x => Vc cut sp step leaf0 leaf1 bestOf 2 x (step a e.2.1 p')) e.2.2 := by
    intro e; rw [child e.2.1]
  have hm := List.map_congr_left (l := sp a) (fun e _ => hv e)
  show (if cut p then _ else _) = (if cut p' then _ else _)
  simp only [h, h', ↓reduceIte]
  rw [hm]

end

#print axioms key3
#print axioms key2
#print axioms key_cut
