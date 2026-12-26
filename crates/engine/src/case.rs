use regex_syntax::hir::{ClassUnicode, ClassUnicodeRange};

pub(crate) struct Folded {
    pub(crate) probes: scan::Fold,
    extra: Vec<u8>,
}

impl Folded {
    pub fn new(s: &str) -> Option<Self> {
        let probes = scan::Fold::new(s.as_bytes())?;
        let mut class = ClassUnicode::new(s.chars().map(|c| ClassUnicodeRange::new(c, c)));
        class.case_fold_simple();
        let mut extra = vec![];
        for r in class.ranges() {
            for ch in r.start()..=r.end() {
                if !ch.is_ascii() {
                    let lead = ch.encode_utf8(&mut [0; 4]).as_bytes()[0];
                    if extra.last() != Some(&lead) {
                        extra.push(lead);
                    }
                }
            }
        }
        Some(Self { probes, extra })
    }

    pub fn supports(&self, bytes: &[u8]) -> bool {
        match self.extra.as_slice() {
            [] => true,
            [a] => memchr::memchr(*a, bytes).is_none(),
            [a, b] => memchr::memchr2(*a, *b, bytes).is_none(),
            _ => bytes.is_ascii(),
        }
    }
}
