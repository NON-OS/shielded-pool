/-
# What every run of the pool keeps

Over every state a run reaches (`ShieldedPool.Pool.Reach`):

* `queue_in_order`: the words inserted from the queue are a prefix of the
  words paid, in the order paid, so each paid note is inserted once, after
  every note paid before it; a subtree takes at most four of them.
* `no_double_spend`: no nullifier is marked twice.
* `money`: for every asset, the pool holds exactly the value of the notes
  not spent.
* `subtrees_in_range`: every subtree index used is below `2^29`.
* `no_privilege`: the outcome of a call is a function of the call and the
  state; no call takes a caller.
-/
import ShieldedPool.Pool

namespace ShieldedPool.Pool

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

theorem valueOf_one (a : Nat) : ∀ (xs : List Note), (∀ x ∈ xs, x.asset = a) → valueOf a xs = sumv xs
  | [], _ => by simp [valueOf, sumv]
  | x :: xs, h => by
    have := valueOf_one a xs (fun y hy => h y (List.mem_cons_of_mem x hy))
    simp only [valueOf, sumv, List.map_cons, List.sum_cons, if_pos (h x (List.mem_cons_self ..))]
    simp only [sumv] at this
    omega

theorem valueOf_other (a b : Nat) (hab : b ≠ a) : ∀ (xs : List Note), (∀ x ∈ xs, x.asset = a) →
    valueOf b xs = 0
  | [], _ => rfl
  | x :: xs, h => by
    have := valueOf_other a b hab xs (fun y hy => h y (List.mem_cons_of_mem x hy))
    have hx := h x (List.mem_cons_self ..)
    simp only [valueOf, this, hx, if_neg (Ne.symm hab)]

structure Inv (s : St) : Prop where
  queue : s.ins ++ s.pending = s.paid
  nodup : s.spent.Nodup
  money : ∀ a, s.bal a = valueOf a s.notes
  room : s.next ≤ SUBTREES

theorem ite_ok {α : Type} {p : Prop} [Decidable p] {x y : α}
    (h : (if p then some x else none) = some y) : p ∧ x = y := by
  by_cases hp : p
  · rw [if_pos hp] at h; exact ⟨hp, Option.some.inj h⟩
  · rw [if_neg hp] at h; cases h

/-- **Every call keeps the invariant.** -/
theorem step_inv {s s' : St} {k : Call} (V : Inv s) (h : step s k = some s') : Inv s' := by
  cases k with
  | pay cm asset v =>
    simp only [step, Option.some.injEq] at h; subst h
    refine ⟨?_, V.nodup, fun a => ?_, V.room⟩
    · show s.ins ++ (s.pending ++ [cm]) = s.paid ++ [cm]
      rw [← List.append_assoc, V.queue]
    · show bumpA s.bal asset v a = valueOf a ((cm, asset, v) :: s.notes)
      simp only [bumpA, valueOf, Note.asset, Note.value, V.money a]
      by_cases e : a = asset
      · subst e; simp; omega
      · simp [e, Ne.symm e]
  | flush n =>
    obtain ⟨⟨-, -, hn⟩, rfl⟩ := ite_ok h
    refine ⟨?_, V.nodup, V.money, by show s.next + 1 ≤ SUBTREES; omega⟩
    show s.ins ++ s.pending.take n ++ s.pending.drop n = s.paid
    rw [List.append_assoc, List.take_append_drop, V.queue]
  | transfer t =>
    obtain ⟨⟨⟨hnd, hfr, hsub, hin, hout, hbal⟩, -, -, hn⟩, rfl⟩ := ite_ok h
    refine ⟨?_, ?_, fun a => ?_, by show s.next + 1 ≤ SUBTREES; omega⟩
    · show s.ins ++ s.pending.take t.k ++ s.pending.drop t.k = s.paid
      rw [List.append_assoc, List.take_append_drop, V.queue]
    · exact List.nodup_append.2 ⟨V.nodup, hnd, fun x hx y hy e => hfr y hy (e ▸ hx)⟩
    · show setA s.bal t.asset (s.bal t.asset + t.deposit - t.withdraw - t.fee) a =
        valueOf a (t.outputs ++ removeAll t.inputs s.notes)
      rw [valueOf_append]
      have r := removeAll_val a t.inputs s.notes hsub
      simp only [setA]
      by_cases e : a = t.asset
      · subst e
        rw [if_pos rfl, V.money]
        have vi := valueOf_one t.asset t.inputs hin
        have vo := valueOf_one t.asset t.outputs hout
        rw [vi] at r; rw [vo]
        omega
      · rw [if_neg e, V.money]
        rw [valueOf_other t.asset a e t.inputs hin] at r
        rw [valueOf_other t.asset a e t.outputs hout]
        omega

theorem reach_inv {s : St} (h : Reach s) : Inv s := by
  induction h with
  | init => exact ⟨rfl, List.nodup_nil, fun _ => rfl, Nat.zero_le _⟩
  | step _ _ hk ih => exact step_inv ih hk

/-- **The queue is inserted once and in order.** -/
theorem queue_in_order {s : St} (h : Reach s) : s.ins <+: s.paid :=
  ⟨s.pending, (reach_inv h).queue⟩

/-- **No nullifier is marked twice.** -/
theorem no_double_spend {s : St} (h : Reach s) : s.spent.Nodup := (reach_inv h).nodup

/-- **Money is conserved**: for every asset the pool holds exactly the value
    of the notes not spent. -/
theorem money {s : St} (h : Reach s) (a : Nat) : s.bal a = valueOf a s.notes :=
  (reach_inv h).money a

/-- **Every subtree index is below `2^29`**: a call that inserts uses index
    `next`, and only while `next < 2^29`. -/
theorem subtrees_in_range {s : St} (h : Reach s) : s.next ≤ SUBTREES := (reach_inv h).room

/-- **A subtree takes at most four queued words.** -/
theorem at_most_four {s s' : St} {k : Call} (h : step s k = some s') :
    s'.ins.length ≤ s.ins.length + 4 := by
  cases k with
  | pay cm asset v => simp only [step, Option.some.injEq] at h; subst h; simp
  | flush n =>
    obtain ⟨⟨hk, -, -⟩, rfl⟩ := ite_ok h
    simp only [List.length_append, List.length_take]; omega
  | transfer t =>
    obtain ⟨⟨-, hk, -, -⟩, rfl⟩ := ite_ok h
    simp only [List.length_append, List.length_take]; omega

/-- **No privilege**: two states that agree field by field answer every
    call alike, and no call takes a caller. -/
theorem no_privilege (s : St) (k : Call) :
    step s k = step ⟨s.ins, s.pending, s.spent, s.next, s.bal, s.notes, s.paid⟩ k := rfl

end ShieldedPool.Pool
