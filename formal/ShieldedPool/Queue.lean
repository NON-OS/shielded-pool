/-
# The queue of paid notes, by index

`contracts/src/queue.vy`: `queued(i)`, the commitment of note `i` while it is
pending and the zero word before its payment and after its insert, and
`tail`, the number of payments made. `push` writes the next index. `take idx`
reads the commitments at up to four named indices, in the order named, zero
past the last, and clears each slot as it reads it; it is refused unless
every named index is pending, so an unpaid index, an inserted one and one
named twice all revert. No order is imposed between pending notes.

* `take_ok`: what a take that succeeds reads and leaves: the words at the
  named indices, at most four, each pending and named once, those slots
  cleared and every other slot and the tail unchanged.
* `take_some`: a take of distinct pending indices, at most four, succeeds.
-/

namespace ShieldedPool.Queue

def K : Nat := 4

structure Q where
  queued : Nat → Nat
  tail : Nat

/-- `push(cm)`: the commitment at the next index. -/
def push (q : Q) (cm : Nat) : Q :=
  { queued := fun j => if j = q.tail then cm else q.queued j, tail := q.tail + 1 }

/-- Clear slot `i`. -/
def clear (q : Q) (i : Nat) : Q := { q with queued := fun j => if j = i then 0 else q.queued j }

/-- The named indices in order, each pending when read, each slot cleared. -/
def takeAll : Q → List Nat → Option (List Nat × Q)
  | q, [] => some ([], q)
  | q, i :: is =>
    if q.queued i ≠ 0 then
      match takeAll (clear q i) is with
      | some (ws, q') => some (q.queued i :: ws, q')
      | none => none
    else none

/-- `take(idx)`: the four leaf words and the queue after, or a revert. -/
def take (q : Q) (idx : List Nat) : Option (List Nat × Q) :=
  if idx.length ≤ K then
    match takeAll q idx with
    | some (ws, q') => some (ws ++ List.replicate (K - ws.length) 0, q')
    | none => none
  else none

theorem takeAll_ok : ∀ (q : Q) (idx : List Nat) (ws : List Nat) (q' : Q),
    takeAll q idx = some (ws, q') →
      idx.Nodup ∧ (∀ i ∈ idx, q.queued i ≠ 0) ∧ ws = idx.map q.queued ∧ q'.tail = q.tail ∧
        ∀ j, q'.queued j = if j ∈ idx then 0 else q.queued j
  | q, [], ws, q', h => by
    simp only [takeAll, Option.some.injEq, Prod.mk.injEq] at h
    obtain ⟨rfl, rfl⟩ := h
    simp
  | q, i :: is, ws, q', h => by
    simp only [takeAll] at h
    by_cases hi : q.queued i ≠ 0
    · rw [if_pos hi] at h
      split at h
      · rename_i ws' q'' e
        obtain ⟨rfl, rfl⟩ := Prod.mk.inj (Option.some.inj h)
        obtain ⟨hn, hp, hw, ht, hq⟩ := takeAll_ok (clear q i) is ws' q'' e
        have hni : i ∉ is := fun m => hp i m (by simp [clear])
        refine ⟨List.nodup_cons.2 ⟨hni, hn⟩, ?_, ?_, ht, ?_⟩
        · intro j hj
          rcases List.mem_cons.1 hj with rfl | hj
          · exact hi
          · have := hp j hj
            simp only [clear] at this
            by_cases e : j = i
            · simp [e] at this
            · simpa [e] using this
        · rw [hw]
          simp only [List.map_cons, List.cons.injEq, true_and]
          apply List.map_congr_left
          intro j hj
          have : j ≠ i := fun e => hni (e ▸ hj)
          simp [clear, this]
        · intro j
          rw [hq j]
          by_cases e : j = i
          · subst e; simp [clear]
          · simp [clear, e]
      · cases h
    · rw [if_neg hi] at h; cases h

/-- **What a take reads and leaves.** -/
theorem take_ok {q q' : Q} {idx out : List Nat} (h : take q idx = some (out, q')) :
    idx.length ≤ K ∧ idx.Nodup ∧ (∀ i ∈ idx, q.queued i ≠ 0) ∧
      out = idx.map q.queued ++ List.replicate (K - idx.length) 0 ∧ q'.tail = q.tail ∧
      ∀ j, q'.queued j = if j ∈ idx then 0 else q.queued j := by
  unfold take at h
  by_cases hk : idx.length ≤ K
  · rw [if_pos hk] at h
    split at h
    · rename_i ws q'' e
      obtain ⟨rfl, rfl⟩ := Prod.mk.inj (Option.some.inj h)
      obtain ⟨hn, hp, hw, ht, hq⟩ := takeAll_ok q idx ws q'' e
      subst hw
      exact ⟨hk, hn, hp, by simp, ht, hq⟩
    · cases h
  · rw [if_neg hk] at h; cases h

theorem takeAll_some : ∀ (q : Q) (idx : List Nat), idx.Nodup → (∀ i ∈ idx, q.queued i ≠ 0) →
    ∃ ws q', takeAll q idx = some (ws, q')
  | q, [], _, _ => ⟨[], q, rfl⟩
  | q, i :: is, hn, hp => by
    obtain ⟨hni, hn'⟩ := List.nodup_cons.1 hn
    have hp' : ∀ j ∈ is, (clear q i).queued j ≠ 0 := by
      intro j hj
      have : j ≠ i := fun e => hni (e ▸ hj)
      simpa [clear, this] using hp j (List.mem_cons_of_mem i hj)
    obtain ⟨ws, q', e⟩ := takeAll_some (clear q i) is hn' hp'
    exact ⟨q.queued i :: ws, q', by simp only [takeAll, if_pos (hp i (List.mem_cons_self ..)), e]⟩

/-- **A take of distinct pending indices, at most four, succeeds**, whatever
    else is pending. -/
theorem take_some (q : Q) (idx : List Nat) (hk : idx.length ≤ K) (hn : idx.Nodup)
    (hp : ∀ i ∈ idx, q.queued i ≠ 0) : ∃ out q', take q idx = some (out, q') := by
  obtain ⟨ws, q', e⟩ := takeAll_some q idx hn hp
  exact ⟨ws ++ List.replicate (K - ws.length) 0, q', by simp only [take, if_pos hk, e]⟩

end ShieldedPool.Queue
