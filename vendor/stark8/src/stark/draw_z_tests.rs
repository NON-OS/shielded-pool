// NONOS Operating System (AGPL-3.0-or-later)

//! `draw_z` refuses every point of H and of L and redraws: the hypothesis of
//! `lean/Shield/LemmaU/Statement.lean` that Z_(H\R) is a unit modulo the
//! minimal polynomials of z and gz rests on z and gz lying off H.

use super::domain::Domains;
use super::draw_z;
use crate::fp::Fp;
use crate::fp3::Fp3;
use crate::hash::Challenger;
use crate::merkle::Digest;

/// A transcript that hands out the scripted draws in order.
#[derive(Clone)]
struct Script(alloc::vec::Vec<Fp3>);

impl Challenger for Script {
    fn new(_: &[u8]) -> Self {
        Script(alloc::vec::Vec::new())
    }
    fn absorb(&mut self, _: &[u8]) {}
    fn absorb_digest(&mut self, _: &Digest) {}
    fn absorb_fp(&mut self, _: &[Fp]) {}
    fn absorb_fp3(&mut self, _: &[Fp3]) {}
    fn draw_fp(&mut self) -> Fp {
        unreachable!()
    }
    fn draw_fp3(&mut self) -> Fp3 {
        self.0.remove(0)
    }
    fn draw_index(&mut self, _: u32) -> usize {
        unreachable!()
    }
    fn grind(&mut self, _: u32) -> u64 {
        unreachable!()
    }
    fn check_grind(&mut self, _: u64, _: u32) -> bool {
        unreachable!()
    }
}

#[test]
fn points_of_h_and_l_are_redrawn() {
    let d = Domains::new(4, 2, 3, 1, 2).expect("a domain");
    let off = Fp3::new(Fp::new(3), Fp::new(5), Fp::new(11));
    let mut draws = alloc::vec::Vec::new();
    for i in 0..d.n() {
        draws.push(Fp3::from_base(d.g().pow(i as u64)));
    }
    for i in 0..d.n() << 3 {
        draws.push(Fp3::from_base(d.l_point(i)));
    }
    let skipped = draws.len();
    draws.push(off);
    let mut t = Script(draws);
    assert_eq!(draw_z(&mut t, &d), off);
    assert!(
        t.0.is_empty(),
        "{skipped} points refused, then the off point"
    );
}

#[test]
fn gz_is_off_h_and_l_when_z_is() {
    let d = Domains::new(4, 2, 3, 1, 2).expect("a domain");
    let s_inv = super::domain::SHIFT.inv();
    let z = Fp3::new(Fp::new(3), Fp::new(5), Fp::new(11));
    let gz = z.scale(d.g());
    let n = d.n() as u64;
    let l = 1u64 << d.log_l();
    assert_ne!(z.pow(n), Fp3::ONE);
    assert_eq!(gz.pow(n), z.pow(n));
    assert_eq!(gz.scale(s_inv).pow(l), z.scale(s_inv).pow(l));
}
