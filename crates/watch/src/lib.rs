mod signal;
pub use signal::ReadSignals;
use std::{
    cell::UnsafeCell,
    collections::BTreeSet,
    ffi::OsString,
    fs::{File, Metadata},
    io,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, ERROR_NOTIFY_ENUM_DIR},
    Storage::FileSystem::{
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY,
        FILE_NOTIFY_CHANGE_ATTRIBUTES, FILE_NOTIFY_CHANGE_CREATION, FILE_NOTIFY_CHANGE_DIR_NAME,
        FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
        ReadDirectoryChangesW,
    },
    System::{
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
        Threading::CreateEventW,
    },
};

#[derive(Clone, Copy, PartialEq)]
pub struct Stamp {
    pub len: u64,
    created: u64,
    modified: u64,
}

impl Stamp {
    pub fn query(file: &File, rooted: bool) -> io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::{
            Wdk::Storage::FileSystem::{
                FILE_NETWORK_OPEN_INFORMATION, FileNetworkOpenInformation, NtQueryInformationFile,
            },
            Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT},
        };
        if rooted {
            let mut data = FILE_NETWORK_OPEN_INFORMATION::default();
            let mut iosb = Default::default();
            let status = unsafe {
                NtQueryInformationFile(
                    file.as_raw_handle(),
                    &mut iosb,
                    std::ptr::from_mut(&mut data).cast(),
                    size_of_val(&data) as u32,
                    FileNetworkOpenInformation,
                )
            };
            if status == 0
                && iosb.Information >= size_of_val(&data)
                && data.FileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)
                    == 0
                && data.EndOfFile >= 0
            {
                return Ok(Self {
                    len: data.EndOfFile as u64,
                    created: data.CreationTime as u64,
                    modified: data.LastWriteTime as u64,
                });
            }
        }
        let meta = file.metadata()?;
        if !meta.is_file() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(io::Error::other("expected a regular file, use refresh"));
        }
        Ok(Self::from(&meta))
    }
}

impl From<&Metadata> for Stamp {
    fn from(m: &Metadata) -> Self {
        Self {
            len: m.len(),
            created: m.creation_time(),
            modified: m.last_write_time(),
        }
    }
}

#[derive(Default)]
pub struct Changes {
    pub paths: BTreeSet<PathBuf>,
    pub structural: BTreeSet<PathBuf>,
    pub lost: bool,
    #[cfg(feature = "phases")]
    pub duplicate_writes: usize,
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
                .map(|s| u16::from_le_bytes(*s));
            if action == 3
                && self.paths.len() == 1
                && self
                    .paths
                    .first()
                    .unwrap()
                    .as_os_str()
                    .encode_wide()
                    .eq(name.clone())
            {
                #[cfg(feature = "phases")]
                {
                    self.duplicate_writes += 1;
                }
            } else {
                let path = PathBuf::from(OsString::from_wide(&name.collect::<Vec<_>>()));
                if !path
                    .components()
                    .any(|c| c.as_os_str().as_encoded_bytes().starts_with(b"."))
                {
                    if action != 3 {
                        self.structural.insert(path.clone());
                    }
                    self.paths.insert(path);
                }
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
    requests: Vec<Request>,
}

struct Request {
    event: OwnedHandle,
    op: Box<UnsafeCell<OVERLAPPED>>,
    data: Box<UnsafeCell<[u32; SIZE / 4]>>,
    pending: bool,
}

impl Request {
    fn new() -> io::Result<Self> {
        let event = unsafe { CreateEventW(null(), 1, 0, null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            event: unsafe { OwnedHandle::from_raw_handle(event) },
            op: Box::new(UnsafeCell::new(OVERLAPPED::default())),
            data: Box::new(UnsafeCell::new([0; SIZE / 4])),
            pending: false,
        })
    }
    fn arm(&mut self, dir: &File) -> io::Result<()> {
        let event = self.event.as_raw_handle();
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
                dir.as_raw_handle(),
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

    fn poll(&mut self, dir: &File, changes: &mut Changes) -> io::Result<bool> {
        let mut used = 0;
        let ok = unsafe { GetOverlappedResult(dir.as_raw_handle(), self.op.get(), &mut used, 0) };
        let error = (ok == 0).then(io::Error::last_os_error);
        if error.as_ref().and_then(io::Error::raw_os_error) == Some(ERROR_IO_INCOMPLETE as i32) {
            return Ok(false);
        }
        self.pending = false;
        if let Some(error) = error {
            if error.raw_os_error() != Some(ERROR_NOTIFY_ENUM_DIR as i32) {
                return Err(error);
            }
            changes.lost = true;
        } else if used == 0 || used as usize > SIZE {
            changes.lost = true;
        } else {
            let bytes =
                unsafe { std::slice::from_raw_parts(self.data.get().cast::<u8>(), used as usize) };
            if changes.parse(bytes).is_none() {
                changes.lost = true;
            }
        }

        Ok(true)
    }
}

impl Watch {
    pub fn open(root: &Path) -> io::Result<Self> {
        Self::queued(root, 1)
    }
    pub fn queued(root: &Path, depth: usize) -> io::Result<Self> {
        let dir = File::options()
            .access_mode(FILE_LIST_DIRECTORY)
            .share_mode(3)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED)
            .open(root)?;
        let mut watch = Self {
            dir,
            requests: Vec::with_capacity(depth),
        };
        for _ in 0..depth {
            watch.requests.push(Request::new()?);
        }
        watch.fill()?;
        Ok(watch)
    }
    pub fn events(&self) -> io::Result<Vec<OwnedHandle>> {
        self.requests.iter().map(|r| r.event.try_clone()).collect()
    }

