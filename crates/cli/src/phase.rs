use std::{
    cell::RefCell,
    fs::File,
    io::{self, BufWriter, Write},
};

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Phase {
    Watch,
    Resolve,
    Parent,
    Open,
    Stat,
    Read,
    Verify,
    Commit,
    Lookup,
    Scan,
    Patch,
    Publish,
    Return,
}

unsafe extern "system" {
    fn QueryPerformanceCounter(counter: &mut i64) -> i32;
}

fn now() -> u64 {
    let mut ticks = 0;
    assert_ne!(unsafe { QueryPerformanceCounter(&mut ticks) }, 0);
    ticks as u64
}

type Row = [u64; Phase::Return as usize + 1];

#[derive(Default)]
struct Profile {
    last: Option<u64>,
    start: u64,
    row: Row,
    samples: Vec<(u64, Row)>,
}

thread_local! {
    static PROFILE: RefCell<Profile> = RefCell::default();
}

pub fn start() {
    PROFILE.with_borrow_mut(|p| {
        p.row.fill(0);
        p.start = now();
        p.last = Some(p.start);
    });
}

pub fn mark(phase: Phase) {
    PROFILE.with_borrow_mut(|p| {
        if let Some(last) = &mut p.last {
            let now = now();
            p.row[phase as usize] += now - *last;
            *last = now;
        }
    });
}

pub fn finish() {
    mark(Phase::Return);
    PROFILE.with_borrow_mut(|p| {
        p.last = None;
        if p.samples.len() < 65536 {
            p.samples.push((p.start, p.row));
        }
    });
}

pub fn flush() -> io::Result<()> {
    if let Some(path) = std::env::var_os("SPITE_PHASES") {
        let mut w = BufWriter::new(File::create_new(path)?);
        writeln!(
            w,
            "start,watch,resolve,parent,open,stat,read,verify,commit,lookup,scan,patch,publish,return"
        )?;
        PROFILE.with_borrow(|p| -> io::Result<()> {
            for (start, row) in &p.samples {
                write!(w, "{start}")?;
                for value in row {
                    write!(w, ",{value}")?;
                }
                writeln!(w)?;
            }
            w.flush()
        })?;
    }
    Ok(())
}
