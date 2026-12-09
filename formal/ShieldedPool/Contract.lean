/-
# The pool contract, call by call

`contracts/src/ShieldedPool.vy` read as a state machine over its storage:
the queue of `queue.vy` (`ShieldedPool.Queue.Q`: the commitment pending at
each index, and the tail), the nullifiers of `spend.vy`, the count of
`ring.vy`, the fees of `fee.vy` and the credits of `payout.vy`, with the
holding of each asset in base units, and three ghosts: the notes not spent,
the commitment each payment wrote at its index, and the indices inserted,
in order. Each external call is one constructor of `Call`, each `assert` a
condition of its step; `none` is a revert.

* `pay`: the value and 0.3% on top come in, the fee accrues and the
  commitment is written at the next index (`queue.push`). A commitment of
  the zero word would be a Poseidon2 preimage of zero, which no payer can
  find; the model takes that as the condition `cm ≠ 0`.
* `settle`: both nullifiers are spent through `spend.spend` (in the
  contract `transfer.open` checks them unspent and distinct and
  `spend_both` writes them once the proof is accepted; with every failure
  a revert, that is the same state), so a record naming one nullifier
  twice reverts, and it checks
  `n == count` with `n < 2^(DEPTH - 3)` (`record.index_ok`, `tree.vy`);
  `queue.take(idx)` reads the commitments at up to four named pending
  indices into the statement and clears them; `ring.push` counts the insert.
  A deposit and its fee come in, the fee on a payout accrues, the payout goes
  out or, refused, is credited, and relay and tip go out in ETH.
* `validateUserOp`: the same with no deposit, no tip and the payout
  credited; of the relay only `missing` goes to the EntryPoint, and the rest
  is credited in ETH to the counterparty.
* `claim`, `send_fees`: a credit, or the fees of an asset but one base
  unit, go out. `stake` passes its value through to the EntryPoint.

The proof enters as a precondition of `settle` (`Rec.proved`): the inputs
it spends are notes of the tree, and the values balance in each asset with
the deposit, the payout and, in ETH, the relay and tip. The note values are
in units of `10^9` base units (`record.UNIT`). Whether a payout is accepted
is the choice of the recipient and enters as the argument `sent`.

`ShieldedPool.ContractRun` proves what every run keeps.
-/
import ShieldedPool.Notes
import ShieldedPool.Queue

namespace ShieldedPool.Contract

open ShieldedPool.Notes
open ShieldedPool.Queue (Q)

/-- `record.UNIT`: base units per unit of note value. -/
def UNIT : Nat := 1000000000

/-- The zero address: ETH. -/
abbrev ETH : Nat := 0

/-- `tree.DEPTH`: the height of the note tree. -/
def DEPTH : Nat := 26

/-- `tree.INDEX_LIMIT`: the 8-leaf subtrees of the tree, the bound
    `record.index_ok` holds every subtree index below. -/
def INDEX_LIMIT : Nat := 2 ^ (DEPTH - 3)

/-- `tree.RESERVE`: the last eighth of the subtrees, kept for exits. -/
def RESERVE : Nat := INDEX_LIMIT / 8

/-- The address of the pool itself. -/
opaque POOL : Nat

/-- `fee.of`: 0.3% of a public amount. -/
def cut (a : Nat) : Nat := a * 30 / 10000

/-- A credit of `payout.owed`: recipient, asset, amount. -/
abbrev Credit := Nat × Nat × Nat

/-- The credits in asset `a`. -/
def owedIn (a : Nat) : List Credit → Nat
  | [] => 0
  | c :: l => (if c.2.1 = a then c.2.2 else 0) + owedIn a l

/-- `owed[to][a]`. -/
def owedTo (to a : Nat) : List Credit → Nat
  | [] => 0
  | c :: l => (if c.1 = to ∧ c.2.1 = a then c.2.2 else 0) + owedTo to a l

/-- The credits after `payout.take(to, a)`. -/
def dropTo (to a : Nat) : List Credit → List Credit
  | [] => []
  | c :: l => if c.1 = to ∧ c.2.1 = a then dropTo to a l else c :: dropTo to a l

structure S where
  /-- `queue.vy`: `queued`, `tail`. -/
  q : Q
  spent : List Nat
  count : Nat
  fees : Nat → Nat
  owed : List Credit
  /-- The base units of each asset the contract holds. -/
  hold : Nat → Nat
  /-- Ghost: the notes not spent. -/
  notes : List Note
  /-- Ghost: the commitment each payment wrote at its index. -/
  paidCm : Nat → Nat
  /-- Ghost: the indices inserted, in order. -/
  ins : List Nat

def S.empty : S := ⟨⟨fun _ => 0, 0⟩, [], 0, fun _ => 0, [], fun _ => 0, [], fun _ => 0, []⟩

/-- `spend.spend(nf)`. -/
def spend (sp : List Nat) (nf : Nat) : Option (List Nat) :=
  if nf ∈ sp then none else some (sp ++ [nf])

/-- A transfer record as `transfer.open` reads it, with the inputs the
    proof spends (dummies left out) and the outputs it creates. -/
structure Rec where
  asset : Nat
  nf0 : Nat
  nf1 : Nat
  ins : List Note
  outs : List Note
  aIn : Nat
  aOut : Nat
  relay : Nat
  tip : Nat
  who : Nat

/-- The per-asset balance the proof establishes, in asset `b`. -/
def Rec.balances (r : Rec) (b : Nat) : Prop :=
  valueOf b r.ins + (if b = r.asset then r.aIn else 0) =
    valueOf b r.outs + (if b = r.asset then r.aOut else 0) + (if b = ETH then r.relay + r.tip else 0)

