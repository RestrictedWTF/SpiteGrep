mod live;
pub use live::{Batch, Refresh, Watched};
mod patch;
mod postings;
#[cfg(feature = "phases")]
pub mod timeline;
mod tracked;
mod words;
use engine::{Query, Requirement};
use memmap2::Mmap;
use rkyv::{Archive, Serialize, rancor::Error};
use std::{
    borrow::Cow,
    fs::File,
    io::{self, Write},
    os::windows::fs::OpenOptionsExt,
    path::Path,
};
pub use words::Words;
use xxhash_rust::xxh3::xxh3_128;

const FORMAT: u32 = 1;
const LIMIT: usize = 1 << 30;

#[derive(Archive, Serialize)]
pub struct Document {
    pub name: String,
    pub data: Vec<u8>,
}

#[derive(Archive, Serialize)]
struct Store {
    version: u32,
    bits: u8,
    docs: Vec<Document>,
    rows: Vec<u64>,
}

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "invalid catalog or document order",
    )
}

fn shape(count: usize, bits: u8) -> io::Result<usize> {
    if !(10..=18).contains(&bits) {
        return Err(invalid());
    }
    count
        .div_ceil(64)
        .checked_mul(1usize << bits)
        .filter(|&n| n <= LIMIT / 8)
        .ok_or_else(invalid)
}

fn ordered(docs: &[Document]) -> io::Result<()> {
    if docs.iter().any(|d| d.name.is_empty()) || !docs.windows(2).all(|p| p[0].name < p[1].name) {
        return Err(invalid());
    }
    Ok(())
}

pub fn create(path: &Path, docs: Vec<Document>, bits: u8) -> io::Result<()> {
    ordered(&docs)?;
    let len = shape(docs.len(), bits)?;
    docs.iter().try_fold(len * 8, |n, d| {
        n.checked_add(d.data.len())
            .and_then(|n| n.checked_add(d.name.len()))
            .and_then(|n| n.checked_add(32))
            .filter(|&n| n < LIMIT)
            .ok_or_else(invalid)
    })?;
    let width = docs.len().div_ceil(64);
    let mut rows = vec![0u64; len];
    let mut temp = vec![0u64; (1usize << bits) / 64];
    for (id, doc) in docs.iter().enumerate() {
        temp.fill(0);
        scan::fill_trigrams(&doc.data, 32 - u32::from(bits), &mut temp);
        for (word, &v) in temp.iter().enumerate() {
            let mut present = v;
            while present != 0 {
                let row = 64 * word + present.trailing_zeros() as usize;
                rows[row * width + id / 64] |= 1u64 << (id % 64);
                present &= present - 1;
            }
        }
    }
    let archive = rkyv::to_bytes::<Error>(&Store {
        version: FORMAT,
        bits,
        docs,
        rows,
    })
    .map_err(io::Error::other)?;
    if archive.len() > LIMIT {
        return Err(invalid());
    }
    let checksum = xxh3_128(&archive).to_le_bytes();
    let mut dest = File::options()
        .create_new(true)
        .write(true)
        .share_mode(0)
        .open(path)?;
    dest.write_all(&archive)?;
    dest.write_all(&checksum)?;
    dest.sync_all()
}

pub struct Mapping {
    map: Mmap,
    _file: File,
}

impl Mapping {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = File::options().read(true).share_mode(1).open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || !(17..=LIMIT as u64 + 16).contains(&metadata.len()) {
            return Err(invalid());
        }
        let map = unsafe { Mmap::map(&file) }?;
        Ok(Self { map, _file: file })
    }
    pub fn validate(&self) -> io::Result<Catalog<'_>> {
        let (bytes, sum) = self.map.split_at(self.map.len() - 16);
        if xxh3_128(bytes).to_le_bytes() != sum {
            return Err(invalid());
        }
        let store = rkyv::access::<ArchivedStore, Error>(bytes).map_err(|_| invalid())?;
        let docs = &store.docs;
        if store.version != FORMAT
            || store.rows.len() != shape(docs.len(), store.bits)?
            || docs.iter().any(|d| d.name.is_empty())
            || !docs
                .windows(2)
                .all(|p| p[0].name.as_str() < p[1].name.as_str())
        {
            return Err(invalid());
        }
        Ok(Catalog {
            store,
            digest: sum.try_into().map_err(|_| invalid())?,
        })
    }
}

pub struct Catalog<'a> {
    digest: [u8; 16],
    store: &'a ArchivedStore,
}

struct Item<'a> {
    name: Cow<'a, str>,
    data: Cow<'a, [u8]>,
}

pub struct View<'a> {
    store: &'a ArchivedStore,
    docs: Vec<Item<'a>>,
    ranks: Vec<usize>,
    extra: Vec<usize>,
    patches: Vec<patch::Patch>,
}

