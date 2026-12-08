/-
# The root ring (`contracts/src/ring.vy`)

The pool keeps root_k, the root after k transfers, for k >= 1 in slot
k mod 8192, and accepts root_i for count - 8191 <= i <= count (root_0 is the
empty root). `push` records root_n+1 after the transfer at n = count.

Over every run, against the ghost history of the roots pushed:

* `window_exact`: `rootAt` answers exactly for i in the window and refuses
  every other i;
* `root_is_history`: every root it answers is the true root after i
  transfers, never one a later push overwrote.
-/

namespace ShieldedPool.Ring

/-- `RING`: 8192 slots. -/
def RING : Nat := 8192

structure R where
  count : Nat
  slots : Nat → Nat
  /-- Ghost: root_1 .. root_count, in order. -/
  hist : List Nat

/-- root_k from the ghost history, root_0 the empty root `e`. -/
def R.root (s : R) (e k : Nat) : Nat := if k = 0 then e else s.hist.getD (k - 1) 0

/-- `push(n, new_root)`: refused unless n is the count. -/
def push (s : R) (n r : Nat) : Option R :=
  if n = s.count then
    some { count := n + 1, slots := fun j => if j = (n + 1) % RING then r else s.slots j,
           hist := s.hist ++ [r] }
  else none

/-- `root_at(i)`, `e` the empty root. -/
def rootAt (s : R) (e i : Nat) : Option Nat :=
  if i ≤ s.count ∧ s.count < i + RING then some (if i = 0 then e else s.slots (i % RING)) else none

/-- What every run keeps: the history has one root a transfer, and each slot
    of the window holds the root its index names. -/
structure Inv (s : R) : Prop where
  len : s.hist.length = s.count
  slot : ∀ k, 1 ≤ k → k ≤ s.count → s.count < k + RING → s.slots (k % RING) = s.hist.getD (k - 1) 0

inductive Reach : R → Prop
  | init (slots : Nat → Nat) : Reach ⟨0, slots, []⟩
  | step {s s' : R} (n r : Nat) : Reach s → push s n r = some s' → Reach s'

theorem push_inv {s s' : R} {n r : Nat} (V : Inv s) (h : push s n r = some s') : Inv s' := by
  unfold push at h
  split at h
  · rename_i hn
    cases h
    subst hn
    refine ⟨by simp [V.len], fun k h1 h2 h3 => ?_⟩
    simp only at h2 h3 ⊢
    by_cases hk : k = s.count + 1
    · subst hk
      simp only [↓reduceIte]
      rw [List.getD_eq_getElem?_getD, List.getElem?_append_right (by rw [V.len]; omega)]
      simp [V.len]
    · have hne : k % RING ≠ (s.count + 1) % RING := by unfold RING at *; omega
      rw [if_neg hne, V.slot k h1 (by omega) (by omega)]
      rw [List.getD_eq_getElem?_getD, List.getD_eq_getElem?_getD,
        List.getElem?_append_left (by rw [V.len]; omega)]
  · cases h

theorem reach_inv {s : R} (h : Reach s) : Inv s := by
  induction h with
  | init slots => exact ⟨rfl, fun k h1 h2 _ => absurd h2 (by simp only; omega)⟩
  | step n r _ hp ih => exact push_inv ih hp

/-- **The window is exact**: `rootAt` answers for the last 8192 counts,
    0 included while the count is below 8192, and refuses every other. -/
theorem window_exact (s : R) (e i : Nat) :
    (rootAt s e i).isSome ↔ i ≤ s.count ∧ s.count < i + RING := by
  unfold rootAt
  split <;> simp_all

/-- **Every answer is the history**: an accepted root is the true root after
    i transfers. -/
theorem root_is_history {s : R} (h : Reach s) (e i v : Nat) (hv : rootAt s e i = some v) :
    v = s.root e i := by
  have V := reach_inv h
  unfold rootAt at hv
  split at hv
  · rename_i hw
    cases hv
    unfold R.root
    by_cases h0 : i = 0
    · simp [h0]
    · simp only [h0, ↓reduceIte]
      exact V.slot i (by omega) hw.1 hw.2
  · cases hv

end ShieldedPool.Ring
