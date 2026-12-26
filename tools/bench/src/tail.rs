use super::{GetCurrentProcess, Lab, SetProcessAffinityMask, mask, now};
use std::{
    io::{self, Write},
    os::windows::io::AsRawHandle,
    process::{Command, Stdio},
};

unsafe extern "system" {
    fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
}

pub fn run(lab: &mut Lab, entry: &str, log: Option<&str>) -> io::Result<()> {
    let mut trace = log.map(std::fs::File::create_new).transpose()?;
    if let Some(f) = &mut trace {
        writeln!(f, "round,slot,arm,pid,hz,start,done,end")?;
    }
    let parent = unsafe { GetCurrentProcess() };
    let original = mask(parent);
    let mut order = ["normal", "wait", "pinned", "both"];
    println!("round,slot,arm,wall_ns,pre_ns,body_ns,post_ns,drain_ns");
    for round in -5..lab.rounds {
        lab.shuffle(&mut order);
        for (slot, arm) in order.into_iter().enumerate() {
            let pinned = matches!(arm, "pinned" | "both");
            let wait = matches!(arm, "wait" | "both");
            let mut cmd = Command::new(entry);
            cmd.arg("--version")
                .env_remove("SPITE_MEASURE_MODULE")
                .stdin(Stdio::null());
            if pinned {
                assert_ne!(unsafe { SetProcessAffinityMask(parent, lab.cpu) }, 0);
            }
            let (start, mut child) = lab.spawn(&mut cmd)?;
            let pid = child.id();
            let drained_from = if wait {
                if unsafe { WaitForSingleObject(child.as_raw_handle() as isize, 5000) } != 0 {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(io::Error::other("expected bounded version output"));
                }
                Some(now())
            } else {
                None
            };
            let result = child.wait_with_output()?;
            let end = now();
            if pinned {
                assert_ne!(unsafe { SetProcessAffinityMask(parent, original) }, 0);
            }
            assert!(result.status.success());
            assert_eq!(result.stdout, b"spitegrep 0.5.0\n");
            let (entry, done) = std::str::from_utf8(&result.stderr)
                .unwrap()
                .trim()
                .split_once(',')
                .unwrap();
            let entry = entry.parse::<i64>().unwrap();
            let done = done.parse::<i64>().unwrap();
            if let Some(f) = &mut trace {
                writeln!(
                    f,
                    "{round},{slot},{arm},{pid},{},{start},{done},{end}",
                    lab.freq
                )?;
            }
            let drain = drained_from.map(|t| lab.ns(end - t)).unwrap_or(0);
            println!(
                "{round},{slot},{arm},{},{},{},{},{drain}",
                lab.ns(end - start),
                lab.ns(entry - start),
                lab.ns(done - entry),
                lab.ns(end - done)
            );
        }
    }
    Ok(())
}