impl<'a> Catalog<'a> {
    pub fn snapshot(&self) -> View<'a> {
        View {
            store: self.store,
            docs: self
                .store
                .docs
                .iter()
                .map(|d| Item {
                    name: Cow::Borrowed(&d.name),
                    data: Cow::Borrowed(&d.data),
                })
                .collect(),
            ranks: vec![],
            extra: vec![],
            patches: vec![],
        }
    }
    pub fn reconcile<'s>(&'s self, live: &'s [Document]) -> io::Result<View<'s>> {
        ordered(live)?;
        let old = &self.store.docs;
        let mut ranks = vec![usize::MAX; old.len()];
        let mut extra = vec![];
        let mut pos = 0;
        let mut docs = Vec::with_capacity(live.len());
        for (rank, d) in live.iter().enumerate() {
            while pos < old.len() && old[pos].name.as_str() < d.name.as_str() {
                pos += 1;
            }
            if pos < old.len()
                && old[pos].name.as_str() == d.name
                && old[pos].data.as_slice() == d.data
            {
                ranks[pos] = rank;
            } else {
                extra.push(rank);
            }
            docs.push(Item {
                name: Cow::Borrowed(&d.name),
                data: Cow::Borrowed(&d.data),
            });
        }
        Ok(View {
            store: self.store,
            patches: extra
                .iter()
                .map(|&file| patch::Patch {
                    file,
                    start: 0,
                    end: docs[file].data.len(),
                })
                .collect(),
            docs,
            ranks,
            extra,
        })
    }
}

impl View<'_> {
    pub fn unindexed(&self) -> usize {
        self.extra.len()
    }

    fn intersection(&self, part: &[u8], word: usize) -> u64 {
        let width = self.store.docs.len().div_ceil(64);
        let shift = 32 - u32::from(self.store.bits);
        let mut hits = u64::MAX;
        for gram in part.windows(3).rev().take(24) {
            let row = (scan::trigram_hash(gram) >> shift) as usize;
            hits &= self.store.rows[row * width + word].to_native();
            if hits == 0 {
                break;
            }
        }
        hits
    }

    pub fn candidates(&self, query: &Query, ids: &mut Vec<usize>) {
        ids.clear();
        let needed = query.requirement();
        if matches!(needed, Requirement::All) {
            ids.extend(0..self.docs.len());
            return;
        }
        let n = self.store.docs.len();
        for word in 0..n.div_ceil(64) {
            let mask = |s: &[u8]| self.intersection(s, word);
            let mut bits = match needed {
                Requirement::Literal(s) => mask(s),
                Requirement::Either(a, b) => mask(a) | mask(b),
                Requirement::Both(a, b) => mask(a) & mask(b),
                Requirement::All => unreachable!(),
            };
            while bits != 0 {
                let id = word * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                if id >= n {
                    break;
                }
                let rank = if self.ranks.is_empty() {
                    id
                } else {
                    self.ranks[id]
                };
                if rank != usize::MAX {
                    ids.push(rank);
                }
            }
        }
        if !self.extra.is_empty() {
            ids.extend_from_slice(&self.extra);
            ids.sort_unstable();
            ids.dedup();
        }
    }
    pub fn count(&self, query: &Query, ids: &mut Vec<usize>) -> io::Result<u64> {
        self.candidates(query, ids);
        ids.iter()
            .try_fold(0u64, |n, &id| Ok(n + query.count(&self.docs[id].data)?))
    }
    pub fn lines(
        &self,
        query: &Query,
        ids: &mut Vec<usize>,
        out: &mut impl Write,
    ) -> io::Result<u64> {
        self.candidates(query, ids);
        let mut n = 0;
        for &id in ids.iter() {
            let doc = &self.docs[id];
            n += query.search(&doc.data, |line| {
                out.write_all(doc.name.as_bytes())?;
                out.write_all(b":")?;
                out.write_all(line)?;
                out.write_all(b"\n")
            })?;
        }
        Ok(n)
    }
}

pub fn read(root: &Path) -> io::Result<Vec<Document>> {
    fn visit(root: &Path, dir: &Path, docs: &mut Vec<Document>) -> io::Result<()> {
        use std::os::windows::fs::MetadataExt;
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            if meta.file_attributes() & 0x400 != 0
                || entry.file_name().as_encoded_bytes().starts_with(b".")
            {
                continue;
            }
            let path = entry.path();
            if meta.is_dir() {
                visit(root, &path, docs)?;
            } else if meta.is_file() {
                let name = path
                    .strip_prefix(root)
                    .map_err(|_| invalid())?
                    .to_str()
                    .ok_or_else(invalid)?
                    .to_string();
                docs.push(Document {
                    name,
                    data: std::fs::read(path)?,
                });
            }
        }
        Ok(())
    }
    let mut docs = vec![];
    visit(root, root, &mut docs)?;
    docs.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    Ok(docs)
}
