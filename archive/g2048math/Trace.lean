/-!
Trace.lean: the trace codec of the data agent reads back every raw trace word for word (MATH.md Lemma 148;
src/repr_trace.rs `encode`, `decode`, `spawn_of`; data agent, 2026-11-21).

Model. A word is a `BitVec 64`. The move `mv : W → Nat → W` is any function: the codec uses only that Tables::mv is
deterministic, so nothing about the game is assumed. The encoded file is a list of tokens: `byte c` is one byte and
`word w` is the 8 little-endian bytes of w. The decoder reads 8 bytes exactly where a `word` token sits (at a game start
and after 0xFE), so the token list is the byte stream cut at those places. Not modelled: the header (magic and word
count; the count check `o.len() == n` follows from the round trip), the 8-byte little-endian round trip, and the zstd
frame of G2048RT2.

Spawn codes. `spawnAt c x y` is spawn_of with the nibble c = trailing_zeros(x ^ y) / 4 of the Rust code. The lemma
`spawn_ok` holds for every c < 16, so it does not depend on how c is found. trailing_zeros of a nonzero u64 is below 64,
so the Rust c is below 16.

Statement (`roundtrip`): for every move function and every list of words, dec (enc raw) = some raw. Core Lean only.
-/

abbrev W := BitVec 64

