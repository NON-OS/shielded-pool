/-
# Notes and their values

A note is its commitment, its asset and its value in units. `valueOf a l` is
the value of asset `a` in the notes `l`; `subBag xs l` says the notes `xs` are
notes of `l`, counted with multiplicity, and `removeAll xs l` takes them out,
one each. `removeAll_val` is what a spend keeps: the value of the notes left
plus the value of those spent is the value of all.
-/

namespace ShieldedPool.Notes

/-- A note: its commitment, asset and value. -/
abbrev Note := Nat × Nat × Nat

def Note.asset (n : Note) : Nat := n.2.1
def Note.value (n : Note) : Nat := n.2.2

/-- The value of asset `a` in `l`. -/
def valueOf (a : Nat) : List Note → Nat
  | [] => 0
  | n :: l => (if n.asset = a then n.value else 0) + valueOf a l

/-- `xs` are notes of `l`, counted with multiplicity. -/
def subBag : List Note → List Note → Bool
  | [], _ => true
  | x :: xs, l => l.contains x && subBag xs (l.erase x)

/-- `l` with the notes `xs` taken out, one each. -/
def removeAll : List Note → List Note → List Note
  | [], l => l
  | x :: xs, l => removeAll xs (l.erase x)

/-- `f` with `v` added at `a`. -/
def bumpA (f : Nat → Nat) (a v : Nat) : Nat → Nat := fun x => if x = a then f x + v else f x

theorem valueOf_append (a : Nat) (l m : List Note) : valueOf a (l ++ m) = valueOf a l + valueOf a m := by
  induction l with
  | nil => simp [valueOf]
  | cons x l ih => simp only [List.cons_append, valueOf, ih]; omega

theorem valueOf_erase (a : Nat) (x : Note) : ∀ (l : List Note), x ∈ l →
    valueOf a (l.erase x) + (if x.asset = a then x.value else 0) = valueOf a l
  | [], h => by cases h
  | y :: l, h => by
    by_cases e : y = x
    · subst e; simp [valueOf]; omega
    · have hx : x ∈ l := by
        rcases List.mem_cons.1 h with h | h
        · exact absurd h.symm e
        · exact h
      rw [List.erase_cons_tail (by simpa using e)]
      simp only [valueOf]
      have := valueOf_erase a x l hx
      omega

theorem removeAll_val (a : Nat) : ∀ (xs l : List Note), subBag xs l = true →
    valueOf a (removeAll xs l) + valueOf a xs = valueOf a l
  | [], l, _ => by simp [removeAll, valueOf]
  | x :: xs, l, h => by
    simp only [subBag, Bool.and_eq_true, List.contains_iff_mem] at h
    have ih := removeAll_val a xs (l.erase x) h.2
    have e := valueOf_erase a x l h.1
    simp only [removeAll, valueOf]
    omega

end ShieldedPool.Notes
