use engine::{Backend, Query, Strategy};
use std::{
    fs::File,
    io::{self, Read},
    os::windows::fs::OpenOptionsExt,
    time::{Duration, Instant},
};

const PATH: &str = "target/log50m.txt";

#[repr(C)]
#[derive(Default)]
struct Memory {
    size: u32,
    faults: u32,
    sizes: [usize; 8],
}

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn GetCurrentThread() -> isize;
    fn GetProcessIoCounters(process: isize, info: &mut [u64; 6]) -> i32;
    fn K32GetProcessMemoryInfo(process: isize, info: &mut Memory, cb: u32) -> i32;
    fn QueryThreadCycleTime(thread: isize, cycles: &mut u64) -> i32;
}

fn sample() -> [u64; 4] {
    let mut cycles = 0;
    let mut io = [0u64; 6];
    let cb = size_of::<Memory>() as u32;
    let mut mem = Memory {
        size: cb,
        ..Default::default()
    };
    unsafe {
        let process = GetCurrentProcess();
        assert_ne!(GetProcessIoCounters(process, &mut io), 0);
        assert_ne!(K32GetProcessMemoryInfo(process, &mut mem, cb), 0);
        assert_ne!(QueryThreadCycleTime(GetCurrentThread(), &mut cycles), 0);
    }
    [io[0], io[3], mem.faults as u64, cycles]
}

struct Measured<R> {
    reader: R,
    elapsed: Duration,
    calls: u64,
    bytes: usize,
}

impl<R: Read> Read for Measured<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let t = Instant::now();
        let n = self.reader.read(buf)?;
        self.elapsed += t.elapsed();
        self.calls += 1;
        self.bytes += n;
        Ok(n)
    }
}

fn main() {
    let src = std::fs::read(PATH).unwrap();
    let q = Query::new(
        "ERROR|WARN",
        Backend::select("archmage").unwrap(),
        Strategy::First,
    )
    .unwrap();
    assert_eq!(q.count(&src).unwrap(), 50029);
    let mut order = [
        "4k",
        "64k",
        "256k",
        "1024k",
        "sequential",
        "random",
        "copy",
        "direct",
        "map_first",
        "map_again",
        "file_walk",
        "file_repeat",
        "ram_walk",
        "ram_repeat",
    ];
    let mut seed = 43119u64;
    println!("round,slot,arm,wall_ns,read_ns,calls,os_reads,os_bytes,faults,cycles");
    for r in -5..30 {
        for i in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(i, seed as usize % (i + 1));
        }
        for (slot, arm) in order.iter().copied().enumerate() {
            let size = match arm {
                "4k" => 4,
                "64k" => 64,
                "1024k" => 1024,
                _ => 256,
            };
            let flags = match arm {
                "sequential" => 0x08000000,
                "random" => 0x10000000,
                _ => 0,
            };
            let file = File::options()
                .read(true)
                .share_mode(1)
                .custom_flags(flags)
                .open(PATH)
                .unwrap();
            let mut scratch = vec![1; size * 1024];
            if arm.ends_with("_walk") || arm.ends_with("_repeat") {
                use std::os::windows::fs::FileExt;
                let mut elapsed = Duration::ZERO;
                let len = scratch.len();
                let calls = src.len() / len;
                let before = sample();
                let start = Instant::now();
                for k in 0..calls {
                    let pos = if arm.ends_with("_walk") { k * len } else { 0 };
                    let expected = &src[pos..pos + len];
                    let t = Instant::now();
                    if arm.starts_with("file") {
                        assert_eq!(file.seek_read(&mut scratch, pos as u64).unwrap(), len);
                    } else {
                        scratch.copy_from_slice(std::hint::black_box(expected));
                    }
                    elapsed += t.elapsed();
                    assert_eq!(std::hint::black_box(scratch.as_slice()), expected);
                }
                let ns = start.elapsed().as_nanos();
                let after = sample();
                let [reads, bytes, faults, cycles] = std::array::from_fn(|i| after[i] - before[i]);
                println!(
                    "{r},{slot},{arm},{ns},{},{calls},{reads},{bytes},{faults},{cycles}",
                    elapsed.as_nanos()
                );
                continue;
            }
            let map = arm
                .starts_with("map")
                .then(|| unsafe { memmap2::Mmap::map(&file).unwrap() });
            if arm == "map_again" {
                assert_eq!(q.count(map.as_ref().unwrap()).unwrap(), 50029);
            }
            let mut source = src.as_slice();
            let mut handle = &file;
            let mut input = Measured {
                reader: if arm == "copy" {
                    &mut source as &mut dyn Read
                } else {
                    &mut handle as &mut dyn Read
                },
                elapsed: Duration::ZERO,
                calls: 0,
                bytes: 0,
            };
            let before = sample();
            let start = Instant::now();
            let n = if let Some(m) = &map {
                q.count(m)
            } else if arm == "direct" {
                q.count(&src)
            } else {
                q.buffered::<true>(&mut input, &mut scratch, |_| Ok(()))
            }
            .unwrap();
            let ns = start.elapsed().as_nanos();
            let after = sample();
            assert_eq!(n, 50029);
            if input.calls > 0 {
                assert_eq!(input.bytes, src.len());
            }
            let [reads, bytes, faults, cycles] = std::array::from_fn(|i| after[i] - before[i]);
            println!(
                "{r},{slot},{arm},{ns},{},{},{reads},{bytes},{faults},{cycles}",
                input.elapsed.as_nanos(),
                input.calls
            );
        }
    }
}
