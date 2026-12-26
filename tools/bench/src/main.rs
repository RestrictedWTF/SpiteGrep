mod delivery;
mod edit;
mod search;
mod tail;
mod tree;
mod watch;
use std::{
    env, fs, io,
    os::windows::io::AsRawHandle,
    process::{Child, Command, Output, Stdio},
};

unsafe extern "system" {
    fn GetPriorityClass(proc: isize) -> u32;
    fn GetCurrentProcessorNumber() -> u32;
    fn GetCurrentProcess() -> isize;
    fn GetProcessAffinityMask(proc: isize, mask: *mut usize, system: *mut usize) -> i32;
    fn SetProcessAffinityMask(proc: isize, mask: usize) -> i32;
    fn QueryPerformanceCounter(t: *mut i64) -> i32;
    fn QueryPerformanceFrequency(f: *mut i64) -> i32;
}

fn mask(proc: isize) -> usize {
    let mut m = 0;
    assert_ne!(unsafe { GetProcessAffinityMask(proc, &mut m, &mut 0) }, 0);
    m
}

fn unrestricted(proc: isize) -> usize {
    let (mut allowed, mut system) = (0, 0);
    assert_ne!(
        unsafe { GetProcessAffinityMask(proc, &mut allowed, &mut system) },
        0
    );
    assert_eq!(allowed, system);
    assert_eq!(unsafe { GetPriorityClass(proc) }, 0x20);
    system
}

fn now() -> i64 {
    let mut ticks = 0;
    assert_ne!(unsafe { QueryPerformanceCounter(&mut ticks) }, 0);
    ticks
}

struct Lab {
    cpu: usize,
    freq: i64,
    seed: u64,
    rounds: i32,
}

impl Lab {
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            items.swap(i, (self.seed >> 32) as usize % (i + 1));
        }
    }

    fn ns(&self, ticks: i64) -> i64 {
        assert!(ticks >= 0);
        (i128::from(ticks) * 1_000_000_000 / i128::from(self.freq)) as i64
    }

    fn spawn(&self, cmd: &mut Command) -> io::Result<(i64, Child)> {
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let parent = unsafe { GetCurrentProcess() };
        if self.cpu == 0 {
            let allowed = unrestricted(parent);
            let start = now();
            let child = cmd.spawn()?;
            assert_eq!(unrestricted(child.as_raw_handle() as isize), allowed);
            return Ok((start, child));
        }
        let original = mask(parent);
        assert_ne!(unsafe { SetProcessAffinityMask(parent, self.cpu) }, 0);
        let start = now();
        let child = cmd.spawn();
        assert_ne!(unsafe { SetProcessAffinityMask(parent, original) }, 0);
        let child = child?;
        assert_eq!(mask(child.as_raw_handle() as isize), self.cpu);
        Ok((start, child))
    }

    fn once(&self, cmd: &mut Command) -> io::Result<(i64, i64, Output)> {
        cmd.stdin(Stdio::null());
        let (start, child) = self.spawn(cmd)?;
        let result = child.wait_with_output()?;
        let end = now();
        assert!(result.status.success(), "{cmd:?} {result:?}");
        Ok((start, end, result))
    }

    fn startup(&mut self, left: &str, right: &str, module: &str) -> io::Result<()> {
        assert!(
            fs::read(left)? == fs::read(right)?
                && fs::canonicalize(left)? != fs::canonicalize(right)?
        );
        println!("round,slot,arm,present,wall_ns,pre_ns,body_ns,post_ns");
        let mut version = None;
        for round in -5..self.rounds {
            let mut order = [("left", left), ("right", right)];
            self.shuffle(&mut order);
            for (slot, (arm, exe)) in order.into_iter().enumerate() {
                let (start, end, result) = self.once(
                    Command::new(exe)
                        .arg("--version")
                        .env("SPITE_MEASURE_MODULE", module),
                )?;
                assert!(result.stdout.starts_with(b"spitegrep ") && result.stdout.ends_with(b"\n"));
                assert_eq!(
                    &result.stdout,
                    version.get_or_insert_with(|| result.stdout.clone())
                );
                let stamps: Vec<i64> = std::str::from_utf8(&result.stderr)
                    .unwrap()
                    .trim()
                    .split(',')
                    .map(|x| x.parse().unwrap())
                    .collect();
                let [entry, done, present] = stamps[..] else {
                    panic!("bad entry markers")
                };
                assert!([0, 1].contains(&present));
                println!(
                    "{round},{slot},{arm},{present},{},{},{},{}",
                    self.ns(end - start),
                    self.ns(entry - start),
                    self.ns(done - entry),
                    self.ns(end - done)
                );
            }
        }
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [cpu, rounds, seed, mode, rest @ ..] = &args[..] else {
        return Err(io::Error::other(
            "launch CPU ROUNDS SEED startup LEFT RIGHT MODULE | search B5 B6 BGREP RG | series B6 | tail ENTRY | tree EXE NAME | edit B7 B8 | burst B8 | watch EXE TREE ARM | delivery EXE TREE ARM CASE",
        ));
    };
    let mut freq = 0;
    assert_ne!(unsafe { QueryPerformanceFrequency(&mut freq) }, 0);
    let mut lab = Lab {
        cpu: if cpu == "free" && mode == "delivery" {
            0
        } else {
            cpu.split(',').fold(0usize, |set, i| {
                set | 1usize.checked_shl(i.parse().unwrap()).unwrap()
            })
        },
        freq,
        seed: seed.parse().unwrap(),
        rounds: rounds.parse().unwrap(),
    };
    assert!(lab.rounds > 0);
    match (mode.as_str(), rest) {
        ("delivery", [exe, tree, arm, case]) => delivery::run(&mut lab, exe, tree, arm, case),
        ("watch", [exe, tree, arm]) => watch::run(&mut lab, exe, tree, arm),
        ("edit", [b7, b8]) => edit::run(&mut lab, Some(b7), b8),
        ("burst", [b8]) => edit::run(&mut lab, None, b8),
        ("tree", [exe, name]) => tree::run(&mut lab, exe, name),
        ("tail", [entry]) => tail::run(&mut lab, entry, None),
        ("tail", [entry, log]) => tail::run(&mut lab, entry, Some(log)),
        ("startup", [left, right, module]) => lab.startup(left, right, module),
        ("series", [b6]) => search::series(&mut lab, b6),
        ("search", [b5, b6, bg, rg]) => search::run(&mut lab, b5, b6, bg, rg),
        _ => Err(io::Error::other(
            "expected startup LEFT RIGHT MODULE or search B5 B6 BGREP RG or series B6 or tail ENTRY or tree EXE NAME or edit B7 B8 or burst B8 or watch EXE TREE ARM | delivery EXE TREE ARM CASE",
        )),
    }
}
