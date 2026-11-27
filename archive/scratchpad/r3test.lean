import Rel3
-- row 0 = 1 1 2 0, row 1 = 0 3 0 3; left gives 2 2 0 0 / 4 0 0 0; down on column 1
def tb : Nat → Nat := fun j => [1,1,2,0, 0,3,0,3, 0,0,0,0, 0,0,0,0].getD j 0
#eval (List.range 16).map (mv 0 tb)
#eval (List.range 16).map (mv 1 tb)
#eval (List.range 16).map (mv 3 tb)
