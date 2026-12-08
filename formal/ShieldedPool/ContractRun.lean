/-
# What every run of the pool contract keeps

Over every state a run reaches (`Reach`):

* `pending_exact`: an index is pending (its slot non-zero) exactly while it
  is paid and not inserted, and a pending slot holds the commitment its
  payment wrote;
* `inserted_paid`, `inserted_once`: every inserted index was paid, and none
  is inserted twice;
* `leaves_paid`: the leaf words a settlement inserts are the commitments
  paid at the indices it names, none inserted before, at most four; none is
  invented;
* `money`: each asset held is exactly `10^9` times the value of the notes
  not spent in it, plus its accrued fees, plus its credits;
* `no_double_spend`, `same_nullifier_refused`: no nullifier is marked twice,
  and a record naming one twice reverts;
* `count_in_range`: the count of inserted subtrees stays at most
  `INDEX_LIMIT`;
* `reserve_refuses_pay`, `reserve_settles_only_exits`: in the last
  `RESERVE` subtrees no payment is taken and only a withdrawal to an
  outside account settles;
* `no_privilege`: no call takes a caller;
* `liveness`: from any reachable state, a settlement that names one pending
  index succeeds and inserts it, whatever else is pending, given what the
  contract asks of the call itself: the tree not full, outside the reserve
  or a withdrawal out, two fresh distinct nullifiers, and a record whose
  proof holds at that state.
-/
import ShieldedPool.Contract

namespace ShieldedPool.Contract

open ShieldedPool.Notes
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
  qcm : ∀ j, s.q.queued j ≠ 0 → j < s.q.tail ∧ s.q.queued j = s.paidCm j ∧ j ∉ s.ins
  pend : ∀ j, j < s.q.tail → j ∉ s.ins → s.q.queued j ≠ 0
  insb : ∀ j ∈ s.ins, j < s.q.tail
  insn : s.ins.Nodup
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

