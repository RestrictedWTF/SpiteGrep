#[allow(dead_code)]
mod command {
    include!("../src/main.rs");

    pub fn invoke() {
        assert!(run().unwrap());
    }
}

fn stamp() -> i64 {
    unsafe extern "system" {
        fn QueryPerformanceCounter(t: &mut i64) -> i32;
    }
    let mut ticks = 0;
    assert_ne!(unsafe { QueryPerformanceCounter(&mut ticks) }, 0);
    ticks
}

fn main() {
    let entry = stamp();
    command::invoke();
    let end = stamp();
    eprintln!("{entry},{end}");
}
