/-
# The pool's queue, as an unbounded list

The queue of paid notes read as two lists: the words inserted into the tree,
in order, and the words pending. `push` appends a commitment; `take k`, for
`k ≤ 4`, returns the next `k` pending words, zero past them, and moves them
to the inserted list. `ShieldedPool.Ring` stores the same queue in 4,096
slots.

* `push_refines`: a push appends to the pending list and leaves the
  inserted list alone.
* `take_refines`: a take moves exactly the first `k` pending words to the
  inserted list; it reverts unless `k ≤ 4` and `k` words are pending.
-/

namespace ShieldedPool.Queue

/-- The words `f a`, …, `f (a + n - 1)`. -/
def seg (f : Nat → Nat) : Nat → Nat → List Nat
  | _, 0 => []
  | a, n + 1 => f a :: seg f (a + 1) n

structure Q where
  queued : Nat → Nat
  head : Nat
  tail : Nat

def Q.done (q : Q) : List Nat := seg q.queued 0 q.head
def Q.pend (q : Q) : List Nat := seg q.queued q.head (q.tail - q.head)

def push (q : Q) (cm : Nat) : Q :=
  { q with queued := fun i => if i = q.tail then cm else q.queued i, tail := q.tail + 1 }

/-- `take k`: the four returned words and the queue after, or a revert. -/
def take (q : Q) (k : Nat) : Option (List Nat × Q) :=
  if k ≤ 4 ∧ q.head + k ≤ q.tail then
    some ((List.range 4).map (fun i => if i < k then q.queued (q.head + i) else 0),
      { q with head := q.head + k })
  else none

theorem seg_congr {f g : Nat → Nat} : ∀ {a n : Nat}, (∀ i, a ≤ i → i < a + n → f i = g i) →
    seg f a n = seg g a n
  | _, 0, _ => rfl
  | a, n + 1, h => by
    simp only [seg]
    rw [h a (Nat.le_refl _) (by omega), seg_congr (fun i h1 h2 => h i (by omega) (by omega))]

theorem seg_add (f : Nat → Nat) : ∀ (a m n : Nat), seg f a (m + n) = seg f a m ++ seg f (a + m) n
  | _, 0, n => by simp [seg]
  | a, m + 1, n => by
    rw [show m + 1 + n = (m + n) + 1 by omega]
    simp only [seg, List.cons_append]
    rw [seg_add f (a + 1) m n, show a + 1 + m = a + (m + 1) by omega]

theorem seg_len (f : Nat → Nat) : ∀ (a n : Nat), (seg f a n).length = n
  | _, 0 => rfl
  | a, n + 1 => by simp [seg, seg_len f (a + 1) n]

/-- **A push is `pay`'s append.** -/
theorem push_refines (q : Q) (cm : Nat) (hq : q.head ≤ q.tail) :
    (push q cm).done = q.done ∧ (push q cm).pend = q.pend ++ [cm] := by
  constructor
  · show seg (push q cm).queued 0 q.head = seg q.queued 0 q.head
    exact seg_congr fun i _ hi => by
      show (if i = q.tail then cm else q.queued i) = q.queued i
      rw [if_neg (by omega)]
  · show seg (push q cm).queued q.head (q.tail + 1 - q.head) = _
    rw [show q.tail + 1 - q.head = (q.tail - q.head) + 1 by omega, seg_add]
    congr 1
    · exact seg_congr fun i _ hi => by
        show (if i = q.tail then cm else q.queued i) = q.queued i
        rw [if_neg (by omega)]
    · simp only [seg]
      rw [show q.head + (q.tail - q.head) = q.tail by omega]
      show [if q.tail = q.tail then cm else q.queued q.tail] = [cm]
      rw [if_pos rfl]

theorem range_map (g : Nat → Nat) (k : Nat) (hk : k ≤ 4) :
    (List.range 4).map (fun i => if i < k then g i else 0) =
      (List.range k).map g ++ List.replicate (4 - k) 0 := by
  rcases (show k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 ∨ k = 4 by omega) with rfl | rfl | rfl | rfl | rfl <;>
    simp [List.range_succ]

theorem seg_range (f : Nat → Nat) : ∀ (a n : Nat), seg f a n = (List.range n).map (fun i => f (a + i))
  | _, 0 => rfl
  | a, n + 1 => by
    rw [List.range_succ_eq_map, List.map_cons, List.map_map]
    simp only [seg, Nat.add_zero]
    rw [seg_range f (a + 1) n]
    congr 1
    apply List.map_congr_left
    intro i _
    simp only [Function.comp]
    congr 1
    omega

/-- **A take is `insert k`.** -/
theorem take_refines {q q' : Q} {k : Nat} {out : List Nat} (hq : q.head ≤ q.tail)
    (h : take q k = some (out, q')) :
    k ≤ 4 ∧ k ≤ q.pend.length ∧ out = q.pend.take k ++ List.replicate (4 - k) 0 ∧
      q'.done = q.done ++ q.pend.take k ∧ q'.pend = q.pend.drop k := by
  unfold take at h
  split at h
  · rename_i hc
    obtain ⟨rfl, rfl⟩ := Prod.mk.inj (Option.some.inj h)
    have split : q.pend = seg q.queued q.head k ++ seg q.queued (q.head + k) (q.tail - (q.head + k)) := by
      unfold Q.pend
      rw [← seg_add, show k + (q.tail - (q.head + k)) = q.tail - q.head by omega]
    have tk : q.pend.take k = seg q.queued q.head k := by
      rw [split, List.take_append_of_le_length (by simp [seg_len]), List.take_of_length_le (by simp [seg_len])]
    refine ⟨hc.1, by unfold Q.pend; rw [seg_len]; omega, ?_, ?_, ?_⟩
    · rw [tk, range_map _ k hc.1, seg_range]
    · show seg q.queued 0 (q.head + k) = _
      rw [seg_add, tk, Nat.zero_add]; rfl
    · show seg q.queued (q.head + k) (q.tail - (q.head + k)) = _
      rw [split, List.drop_append_of_le_length (by simp [seg_len]),
        List.drop_of_length_le (by simp [seg_len]), List.nil_append]
  · cases h

/-- A take that reverts asked for more than four words, or more than are
    pending. -/
theorem take_none {q : Q} {k : Nat} (h : take q k = none) : 4 < k ∨ q.tail < q.head + k := by
  unfold take at h
  split at h
  · cases h
  · omega

end ShieldedPool.Queue
