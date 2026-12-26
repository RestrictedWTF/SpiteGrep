use spitegrep::{Options, Searcher};
use std::{
    ffi::{CStr, c_char},
    io,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

struct Session {
    search: Searcher,
    bytes: Vec<u8>,
    poisoned: bool,
}

#[repr(C)]
#[derive(Default)]
struct Reply {
    matches: u64,
    data: *const u8,
    len: usize,
}

#[repr(C)]
struct Error {
    text: [u8; 512],
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid argument or UTF-8")
}

unsafe fn input<'a>(p: *const c_char) -> io::Result<&'a str> {
    if p.is_null() {
        return Err(invalid());
    }
    unsafe { CStr::from_ptr(p) }.to_str().map_err(|_| invalid())
}

fn boundary(error: *mut Error, body: impl FnOnce() -> io::Result<()>) -> i32 {
    let result = catch_unwind(AssertUnwindSafe(|| {
        body().map_err(|e| {
            let status = if e.kind() == io::ErrorKind::InvalidInput {
                1
            } else {
                2
            };
            (status, e.to_string())
        })
    }));
    let (status, msg) = match &result {
        Ok(Ok(())) => (0, ""),
        Ok(Err((code, msg))) => (*code, msg.as_str()),
        Err(_) => (3, "search panicked, close the session"),
    };
    if !error.is_null() {
        let mut text = [0; 512];
        let n = msg.floor_char_boundary(511.min(msg.len()));
        text[..n].copy_from_slice(&msg.as_bytes()[..n]);
        unsafe { error.write(Error { text }) };
    }
    status
}

#[unsafe(no_mangle)]
extern "C" fn sg_abi_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sg_open(
    root: *const c_char,
    workers: u32,
    cache_bytes: usize,
    out: *mut *mut Session,
    error: *mut Error,
) -> i32 {
    boundary(error, || {
        if out.is_null() {
            return Err(invalid());
        }
        unsafe { out.write(ptr::null_mut()) };
        let path = std::path::absolute(unsafe { input(root) }?)?;
        let mut options = Options::default();
        options.workers = workers as usize;
        options.cache_bytes = cache_bytes;
        let search = Searcher::with_options(path, options)?;
        let session = Box::new(Session {
            search,
            bytes: Vec::new(),
            poisoned: false,
        });
        unsafe { out.write(Box::into_raw(session)) };
        Ok(())
    })
}

unsafe fn access(
    p: *mut Session,
    f: impl FnOnce(&mut Session) -> io::Result<()>,
) -> io::Result<()> {
    let s = unsafe { p.as_mut() }.ok_or_else(invalid)?;
    if s.poisoned {
        return Err(io::Error::other("close poisoned session"));
    }
    s.poisoned = true;
    let r = f(s);
    s.poisoned = false;
    r
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sg_search(
    session: *mut Session,
    pattern: *const c_char,
    mode: u32,
    out: *mut Reply,
    error: *mut Error,
) -> i32 {
    boundary(error, || {
        if out.is_null() {
            return Err(invalid());
        }
        unsafe { out.write(Reply::default()) };
        let pattern = unsafe { input(pattern) }?;
        let query = |s: &mut Session| {
            let mut result = Reply::default();
            match mode {
                0 => result.matches = s.search.count(pattern)?,
                1 => {
                    result.matches = s.search.lines_into(pattern, &mut s.bytes)?;
                    if !s.bytes.is_empty() {
                        result.data = s.bytes.as_ptr();
                        result.len = s.bytes.len();
                    }
                }
                _ => return Err(invalid()),
            }
            unsafe { out.write(result) };
            Ok(())
        };
        unsafe { access(session, query) }
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sg_refresh(session: *mut Session, error: *mut Error) -> i32 {
    boundary(error, || unsafe { access(session, |s| s.search.refresh()) })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sg_close(session: *mut Session) {
    if !session.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| drop(unsafe { Box::from_raw(session) })));
    }
}

#[repr(C)]
#[derive(Default)]
struct Bytes {
    data: *mut u8,
    len: usize,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sg_search_path(
    path: *const c_char,
    pattern: *const c_char,
    glob: *const c_char,
    flags: u32,
    workers: u32,
    out: *mut Bytes,
    error: *mut Error,
) -> i32 {
    boundary(error, || {
        if out.is_null() {
            return Err(invalid());
        }
        unsafe { out.write(Bytes::default()) };
        if flags & !127 != 0 || workers > 64 {
            return Err(invalid());
        }
        let path = unsafe { input(path) }?;
        let pattern = unsafe { input(pattern) }?;
        let mut options = spitegrep::PathOptions::default();
        options.workers = workers as usize;
        options.count = flags & 1 != 0;
        options.ignore_case = flags & 2 != 0;
        options.fixed = flags & 4 != 0;
        options.numbered = flags & 8 != 0;
        options.hidden = flags & 16 != 0;
        options.no_ignore = flags & 32 != 0;
        options.text = flags & 64 != 0;
        if !glob.is_null() {
            options.globs.push(unsafe { input(glob) }?.to_owned());
        }
        let mut buf = Vec::new();
        options.search(path, pattern, &mut buf)?;
        if !buf.is_empty() {
            let len = buf.len();
            let data = Box::into_raw(buf.into_boxed_slice()).cast::<u8>();
            unsafe { out.write(Bytes { data, len }) };
        }
        Ok(())
    })
}

#[unsafe(no_mangle)]
unsafe extern "C" fn sg_bytes_free(out: *mut Bytes) {
    if let Some(bytes) = unsafe { out.as_mut() } {
        let bytes = std::mem::take(bytes);
        if !bytes.data.is_null() {
            let p = ptr::slice_from_raw_parts_mut(bytes.data, bytes.len);
            drop(unsafe { Box::from_raw(p) });
        }
    }
}