/-- **A settlement, its checks passed, keeps the invariant.** -/
theorem settled_inv {s : S} {r : Rec} {sp sp' : List Nat} {q' : Q} {idx out : List Nat}
    {sent : Bool} (V : Inv' s) (h0 : spend s.spent r.nf0 = some sp)
    (h1 : spend sp r.nf1 = some sp') (hc : s.count < INDEX_LIMIT) (hp : r.proved s)
    (ht : Queue.take s.q idx = some (out, q')) : Inv' (settled s r sp' q' idx sent) := by
  obtain ⟨-, hn, hpd, -, htl, hq⟩ := Queue.take_ok ht
  refine ⟨?_, ?_, ?_, ?_, spend_nodup (spend_nodup V.nodup h0) h1,
    by show s.count + 1 ≤ _; omega, ?_⟩
  · intro j hj
    show j < q'.tail ∧ q'.queued j = s.paidCm j ∧ j ∉ s.ins ++ idx
    change q'.queued j ≠ 0 at hj
    rw [hq j] at hj ⊢
    by_cases e : j ∈ idx
    · rw [if_pos e] at hj; exact absurd rfl hj
    · rw [if_neg e] at hj ⊢
      obtain ⟨a, b, c⟩ := V.qcm j hj
      exact ⟨htl ▸ a, b, fun m => (List.mem_append.1 m).elim c e⟩
  · intro j hj hni
    show q'.queued j ≠ 0
    have hni' : j ∉ s.ins := fun m => hni (List.mem_append_left _ m)
    have hnx : j ∉ idx := fun m => hni (List.mem_append_right _ m)
    rw [hq j, if_neg hnx]
    exact V.pend j (htl ▸ hj) hni'
  · intro j hj
    show j < q'.tail
    rw [htl]
    rcases List.mem_append.1 hj with hj | hj
    · exact V.insb j hj
    · exact (V.qcm j (hpd j hj)).1
  · show (s.ins ++ idx).Nodup
    exact List.nodup_append.2 ⟨V.insn, hn, fun x hx y hy e => (V.qcm y (hpd y hy)).2.2 (e ▸ hx)⟩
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

theorem settle_inv {s s' : S} {r : Rec} {idx : List Nat} {sent : Bool} (V : Inv' s)
    (h : settle s r idx sent = some s') : Inv' s' := by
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
        · rename_i out q' ht
          cases h
          exact settled_inv V h0 h1 hc.1 hc.2.1 ht
      · cases h

/-- **Every call keeps the invariant.** -/
theorem step_inv {s s' : S} {k : Call} (V : Inv' s) (h : step s k = some s') : Inv' s' := by
  cases k with
  | pay cm asset units =>
    simp only [step] at h
    split at h
    · rename_i hu
      cases h
      have hcm : cm ≠ 0 := hu.2.2.2
      refine ⟨?_, ?_, ?_, V.insn, V.nodup, V.count, fun b => ?_⟩
      · intro j hj
        show j < s.q.tail + 1 ∧ (if j = s.q.tail then cm else s.q.queued j) =
          (if j = s.q.tail then cm else s.paidCm j) ∧ j ∉ s.ins
        change (if j = s.q.tail then cm else s.q.queued j) ≠ 0 at hj
        by_cases e : j = s.q.tail
        · subst e
          exact ⟨by omega, by simp, fun m => by have := V.insb _ m; omega⟩
        · rw [if_neg e] at hj
          obtain ⟨a, b, c⟩ := V.qcm j hj
          simp only [if_neg e]
          exact ⟨by omega, b, c⟩
      · intro j hj hni
        show (if j = s.q.tail then cm else s.q.queued j) ≠ 0
        by_cases e : j = s.q.tail
        · rw [if_pos e]; exact hcm
        · rw [if_neg e]
          change j < s.q.tail + 1 at hj
          exact V.pend j (by omega) hni
      · intro j hj
        show j < s.q.tail + 1
        have := V.insb j hj; omega
      · have hm := V.money b
        show bumpA s.hold asset (units * UNIT + cut (units * UNIT)) b =
          UNIT * valueOf b ((cm, asset, units) :: s.notes) + bumpA s.fees asset (cut (units * UNIT)) b +
            owedIn b s.owed
        simp only [bumpA, valueOf, Note.asset, Note.value, UNIT, cut] at hm ⊢
        by_cases e : b = asset
        · subst e; simp only [↓reduceIte] at hm ⊢; omega
        · simp only [e, Ne.symm e, ↓reduceIte] at hm ⊢; omega
    · cases h
  | settle r idx sent => exact settle_inv V h
  | validate r idx missing =>
    simp only [step] at h
    split at h
    · obtain ⟨s', hs, he⟩ := Option.map_eq_some_iff.1 h
      subst he
      have V' := settle_inv V hs
      refine ⟨V'.qcm, V'.pend, V'.insb, V'.insn, V'.nodup, V'.count, fun b => ?_⟩
      have hm := V'.money b
      show bumpA s'.hold ETH (r.relay * UNIT - missing) b =
        UNIT * valueOf b s'.notes + s'.fees b + owedIn b ((r.who, ETH, r.relay * UNIT - missing) :: s'.owed)
      simp only [bumpA, owedIn]
      by_cases e : b = ETH
      · subst e; simp only [↓reduceIte]; omega
      · simp only [e, Ne.symm e, ↓reduceIte]; omega
    · cases h
  | claim to a =>
    simp only [step] at h
    split at h
    · cases h
      refine ⟨V.qcm, V.pend, V.insb, V.insn, V.nodup, V.count, fun b => ?_⟩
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
      refine ⟨V.qcm, V.pend, V.insb, V.insn, V.nodup, V.count, fun b => ?_⟩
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
  | init =>
    refine ⟨fun j hj => absurd rfl hj, fun j hj => absurd hj (Nat.not_lt_zero _),
      fun j hj => (by cases hj), List.nodup_nil, List.nodup_nil, Nat.zero_le _, fun _ => rfl⟩
  | step _ _ hk ih => exact step_inv ih hk

/-- **Money**: each asset held is `10^9` times the value of the notes not
    spent in it, plus its accrued fees, plus its credits. -/
theorem money {s : S} (h : Reach s) (b : Nat) :
    s.hold b = UNIT * valueOf b s.notes + s.fees b + owedIn b s.owed :=
  (reach_inv h).money b

/-- **An index is pending exactly while it is paid and not inserted**, and a
    pending slot holds the commitment its payment wrote. -/
theorem pending_exact {s : S} (h : Reach s) (j : Nat) :
    (s.q.queued j ≠ 0 ↔ j < s.q.tail ∧ j ∉ s.ins) ∧
      (s.q.queued j ≠ 0 → s.q.queued j = s.paidCm j) :=
  ⟨⟨fun hj => ⟨((reach_inv h).qcm j hj).1, ((reach_inv h).qcm j hj).2.2⟩,
    fun ⟨a, b⟩ => (reach_inv h).pend j a b⟩, fun hj => ((reach_inv h).qcm j hj).2.1⟩

/-- **Every inserted index was paid.** -/
theorem inserted_paid {s : S} (h : Reach s) : ∀ j ∈ s.ins, j < s.q.tail := (reach_inv h).insb

/-- **No index is inserted twice.** -/
theorem inserted_once {s : S} (h : Reach s) : s.ins.Nodup := (reach_inv h).insn

/-- **No nullifier is marked twice.** -/
theorem no_double_spend {s : S} (h : Reach s) : s.spent.Nodup := (reach_inv h).nodup

/-- **The count of inserted subtrees is at most `INDEX_LIMIT`.** -/
theorem count_in_range {s : S} (h : Reach s) : s.count ≤ INDEX_LIMIT := (reach_inv h).count

/-- **The leaves a settlement inserts are paid commitments**: at most four
    indices, distinct, each paid and none inserted before, and the leaf words
    are the commitments paid there, zero past the last. -/
theorem leaves_paid {s s' : S} {r : Rec} {idx : List Nat} {sent : Bool} (h : Reach s)
    (e : settle s r idx sent = some s') :
    idx.length ≤ 4 ∧ idx.Nodup ∧ (∀ i ∈ idx, i < s.q.tail ∧ i ∉ s.ins) ∧
      ∃ out q', Queue.take s.q idx = some (out, q') ∧
        out = idx.map s.paidCm ++ List.replicate (4 - idx.length) 0 ∧ s'.ins = s.ins ++ idx := by
  have V := reach_inv h
  unfold settle at e
  split at e
  · cases e
  · split at e
    · cases e
    · split at e
      · split at e
        · cases e
        · rename_i out q' ht
          cases e
          obtain ⟨hk, hn, hpd, ho, -, -⟩ := Queue.take_ok ht
          refine ⟨hk, hn, fun i hi => ⟨(V.qcm i (hpd i hi)).1, (V.qcm i (hpd i hi)).2.2⟩,
            out, q', ht, ?_, rfl⟩
          rw [ho]
          congr 1
          exact List.map_congr_left (fun i hi => (V.qcm i (hpd i hi)).2.1)
      · cases e

/-- **A record naming one nullifier twice reverts.** -/
theorem same_nullifier_refused (s : S) (r : Rec) (idx : List Nat) (sent : Bool) (e : r.nf0 = r.nf1) :
    settle s r idx sent = none := by
  unfold settle
  split
  · rfl
  · rename_i sp h0
    obtain ⟨-, rfl⟩ := spend_ok h0
    rw [show spend (s.spent ++ [r.nf0]) r.nf1 = none by
      unfold spend; rw [if_pos (by rw [← e]; simp)]]

/-- **Liveness**: from any reachable state, a settlement that names one
    pending index succeeds and inserts it, whatever else is pending. What it
    needs is what the contract asks of the call itself: the tree not full,
    two fresh distinct nullifiers, and a record whose proof holds at this
    state (built at this count, so not stale). -/
theorem liveness {s : S} (h : Reach s) (i : Nat) (hi : i < s.q.tail) (hni : i ∉ s.ins)
    (r : Rec) (sent : Bool) (hc : s.count < INDEX_LIMIT) (h0 : r.nf0 ∉ s.spent)
    (h1 : r.nf1 ∉ s.spent) (hne : r.nf0 ≠ r.nf1) (hp : r.proved s)
    (hb : s.count + RESERVE < INDEX_LIMIT ∨ r.exits) :
    ∃ s', settle s r [i] sent = some s' ∧ i ∈ s'.ins := by
  have V := reach_inv h
  obtain ⟨out, q', ht⟩ := Queue.take_some s.q [i] (by show 1 ≤ 4; omega) (List.nodup_cons.2 ⟨List.not_mem_nil, List.nodup_nil⟩)
    (fun j hj => by rw [List.mem_singleton.1 hj]; exact V.pend i hi hni)
  have e0 : spend s.spent r.nf0 = some (s.spent ++ [r.nf0]) := by unfold spend; rw [if_neg h0]
  have e1 : spend (s.spent ++ [r.nf0]) r.nf1 = some (s.spent ++ [r.nf0] ++ [r.nf1]) := by
    unfold spend
    rw [if_neg (by simp only [List.mem_append, List.mem_singleton, not_or]; exact ⟨h1, Ne.symm hne⟩)]
  refine ⟨settled s r (s.spent ++ [r.nf0] ++ [r.nf1]) q' [i] sent, ?_, ?_⟩
  · unfold settle
    rw [e0]
    simp only [e1, if_pos (And.intro hc (And.intro hp hb)), ht]
  · show i ∈ s.ins ++ [i]
    simp

/-- **The reserve takes no payment**: once the count reaches
    `INDEX_LIMIT - RESERVE`, `pay` is refused. -/
theorem reserve_refuses_pay (s : S) (cm asset units : Nat) (h : INDEX_LIMIT ≤ s.count + RESERVE) :
    step s (.pay cm asset units) = none := by
  simp only [step]
  rw [if_neg (fun hc => absurd hc.1 (by omega))]

/-- **In the reserve only an exit settles**: a settlement there is a
    withdrawal to an outside account. -/
theorem reserve_settles_only_exits {s s' : S} {r : Rec} {idx : List Nat} {sent : Bool}
    (hr : INDEX_LIMIT ≤ s.count + RESERVE) (h : settle s r idx sent = some s') : r.exits := by
  unfold settle at h
  split at h
  · cases h
  · split at h
    · cases h
    · split at h
      · rename_i hc
        exact hc.2.2.resolve_left (by omega)
      · cases h

/-- **No privilege**: no call takes a caller, and the state holds no owner,
    parameter or pause, so two states that agree field by field answer every
    call alike. -/
theorem no_privilege (s : S) (k : Call) :
    step s k = step ⟨s.q, s.spent, s.count, s.fees, s.owed, s.hold, s.notes, s.paidCm, s.ins⟩ k :=
  rfl

end ShieldedPool.Contract