/-- the word x with a tile of exponent s / 16 + 1 on the cell s mod 16 (the decoder's `p | ((s >> 4) + 1) << 4 (s & 15)`) -/
def place (x : W) (s : Nat) : W := x ||| (BitVec.ofNat 64 (s / 16 + 1) <<< (4 * (s % 16)))

/-- spawn_of(x, y) with its cell c given -/
def spawnAt (c : Nat) (x y : W) : Option Nat :=
  if x ^^^ y = 0 then none
  else if (x ^^^ y) &&& ~~~(15#64 <<< (4 * c)) = 0 ∧ (x >>> (4 * c)) &&& 15#64 = 0 then
    (if ((y >>> (4 * c)) &&& 15#64).toNat = 1 then some c
     else if ((y >>> (4 * c)) &&& 15#64).toNat = 2 then some (c + 16) else none)
  else none

theorem t15 (j : Nat) : (15 : Nat).testBit j = decide (j < 4) := by
  match j with
  | 0 => decide
  | 1 => decide
  | 2 => decide
  | 3 => decide
  | j + 4 =>
    have h : 15 < 2 ^ (j + 4) := by
      rw [Nat.pow_add]; have := Nat.one_le_two_pow (n := j); omega
    simp [Nat.testBit, Nat.shiftRight_eq_div_pow, Nat.div_eq_of_lt h]

theorem bit_of_zero {a : W} (h : a = 0) (i : Nat) : a.getLsbD i = false := by rw [h]; simp

/-- the spawn fact: when spawn_of finds the code s, the word y is x with the new tile placed -/
theorem spawn_ok (c : Nat) (hc : c < 16) (x y : W) (s : Nat) (h : spawnAt c x y = some s) :
    s < 32 ∧ place x s = y := by
  unfold spawnAt at h
  by_cases h0 : x ^^^ y = 0
  · simp [h0] at h
  rw [if_neg h0] at h
  by_cases hm : (x ^^^ y) &&& ~~~(15#64 <<< (4 * c)) = 0 ∧ (x >>> (4 * c)) &&& 15#64 = 0
  · rw [if_pos hm] at h
    obtain ⟨h1, h2⟩ := hm
    -- E is the nibble c of y, and it is 1 or 2
    have key : ∀ e : Nat, ((y >>> (4 * c)) &&& 15#64).toNat = e → e < 16 →
        x ||| (BitVec.ofNat 64 e <<< (4 * c)) = y := by
      intro e he _
      have hE : BitVec.ofNat 64 e = (y >>> (4 * c)) &&& 15#64 := by
        rw [← he, BitVec.ofNat_toNat, BitVec.setWidth_eq]
      rw [hE]
      apply BitVec.eq_of_getLsbD_eq
      intro i hi
      have b1 := bit_of_zero h1 i
      have b2 := bit_of_zero h2 (i - 4 * c)
      simp only [BitVec.getLsbD_or, BitVec.getLsbD_shiftLeft, BitVec.getLsbD_and, BitVec.getLsbD_ushiftRight,
        BitVec.getLsbD_ofNat, BitVec.getLsbD_xor, BitVec.getLsbD_not, t15] at b1 b2 ⊢
      by_cases hw : 4 * c ≤ i ∧ i < 4 * c + 4
      · have e1 : 4 * c + (i - 4 * c) = i := by omega
        have e2 : i - 4 * c < 4 := by omega
        rw [e1] at b2 ⊢
        simp [hi, e2, show ¬ i < 4 * c by omega] at b2 ⊢
        have hx : ¬ x[i] = true := fun h => by have := b2 h; omega
        simp [hx, show i - 4 * c < 64 by omega]
      · have hz : (decide (i < 64) && !decide (i < 4 * c) && (decide (i - 4 * c < 64) && decide (i - 4 * c < 4))) = false := by
          by_cases hlt : i < 4 * c
          · simp [hlt]
          · simp [hlt, show ¬ i - 4 * c < 4 by omega]
        rw [hz] at b1
        have hb : (x.getLsbD i ^^ y.getLsbD i) = false := by simpa [hi] using b1
        by_cases hlt : i < 4 * c
        · simp [hlt]; revert hb; cases x.getLsbD i <;> cases y.getLsbD i <;> simp
        · have e2 : ¬ i - 4 * c < 4 := by omega
          simp [hlt, e2]; revert hb; cases x.getLsbD i <;> cases y.getLsbD i <;> simp
    by_cases e1 : ((y >>> (4 * c)) &&& 15#64).toNat = 1
    · rw [if_pos e1] at h
      have hs : s = c := (Option.some.inj h).symm
      subst hs
      refine ⟨by omega, ?_⟩
      unfold place
      rw [show s / 16 + 1 = 1 by omega, show s % 16 = s by omega]
      exact key 1 e1 (by omega)
    · rw [if_neg e1] at h
      by_cases e2 : ((y >>> (4 * c)) &&& 15#64).toNat = 2
      · rw [if_pos e2] at h
        have hs : s = c + 16 := (Option.some.inj h).symm
        subst hs
        refine ⟨by omega, ?_⟩
        unfold place
        rw [show (c + 16) / 16 + 1 = 2 by omega, show (c + 16) % 16 = c by omega]
        exact key 2 e2 (by omega)
      · rw [if_neg e2] at h; cases h
  · rw [if_neg hm] at h; cases h

/-! The codec. -/

inductive Tok where
  | byte (c : Nat)
  | word (w : W)

section
variable (mv : W → Nat → W) (sp : W → W → Option Nat)

/-- the one-byte (or escaped) code of the word y after the word p, in the encoder's order a), b), c), d) -/
def codeOf (p y : W) : List Tok :=
  match (List.range 4).find? (fun d => decide (mv p d = y ∧ y ≠ p)) with
  | some d => [.byte d]
  | none =>
    match sp p y with
    | some s => [.byte (4 + s)]
    | none =>
      match (List.range 4).findSome? (fun d => if mv p d = p then none else (sp (mv p d) y).map (fun s => 36 + 32 * d + s)) with
      | some c => [.byte c]
      | none => [.byte 0xFE, .word y]

mutual
/-- the encoder at a game start -/
def enc : List W → List Tok
  | [] => []
  | w :: rest => if w = 0 then .word 0 :: .byte 0xFF :: enc rest else .word w :: encTail w rest
/-- the encoder inside a game, p = the word before -/
def encTail (p : W) : List W → List Tok
  | [] => [.byte 0xFD]
  | y :: rest => if y = 0 then .byte 0xFF :: enc rest else codeOf mv sp p y ++ encTail y rest
end

mutual
def dec : List Tok → Option (List W)
  | [] => some []
  | .word w :: r => if w = 0 then decFF r else (decTail w r).map (w :: ·)
  | .byte _ :: _ => none
/-- after an empty game's 8 zero bytes: the byte 0xFF is asserted -/
def decFF : List Tok → Option (List W)
  | .byte c :: r => if c = 0xFF then (dec r).map (0 :: ·) else none
  | _ => none
def decTail (p : W) : List Tok → Option (List W)
  | [] => none
  | .word _ :: _ => none
  | .byte c :: r =>
    if c = 0xFF then (dec r).map (0 :: ·)
    else if c = 0xFD then dec r
    else if c = 0xFE then decEsc r
    else if c < 4 then (decTail (mv p c) r).map (mv p c :: ·)
    else if c < 0x24 then (decTail (place p (c - 4)) r).map (place p (c - 4) :: ·)
    else if c < 0xA4 then
      (decTail (place (mv p ((c - 36) / 32)) ((c - 36) % 32)) r).map (place (mv p ((c - 36) / 32)) ((c - 36) % 32) :: ·)
    else none
/-- after 0xFE: the word itself -/
def decEsc : List Tok → Option (List W)
  | .word y :: r => (decTail y r).map (y :: ·)
  | _ => none
end

variable {mv sp}

theorem code_dec (hsp : ∀ x y s, sp x y = some s → s < 32 ∧ place x s = y) (p y : W) (r : List Tok) :
    decTail mv p (codeOf mv sp p y ++ r) = (decTail mv y r).map (y :: ·) := by
  unfold codeOf
  cases ha : (List.range 4).find? (fun d => decide (mv p d = y ∧ y ≠ p)) with
  | some d =>
    have hd := List.find?_some ha
    have hm := List.mem_of_find?_eq_some ha
    simp only [decide_eq_true_eq] at hd
    rw [List.mem_range] at hm
    simp only [List.cons_append, List.nil_append, decTail]
    rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_pos hm, hd.1]
  | none =>
    simp only
    cases hb : sp p y with
    | some s =>
      have ⟨hs, hy⟩ := hsp _ _ _ hb
      simp only [List.cons_append, List.nil_append, decTail]
      rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega), if_pos (by omega),
        show 4 + s - 4 = s by omega, hy]
    | none =>
      simp only
      cases hc : (List.range 4).findSome? (fun d => if mv p d = p then none else (sp (mv p d) y).map (fun s => 36 + 32 * d + s)) with
      | some c =>
        obtain ⟨d, hd, hf⟩ := List.exists_of_findSome?_eq_some hc
        rw [List.mem_range] at hd
        by_cases hx : mv p d = p
        · rw [if_pos hx] at hf; cases hf
        rw [if_neg hx] at hf
        cases hs : sp (mv p d) y with
        | none => rw [hs] at hf; cases hf
        | some s =>
          rw [hs] at hf; simp only [Option.map_some, Option.some.injEq] at hf
          have ⟨hs32, hy⟩ := hsp _ _ _ hs
          subst hf
          simp only [List.cons_append, List.nil_append, decTail]
          rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega), if_neg (by omega),
            if_pos (by omega), show (36 + 32 * d + s - 36) / 32 = d by omega, show (36 + 32 * d + s - 36) % 32 = s by omega, hy]
      | none =>
        simp only [List.cons_append, List.nil_append, decTail, decEsc]
        rw [if_neg (by omega), if_neg (by omega)]; exact if_pos trivial

theorem roundtrip_both (hsp : ∀ x y s, sp x y = some s → s < 32 ∧ place x s = y) :
    ∀ raw : List W, dec mv (enc mv sp raw) = some raw ∧ ∀ p, decTail mv p (encTail mv sp p raw) = some raw
  | [] => by simp [enc, encTail, dec, decTail]
  | y :: rest => by
    have ih := roundtrip_both hsp rest
    constructor
    · by_cases hy : y = 0
      · simp only [enc, if_pos hy, dec, decFF, if_true, ih.1, Option.map_some, hy]
      · simp only [enc, if_neg hy, dec, ih.2 y, Option.map_some]
    · intro p
      by_cases hy : y = 0
      · simp only [encTail, if_pos hy, decTail, if_true, ih.1, Option.map_some, hy]
      · simp only [encTail, if_neg hy]
        rw [code_dec hsp, ih.2 y]; rfl

/-- the codec reads back every raw trace, given any deterministic move and any spawn finder with the property of
`spawn_ok` -/
theorem roundtrip (hsp : ∀ x y s, sp x y = some s → s < 32 ∧ place x s = y) (raw : List W) :
    dec mv (enc mv sp raw) = some raw := (roundtrip_both hsp raw).1

end

/-- the Rust spawn_of: c = trailing_zeros(x ^ y) / 4 for any cell function below 16 -/
theorem roundtrip_rust (mv : W → Nat → W) (cz : W → W → Nat) (hcz : ∀ x y, cz x y < 16) (raw : List W) :
    dec mv (enc mv (fun x y => spawnAt (cz x y) x y) raw) = some raw :=
  roundtrip (fun x y s h => spawn_ok (cz x y) (hcz x y) x y s h) raw

#print axioms spawn_ok
#print axioms code_dec
#print axioms roundtrip_rust
