use std::{cell::Cell, sync::OnceLock};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryPerformanceCounter(ticks: *mut i64) -> i32;
    fn QueryPerformanceFrequency(hz: *mut i64) -> i32;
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

#[derive(Clone, Copy, Default)]
pub struct Submission {
    pub begin: u64,
    pub end: u64,
    pub sleeping: bool,
    pub sent: u64,
    pub prepared: u64,
    pub observed: u64,
    pub parked: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Receipt {
    pub wait: u64,
    pub returned: u64,
    pub slot: u32,
    pub timeouts: u32,
    pub peek: u64,
    pub checked: u64,
    pub ready: u64,
}

thread_local! {
    static CLIENT: Cell<Submission> = Cell::default();
    static HOST: Cell<Receipt> = Cell::default();
}

pub fn submission() -> Submission {
    CLIENT.get()
}

pub fn receipt() -> Receipt {
    HOST.get()
}

pub(super) fn submitted(begin: u64, end: u64, sleeping: bool) {
    CLIENT.set(Submission {
        begin,
        end,
        sleeping,
        sent: now(),
        ..Default::default()
    });
}

pub(super) fn observed(prepared: u64, parked: bool) {
    let mut record = submission();
    record.prepared = prepared;
    record.observed = now();
    record.parked = parked;
    CLIENT.set(record);
}

pub(super) fn reset() {
    HOST.set(Receipt::default());
}

pub(super) fn wait() {
    let mut record = receipt();
    if record.wait == 0 {
        record.wait = now();
        HOST.set(record);
    }
}

pub(super) fn returned(slot: u32) {
    let mut record = receipt();
    record.returned = now();
    record.slot = slot;
    HOST.set(record);
}

pub(super) fn checked(peek: u64) {
    let mut record = receipt();
    record.timeouts += 1;
    record.peek = peek;
    record.checked = now();
    HOST.set(record);
}

pub(super) fn ready() {
    let mut record = receipt();
    record.ready = now();
    HOST.set(record);
}
