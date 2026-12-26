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
    len: usize,
}

pub(super) struct Region {
    slots: Vec<Slot>,
    next: usize,
    mapping: Mapping,
    version: u64,
}

pub(super) struct Mapping {
    pub(super) base: MEMORY_MAPPED_VIEW_ADDRESS,
    _handle: OwnedHandle,
}

impl Mapping {
    fn map(handle: OwnedHandle, access: u32, size: usize) -> io::Result<Self> {
        let base = unsafe { MapViewOfFile(handle.as_raw_handle(), access, 0, 0, size) };
        if base.Value.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            base,
            _handle: handle,
        })
    }

    pub(super) fn create(name: &str, size: usize) -> io::Result<Self> {
        let encoded = wide(name);
        let attrs = permissions()?;
        let handle = unsafe {
            let raw = CreateFileMappingW(
                INVALID_HANDLE_VALUE,
                &attrs,
                PAGE_READWRITE,
                0,
                size as u32,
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
        Self::map(handle, FILE_MAP_WRITE, size)
    }

    pub(super) fn open(name: &str, access: u32, size: usize) -> io::Result<Self> {
        let handle = unsafe { OpenFileMappingW(access, 0, wide(name).as_ptr()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        Self::map(
            unsafe { OwnedHandle::from_raw_handle(handle) },
            access,
            size,
        )
    }
}

impl Region {
    fn new(mapping: Mapping) -> Self {
        Self {
            mapping,
            version: 0,
            slots: vec![],
            next: 0,
        }
    }
    pub(super) fn create() -> io::Result<(Self, String)> {
        let id = RandomState::new().hash_one(std::process::id());
        let name = format!("{PREFIX}{id:016x}");
        Ok((Self::new(Mapping::create(&name, START + CAP)?), name))
    }

    pub(super) fn open(name: &str) -> io::Result<Self> {
        if !name
            .strip_prefix(PREFIX)
            .is_some_and(|id| id.len() == 16 && id.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            return Err(io::Error::other("invalid shared region"));
        }
        Ok(Self::new(Mapping::open(name, FILE_MAP_READ, START + CAP)?))
    }

    fn generation(&self) -> &AtomicU64 {
        unsafe { &*self.mapping.base.Value.cast::<AtomicU64>() }
    }

    pub(super) fn bytes(&self, offset: usize, len: usize) -> &[u8] {
        assert!(offset <= CAP && len <= CAP - offset);
        unsafe {
            std::slice::from_raw_parts(
                self.mapping.base.Value.cast::<u8>().add(START + offset),
                len,
            )
        }
    }

    pub(super) fn write(&mut self, offset: usize, bytes: &[u8]) {
        assert!(offset <= CAP && bytes.len() <= CAP - offset);
        unsafe {
            std::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                self.mapping.base.Value.cast::<u8>().add(START + offset),
                bytes.len(),
            );
        }
    }

    pub(super) fn prefetch(&self) {
        #[cfg(target_arch = "x86_64")]
        {
            use std::arch::x86_64::*;
            let mut budget = 768 * 1024;
            for slot in self.slots.iter().rev().take(8) {
                let len = slot.len.min(budget);
                for part in self.bytes(slot.offset, len).chunks(64) {
                    unsafe {
                        _mm_prefetch::<_MM_HINT_T0>(part.as_ptr().cast());
                    }
                }
                budget -= len;
                if budget == 0 {
                    break;
                }
            }
        }
    }

    pub(super) fn clear(&mut self) {
        self.slots.clear();
        self.next = 0;
    }

    pub(super) fn patch(
        &mut self,
        bytes: &[u8],
        patch: &super::Patch,
        split: bool,
    ) -> (usize, usize) {
        let gap = if split { 0..0 } else { patch.gap.clone() };
        let len = bytes.len() - gap.len();
        if let Some(index) = self.slots.iter().position(|s| s.id == patch.id) {
            let slot = &mut self.slots[index];
            if len <= slot.capacity {
                let offset = slot.offset;
                let old = std::mem::replace(&mut slot.len, len);
                let logical = |i: usize| {
                    if i >= gap.end {
                        i - gap.len()
                    } else {
                        i.min(gap.start)
                    }
                };
                let start = logical(patch.range.start);
                let end = if old == len || split {
                    logical(patch.range.end)
                } else {
                    len
                };
                if start < gap.start {
                    self.write(offset + start, &bytes[start..end.min(gap.start)]);
                }
                if end > gap.start {
                    let at = start.max(gap.start);
                    self.write(offset + at, &bytes[at + gap.len()..end + gap.len()]);
                }
                return (offset, len);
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
            len,
        });
        self.write(offset, &bytes[..gap.start]);
        self.write(offset + gap.start, &bytes[gap.end..]);
        (offset, len)
    }

    fn split(&self) -> &AtomicU64 {
        unsafe { &*self.mapping.base.Value.cast::<AtomicU64>().add(1) }
    }
    pub(super) fn set_gap(&mut self, gap: std::ops::Range<usize>) {
        self.split().store(
            ((gap.start as u64) << 32) | gap.end as u64,
            Ordering::Release,
        );
    }
    pub(super) fn gap(&self, len: usize) -> io::Result<std::ops::Range<usize>> {
        let word = self.split().load(Ordering::Acquire);
        let gap = (word >> 32) as usize..word as u32 as usize;
        if gap.start > gap.end || gap.end > len {
            return Err(io::Error::other("invalid result gap"));
        }
        Ok(gap)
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

impl Drop for Mapping {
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
            let offset = owner
                .patch(
                    bytes,
                    &Patch {
                        id,
                        range,
                        gap: 0..0,
                    },
                    false,
                )
                .0;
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
