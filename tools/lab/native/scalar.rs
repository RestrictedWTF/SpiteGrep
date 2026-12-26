#![no_std]

#[unsafe(no_mangle)]
pub unsafe extern "C" fn scalar(data: *const u8, n: i32, _: *mut u64, mode: u32) -> u64 {
    let mut first = 0_u64;
    let mut lines = 0_u64;
    for i in 0..n as usize {
        let x = unsafe { *data.add(i) };
        if mode == 2 {
            first += (x == b'=' && unsafe { *data.add(i + 1) } & 254 == b'8') as u64;
        } else {
            first += (x == b'R') as u64;
            if mode == 1 {
                lines += (x == b'\n') as u64;
            }
        }
    }
    first | (lines << 32)
}
