import Account
import Lean
open Lean in
#eval show CoreM Unit from do
  let env ← getEnv
  let std : List Name := [``propext, ``Classical.choice, ``Quot.sound]
  let mut perMod : Std.HashMap Name (Nat × Nat × List Name) := {}
  for (n, ci) in env.constants.toList do
    match env.getModuleIdxFor? n with
    | none => pure ()
    | some idx =>
      let m := env.header.moduleNames[idx.toNat]!
      if (`Init).isPrefixOf m || (`Std).isPrefixOf m || (`Lean).isPrefixOf m then continue
      if !ci.isTheorem then continue
      if n.isInternal then continue
      let ax ← collectAxioms n
      let bad := ax.toList.filter (fun a => !std.contains a)
      let (t, b, l) := perMod.getD m (0, 0, [])
      perMod := perMod.insert m (t + 1, b + (if bad.isEmpty then 0 else 1), if bad.isEmpty then l else (bad ++ l).eraseDups)
  for (m, (t, b, l)) in perMod.toList do
    IO.println s!"{m} theorems={t} nonstandard={b} {l}"
