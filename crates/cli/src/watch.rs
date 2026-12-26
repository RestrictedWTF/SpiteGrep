use std::{
    cell::UnsafeCell,
    collections::BTreeSet,
    ffi::OsString,
    fs::File,
    io,
    os::windows::{
        ffi::OsStringExt,
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{ERROR_IO_PENDING, ERROR_NOTIFY_ENUM_DIR, WAIT_OBJECT_0, WAIT_TIMEOUT},
    Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY,
        FILE_NOTIFY_CHANGE_ATTRIBUTES, FILE_NOTIFY_CHANGE_CREATION, FILE_NOTIFY_CHANGE_DIR_NAME,
        FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
        ReadDirectoryChangesW,
    },
    System::{
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
        Threading::{CreateEventW, ResetEvent, WaitForSingleObject},
    },
};

#[derive(Default)]
pub struct Changes {
    pub paths: BTreeSet<PathBuf>,
    pub structural: BTreeSet<PathBuf>,
    pub lost: bool,
}

impl Changes {
    fn parse(&mut self, mut bytes: &[u8]) -> Option<()> {
        loop {
            let word = |i| Some(u32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?) as usize);
            let next = word(0)?;
            let action = word(4)?;
            let length = word(8)?;
            if length == 0 || length % 2 != 0 || !(1..=5).contains(&action) {
                return None;
            }
            let name = bytes
                .get(12..12 + length)?
                .as_chunks::<2>()
                .0
                .iter()
                .map(|s| u16::from_le_bytes([s[0], s[1]]))
                .collect::<Vec<_>>();
            let path = PathBuf::from(OsString::from_wide(&name));
            if !path
                .components()
                .any(|c| c.as_os_str().as_encoded_bytes().starts_with(b"."))
            {
                if action != 3 {
                    self.structural.insert(path.clone());
                }
                self.paths.insert(path);
            }
            if next == 0 {
                return Some(());
            }
            if next < 12 + length || next % 4 != 0 {
                return None;
            }
            bytes = bytes.get(next..)?;
        }
    }
}

const SIZE: usize = 65536;

pub struct Watch {
    dir: File,
    event: OwnedHandle,
    op: Box<UnsafeCell<OVERLAPPED>>,
    data: Box<UnsafeCell<[u32; SIZE / 4]>>,
    pending: bool,
}

impl Watch {
    pub fn open(root: &Path) -> io::Result<Self> {
        let dir = File::options()
            .access_mode(FILE_LIST_DIRECTORY)
            .share_mode(3)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED)
            .open(root)?;
        let event = unsafe { CreateEventW(null(), 1, 0, null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut watch = Self {
            dir,
            event: unsafe { OwnedHandle::from_raw_handle(event) },
            op: Box::new(UnsafeCell::new(OVERLAPPED::default())),
            data: Box::new(UnsafeCell::new([0; SIZE / 4])),
            pending: false,
        };
        watch.arm()?;
        Ok(watch)
    }

    fn arm(&mut self) -> io::Result<()> {
        let event = self.event.as_raw_handle();
        if unsafe { ResetEvent(event) } == 0 {
            return Err(io::Error::last_os_error());
        }
        *self.op.get_mut() = OVERLAPPED {
            hEvent: event,
            ..Default::default()
        };
        let filter = FILE_NOTIFY_CHANGE_DIR_NAME
            | FILE_NOTIFY_CHANGE_FILE_NAME
            | FILE_NOTIFY_CHANGE_SIZE
            | FILE_NOTIFY_CHANGE_LAST_WRITE
            | FILE_NOTIFY_CHANGE_CREATION
            | FILE_NOTIFY_CHANGE_ATTRIBUTES;
        if unsafe {
            ReadDirectoryChangesW(
                self.dir.as_raw_handle(),
                self.data.get().cast(),
                SIZE as u32,
                1,
                filter,
                null_mut(),
                self.op.get(),
                None,
            )
        } == 0
        {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(ERROR_IO_PENDING as i32) {
                return Err(error);
            }
        }
        self.pending = true;
        Ok(())
    }

    pub fn drain(&mut self, changes: &mut Changes) -> io::Result<()> {
        for _ in 0..64 {
            match unsafe { WaitForSingleObject(self.event.as_raw_handle(), 0) } {
                WAIT_TIMEOUT => return Ok(()),
                WAIT_OBJECT_0 => (),
                _ => return Err(io::Error::last_os_error()),
            }
            let mut used = 0;
            let ok = unsafe {
                GetOverlappedResult(self.dir.as_raw_handle(), self.op.get(), &mut used, 1)
            };
            self.pending = false;
            if ok == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() != Some(ERROR_NOTIFY_ENUM_DIR as i32) {
                    return Err(error);
                }
                changes.lost = true;
            } else if used == 0 || used as usize > SIZE {
                changes.lost = true;
            } else {
                let bytes = unsafe {
                    std::slice::from_raw_parts(self.data.get().cast::<u8>(), used as usize)
                };
                if changes.parse(bytes).is_none() {
                    changes.lost = true;
                }
            }
            self.arm()?;
        }
        changes.lost = true;
        Ok(())
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        if self.pending {
            unsafe {
                CancelIoEx(self.dir.as_raw_handle(), self.op.get());
                GetOverlappedResult(self.dir.as_raw_handle(), self.op.get(), &mut 0, 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn replacement_events() {
        let root = std::env::temp_dir().join(format!("b9-rename-{}", std::process::id()));
        let folder = root.join("Objects");
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("listobject.c");
        let temp = folder.join("listobject.b9-13579.tmp");
        fs::write(&file, b"before").unwrap();
        let mut watch = Watch::open(&root).unwrap();
        fs::write(&temp, b"after!").unwrap();
        fs::rename(&temp, &file).unwrap();
        let mut changes = Changes::default();
        watch.drain(&mut changes).unwrap();

        drop(watch);
        fs::remove_file(&file).unwrap();
        fs::remove_dir(&folder).unwrap();
        fs::remove_dir(&root).unwrap();
        assert!(!changes.structural.is_empty() && !changes.lost);
        assert!(changes.paths.contains(Path::new(r"Objects\listobject.c")));
    }
}
