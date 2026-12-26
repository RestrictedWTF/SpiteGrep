use crate::Refresh;
use std::{
    fs::File,
    io::{self, Write},
    sync::OnceLock,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryPerformanceCounter(ticks: *mut i64) -> i32;
    fn QueryPerformanceFrequency(hz: *mut i64) -> i32;
    fn GetCurrentProcessorNumber() -> u32;
}

pub fn now() -> u64 {
    static RATE: OnceLock<i64> = OnceLock::new();
    let hz = *RATE.get_or_init(|| {
        let mut rate = 0;
        assert_ne!(unsafe { QueryPerformanceFrequency(&mut rate) }, 0);
        assert!(rate > 0);
        rate
    });
    let mut ticks = 0;
    assert_ne!(unsafe { QueryPerformanceCounter(&mut ticks) }, 0);
    ((ticks as u128 * 1_000_000_000) / hz as u128) as u64
}

pub fn cpu() -> u32 {
    unsafe { GetCurrentProcessorNumber() }
}

#[derive(Default)]
pub(crate) struct Sample {
    pub wake: u64,
    pub collected: u64,
    pub callbacks: u32,
    pub armed: u64,
    pub signals: u64,
    pub wakes: u64,
    pub parked_breaks: u64,
    pub probe: u64,
    pub probed: u64,
    pub success: u64,
    pub prepared: u64,
    pub enter: u64,
    pub refreshed: u64,
    pub updated: u64,
    pub published: u64,
    pub first_cpu: u32,
    pub last_cpu: u32,
    pub refresh: Refresh,
    pub serial: u64,
}

pub(crate) struct Trace {
    file: File,
    samples: Vec<Sample>,
}

impl Trace {
    pub fn open() -> io::Result<Option<Trace>> {
        let Some(path) = std::env::var_os("SPITE_CATALOG_TIMELINE") else {
            return Ok(None);
        };
        let file = File::create_new(path)?;
        Ok(Some(Self {
            file,
            samples: Vec::with_capacity(8192),
        }))
    }
    pub fn push(&mut self, event: Sample) {
        if self.samples.len() < 8192 {
            self.samples.push(event);
        }
    }
    pub fn finish(self) -> io::Result<()> {
        let mut out = io::BufWriter::new(self.file);
        writeln!(
            out,
            "serial,wake,collected,callbacks,enter,refreshed,updated,published,host_start,host_end,paths,changed,rescan,drain_ns,read_ns,transfer_ns,armed,signals,wakes,parked_breaks,probe,probed,success,prepared"
        )?;
        for s in self.samples {
            let r = s.refresh;
            writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                s.serial,
                s.wake,
                s.collected,
                s.callbacks,
                s.enter,
                s.refreshed,
                s.updated,
                s.published,
                s.first_cpu,
                s.last_cpu,
                r.notifications,
                r.changed,
                u8::from(r.rescanned),
                r.drain_ns,
                r.read_ns,
                r.transfer_ns,
                s.armed,
                s.signals,
                s.wakes,
                s.parked_breaks,
                s.probe,
                s.probed,
                s.success,
                s.prepared
            )?;
        }
        out.flush()
    }
}
