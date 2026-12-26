use super::{Check, Query};

#[derive(Clone, Copy, Debug)]
pub enum Requirement<'a> {
    All,
    Literal(&'a [u8]),
    Either(&'a [u8], &'a [u8]),
    Both(&'a [u8], &'a [u8]),
}

impl Query {
    pub fn exact_literals(&self) -> Option<(&[u8], Option<&[u8]>)> {
        if let Some(anchor) = &self.required
            && anchor.exact
        {
            return Some((anchor.finder.needle(), None));
        }
        if let Some(Check::Literals(a, b)) = self.plan.as_ref().map(|p| &p.check) {
            return Some((a, Some(b)));
        }
        None
    }

    pub fn requirement(&self) -> Requirement<'_> {
        if let Some(anchor) = &self.required {
            return Requirement::Literal(anchor.finder.needle());
        }
        match self.plan.as_ref().map(|p| &p.check) {
            Some(Check::Literals(a, b)) => Requirement::Either(a, b),
            Some(Check::Ordered(order)) => {
                let [a, b] = order.prefixes();
                Requirement::Both(a, b)
            }
            None => Requirement::All,
        }
    }
}

pub struct Signature {
    bits: Box<[u64]>,
    shift: u32,
}

use scan::trigram_hash as hash;

impl Signature {
    pub fn build(src: &[u8]) -> Self {
        let words = src.len().div_ceil(64).clamp(1, 4096).next_power_of_two();
        let shift = 32 - (words * 64).ilog2();
        let mut bits = vec![0u64; words].into_boxed_slice();
        scan::fill_trigrams(src, shift, &mut bits);
        Self { bits, shift }
    }

    fn admits(&self, literal: &[u8]) -> bool {
        literal.windows(3).rev().take(24).all(|gram| {
            let bit = (hash(gram) >> self.shift) as usize;
            self.bits[bit / 64] & (1 << (bit % 64)) != 0
        })
    }

    pub fn candidate(&self, q: &Query) -> bool {
        match q.requirement() {
            Requirement::All => true,
            Requirement::Literal(s) => self.admits(s),
            Requirement::Either(a, b) => self.admits(a) || self.admits(b),
            Requirement::Both(a, b) => self.admits(a) && self.admits(b),
        }
    }
}
