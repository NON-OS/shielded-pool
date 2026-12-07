/-
# The pool

One settlement path: a transfer whose proof is verified in the same
transaction. The state:

* the queue of paid notes, as `ShieldedPool.Queue` reads it: `ins`, the
  words inserted into the tree in order, and `pending`;
* `spent`, the nullifiers marked;
* `next`, the index of the next 8-leaf subtree of the height-32 tree, below
  `2^29`;
* `bal a`, the pool's holding of asset `a`;
* `notes`, ghost: every note not spent, `(id, asset, value)`;
* `paid`, ghost: every commitment paid, in the order paid.

`pay(asset, v, t)` needs no proof: the pool computes `cm = H_CM(t, v, asset)`
and queues it, and takes `v` of the asset. A transfer spends input notes
under fresh nullifiers, creates output notes, takes a deposit, pays out a
withdrawal and a fee, and inserts one subtree: up to four queued leaves and
its own outputs. Its proof establishes the balance equation of one asset,
`Σ inputs + deposit = Σ outputs + withdrawal + fee`, and that its inputs
are notes of the tree; the model takes both as the transfer's precondition.
`flush` inserts a subtree of up to four queued leaves alone. No call takes a
caller: no state is an owner, a parameter or a pause.
-/

namespace ShieldedPool.Pool

/-- A note: its id (the commitment), asset and value. -/
abbrev Note := Nat × Nat × Nat

def Note.asset (n : Note) : Nat := n.2.1
def Note.value (n : Note) : Nat := n.2.2

/-- The subtrees of 8 leaves a height-32 tree holds. -/
def SUBTREES : Nat := 2 ^ 29

structure St where
  ins : List Nat
  pending : List Nat
  spent : List Nat
  next : Nat
  bal : Nat → Nat
  notes : List Note
  /-- Ghost: every commitment paid, in the order paid. -/
  paid : List Nat

def St.empty : St := ⟨[], [], [], 0, fun _ => 0, [], []⟩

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

def sumv (l : List Note) : Nat := (l.map Note.value).sum

/-- A verified transfer of asset `a`. -/
structure Transfer where
  asset : Nat
  nulls : List Nat
  inputs : List Note
  outputs : List Note
  deposit : Nat
  withdraw : Nat
  fee : Nat
  k : Nat

/-- What the proof establishes about a transfer. -/
def Transfer.ok (s : St) (t : Transfer) : Prop :=
  t.nulls.Nodup ∧ (∀ n ∈ t.nulls, n ∉ s.spent) ∧ subBag t.inputs s.notes = true ∧
    (∀ x ∈ t.inputs, x.asset = t.asset) ∧ (∀ x ∈ t.outputs, x.asset = t.asset) ∧
    sumv t.inputs + t.deposit = sumv t.outputs + t.withdraw + t.fee

instance (s : St) (t : Transfer) : Decidable (t.ok s) := by
  unfold Transfer.ok; exact inferInstance

def bumpA (f : Nat → Nat) (a v : Nat) : Nat → Nat := fun x => if x = a then f x + v else f x

def setA (f : Nat → Nat) (a v : Nat) : Nat → Nat := fun x => if x = a then v else f x

inductive Call
  | pay (cm asset v : Nat)
  | flush (k : Nat)
  | transfer (t : Transfer)

def step (s : St) : Call → Option St
  | .pay cm asset v =>
    some { s with pending := s.pending ++ [cm], bal := bumpA s.bal asset v,
                  notes := (cm, asset, v) :: s.notes, paid := s.paid ++ [cm] }
  | .flush k =>
    if k ≤ 4 ∧ k ≤ s.pending.length ∧ s.next < SUBTREES then
      some { s with ins := s.ins ++ s.pending.take k, pending := s.pending.drop k, next := s.next + 1 }
    else none
  | .transfer t =>
    if t.ok s ∧ t.k ≤ 4 ∧ t.k ≤ s.pending.length ∧ s.next < SUBTREES then
      some { s with ins := s.ins ++ s.pending.take t.k, pending := s.pending.drop t.k,
                    spent := s.spent ++ t.nulls, next := s.next + 1,
                    bal := setA s.bal t.asset (s.bal t.asset + t.deposit - t.withdraw - t.fee),
                    notes := t.outputs ++ removeAll t.inputs s.notes }
    else none

inductive Reach : St → Prop
  | init : Reach St.empty
  | step {s s' : St} (k : Call) : Reach s → step s k = some s' → Reach s'

end ShieldedPool.Pool