    pub fn needs_refill(&self) -> bool {
        self.requests.iter().any(|r| !r.pending)
    }
    pub fn open_relative(&self, relative: &Path) -> io::Result<File> {
        self.open_file(relative, false)
    }

    pub fn open_file(&self, relative: &Path, shared: bool) -> io::Result<File> {
        Self::open_mode(&self.dir, relative, shared, false)
    }
    fn open_mode(
        dir: &File,
        relative: &Path,
        shared: bool,
        asynchronous: bool,
    ) -> io::Result<File> {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::{
            Wdk::{
                Foundation::OBJECT_ATTRIBUTES,
                Storage::FileSystem::{
                    FILE_NON_DIRECTORY_FILE, FILE_OPEN, FILE_SYNCHRONOUS_IO_NONALERT, NtCreateFile,
                },
            },
            Win32::{
                Foundation::{OBJ_DONT_REPARSE, RtlNtStatusToDosError, UNICODE_STRING},
                Storage::FileSystem::{
                    FILE_GENERIC_READ, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
                },
            },
        };
        let mut path = Vec::new();
        for component in relative.components() {
            let std::path::Component::Normal(part) = component else {
                return Err(io::ErrorKind::InvalidInput.into());
            };
            if !path.is_empty() {
                path.push(92);
            }
            path.extend(part.encode_wide());
        }
        if path.is_empty() || path.contains(&0) || path.contains(&58) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let len = u16::try_from(size_of_val(path.as_slice())).map_err(io::Error::other)?;
        let name = UNICODE_STRING {
            Length: len,
            MaximumLength: len,
            Buffer: path.as_mut_ptr(),
        };
        let attrs = OBJECT_ATTRIBUTES {
            Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
            RootDirectory: dir.as_raw_handle(),
            ObjectName: &name,
            Attributes: OBJ_DONT_REPARSE,
            ..Default::default()
        };
        let mut raw = null_mut();
        let status = unsafe {
            NtCreateFile(
                &mut raw,
                FILE_GENERIC_READ,
                &attrs,
                &mut Default::default(),
                null(),
                0,
                if shared {
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
                } else {
                    FILE_SHARE_READ
                },
                FILE_OPEN,
                FILE_NON_DIRECTORY_FILE
                    | if asynchronous {
                        0
                    } else {
                        FILE_SYNCHRONOUS_IO_NONALERT
                    },
                null(),
                0,
            )
        };
        if status < 0 {
            return Err(io::Error::from_raw_os_error(
                unsafe { RtlNtStatusToDosError(status) } as i32,
            ));
        }
        Ok(unsafe { File::from_raw_handle(raw) })
    }

