/-
# What every run of the pool contract keeps

Over every state a run reaches (`Reach`):

* `money`: each asset held is exactly `10^9` times the value of the notes
  not spent in it, plus its accrued fees, plus its credits.
* `queue_in_order`: the commitments inserted are a prefix of those paid.
* `no_double_spend`: no nullifier is marked twice.
* `count_in_range`: the count of inserted subtrees stays at most `2^29`.
* `take_at_most_four`, `same_nullifier_refused`: a settlement inserts at
  most four queued commitments, and a record with one nullifier twice
  reverts.
-/
import ShieldedPool.Contract

namespace ShieldedPool.Contract

open ShieldedPool.Pool (Note Note.asset Note.value valueOf subBag removeAll bumpA valueOf_append
  removeAll_val)
open ShieldedPool.Queue (Q)

theorem owed_split (to a b : Nat) : ∀ l : List Credit,
    owedIn b l = (if a = b then owedTo to a l else 0) + owedIn b (dropTo to a l)
  | [] => by simp [owedIn, owedTo, dropTo]
  | c :: l => by
    have ih := owed_split to a b l
    by_cases hc : c.1 = to ∧ c.2.1 = a
    · simp only [dropTo, if_pos hc, owedIn, owedTo]
      by_cases hab : a = b
      · simp only [if_pos hab, if_pos (hc.2.trans hab)] at ih ⊢; omega
      · simp only [if_neg hab, if_neg (fun e => hab (hc.2.symm.trans e))] at ih ⊢; omega
    · simp only [dropTo, if_neg hc, owedIn, owedTo]
      by_cases hab : a = b
      · simp only [if_pos hab] at ih ⊢; omega
      · simp only [if_neg hab] at ih ⊢; omega

structure Inv' (s : S) : Prop where
  rel : Ring.Rel s.queue s.q
  order : s.q.head ≤ s.q.tail
  queue : s.q.done ++ s.q.pend = s.paid
  nodup : s.spent.Nodup
  count : s.count ≤ INDEX_LIMIT
  money : ∀ b, s.hold b = UNIT * valueOf b s.notes + s.fees b + owedIn b s.owed

theorem spend_ok {sp sp' : List Nat} {nf : Nat} (h : spend sp nf = some sp') :
    nf ∉ sp ∧ sp' = sp ++ [nf] := by
  unfold spend at h
  by_cases hn : nf ∈ sp
  · rw [if_pos hn] at h; cases h
  · rw [if_neg hn] at h; exact ⟨hn, (Option.some.inj h).symm⟩

theorem spend_nodup {sp sp' : List Nat} {nf : Nat} (V : sp.Nodup) (h : spend sp nf = some sp') :
    sp'.Nodup := by
  obtain ⟨hn, rfl⟩ := spend_ok h
  exact List.nodup_append.2 ⟨V, List.nodup_cons.2 ⟨List.not_mem_nil, List.nodup_nil⟩, fun x hx y hy e => by
    simp at hy; subst hy; subst e; exact hn hx⟩

/-- A take from the ring is the take of the queue it holds, which moves the
    head by `k`. -/
