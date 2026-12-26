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
    if let Ok(name) = std::env::var("SPITE_MEASURE_MODULE") {
        unsafe extern "system" {
            fn GetModuleHandleW(name: *const u16) -> isize;
        }
        let wide: Vec<_> = name.encode_utf16().chain([0]).collect();
        let present = unsafe { GetModuleHandleW(wide.as_ptr()) } != 0;
        eprintln!("{entry},{end},{}", u8::from(present));
    } else {
        eprintln!("{entry},{end}");
    }
}
