use super::{permissions, wide};
use std::{
    hash::{BuildHasher, RandomState},
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    sync::atomic::{AtomicU64, Ordering},
};
use windows_sys::Win32::{
    Foundation::{ERROR_ALREADY_EXISTS, GetLastError, INVALID_HANDLE_VALUE, LocalFree},
    System::Memory::{
        CreateFileMappingW, FILE_MAP_READ, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS,
        MapViewOfFile, OpenFileMappingW, PAGE_READWRITE, UnmapViewOfFile,
    },
};

pub(super) const CAP: usize = 4 * 1024 * 1024;
const START: usize = 64;
const PREFIX: &str = r"Local\spitegrep-";

struct Slot {
    id: u64,
    offset: usize,
    capacity: usize,
}

pub(super) struct Region {
    slots: Vec<Slot>,
    next: usize,
    base: MEMORY_MAPPED_VIEW_ADDRESS,
    _handle: OwnedHandle,
    version: u64,
}

impl Region {
    fn map(handle: OwnedHandle, access: u32) -> io::Result<Self> {
        let base = unsafe { MapViewOfFile(handle.as_raw_handle(), access, 0, 0, START + CAP) };
        if base.Value.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            base,
            _handle: handle,
            version: 0,
            slots: vec![],
            next: 0,
        })
    }

    pub(super) fn create() -> io::Result<(Self, String)> {
        let id = RandomState::new().hash_one(std::process::id());
        let name = format!("{PREFIX}{id:016x}");
        let encoded = wide(&name);
        let attrs = permissions()?;
        let handle = unsafe {
            let raw = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                &attrs,
                PAGE_READWRITE,
                0,
                (CAP + START) as u32,
                encoded.as_ptr(),
            );
            let code = GetLastError();
            LocalFree(attrs.lpSecurityDescriptor);
            if raw.is_null() {
                return Err(io::Error::from_raw_os_error(code as i32));
            }
            let handle = OwnedHandle::from_raw_handle(raw);
            if code == ERROR_ALREADY_EXISTS {
                return Err(io::ErrorKind::AlreadyExists.into());
            }
            handle
        };
        Ok((Self::map(handle, FILE_MAP_WRITE)?, name))
    }

    pub(super) fn open(name: &str) -> io::Result<Self> {
        if !name
            .strip_prefix(PREFIX)
            .is_some_and(|id| id.len() == 16 && id.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            return Err(io::Error::other("invalid shared region"));
        }
        let handle = unsafe { OpenFileMappingW(FILE_MAP_READ, 0, wide(name).as_ptr()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Self::map(
            unsafe { OwnedHandle::from_raw_handle(handle) },
            FILE_MAP_READ,
        )
    }

    fn generation(&self) -> &AtomicU64 {
        unsafe { &*self.base.Value.cast::<AtomicU64>() }
    }

    pub(super) fn bytes(&self, offset: usize, len: usize) -> &[u8] {
        assert!(offset <= CAP && len <= CAP - offset);
        unsafe { std::slice::from_raw_parts(self.base.Value.cast::<u8>().add(START + offset), len) }
    }

    pub(super) fn write(&mut self, offset: usize, bytes: &[u8]) {
        assert!(offset <= CAP && bytes.len() <= CAP - offset);
        unsafe {
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                self.base.Value.cast::<u8>().add(START + offset),
                bytes.len(),
            );
        }
    }

    pub(super) fn clear(&mut self) {
        self.slots.clear();
        self.next = 0;
    }

    pub(super) fn patch(&mut self, bytes: &[u8], patch: super::Patch) -> usize {
        let len = bytes.len();
        if let Some(index) = self.slots.iter().position(|s| s.id == patch.id) {
            let slot = &self.slots[index];
            if len <= slot.capacity {
                let offset = slot.offset;
                self.write(offset + patch.range.start, &bytes[patch.range]);
                return offset;
            }
            self.slots.swap_remove(index);
        }
        let capacity = (len + 256).min(CAP).next_multiple_of(256);
        if self.next + capacity > CAP {
            self.clear();
        }
        let offset = self.next;
        self.next += capacity;
        self.slots.push(Slot {
            id: patch.id,
            offset,
            capacity,
        });
        self.write(offset, bytes);
        offset
    }

    pub(super) fn publish(&mut self) {
        self.version = self.version.wrapping_add(1);
        self.generation().store(self.version, Ordering::Release);
    }

    pub(super) fn receive(&mut self, offset: usize, len: usize) -> io::Result<&[u8]> {
        self.version = self.version.wrapping_add(1);
        if offset > CAP
            || len > CAP - offset
            || self.generation().load(Ordering::Acquire) != self.version
        {
            return Err(io::Error::other("invalid shared reply"));
        }
        Ok(self.bytes(offset, len))
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        unsafe {
            UnmapViewOfFile(self.base);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Patch;

    #[test]
    fn slots_survive_patches_and_reset_on_wrap() {
        let (mut owner, name) = Region::create().unwrap();
        let mut client = Region::open(&name).unwrap();
        let mut send = |id, bytes: &[u8], range| {
            let offset = owner.patch(bytes, Patch { id, range });
            owner.publish();
            assert!(client.receive(offset, bytes.len()).unwrap() == bytes);
            offset
        };
        assert_eq!(send(1, b"abcdef", 0..0), 0);
        assert_eq!(send(2, b"ghijkl", 0..0), 512);
        assert_eq!(send(1, b"aBCdef", 1..3), 0);
        assert_eq!(send(2, b"ghi", 3..3), 512);
        assert_eq!(send(1, &[9; 700], 0..700), 1024);
        assert_eq!(send(3, &vec![42; CAP], 0..0), 0);
        assert_eq!(send(2, b"ghi", 0..0), 0);
        assert!(client.receive(0, 3).is_err());
        assert!(client.receive(usize::MAX, 1).is_err());
    }
}
