// NONOS Operating System (AGPL-3.0-or-later)

//! Row rules as expressions over a two-row window: constants, cells of the
//! current row and of the next, sums, differences and products. A rule holds
//! where its expression vanishes. Expressions compare by structure, so the
//! same rule at many rows becomes one row set.

use alloc::boxed::Box;
use stark8::field::Field;
use stark8::Fp;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum E {
    /// A field constant, canonical.
    C(u64),
    /// A cell of the current row.
    Cur(usize),
    /// A cell of the next row.
    Next(usize),
    Add(Box<E>, Box<E>),
    Sub(Box<E>, Box<E>),
    Mul(Box<E>, Box<E>),
}

impl E {
    pub fn c(v: Fp) -> E {
        E::C(v.value())
    }

    pub fn plus(self, o: E) -> E {
        E::Add(Box::new(self), Box::new(o))
    }

    pub fn minus(self, o: E) -> E {
        E::Sub(Box::new(self), Box::new(o))
    }

    pub fn times(self, o: E) -> E {
        E::Mul(Box::new(self), Box::new(o))
    }

    /// `a + s (b - a)`: a when the selector s is 0, b when it is 1.
    pub fn select(s: E, a: E, b: E) -> E {
        a.clone().plus(s.times(b.minus(a)))
    }

    /// The degree in the trace's cells.
    pub fn degree(&self) -> usize {
        match self {
            E::C(_) => 0,
            E::Cur(_) | E::Next(_) => 1,
            E::Add(a, b) | E::Sub(a, b) => a.degree().max(b.degree()),
            E::Mul(a, b) => a.degree() + b.degree(),
        }
    }

    /// The same expression with every constant passed through `f`.
    pub fn map_consts(&self, f: &dyn Fn(u64) -> u64) -> E {
        match self {
            E::C(v) => E::C(f(*v)),
            E::Cur(i) => E::Cur(*i),
            E::Next(i) => E::Next(*i),
            E::Add(a, b) => E::Add(Box::new(a.map_consts(f)), Box::new(b.map_consts(f))),
            E::Sub(a, b) => E::Sub(Box::new(a.map_consts(f)), Box::new(b.map_consts(f))),
            E::Mul(a, b) => E::Mul(Box::new(a.map_consts(f)), Box::new(b.map_consts(f))),
        }
    }

    pub fn eval<F: Field>(&self, cur: &[F], next: &[F]) -> F {
        match self {
            E::C(v) => F::from(Fp::new(*v)),
            E::Cur(i) => cur[*i],
            E::Next(i) => next[*i],
            E::Add(a, b) => a.eval(cur, next) + b.eval(cur, next),
            E::Sub(a, b) => a.eval(cur, next) - b.eval(cur, next),
            E::Mul(a, b) => a.eval(cur, next) * b.eval(cur, next),
        }
    }
}

/// Rules gathered by row: each distinct expression with the rows it holds
/// on, and the distinct row sets they use.
#[derive(Default, Clone, Debug)]
pub struct Rules {
    pub rules: alloc::vec::Vec<(E, alloc::vec::Vec<usize>)>,
}

impl Rules {
    /// Require `e` to vanish on the window at `row`.
    pub fn at(&mut self, row: usize, e: E) {
        match self.rules.iter_mut().find(|(x, _)| *x == e) {
            Some((_, rows)) if !rows.contains(&row) => rows.push(row),
            Some(_) => {}
            None => self.rules.push((e, alloc::vec![row])),
        }
    }

    /// The distinct row sets, and for each rule the index of its set.
    pub fn sets(
        &self,
    ) -> (
        alloc::vec::Vec<alloc::vec::Vec<usize>>,
        alloc::vec::Vec<usize>,
    ) {
        let mut sets: alloc::vec::Vec<alloc::vec::Vec<usize>> = alloc::vec::Vec::new();
        let mut idx = alloc::vec::Vec::with_capacity(self.rules.len());
        for (_, rows) in &self.rules {
            let mut r = rows.clone();
            r.sort_unstable();
            match sets.iter().position(|s| *s == r) {
                Some(k) => idx.push(k),
                None => {
                    idx.push(sets.len());
                    sets.push(r);
                }
            }
        }
        (sets, idx)
    }
}

/// Expressions compiled to one straight-line program: every distinct
/// subexpression once, in an order where each operand comes first, and the
/// index of each expression's value. Evaluating it gives each expression's
/// `eval`, the same field operations on the same operands.
#[derive(Clone, Debug, Default)]
pub struct Program {
    ops: alloc::vec::Vec<Op>,
    outs: alloc::vec::Vec<u32>,
}

#[derive(Clone, Copy, Debug)]
enum Op {
    C(u64),
    Cur(u32),
    Next(u32),
    Add(u32, u32),
    Sub(u32, u32),
    Mul(u32, u32),
}

impl Program {
    pub fn new(exprs: &[E]) -> Program {
        let mut p = Program::default();
        let mut seen = alloc::collections::BTreeMap::new();
        for e in exprs {
            let i = p.intern(e, &mut seen);
            p.outs.push(i);
        }
        p
    }

    fn intern(
        &mut self,
        e: &E,
        seen: &mut alloc::collections::BTreeMap<(u8, u64, u64), u32>,
    ) -> u32 {
        let (key, op) = match e {
            E::C(v) => ((0, *v, 0), Op::C(*v)),
            E::Cur(i) => ((1, *i as u64, 0), Op::Cur(*i as u32)),
            E::Next(i) => ((2, *i as u64, 0), Op::Next(*i as u32)),
            E::Add(a, b) | E::Sub(a, b) | E::Mul(a, b) => {
                let (x, y) = (self.intern(a, seen), self.intern(b, seen));
                match e {
                    E::Add(..) => ((3, x as u64, y as u64), Op::Add(x, y)),
                    E::Sub(..) => ((4, x as u64, y as u64), Op::Sub(x, y)),
                    _ => ((5, x as u64, y as u64), Op::Mul(x, y)),
                }
            }
        };
        *seen.entry(key).or_insert_with(|| {
            self.ops.push(op);
            (self.ops.len() - 1) as u32
        })
    }

    /// Every expression's value on the window, into `out`.
    pub fn eval<F: Field>(&self, cur: &[F], next: &[F], out: &mut [F]) {
        let mut v: alloc::vec::Vec<F> = alloc::vec::Vec::with_capacity(self.ops.len());
        for op in &self.ops {
            let x = match *op {
                Op::C(c) => F::from(Fp::new(c)),
                Op::Cur(i) => cur[i as usize],
                Op::Next(i) => next[i as usize],
                Op::Add(a, b) => v[a as usize] + v[b as usize],
                Op::Sub(a, b) => v[a as usize] - v[b as usize],
                Op::Mul(a, b) => v[a as usize] * v[b as usize],
            };
            v.push(x);
        }
        for (o, &i) in out.iter_mut().zip(&self.outs) {
            *o = v[i as usize];
        }
    }

    /// Operations after merging, for the record.
    pub fn len(&self) -> usize {
        self.ops.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
}