theorem ring_take {r r' : Ring.R} {q : Q} {k : Nat} {out : List Nat} (h : Ring.Rel r q)
    (e : Ring.take r k = some (out, r')) :
    Queue.take q k = some (out, { q with head := q.head + k }) ∧
      Ring.Rel r' { q with head := q.head + k } := by
  obtain ⟨q', hq, hrel⟩ := Ring.take_refines h e
  have : q' = { q with head := q.head + k } := by
    unfold Queue.take at hq
    split at hq
    · obtain ⟨-, rfl⟩ := Prod.mk.inj (Option.some.inj hq); rfl
    · cases hq
  subst this
  exact ⟨hq, hrel⟩

/-- **A settlement, its checks passed, keeps the invariant.** -/
theorem settled_inv {s : S} {r : Rec} {sp sp' : List Nat} {r' : Ring.R} {k : Nat} {sent : Bool}
    {out : List Nat} (V : Inv' s) (h0 : spend s.spent r.nf0 = some sp)
    (h1 : spend sp r.nf1 = some sp') (hc : s.count < INDEX_LIMIT) (hp : r.proved s)
    (hT : Ring.take s.queue k = some (out, r')) : Inv' (settled s r sp' r' k sent) := by
  obtain ⟨ht, hrel⟩ := ring_take V.rel hT
  show Inv' { settled s r sp' r' k sent with q := { s.q with head := s.q.head + k } }
  generalize ({ s.q with head := s.q.head + k } : Q) = q' at ht hrel ⊢
  obtain ⟨-, -, -, hd, hpd⟩ := Queue.take_refines V.order ht
  have hord : q'.head ≤ q'.tail := by
    unfold Queue.take at ht
    split at ht
    · rename_i c; obtain ⟨-, rfl⟩ := Prod.mk.inj (Option.some.inj ht); show s.q.head + k ≤ s.q.tail; omega
    · cases ht
  refine ⟨hrel, hord, ?_, spend_nodup (spend_nodup V.nodup h0) h1, by show s.count + 1 ≤ _; omega, ?_⟩
  · show q'.done ++ q'.pend = s.paid
    rw [hd, hpd, List.append_assoc, List.take_append_drop, V.queue]
  · intro b
    have hm := V.money b
    have hr := removeAll_val b r.ins s.notes hp.1
    have hb : r.balances b := balances_all hp b
    unfold Rec.balances at hb
    show s.hold b + inflow r b - outflow r sent b =
      UNIT * valueOf b (r.outs ++ removeAll r.ins s.notes) +
        bumpA s.fees r.asset (cut (r.aIn * UNIT) + cut (r.aOut * UNIT)) b +
        owedIn b (if sent then s.owed else (r.who, r.asset, r.aOut * UNIT - cut (r.aOut * UNIT)) :: s.owed)
    rw [valueOf_append]
    have hcut : cut (r.aOut * UNIT) ≤ r.aOut * UNIT := Nat.div_le_of_le_mul (by unfold UNIT; omega)
    cases sent <;> simp only [inflow, outflow, bumpA, UNIT, ETH, cut, owedIn, Bool.false_eq_true,
      and_false, and_true, if_false, if_true] at hm hb hcut ⊢ <;>
      by_cases hA : b = r.asset <;> by_cases hE : b = 0 <;>
      first
      | (simp only [if_pos hA, if_pos hA.symm, if_pos hE] at hm hb ⊢; omega)
      | (simp only [if_pos hA, if_pos hA.symm, if_neg hE] at hm hb ⊢; omega)
      | (simp only [if_neg hA, if_neg (Ne.symm hA), if_pos hE] at hm hb ⊢; omega)
      | (simp only [if_neg hA, if_neg (Ne.symm hA), if_neg hE] at hm hb ⊢; omega)

theorem settle_inv {s s' : S} {r : Rec} {k : Nat} {sent : Bool} (V : Inv' s)
    (h : settle s r k sent = some s') : Inv' s' := by
  unfold settle at h
  split at h
  · cases h
  · rename_i sp h0
    split at h
    · cases h
    · rename_i sp' h1
      split at h
      · rename_i hc
        split at h
        · cases h
        · rename_i out r' ht
          cases h
          exact settled_inv V h0 h1 hc.1 hc.2 ht
      · cases h

/-- **Every call keeps the invariant.** -/
theorem step_inv {s s' : S} {k : Call} (V : Inv' s) (h : step s k = some s') : Inv' s' := by
  cases k with
  | pay cm asset units =>
    simp only [step] at h
    split at h
    · cases h
    rename_i queue hpush
    split at h
    · cases h
      obtain ⟨hdone, hpend⟩ := Queue.push_refines s.q cm V.order
      refine ⟨Ring.push_refines V.rel hpush, by simp only [Queue.push]; have := V.order; omega, ?_, V.nodup, V.count, fun b => ?_⟩
      · show (Queue.push s.q cm).done ++ (Queue.push s.q cm).pend = s.paid ++ [cm]
        rw [hdone, hpend, ← List.append_assoc, V.queue]
      · have hm := V.money b
        show bumpA s.hold asset (units * UNIT + cut (units * UNIT)) b =
          UNIT * valueOf b ((cm, asset, units) :: s.notes) + bumpA s.fees asset (cut (units * UNIT)) b +
            owedIn b s.owed
        simp only [bumpA, valueOf, Note.asset, Note.value, UNIT, cut] at hm ⊢
        by_cases e : b = asset
        · subst e; simp only [↓reduceIte] at hm ⊢; omega
        · simp only [e, Ne.symm e, ↓reduceIte] at hm ⊢; omega
    · cases h
  | settle r k sent => exact settle_inv V h
  | validate r k =>
    simp only [step] at h
    split at h
    · exact settle_inv V h
    · cases h
  | claim to a =>
    simp only [step] at h
    split at h
    · cases h
      refine ⟨V.rel, V.order, V.queue, V.nodup, V.count, fun b => ?_⟩
      have hm := V.money b
      have ho := owed_split to a b s.owed
      show (if b = a then s.hold b - owedTo to a s.owed else s.hold b) =
        UNIT * valueOf b s.notes + s.fees b + owedIn b (dropTo to a s.owed)
      by_cases e : b = a
      · subst e; simp only [↓reduceIte] at ho ⊢; omega
      · simp only [e, Ne.symm e, ↓reduceIte] at ho ⊢; omega
    · cases h
  | sendFees a =>
    simp only [step] at h
    split at h
    · rename_i hf
      cases h
      refine ⟨V.rel, V.order, V.queue, V.nodup, V.count, fun b => ?_⟩
      have hm := V.money b
      show (if b = a then s.hold b - (s.fees a - 1) else s.hold b) =
        UNIT * valueOf b s.notes + (if b = a then 1 else s.fees b) + owedIn b s.owed
      by_cases e : b = a
      · subst e; simp only [↓reduceIte]; omega
      · simp only [e, ↓reduceIte]; omega
    · cases h
  | stake => simp only [step, Option.some.injEq] at h; subst h; exact V

theorem reach_inv {s : S} (h : Reach s) : Inv' s := by
  induction h with
  | init => exact ⟨⟨rfl, rfl, Nat.le_refl _, Nat.zero_le _, fun _ _ h => absurd h (Nat.not_lt_zero _)⟩,
      Nat.le_refl _, rfl, List.nodup_nil, Nat.zero_le _, fun _ => rfl⟩
  | step _ _ hk ih => exact step_inv ih hk

/-- **Money**: each asset held is `10^9` times the value of the notes not
    spent in it, plus its accrued fees, plus its credits. -/
theorem money {s : S} (h : Reach s) (b : Nat) :
    s.hold b = UNIT * valueOf b s.notes + s.fees b + owedIn b s.owed :=
  (reach_inv h).money b

/-- **The queue is inserted once and in order.** -/
theorem queue_in_order {s : S} (h : Reach s) : s.q.done <+: s.paid :=
  ⟨s.q.pend, (reach_inv h).queue⟩

/-- **No nullifier is marked twice.** -/
theorem no_double_spend {s : S} (h : Reach s) : s.spent.Nodup := (reach_inv h).nodup

/-- **The count of inserted subtrees is at most `2^29`.** -/
theorem count_in_range {s : S} (h : Reach s) : s.count ≤ INDEX_LIMIT := (reach_inv h).count

/-- **A record naming one nullifier twice reverts.** -/
theorem same_nullifier_refused (s : S) (r : Rec) (k : Nat) (sent : Bool) (e : r.nf0 = r.nf1) :
    settle s r k sent = none := by
  unfold settle
  split
  · rfl
  · rename_i sp h0
    obtain ⟨-, rfl⟩ := spend_ok h0
    rw [show spend (s.spent ++ [r.nf0]) r.nf1 = none by
      unfold spend; rw [if_pos (by rw [← e]; simp)]]

/-- **A settlement inserts at most four queued commitments.** -/
theorem take_at_most_four {s s' : S} {r : Rec} {k : Nat} {sent : Bool} (V : Inv' s)
    (h : settle s r k sent = some s') : s'.q.done.length ≤ s.q.done.length + 4 := by
  unfold settle at h
  split at h
  · cases h
  · split at h
    · cases h
    · split at h
      · split at h
        · cases h
        · rename_i out r' hT
          cases h
          obtain ⟨ht, -⟩ := ring_take V.rel hT
          obtain ⟨hk, -, -, hd, -⟩ := Queue.take_refines V.order ht
          show ({ s.q with head := s.q.head + k } : Q).done.length ≤ _
          rw [hd, List.length_append, List.length_take]; omega
      · cases h

end ShieldedPool.Contract
