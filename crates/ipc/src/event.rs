use super::{check, permissions, wide};
use std::{
    fs::File,
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LocalFree, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        Pipes::PeekNamedPipe,
        Threading::{
            CreateEventW, EVENT_MODIFY_STATE, OpenEventW, SYNCHRONIZATION_SYNCHRONIZE, SetEvent,
            WaitForMultipleObjects,
        },
    },
};

struct Event(OwnedHandle);

impl Event {
    fn new(name: &str, owner: bool, send: bool) -> io::Result<Self> {
        let name = wide(name);
        if !owner {
            let rights = if send {
                EVENT_MODIFY_STATE
            } else {
                SYNCHRONIZATION_SYNCHRONIZE
            };
            let h = unsafe { OpenEventW(rights, 0, name.as_ptr()) };
            if h.is_null() {
                return Err(io::Error::last_os_error());
            }
            return Ok(Self(unsafe { OwnedHandle::from_raw_handle(h) }));
        }
        let attrs = permissions()?;
        unsafe {
            let h = CreateEventW(&attrs, 0, 0, name.as_ptr());
            let code = GetLastError();
            LocalFree(attrs.lpSecurityDescriptor);
            if h.is_null() {
                return Err(io::Error::from_raw_os_error(code as i32));
            }
            let handle = OwnedHandle::from_raw_handle(h);
            if code == ERROR_ALREADY_EXISTS {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            Ok(Self(handle))
        }
    }

    fn signal(&self) -> io::Result<()> {
        check(unsafe { SetEvent(self.0.as_raw_handle()) })
    }

    fn wait(&self, pipe: &File, extra: &[OwnedHandle]) -> io::Result<bool> {
        if extra.len() >= 64 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut handles = [null_mut(); 64];
        handles[0] = self.0.as_raw_handle();
        for (dst, src) in handles[1..].iter_mut().zip(extra) {
            *dst = src.as_raw_handle();
        }
        #[cfg(feature = "timing")]
        super::timing::wait();
        loop {
            let result =
                unsafe { WaitForMultipleObjects(1 + extra.len() as u32, handles.as_ptr(), 0, 250) };
            #[cfg(feature = "timing")]
            if result <= extra.len() as u32 {
                super::timing::returned(result);
            }
            match result {
                WAIT_OBJECT_0 => return Ok(false),
                index if index as usize <= extra.len() => return Ok(true),
                WAIT_TIMEOUT => {
                    #[cfg(feature = "timing")]
                    let begin = super::timing::now();
                    check(unsafe {
                        PeekNamedPipe(
                            pipe.as_raw_handle(),
                            null_mut(),
                            0,
                            null_mut(),
                            null_mut(),
                            null_mut(),
                        )
                    })?;
                    #[cfg(feature = "timing")]
                    super::timing::checked(begin);
                }
                _ => return Err(io::Error::last_os_error()),
            }
        }
    }
}

pub(super) struct Pair {
    send: Event,
    receive: Event,
    pub(super) client: bool,
}

impl Pair {
    pub(super) fn new(id: &str, client: bool) -> io::Result<Self> {
        let request = Event::new(&format!("{id}-request"), !client, true)?;
        let answer = Event::new(&format!("{id}-answer"), !client, false)?;
        let (send, receive) = if client {
            (request, answer)
        } else {
            (answer, request)
        };
        Ok(Self {
            send,
            receive,
            client,
        })
    }
    pub(super) fn signal(&self) -> io::Result<()> {
        self.send.signal()
    }
    pub(super) fn wait(&self, pipe: &File) -> io::Result<()> {
        self.receive.wait(pipe, &[]).map(drop)
    }
    pub(super) fn wait_io(&self, pipe: &File, event: &[OwnedHandle]) -> io::Result<bool> {
        self.receive.wait(pipe, event)
    }
}
