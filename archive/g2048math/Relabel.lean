/-! Relabel.lean: relabelling the tiles of a line (MATH.md Lemma 129). A line is a list of exponents, 0 for an empty
cell. A move drops the empty cells and merges equal neighbours from the front. If phi keeps the empty cells, is
injective on the tiles of the line and steps with every pair that merges (phi (a + 1) = phi a + 1 for each a that
sits next to an equal tile), the move commutes with phi. The map that closes a gap at h (every exponent above h and
below 14 moves down one step) has these properties on a line without a tile 2^h and without two neighbouring 8192.
Core Lean only. -/

def merge : List Nat → List Nat
  | a :: b :: t => if a = b then (a + 1) :: merge t else a :: merge (b :: t)
  | l => l

def compact (r : List Nat) : List Nat := r.filter (fun a => a ≠ 0)
def slide (r : List Nat) : List Nat := merge (compact r)
def AdjPair (a : Nat) (c : List Nat) : Prop := ∃ l₁ l₂, c = l₁ ++ a :: a :: l₂

/-- merging commutes with a relabelling that is injective on the line and steps with the pairs that merge -/
theorem merge_map (φ : Nat → Nat) : ∀ (c : List Nat),
    (∀ a, a ∈ c → ∀ b, b ∈ c → φ a = φ b → a = b) →
    (∀ a, AdjPair a c → φ (a + 1) = φ a + 1) →
    merge (c.map φ) = (merge c).map φ
  | [], _, _ => by simp [merge]
  | [a], _, _ => by simp [merge]
  | a :: b :: t, hinj, hs => by
    by_cases h : a = b
    · subst h
      have e1 : φ (a + 1) = φ a + 1 := hs a ⟨[], t, rfl⟩
      have ih := merge_map φ t
        (fun x hx y hy => hinj x (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ hx)) y (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ hy)))
        (fun x hp => by
          obtain ⟨l₁, l₂, e⟩ := hp
          exact hs x ⟨a :: a :: l₁, l₂, by rw [e]; rfl⟩)
      simp [merge, ih, e1]
    · have h' : φ a ≠ φ b := fun e => h (hinj a (List.mem_cons_self) b (List.mem_cons_of_mem _ (List.mem_cons_self)) e)
      have ih := merge_map φ (b :: t)
        (fun x hx y hy => hinj x (List.mem_cons_of_mem _ hx) y (List.mem_cons_of_mem _ hy))
        (fun x hp => by
          obtain ⟨l₁, l₂, e⟩ := hp
          exact hs x ⟨a :: l₁, l₂, by rw [e]; rfl⟩)
      have ih' : merge (φ b :: List.map φ t) = List.map φ (merge (b :: t)) := by simpa using ih
      simp [merge, h, h', ih']

/-- dropping the empty cells commutes with a relabelling that keeps exactly the empty cells empty -/
theorem compact_map (φ : Nat → Nat) (h0 : ∀ a, φ a = 0 ↔ a = 0) (r : List Nat) : compact (r.map φ) = (compact r).map φ := by
  induction r with
  | nil => rfl
  | cons a t ih =>
    unfold compact at *
    by_cases ha : a = 0
    · subst ha
      have e : φ 0 = 0 := (h0 0).2 rfl
      simpa [List.filter_cons, e] using ih
    · have e : φ a ≠ 0 := fun e => ha ((h0 a).1 e)
      simpa [List.filter_cons, ha, e] using ih

/-- a move of a line commutes with the relabelling -/
theorem slide_map (φ : Nat → Nat) (h0 : ∀ a, φ a = 0 ↔ a = 0) (r : List Nat)
    (hinj : ∀ a, a ∈ compact r → ∀ b, b ∈ compact r → φ a = φ b → a = b)
    (hs : ∀ a, AdjPair a (compact r) → φ (a + 1) = φ a + 1) :
    slide (r.map φ) = (slide r).map φ := by
  unfold slide
  rw [compact_map φ h0 r]
  exact merge_map φ (compact r) hinj hs

/-- the map that closes a gap at h: every exponent above h and below 14 moves down one step -/
def gd (h e : Nat) : Nat := if h < e ∧ e < 14 then e - 1 else e

theorem gd_zero (h : Nat) (hh : 1 ≤ h) (a : Nat) : gd h a = 0 ↔ a = 0 := by
  unfold gd; split <;> omega

/-- injective on the exponents other than h -/
theorem gd_inj (h a b : Nat) (ha : a ≠ h) (hb : b ≠ h) (e : gd h a = gd h b) : a = b := by
  unfold gd at e; split at e <;> split at e <;> omega

/-- it steps with every merge except the merge of two tiles 2^h (absent) and of two 8192 -/
theorem gd_step (h a : Nat) (hh : h < 13) (ha : a ≠ h) (h13 : a ≠ 13) : gd h (a + 1) = gd h a + 1 := by
  unfold gd; split <;> split <;> omega

/-- Lemma 129 for one line: on a line with no tile 2^h and no two neighbouring 8192, a move commutes with closing
the gap at h. The four moves of a board are moves of its lines read in one of four orders, so the same holds for a board. -/
theorem slide_gd (h : Nat) (h1 : 1 ≤ h) (hh : h < 13) (r : List Nat)
    (hno : ∀ a, a ∈ compact r → a ≠ h) (hp : ¬ AdjPair 13 (compact r)) :
    slide (r.map (gd h)) = (slide r).map (gd h) := by
  apply slide_map (gd h) (gd_zero h h1) r
  · intro a ha b hb e; exact gd_inj h a b (hno a ha) (hno b hb) e
  · intro a hpa
    have ha : a ∈ compact r := by
      obtain ⟨l₁, l₂, e⟩ := hpa
      rw [e]; simp
    have h13 : a ≠ 13 := fun e => hp (e ▸ hpa)
    exact gd_step h a hh (hno a ha) h13

/-- Lemma 132 for one line: a relabelling that keeps every tile below 2^m as it is and sends the tiles 2^m and above
to tiles 2^m and above without mixing two of them commutes with a move, on a line where no merge makes a tile 2^m
or above (every pair of equal neighbours is below 2^(m-1), so only small tiles merge and their sum stays small).
This is the play of a frame that fixes only large tiles, read on a board with other large tiles on the fixed cells. -/
theorem slide_small (φ : Nat → Nat) (m : Nat) (h0 : ∀ a, φ a = 0 ↔ a = 0)
    (hid : ∀ a, a < m → φ a = a) (hbig : ∀ a, m ≤ a → m ≤ φ a)
    (hinj : ∀ a b, m ≤ a → m ≤ b → φ a = φ b → a = b) (r : List Nat)
    (hp : ∀ a, AdjPair a (compact r) → a + 1 < m) :
    slide (r.map φ) = (slide r).map φ := by
  apply slide_map φ h0 r
  · intro a _ b _ e
    by_cases ha : a < m
    · by_cases hb : b < m
      · rw [hid a ha, hid b hb] at e; exact e
      · have hb' : m ≤ b := Nat.le_of_not_lt hb
        have := hbig b hb'
        rw [hid a ha] at e; omega
    · have ha' : m ≤ a := Nat.le_of_not_lt ha
      by_cases hb : b < m
      · have := hbig a ha'
        rw [hid b hb] at e; omega
      · exact hinj a b ha' (Nat.le_of_not_lt hb) e
  · intro a hpa
    have h1 := hp a hpa
    rw [hid (a + 1) h1, hid a (by omega)]
