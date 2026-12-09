/-
# validateUserOp when the verifier refuses the proof

`contracts/src/ShieldedPool.vy` at pool 0da069e: before the verifier call,
`validateUserOp` only reads (`transfer.open` and `_reserve` are `@view`,
`queue.read` and `check.shape` are views, the call is static); with the
proof accepted it does what `Contract.step (.validate ...)` does; with the
proof refused it returns SIG_VALIDATION_FAILED (1) and writes nothing, the
ETH it holds less only `missing`, the prefund the EntryPoint asks for.

`validateAt s r idx missing ok` is that call with `ok` the answer of the
verifier: `none` is a revert, `some (k, s')` a return of `k` in state `s'`.
The EntryPoint then reverts the whole `handleOps` on a return of 1 (AA24),
so `Contract.Reach`, which counts only calls that take effect, is the same.

* `refused_writes_nothing`: a refused proof returns 1, and every part of
  the state but the ETH held is as it was; that is less `missing` exactly.
* `accepted_is_the_step`: an accepted proof returns 0 in the state of
  `Contract.step`.
* `step_passes_reads`: every state `Contract.step` reaches by a validation
  passes the reads, so the reads refuse nothing the contract settles.
-/
import ShieldedPool.Contract

namespace ShieldedPool.Validate

open ShieldedPool ShieldedPool.Contract

/-- ERC-4337 SIG_VALIDATION_FAILED. -/
def SIG_VALIDATION_FAILED : Nat := 1

/-- What `validateUserOp` checks before the verifier call, all reads: the
    withdrawal conditions, both nullifiers unspent and distinct
    (`transfer.open`), and every named queue index pending (`queue.read`). -/
def reads (s : S) (r : Rec) (idx : List Nat) (missing : Nat) : Bool :=
  decide (r.aIn = 0 ∧ 0 < r.aOut ∧ r.tip = 0 ∧ missing ≤ r.relay * UNIT) &&
    (match spend s.spent r.nf0 with
     | none => false
     | some sp => (spend sp r.nf1).isSome) &&
    (Queue.take s.q idx).isSome

/-- The state after a refused proof: the prefund `missing` leaves in ETH. -/
def prefunded (s : S) (missing : Nat) : S :=
  { s with hold := fun b => if b = ETH then s.hold b - missing else s.hold b }

/-- `validateUserOp` with the verifier answering `ok`. -/
def validateAt (s : S) (r : Rec) (idx : List Nat) (missing : Nat) (ok : Bool) : Option (Nat × S) :=
  if reads s r idx missing then
    if ok then (step s (.validate r idx missing)).map fun s' => (0, s')
    else some (SIG_VALIDATION_FAILED, prefunded s missing)
  else none

theorem refused_writes_nothing {s s' : S} {r : Rec} {idx : List Nat} {missing k : Nat}
    (h : validateAt s r idx missing false = some (k, s')) :
    k = SIG_VALIDATION_FAILED ∧ s'.q = s.q ∧ s'.spent = s.spent ∧ s'.ins = s.ins ∧
      s'.paidCm = s.paidCm ∧ s'.count = s.count ∧ s'.fees = s.fees ∧ s'.owed = s.owed ∧
      s'.notes = s.notes ∧ s'.hold ETH = s.hold ETH - missing ∧
      ∀ b, b ≠ ETH → s'.hold b = s.hold b := by
  unfold validateAt at h
  split at h
  · simp only [Bool.false_eq_true, ↓reduceIte, Option.some.injEq, Prod.mk.injEq] at h
    obtain ⟨rfl, rfl⟩ := h
    refine ⟨rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, rfl, by simp [prefunded], ?_⟩
    intro b hb
    simp [prefunded, hb]
  · exact absurd h (by simp)

theorem accepted_is_the_step {s s' : S} {r : Rec} {idx : List Nat} {missing k : Nat}
    (h : validateAt s r idx missing true = some (k, s')) :
    k = 0 ∧ step s (.validate r idx missing) = some s' := by
  unfold validateAt at h
  split at h
  · simp only [↓reduceIte] at h
    cases e : step s (.validate r idx missing) with
    | none => simp [e] at h
    | some t =>
      simp only [e, Option.map_some, Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨rfl, rfl⟩ := h
      exact ⟨rfl, rfl⟩
  · exact absurd h (by simp)

theorem step_passes_reads {s s' : S} {r : Rec} {idx : List Nat} {missing : Nat}
    (h : step s (.validate r idx missing) = some s') : reads s r idx missing = true := by
  simp only [step] at h
  split at h
  · rename_i c
    cases e : settle s r idx false with
    | none => simp [e] at h
    | some t =>
      unfold settle at e
      cases e0 : spend s.spent r.nf0 with
      | none => simp [e0] at e
      | some sp =>
        cases e1 : spend sp r.nf1 with
        | none => simp [e0, e1] at e
        | some sp' =>
          simp only [e0, e1] at e
          split at e
          · cases eq : Queue.take s.q idx with
            | none => simp [eq] at e
            | some p => simp [reads, c, e0, e1, eq]
          · simp at e
  · simp at h

end ShieldedPool.Validate