/-- The assets a record names: ETH, its asset, and those of its notes. -/
def Rec.assets (r : Rec) : List Nat := ETH :: r.asset :: (r.ins ++ r.outs).map Note.asset

/-- What a verified proof establishes about the record: its inputs are
    notes of the tree, and the values balance in each asset it names. -/
def Rec.proved (s : S) (r : Rec) : Prop :=
  subBag r.ins s.notes = true ∧ ∀ b ∈ r.assets, r.balances b

instance (s : S) (r : Rec) : Decidable (r.proved s) := by
  unfold Rec.proved Rec.balances; exact inferInstance

theorem valueOf_absent (b : Nat) : ∀ l : List Note, b ∉ l.map Note.asset → valueOf b l = 0
  | [], _ => rfl
  | x :: l, h => by
    simp only [List.map_cons, List.mem_cons, not_or] at h
    simp only [valueOf, if_neg (Ne.symm h.1), valueOf_absent b l h.2]

/-- An asset the record does not name balances too: every term is zero. -/
theorem balances_all {s : S} {r : Rec} (hp : r.proved s) (b : Nat) : r.balances b := by
  by_cases hb : b ∈ r.assets
  · exact hp.2 b hb
  · simp only [Rec.assets, List.mem_cons, List.map_append, List.mem_append, not_or] at hb
    obtain ⟨hE, hA, hi, ho⟩ := hb
    unfold Rec.balances
    simp only [valueOf_absent b _ hi, valueOf_absent b _ ho, if_neg hA, if_neg hE]

/-- A withdrawal to an outside account: no deposit, a payout, not to the
    pool. In the reserve only these settle (`_reserve`). -/
abbrev Rec.exits (r : Rec) : Prop := r.aIn = 0 ∧ 0 < r.aOut ∧ r.who ≠ POOL

/-- What a settlement adds to the holding of `b`, and what it sends out. -/
def inflow (r : Rec) (b : Nat) : Nat := if b = r.asset then r.aIn * UNIT + cut (r.aIn * UNIT) else 0

def outflow (r : Rec) (sent : Bool) (b : Nat) : Nat :=
  (if b = r.asset ∧ sent = true then r.aOut * UNIT - cut (r.aOut * UNIT) else 0) +
    (if b = ETH then (r.relay + r.tip) * UNIT else 0)

/-- The state after a settlement, its checks passed. -/
def settled (s : S) (r : Rec) (sp : List Nat) (q : Q) (idx : List Nat) (sent : Bool) : S :=
  { q := q, spent := sp, ins := s.ins ++ idx, paidCm := s.paidCm, count := s.count + 1,
    fees := bumpA s.fees r.asset (cut (r.aIn * UNIT) + cut (r.aOut * UNIT)),
    owed := if sent then s.owed else (r.who, r.asset, r.aOut * UNIT - cut (r.aOut * UNIT)) :: s.owed,
    hold := fun b => s.hold b + inflow r b - outflow r sent b,
    notes := r.outs ++ removeAll r.ins s.notes }

/-- `settle(record, call, payee, idx)`; `sent` is whether the payout was
    accepted. -/
def settle (s : S) (r : Rec) (idx : List Nat) (sent : Bool) : Option S :=
  match spend s.spent r.nf0 with
  | none => none
  | some sp =>
    match spend sp r.nf1 with
    | none => none
    | some sp' =>
      if s.count < INDEX_LIMIT ∧ r.proved s ∧ (s.count + RESERVE < INDEX_LIMIT ∨ r.exits) then
        match Queue.take s.q idx with
        | none => none
        | some (_, q) => some (settled s r sp' q idx sent)
      else none

inductive Call
  | pay (cm asset units : Nat)
  | settle (r : Rec) (idx : List Nat) (sent : Bool)
  | validate (r : Rec) (idx : List Nat) (missing : Nat)
  | claim (to a : Nat)
  | sendFees (a : Nat)
  | stake

def step (s : S) : Call → Option S
  | .pay cm asset units =>
    if s.count + RESERVE < INDEX_LIMIT ∧ 0 < units ∧ units < 2 ^ 61 ∧ cm ≠ 0 then
      some { s with q := Queue.push s.q cm,
                    paidCm := fun j => if j = s.q.tail then cm else s.paidCm j,
                    fees := bumpA s.fees asset (cut (units * UNIT)),
                    hold := bumpA s.hold asset (units * UNIT + cut (units * UNIT)),
                    notes := (cm, asset, units) :: s.notes }
    else none
  | .settle r idx sent => settle s r idx sent
  | .validate r idx missing =>
    if r.aIn = 0 ∧ 0 < r.aOut ∧ r.tip = 0 ∧ missing ≤ r.relay * UNIT then
      (settle s r idx false).map fun s' =>
        { s' with owed := (r.who, ETH, r.relay * UNIT - missing) :: s'.owed,
                  hold := bumpA s'.hold ETH (r.relay * UNIT - missing) }
    else none
  | .claim to a =>
    if 0 < owedTo to a s.owed then
      some { s with owed := dropTo to a s.owed,
                    hold := fun b => if b = a then s.hold b - owedTo to a s.owed else s.hold b }
    else none
  | .sendFees a =>
    if 1 < s.fees a then
      some { s with fees := fun b => if b = a then 1 else s.fees b,
                    hold := fun b => if b = a then s.hold b - (s.fees a - 1) else s.hold b }
    else none
  | .stake => some s

inductive Reach : S → Prop
  | init : Reach S.empty
  | step {s s' : S} (k : Call) : Reach s → step s k = some s' → Reach s'

end ShieldedPool.Contract
