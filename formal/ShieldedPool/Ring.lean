/-
# The queue in 4,096 slots

The contract keeps the queue in a ring of `SLOTS = 4096` words with two
counters, `head` and `tail`, that only grow. A push writes slot
`tail mod 4096` and is refused when `tail - head = 4096`, so it never
overwrites a pending word; `take k` reads slots `(head + i) mod 4096`.

`Rel r q`: the ring `r` holds the queue `q` (`ShieldedPool.Queue`): the
same counters, at most 4,096 pending, and each pending word in its slot.

* `push_refines`: a push to a ring that holds `q` holds `Queue.push q cm`.
* `push_full`: a push to a full ring is refused.
* `take_refines`: a take returns what `Queue.take` returns, and the ring
  after holds the queue after.
-/
import ShieldedPool.Queue

namespace ShieldedPool.Ring

open ShieldedPool.Queue

def SLOTS : Nat := 4096

structure R where
  slot : Nat → Nat
  head : Nat
  tail : Nat

/-- `push(cm)`: refused when the ring is full. -/
def push (r : R) (cm : Nat) : Option R :=
  if r.tail - r.head < SLOTS then
    some { r with slot := fun j => if j = r.tail % SLOTS then cm else r.slot j, tail := r.tail + 1 }
  else none

/-- `take(k)`: the four words and the ring after, or a revert. -/
def take (r : R) (k : Nat) : Option (List Nat × R) :=
  if k ≤ 4 ∧ r.head + k ≤ r.tail then
    some ((List.range 4).map (fun i => if i < k then r.slot ((r.head + i) % SLOTS) else 0),
      { r with head := r.head + k })
  else none

/-- The ring `r` holds the queue `q`. -/
structure Rel (r : R) (q : Q) : Prop where
  head : r.head = q.head
  tail : r.tail = q.tail
  order : q.head ≤ q.tail
  room : q.tail - q.head ≤ SLOTS
  words : ∀ i, q.head ≤ i → i < q.tail → r.slot (i % SLOTS) = q.queued i

theorem mod_ne {i t h : Nat} (hi : h ≤ i) (it : i < t) (room : t - h ≤ SLOTS) (full : t - h < SLOTS) :
    i % SLOTS ≠ t % SLOTS := by
  intro e
  have := Nat.sub_mod_eq_zero_of_mod_eq e.symm
  have hpos : 0 < t - i := by omega
  have hlt : t - i < SLOTS := by omega
  rw [Nat.mod_eq_of_lt hlt] at this
  omega

/-- **A push is the queue's push.** -/
theorem push_refines {r : R} {q : Q} {cm : Nat} {r' : R} (h : Rel r q) (e : push r cm = some r') :
    Rel r' (Queue.push q cm) := by
  unfold push at e
  split at e
  · rename_i full
    cases e
    refine ⟨h.head, by simp [Queue.push, h.tail], by simp [Queue.push]; have := h.order; omega,
      by simp only [Queue.push]; rw [← h.head, ← h.tail]; omega, ?_⟩
    intro i hi it
    simp only [Queue.push] at hi it ⊢
    by_cases hit : i = q.tail
    · subst hit; simp [h.tail]
    · have it' : i < q.tail := by omega
      rw [if_neg (by rw [h.tail]; exact mod_ne hi it' (by rw [← h.head, ← h.tail]; exact
        (by have := h.room; rw [h.head, h.tail]; exact this)) (by rw [← h.head, ← h.tail]; exact full)),
        if_neg hit]
      exact h.words i hi it'
  · cases e

/-- **A push to a full ring is refused.** -/
theorem push_full {r : R} {q : Q} (h : Rel r q) (full : q.tail - q.head = SLOTS) (cm : Nat) :
    push r cm = none := by
  unfold push
  rw [if_neg (by rw [h.head, h.tail]; omega)]

/-- **A take is the queue's take.** -/
theorem take_refines {r : R} {q : Q} {k : Nat} {out : List Nat} {r' : R} (h : Rel r q)
    (e : take r k = some (out, r')) :
    ∃ q', Queue.take q k = some (out, q') ∧ Rel r' q' := by
  unfold take at e
  split at e
  · rename_i hc
    obtain ⟨rfl, rfl⟩ := Prod.mk.inj (Option.some.inj e)
    refine ⟨{ q with head := q.head + k }, ?_, ?_⟩
    · unfold Queue.take
      rw [if_pos (by rw [← h.head, ← h.tail]; exact hc)]
      congr 2
      apply List.map_congr_left
      intro i hi
      have hi4 : i < 4 := List.mem_range.1 hi
      split
      · rename_i hik
        rw [h.head]
        have t := hc.2
        rw [h.head, h.tail] at t
        exact (h.words (q.head + i) (by omega) (by omega)).symm
      · rfl
    · exact ⟨by simp [h.head], h.tail, by have := hc.2; rw [h.head, h.tail] at this; exact this,
        by have := h.room; simp; omega, fun i hi it => h.words i (by simp at hi; omega) it⟩
  · cases e

end ShieldedPool.Ring
