use crate::Refresh;
use std::{
    fs::File,
    io::{self, Write},
};

use windows_sys::Win32::{
    Foundation::HANDLE,
    System::{
        Performance::HardwareCounterProfiling::{
            DisableThreadProfiling, EnableThreadProfiling, PERFORMANCE_DATA,
            ReadThreadProfilingData,
        },
        SystemServices::{
            PERFORMANCE_DATA_VERSION, READ_THREAD_PROFILING_FLAG_DISPATCHING,
            THREAD_PROFILING_FLAG_DISPATCH,
        },
        Threading::{GetCurrentProcessorNumber, GetCurrentThread},
        WindowsProgramming::QueryThreadCycleTime,
    },
};

pub use ipc::timing::now;

#[derive(Default)]
pub struct Counters {
    pub cycles: u64,
    pub switches: u32,
}

pub struct Profile(HANDLE);

impl Profile {
    pub fn start() -> io::Result<Self> {
        let mut handle = std::ptr::null_mut();
        let status = unsafe {
            EnableThreadProfiling(
                GetCurrentThread(),
                THREAD_PROFILING_FLAG_DISPATCH,
                0,
                &mut handle,
            )
        };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        Ok(Self(handle))
    }

    pub fn snapshot(&self) -> io::Result<Counters> {
        Ok(Counters {
            switches: self.switches()?,
            cycles: cycles(),
        })
    }

    pub fn switches(&self) -> io::Result<u32> {
        let mut data = PERFORMANCE_DATA {
            Size: size_of::<PERFORMANCE_DATA>() as u16,
            Version: PERFORMANCE_DATA_VERSION as u8,
            ..Default::default()
        };
        let status = unsafe {
            ReadThreadProfilingData(self.0, READ_THREAD_PROFILING_FLAG_DISPATCHING, &mut data)
        };
        if status != 0 {
            return Err(io::Error::from_raw_os_error(status as i32));
        }
        Ok(data.ContextSwitchCount)
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        unsafe {
            DisableThreadProfiling(self.0);
        }
    }
}

pub fn cycles() -> u64 {
    let mut value = 0;
    assert_ne!(
        unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut value) },
        0
    );
    value
}

pub fn cpu() -> u32 {
    unsafe { GetCurrentProcessorNumber() }
}

#[derive(Default)]
pub(crate) struct Sample {
    pub receipt: ipc::timing::Receipt,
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
    pub host_cycles: u64,
    pub prep_switches: u32,
    pub host_switches: u32,
    pub first_cpu: u32,
    pub last_cpu: u32,
    pub refresh: Refresh,
    pub serial: u64,
}

pub(crate) struct Trace {
    pub profile: Profile,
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
            profile: Profile::start()?,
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
            "serial,wake,collected,callbacks,enter,refreshed,updated,published,host_start,host_end,paths,changed,rescan,drain_ns,read_ns,transfer_ns,armed,signals,wakes,parked_breaks,probe,probed,success,prepared,wait,returned,slot,timeouts,peek,checked,ready,first_ns,last_ns,duplicate_writes,host_cycles,read_cycles,prep_switches,host_switches"
        )?;
        for s in self.samples {
            let r = s.refresh;
            let h = s.receipt;
            writeln!(
                out,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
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
                s.prepared,
                h.wait,
                h.returned,
                h.slot,
                h.timeouts,
                h.peek,
                h.checked,
                h.ready,
                r.first_ns,
                r.last_ns,
                r.duplicate_writes,
                s.host_cycles,
                r.read_cycles,
                s.prep_switches,
                s.host_switches
            )?;
        }
        out.flush()
    }
}

#[test]
fn dispatch_counts_follow_real_waits() {
    for _ in 0..2 {
        let profile = Profile::start().unwrap();
        let before = profile.switches().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert!(profile.switches().unwrap().wrapping_sub(before) > 0);
    }
}
