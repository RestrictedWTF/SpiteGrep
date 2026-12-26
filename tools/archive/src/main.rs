use memmap2::Mmap;
use rkyv::{Archive, Serialize, rancor::Error};
use std::{
    fs::{self, File},
    io::Write,
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    time::Instant,
};

#[derive(Archive, Serialize)]
struct Entry {
    name: String,
    bits: Vec<u64>,
}
#[derive(Archive, Serialize)]
struct Index {
    version: u32,
    files: Vec<Entry>,
}

fn collect(root: &Path, paths: &mut Vec<PathBuf>) {
    for item in fs::read_dir(root).unwrap() {
        let item = item.unwrap();
        let kind = item.file_type().unwrap();
        if kind.is_dir() {
            collect(&item.path(), paths)
        } else if kind.is_file() {
            paths.push(item.path())
        }
    }
}

const LITERAL: &[u8] = b"PyErr_SetString";
fn admits(n: usize, word: impl Fn(usize) -> u64) -> bool {
    let shift = 32 - (n * 64).ilog2();
    LITERAL.windows(3).rev().all(|gram| {
        let bit = (scan::trigram_hash(gram) >> shift) as usize;
        word(bit / 64) & (1 << (bit % 64)) != 0
    })
}

fn schema(bytes: &[u8]) -> Option<&ArchivedIndex> {
    let index = rkyv::access::<ArchivedIndex, Error>(bytes).ok()?;
    (index.version == 1
        && index.files.len() == 3196
        && index.files.iter().all(|e| {
            let n = e.bits.len();
            n.is_power_of_two() && n <= 4096
        }))
    .then_some(index)
}

fn main() {
    let root = Path::new("target/b10/cpython");
    let path = Path::new("target/b22/signatures.rkyv");
    let mut paths = Vec::new();
    collect(root, &mut paths);
    paths.sort();
    assert_eq!(paths.len(), 3196);
    let docs: Vec<_> = paths.iter().map(|p| fs::read(p).unwrap()).collect();
    let truth: Vec<_> = docs
        .iter()
        .map(|d| d.windows(LITERAL.len()).any(|s| s == LITERAL))
        .collect();
    let build = || Index {
        version: 1,
        files: docs
            .iter()
            .zip(&paths)
            .map(|(src, p)| {
                let n = src.len().div_ceil(64).clamp(1, 4096).next_power_of_two();
                let mut bits = vec![0; n];
                scan::fill_trigrams(src, 32 - (n * 64).ilog2(), &mut bits);
                Entry {
                    name: p.strip_prefix(root).unwrap().to_str().unwrap().into(),
                    bits,
                }
            })
            .collect(),
    };
    let index = build();
    let reference: Vec<_> = index
        .files
        .iter()
        .map(|e| admits(e.bits.len(), |i| e.bits[i]))
        .collect();
    assert!(
        truth
            .iter()
            .zip(&reference)
            .all(|(&hit, &maybe)| !hit || maybe)
    );
    let start = Instant::now();
    let bytes = rkyv::to_bytes::<Error>(&index).unwrap();
    let encode = start.elapsed();
    assert!(schema(&bytes[..bytes.len() - 8]).is_none());
    let mut file = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path)
        .unwrap();
    file.write_all(&bytes).unwrap();
    file.sync_all().unwrap();
    drop(file);
    eprintln!(
        "bytes={} encode_ns={} positive_files={} candidates={}",
        bytes.len(),
        encode.as_nanos(),
        truth.iter().filter(|&&x| x).count(),
        reference.iter().filter(|&&x| x).count()
    );
    println!("round,mode,prepare_ns,filter_ns");
    for round in 0..24 {
        for slot in 0..3 {
            let mode = (round + slot) % 3;
            let start = Instant::now();
            if mode == 0 {
                let fresh = build();
                let elapsed = start.elapsed();
                let filter = Instant::now();
                let result: Vec<_> = fresh
                    .files
                    .iter()
                    .map(|e| admits(e.bits.len(), |i| e.bits[i]))
                    .collect();
                let filtered = filter.elapsed();
                assert_eq!(result, reference);
                std::hint::black_box(&fresh);
                println!(
                    "{round},build,{},{}",
                    elapsed.as_nanos(),
                    filtered.as_nanos()
                );
            } else {
                let (copy, map, file);
                let (label, slice) = if mode == 1 {
                    copy = fs::read(path).unwrap();
                    ("read", &copy[..])
                } else {
                    file = File::options().read(true).share_mode(0).open(path).unwrap();
                    map = unsafe { Mmap::map(&file).unwrap() };
                    ("map", &map[..])
                };
                let archived = schema(slice).unwrap();
                let elapsed = start.elapsed();
                let filter = Instant::now();
                let result: Vec<_> = archived
                    .files
                    .iter()
                    .map(|e| admits(e.bits.len(), |i| e.bits[i].to_native()))
                    .collect();
                let filtered = filter.elapsed();
                assert_eq!(reference, result);
                assert_eq!(slice, &bytes[..]);
                println!(
                    "{round},{label},{},{}",
                    elapsed.as_nanos(),
                    filtered.as_nanos()
                );
            }
        }
    }
}
