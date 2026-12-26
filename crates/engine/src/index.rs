use super::{Check, Query};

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
        if let Some(anchor) = &q.required {
            return self.admits(anchor.finder.needle());
        }
        match q.plan.as_ref().map(|p| &p.check) {
            Some(Check::Literals(a, b)) => self.admits(a) || self.admits(b),
            Some(Check::Ordered(order)) => order.prefixes().into_iter().all(|s| self.admits(s)),
            None => true,
        }
    }
}