    pub fn fill(&mut self) -> io::Result<()> {
        for r in &mut self.requests {
            if !r.pending {
                r.arm(&self.dir)?;
            }
        }
        Ok(())
    }
    pub fn drain(&mut self, changes: &mut Changes) -> io::Result<()> {
        self.fill()?;
        self.collect(changes)
    }
    pub fn collect(&mut self, changes: &mut Changes) -> io::Result<()> {
        for _ in 0..64 {
            let mut active = 0;
            for r in &mut self.requests {
                if r.pending && !r.poll(&self.dir, changes)? {
                    active += 1;
                }
            }
            if active > 0 {
                return Ok(());
            }
            self.fill()?;
        }
        changes.lost = true;
        Ok(())
    }
}
impl Drop for Watch {
    fn drop(&mut self) {
        for r in &mut self.requests {
            if r.pending {
                unsafe {
                    CancelIoEx(self.dir.as_raw_handle(), r.op.get());
                    GetOverlappedResult(self.dir.as_raw_handle(), r.op.get(), &mut 0, 1);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn record(action: u32, name: &[u16]) -> Vec<u8> {
        [0, action, name.len() as u32 * 2]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .chain(name.iter().copied().flat_map(u16::to_le_bytes))
            .collect()
    }

    #[test]
    fn duplicate_writes_preserve_structural_events() {
        for name in [
            r"src\file.txt".encode_utf16().collect::<Vec<_>>(),
            r"lib\résumé-🦀".encode_utf16().collect(),
            vec![0x61, 0xd800, 0x62],
        ] {
            let path = PathBuf::from(OsString::from_wide(&name));
            for action in [1, 2, 4, 5] {
                let mut changes = Changes::default();
                changes.paths.insert(path.clone());
                let mut bytes = record(3, &name);
                let next = bytes.len().next_multiple_of(4);
                bytes.resize(next, 0);
                bytes[..4].copy_from_slice(&(next as u32).to_le_bytes());
                bytes.extend(record(action, &name));
                changes.parse(&bytes).unwrap();
                changes.parse(&record(3, &name)).unwrap();
                assert_eq!(changes.paths.len(), 1);
                assert!(changes.structural.contains(&path));
                #[cfg(feature = "phases")]
                assert_eq!(changes.duplicate_writes, 2);
            }
        }
    }

    #[test]
    fn exact_duplicates_still_validate_the_chain() {
        let mut changes = Changes::default();
        let name = [65, 66];
        changes.parse(&record(3, &name)).unwrap();
        for next in [4_u32, 16, 19, 32] {
            let mut bad = record(3, &name);
            bad[..4].copy_from_slice(&next.to_le_bytes());
            assert!(changes.parse(&bad).is_none());
        }
        assert!(changes.parse(&record(6, &name)).is_none());
        changes.parse(&record(3, &[65])).unwrap();
        changes.parse(&record(3, &[65, 66, 67])).unwrap();
        changes.parse(&record(3, &[65, 0x142])).unwrap();
        assert_eq!(changes.paths.len(), 4);
        assert!(changes.structural.is_empty());
    }

    #[test]
    fn relative_reads_are_guarded() {
        let root = std::env::temp_dir().join(format!("b12-read-{}", std::process::id()));
        let folder = root.join("nested");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("é.txt");
        fs::write(&path, b"text").unwrap();
        let watch = Watch::open(&root).unwrap();
        for name in ["", r"..\other", r"C:\other", r"nested\é.txt:alt"] {
            assert!(watch.open_relative(Path::new(name)).is_err());
        }
        let file = watch.open_relative(Path::new("nested/é.txt")).unwrap();
        assert!(File::options().write(true).open(&path).is_err());
        drop(file);
        let link = root.join("link");
        match std::os::windows::fs::symlink_dir(&folder, &link) {
            Ok(()) => {
                let result = watch.open_relative(Path::new("link/é.txt"));
                fs::remove_dir(&link).unwrap();
                assert!(result.is_err());
            }
            Err(e) if e.raw_os_error() == Some(1314) => (),
            Err(e) => panic!("{e}"),
        }
        drop(watch);
        fs::remove_file(path).unwrap();
        fs::remove_dir(folder).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn queued_notifications_survive_bursts_and_deferred_refill() {
        let root = std::env::temp_dir().join(format!("b17-queue-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut watch = Watch::queued(&root, 5).unwrap();
        let names = (0..12)
            .map(|i| PathBuf::from(format!("file-{i}")))
            .collect::<BTreeSet<_>>();
        for round in 0..8 {
            for name in &names {
                fs::write(root.join(name), [round]).unwrap();
            }
            let mut changes = Changes::default();
            watch.drain(&mut changes).unwrap();
            assert!(!changes.lost);
            assert_eq!(changes.paths, names);
            if round % 2 == 0 {
                watch.fill().unwrap();
            }
        }
        for name in &names {
            fs::remove_file(root.join(name)).unwrap();
        }
        let mut changes = Changes::default();
        watch.drain(&mut changes).unwrap();
        assert_eq!(changes.structural, names);
        drop(watch);
        fs::remove_dir(root).unwrap();
    }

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
