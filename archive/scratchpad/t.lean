inductive G where
  | leaf (z : Rat)
  | node (l : List (Rat × Rat × G))

mutual
def ev : G → Rat
  | .leaf z => z
  | .node l => evl l
def evl : List (Rat × Rat × G) → Rat
  | [] => 0
  | (p, _, t) :: r => p * ev t + evl r
end
#eval ev (.node [(1/2, 0, .leaf 1), (1/2, 0, .leaf 0)])
