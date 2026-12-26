use memchr::memchr_iter;
use regex_syntax::hir::{Class, Hir, HirKind};

#[derive(Clone, Copy)]
struct Range(u8, u8);
type Rows = Vec<Vec<Range>>;

fn append(rows: &mut Rows, part: &Hir) -> Option<()> {
    match part.kind() {
        HirKind::Literal(s) if s.0.len() <= 64 && s.0.is_ascii() => {
            for row in rows.iter_mut() {
                row.extend(s.0.iter().map(|&x| Range(x, x)));
            }
        }
        HirKind::Class(class) => {
            let r = match class {
                Class::Unicode(x) if x.ranges().len() == 1 && x.ranges()[0].end().is_ascii() => {
                    let y = &x.ranges()[0];
                    Range(y.start() as u8, y.end() as u8)
                }
                Class::Bytes(x) if x.ranges().len() == 1 && x.ranges()[0].end().is_ascii() => {
                    let y = &x.ranges()[0];
                    Range(y.start(), y.end())
                }
                _ => return None,
            };
            for row in rows.iter_mut() {
                row.push(r);
            }
        }
        HirKind::Capture(c) => append(rows, &c.sub)?,
        HirKind::Repetition(r) if r.max == Some(r.min) && (1..=16).contains(&r.min) => {
            for _ in 0..r.min {
                append(rows, &r.sub)?;
            }
        }
        HirKind::Concat(parts) => {
            for sub in parts {
                append(rows, sub)?;
            }
        }
        HirKind::Alternation(parts) if parts.len() <= 8 => {
            let mut expanded = vec![];
            for sub in parts {
                let mut branch = rows.clone();
                append(&mut branch, sub)?;
                expanded.append(&mut branch);
                if expanded.len() > 8 {
                    return None;
                }
            }
            *rows = expanded;
        }
        _ => return None,
    }
    if rows.iter().any(|r| r.len() > 64) {
        return None;
    }
    Some(())
}

struct Field {
    prefix: Vec<u8>,
    endings: Rows,
}

impl Field {
    fn compile(parts: &[Hir]) -> Option<Self> {
        let mut rows = vec![vec![]];
        for part in parts {
            append(&mut rows, part)?;
        }
        let first = rows.first()?;
        if first.is_empty() || !rows.iter().all(|r| r.len() == first.len()) {
            return None;
        }
        let common = first
            .iter()
            .enumerate()
            .take_while(|(i, r)| {
                r.0 == r.1 && rows.iter().all(|v| v[*i].0 == r.0 && v[*i].1 == r.0)
            })
            .count();
        if common == 0 {
            return None;
        }
        let prefix = first[..common].iter().map(|x| x.0).collect();
        for v in &mut rows {
            v.drain(..common);
        }
        Some(Self {
            prefix,
            endings: rows,
        })
    }

    fn width(&self) -> usize {
        self.prefix.len() + self.endings[0].len()
    }

    fn accepts(&self, bytes: &[u8]) -> bool {
        if bytes.len() < self.width() || !bytes.starts_with(&self.prefix) {
            return false;
        }
        let rest = &bytes[self.prefix.len()..];
        self.endings.iter().any(|row| {
            row.iter()
                .zip(rest)
                .all(|(r, &b)| b.wrapping_sub(r.0) <= r.1 - r.0)
        })
    }

    fn first(&self, data: &[u8]) -> Option<usize> {
        memchr_iter(self.prefix[0], data).find(|&i| self.accepts(&data[i..]))
    }
}

pub(crate) struct Ordered {
    left: Field,
    right: Field,
    offset: usize,
}

impl Ordered {
    pub(crate) fn prefixes(&self) -> [&[u8]; 2] {
        [&self.left.prefix, &self.right.prefix]
    }
    pub(crate) fn matches(&self, line: &[u8], hit: usize) -> bool {
        let Some(i) = self.left.first(line) else {
            return false;
        };
        let start = i + self.left.width();
        if let Some(j) = hit.checked_sub(self.offset)
            && j >= start
            && self.right.accepts(&line[j..])
        {
            return true;
        }
        self.right.first(&line[start..]).is_some()
    }
}

pub(crate) enum Check {
    Literals(Vec<u8>, Vec<u8>),
    Ordered(Ordered),
}

pub(crate) struct Plan {
    pub(crate) key: [u8; 4],
    pub(crate) check: Check,
}

impl Plan {
    fn pair(a: &[u8], b: &[u8]) -> Self {
        Self {
            key: [a[0], a[1], b[0], b[1]],
            check: Check::Literals(a.to_vec(), b.to_vec()),
        }
    }

    pub(crate) fn simple_pair(pattern: &str) -> Option<Self> {
        let (a, b) = pattern.split_once('|')?;
        let plain = |s: &str| {
            (2..=256).contains(&s.len())
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b' ' | b'-'))
        };
        (plain(a) && plain(b)).then(|| Self::pair(a.as_bytes(), b.as_bytes()))
    }
}

pub(crate) fn compile(pattern: &str) -> Option<Plan> {
    let hir = regex_syntax::parse(pattern).ok()?;
    if let HirKind::Alternation(v) = hir.kind()
        && let [a, b] = v.as_slice()
        && let (HirKind::Literal(a), HirKind::Literal(b)) = (a.kind(), b.kind())
        && a.0.len() >= 2
        && b.0.len() >= 2
        && !a.0.contains(&10)
        && !b.0.contains(&10)
    {
        return Some(Plan::pair(&a.0, &b.0));
    }
    let HirKind::Concat(parts) = hir.kind() else {
        return None;
    };
    let gap = regex_syntax::parse(".*").ok()?;
    let pivot = parts.iter().position(|x| x == &gap)?;
    let left = Field::compile(&parts[..pivot])?;
    let right = Field::compile(&parts[pivot + 1..])?;
    let offset = right.prefix.len() - 1;
    let sign = right.prefix[offset];
    let [end] = right.endings.as_slice() else {
        return None;
    };
    let Range(lo, hi) = *end.first()?;
    if hi - lo > 1 {
        return None;
    }
    Some(Plan {
        key: [sign, lo, sign, hi],
        check: Check::Ordered(Ordered {
            left,
            right,
            offset,
        }),
    })
}

pub(crate) struct Anchor {
    pub finder: memchr::memmem::Finder<'static>,
    pub exact: bool,
    pub offset: usize,
}
impl Anchor {
    pub(crate) fn literal(bytes: &[u8], exact: bool) -> Self {
        Self {
            finder: memchr::memmem::Finder::new(bytes).into_owned(),
            exact,
            offset: scan::select_trigram(bytes),
        }
    }
}
pub(crate) fn required(pattern: &str) -> Option<Anchor> {
    let hir = regex_syntax::parse(pattern).ok()?;
    let parts = match hir.kind() {
        HirKind::Literal(_) => std::slice::from_ref(&hir),
        HirKind::Concat(v) => v.as_slice(),
        _ => return None,
    };
    let literal = parts
        .iter()
        .filter_map(|p| match p.kind() {
            HirKind::Literal(s) if s.0.len() >= 3 && !s.0.contains(&10) => Some(&s.0),
            _ => None,
        })
        .max_by_key(|s| s.len())?;
    Some(Anchor::literal(
        literal,
        matches!(hir.kind(), HirKind::Literal(_)),
    ))
}
