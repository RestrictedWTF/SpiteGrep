use engine::{Backend, Query, Strategy};
use memmap2::Mmap;
use std::{
    fs::File,
    io::{self, Read},
    os::windows::fs::OpenOptionsExt,
    time::Instant,
};

#[derive(Default)]
#[repr(C)]
struct Memory {
    size: u32,
    faults: u32,
    sizes: [usize; 8],
}

#[repr(C)]
struct Range {
    address: *const u8,
    len: usize,
}

unsafe extern "system" {
    fn GetCurrentProcess() -> isize;
    fn K32GetProcessMemoryInfo(process: isize, info: &mut Memory, cb: u32) -> i32;
    fn PrefetchVirtualMemory(process: isize, count: usize, ranges: &Range, flags: u32) -> i32;
}

fn faults() -> u32 {
    let size = size_of::<Memory>() as u32;
    let mut mem = Memory {
        size,
        ..Default::default()
    };
    assert_ne!(
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut mem, size) },
        0
    );
    mem.faults
}

fn measure<T>(f: impl FnOnce() -> T) -> (T, u128, u32) {
    let before = faults();
    let t = Instant::now();
    let result = f();
    let ns = t.elapsed().as_nanos();
    (result, ns, faults().wrapping_sub(before))
}

fn walk(data: &[u8], step: usize) -> u64 {
    data.iter().step_by(step).map(|&x| u64::from(x)).sum()
}

fn main() -> io::Result<()> {
    let path = "target/log50m.txt";
    let mut buffer = std::fs::read(path)?;
    let query = Query::new("ERROR|WARN", Backend::default(), Strategy::Auto).unwrap();
    assert_eq!(buffer.len(), 50_347_177);
    assert_eq!(query.count(&buffer)?, 50_029);
    let sums = [4096, 16384, 65536].map(|step| walk(&buffer, step));
    let mut seed = 703u64;
    let mut order = ["direct", "4k", "16k", "64k", "prefetch", "read"];
    println!(
        "round,slot,arm,open_ns,setup_ns,prepare_ns,first_ns,second_ns,drop_ns,close_ns,setup_faults,prepare_faults,first_faults,second_faults"
    );
    for round in -5..60 {
        for i in (1..order.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            order.swap(i, (seed >> 32) as usize % (i + 1));
        }
        for (slot, arm) in order.into_iter().enumerate() {
            let (file, open, _) = measure(|| File::options().read(true).share_mode(1).open(path));
            let mut file = file?;
            let (view, setup, sf) = measure(|| {
                (arm != "read")
                    .then(|| unsafe { Mmap::map(&file) })
                    .transpose()
            });
            let view = view?;
            let (check, prepare, pf) = measure(|| -> io::Result<u64> {
                let Some(data) = view.as_deref() else {
                    file.read_exact(&mut buffer)?;
                    return Ok(0);
                };
                match arm {
                    "4k" => Ok(walk(data, 4096)),
                    "16k" => Ok(walk(data, 16384)),
                    "64k" => Ok(walk(data, 65536)),
                    "prefetch" => {
                        let range = Range {
                            address: data.as_ptr(),
                            len: data.len(),
                        };
                        if unsafe { PrefetchVirtualMemory(GetCurrentProcess(), 1, &range, 0) } == 0
                        {
                            return Err(io::Error::last_os_error());
                        }
                        Ok(0)
                    }
                    _ => Ok(0),
                }
            });
            let data = view.as_deref().unwrap_or(&buffer);
            let (first, a, af) = measure(|| query.count(data));
            let (second, b, bf) = measure(|| query.count(data));
            let (_, drop_ns, _) = measure(|| drop(view));
            let (_, close, _) = measure(|| drop(file));
            assert_eq!(
                check?,
                match arm {
                    "4k" => sums[0],
                    "16k" => sums[1],
                    "64k" => sums[2],
                    _ => 0,
                }
            );
            assert_eq!((first?, second?), (50029, 50029));
            println!(
                "{round},{slot},{arm},{open},{setup},{prepare},{a},{b},{drop_ns},{close},{sf},{pf},{af},{bf}"
            );
        }
    }
    Ok(())
}
