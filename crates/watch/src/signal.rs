use super::*;
use windows_sys::Win32::System::{
    IO::DeviceIoControl,
    Ioctl::{
        FSCTL_REQUEST_OPLOCK, OPLOCK_LEVEL_CACHE_READ, REQUEST_OPLOCK_CURRENT_VERSION,
        REQUEST_OPLOCK_INPUT_BUFFER, REQUEST_OPLOCK_INPUT_FLAG_REQUEST,
        REQUEST_OPLOCK_OUTPUT_BUFFER,
    },
    Threading::ResetEvent,
};

struct Slot {
    op: OVERLAPPED,
    input: REQUEST_OPLOCK_INPUT_BUFFER,
    output: REQUEST_OPLOCK_OUTPUT_BUFFER,
}

struct Signal {
    event: OwnedHandle,
    state: Box<UnsafeCell<Slot>>,
    target: Option<(PathBuf, File)>,
    pending: bool,
}

impl Signal {
    fn new() -> io::Result<Self> {
        let raw = unsafe { CreateEventW(null(), 1, 0, null()) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        let event = unsafe { OwnedHandle::from_raw_handle(raw) };
        let state = Box::new(UnsafeCell::new(Slot {
            op: OVERLAPPED::default(),
            input: REQUEST_OPLOCK_INPUT_BUFFER {
                StructureVersion: REQUEST_OPLOCK_CURRENT_VERSION as u16,
                StructureLength: size_of::<REQUEST_OPLOCK_INPUT_BUFFER>() as u16,
                RequestedOplockLevel: OPLOCK_LEVEL_CACHE_READ,
                Flags: REQUEST_OPLOCK_INPUT_FLAG_REQUEST,
            },
            output: REQUEST_OPLOCK_OUTPUT_BUFFER::default(),
        }));
        Ok(Self {
            event,
            state,
            target: None,
            pending: false,
        })
    }
    fn event(&self) -> io::Result<OwnedHandle> {
        self.event.try_clone()
    }
    fn close(&mut self) {
        if self.target.is_none() {
            return;
        }
        if self.pending {
            let file = self.target.as_ref().unwrap().1.as_raw_handle();
            unsafe {
                let op = std::ptr::addr_of_mut!((*self.state.get()).op);
                CancelIoEx(file, op);
                GetOverlappedResult(file, op, &mut 0, 1);
            }
            self.pending = false;
        }
        self.target = None;
        unsafe {
            ResetEvent(self.event.as_raw_handle());
        }
    }
    fn arm(&mut self, dir: &File, name: &Path) -> io::Result<()> {
        if self.target.as_ref().is_none_or(|t| t.0 != name) {
            self.close();
            self.target = Some((name.to_owned(), Watch::open_mode(dir, name, true, true)?));
        }
        if self.pending {
            return Ok(());
        }
        let file = self.target.as_ref().unwrap().1.as_raw_handle();
        let slot = self.state.get_mut();
        slot.op = OVERLAPPED {
            hEvent: self.event.as_raw_handle(),
            ..Default::default()
        };
        slot.output = Default::default();
        let status = unsafe {
            DeviceIoControl(
                file,
                FSCTL_REQUEST_OPLOCK,
                std::ptr::from_ref(&slot.input).cast(),
                size_of_val(&slot.input) as u32,
                std::ptr::from_mut(&mut slot.output).cast(),
                size_of_val(&slot.output) as u32,
                null_mut(),
                &mut slot.op,
            )
        };
        let error = io::Error::last_os_error();
        if status == 0 && error.raw_os_error() == Some(ERROR_IO_PENDING as i32) {
            self.pending = true;
            Ok(())
        } else {
            self.close();
            Err(if status == 0 {
                error
            } else {
                io::Error::other("read notification completed immediately")
            })
        }
    }
    fn collect(&mut self, changes: &mut Changes) -> Option<bool> {
        if !self.pending {
            return None;
        }
        let (name, file) = self.target.as_ref().unwrap();
        let ok = unsafe {
            GetOverlappedResult(
                file.as_raw_handle(),
                std::ptr::addr_of!((*self.state.get()).op),
                &mut 0,
                0,
            )
        };
        if ok == 0 && io::Error::last_os_error().raw_os_error() == Some(ERROR_IO_INCOMPLETE as i32)
        {
            return None;
        }
        self.pending = false;
        changes.paths.insert(name.clone());
        if ok == 0
            || self.state.get_mut().output.Flags
                & windows_sys::Win32::System::Ioctl::REQUEST_OPLOCK_OUTPUT_FLAG_ACK_REQUIRED
                != 0
        {
            self.close();
            Some(false)
        } else {
            unsafe {
                ResetEvent(self.event.as_raw_handle());
            }
            Some(true)
        }
    }
}
impl Drop for Signal {
    fn drop(&mut self) {
        self.close();
    }
}

fn local_ntfs(dir: &File) -> bool {
    use windows_sys::Win32::{
        Storage::FileSystem::{
            GetDriveTypeW, GetFinalPathNameByHandleW, GetVolumeInformationByHandleW,
        },
        System::WindowsProgramming::DRIVE_FIXED,
    };
    let mut path = vec![0u16; 32768];
    let mut fs = [0u16; 32];
    let handle = dir.as_raw_handle();
    unsafe {
        let n = GetFinalPathNameByHandleW(handle, path.as_mut_ptr(), path.len() as u32, 0);
        if n < 7
            || n as usize >= path.len()
            || path[..4] != [92, 92, 63, 92]
            || path[5..7] != [58, 92]
        {
            return false;
        }
        let root = [path[4], 58, 92, 0];
        GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED
            && GetVolumeInformationByHandleW(
                handle,
                null_mut(),
                0,
                null_mut(),
                null_mut(),
                null_mut(),
                fs.as_mut_ptr(),
                fs.len() as u32,
            ) != 0
            && fs[..5] == [78, 84, 70, 83, 0]
    }
}

pub struct ReadSignals {
    dir: File,
    slots: Vec<Signal>,
}

impl ReadSignals {
    pub fn new(watch: &Watch) -> io::Result<Self> {
        if !local_ntfs(&watch.dir) {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "read signals require local fixed NTFS storage",
            ));
        }
        Ok(Self {
            dir: watch.dir.try_clone()?,
            slots: (0..8).map(|_| Signal::new()).collect::<io::Result<_>>()?,
        })
    }
    pub fn events(&self) -> io::Result<Vec<OwnedHandle>> {
        self.slots.iter().map(Signal::event).collect()
    }
    pub fn clear(&mut self) {
        for s in &mut self.slots {
            s.close();
        }
    }
    pub fn arm<'a>(
        &mut self,
        paths: impl IntoIterator<Item = &'a Path>,
        interrupted: &dyn Fn() -> bool,
    ) -> usize {
        let mut paths = paths.into_iter();
        let mut armed = 0;
        for signal in &mut self.slots {
            if interrupted() {
                break;
            }
            if let Some(path) = paths.next() {
                if signal.arm(&self.dir, path).is_ok() {
                    armed += 1;
                }
            } else {
                signal.close();
            }
        }
        armed
    }
    pub fn collect(&mut self, changes: &mut Changes) -> usize {
        self.collect_breaks(changes).0
    }
    pub fn collect_breaks(&mut self, changes: &mut Changes) -> (usize, usize) {
        let mut completed = 0;
        let mut breaks = 0;
        for s in &mut self.slots {
            if let Some(clean) = s.collect(changes) {
                completed += 1;
                breaks += usize::from(clean);
            }
        }
        (completed, breaks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{Duration, Instant};

    #[test]
    fn denial_rearm_and_teardown() {
        let root = std::env::temp_dir().join(format!("sg-notify-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = Path::new("target.txt");
        let file = root.join(path);
        fs::write(&file, b"before").unwrap();
        let watch = Watch::queued(&root, 5).unwrap();
        let mut signals = ReadSignals::new(&watch).unwrap();
        let events = signals.events().unwrap();
        assert_eq!(events.len(), 8);
        let writer = File::options()
            .read(true)
            .share_mode(0)
            .open(&file)
            .unwrap();
        assert_eq!(signals.arm([path], &|| false), 0);
        drop(writer);
        assert_eq!(signals.arm([Path::new("../outside")], &|| false), 0);
        assert_eq!(signals.arm([Path::new("missing")], &|| false), 0);
        assert_eq!(signals.arm([path], &|| true), 0);
        for i in 0..16 {
            assert_eq!(signals.arm([path], &|| false), 1);
            let mut changes = Changes::default();
            assert_eq!(signals.collect(&mut changes), 0);
            fs::write(&file, [i; 6]).unwrap();
            let limit = Instant::now() + Duration::from_secs(3);
            loop {
                let counts = signals.collect_breaks(&mut changes);
                if counts.0 != 0 {
                    assert_eq!(counts, (1, 1));
                    break;
                }
                assert_eq!(counts, (0, 0));
                assert!(Instant::now() < limit);
                std::thread::yield_now();
            }
            assert_eq!(changes.paths, BTreeSet::from([path.to_owned()]));
            assert_eq!(signals.collect(&mut changes), 0);
        }
        for _ in 0..16 {
            assert_eq!(signals.arm([path], &|| false), 1);
            signals.clear();
            assert!(File::options().read(true).share_mode(0).open(&file).is_ok());
        }
        assert_eq!(signals.arm([path], &|| false), 1);
        drop(signals);
        assert!(File::options().read(true).share_mode(0).open(&file).is_ok());
        drop(watch);
        fs::remove_file(file).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
