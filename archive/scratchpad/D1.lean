def compress (l : List Nat) : List Nat := l.filter (· != 0)

def merge : List Nat → List Nat
  | a :: b :: t => if a = b then (a + 1) :: merge t else a :: merge (b :: t)
  | l => l

def slide (l : List Nat) : List Nat :=
  let m := merge (compress l)
  m ++ List.replicate (l.length - m.length) 0

def line (a b c d : Nat) : List Nat := [a, b, c, d]

/-- no tile after an empty cell -/
def packed : List Nat → Bool
  | a :: b :: t => (a != 0 || b == 0) && packed (b :: t)
  | _ => true

/-- a check over every line of four cells with values under 18 -/
def all4 (p : Nat → Nat → Nat → Nat → Bool) : Bool :=
  (List.range 18).all fun a => (List.range 18).all fun b => (List.range 18).all fun c => (List.range 18).all fun d => p a b c d

theorem col_check : (List.range 18).all (fun a => slide [a, 0] == [a, 0]) = true := by decide +kernel
theorem empty_row : slide (line 0 0 0 0) = line 0 0 0 0 := by decide +kernel
theorem valve_check : all4 (fun a b c d => packed (slide (line a b c d)) && (slide (line a b c d)).length == 4) = true := by
  decide +kernel
#print axioms valve_check
#print axioms col_check
