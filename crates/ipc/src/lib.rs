use std::{
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    os::windows::{
        fs::OpenOptionsExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{
        ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE, LocalFree,
    },
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SDDL_REVISION_1,
        },
        GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
    },
    Storage::FileSystem::{
        FILE_FLAG_FIRST_PIPE_INSTANCE, FlushFileBuffers, PIPE_ACCESS_DUPLEX,
        SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
    },
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_REJECT_REMOTE_CLIENTS,
            WaitNamedPipeW,
        },
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
};

const LIMIT: usize = 1024 * 1024;

fn path(name: &str) -> io::Result<String> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(io::Error::other(
            "service name must be 1..64 ASCII letters, digits, underscores or dashes",
        ));
    }
    Ok(format!(r"\\.\pipe\spitegrep-{name}"))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

fn permissions() -> io::Result<SECURITY_ATTRIBUTES> {
    unsafe {
        let mut token = null_mut();
        check(OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_QUERY,
            &mut token,
        ))?;
        let token = OwnedHandle::from_raw_handle(token);
        let mut data = [0usize; 64];
        let mut len = 0;
        check(GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            data.as_mut_ptr().cast(),
            size_of_val(&data) as u32,
            &mut len,
        ))?;
        let user = &*data.as_ptr().cast::<TOKEN_USER>();
        let mut sid = null_mut();
        check(ConvertSidToStringSidW(user.User.Sid, &mut sid))?;
        let mut acl = Vec::from_iter("D:P(A;;GA;;;".encode_utf16());
        let mut p = sid;
        while *p != 0 {
            acl.push(*p);
            p = p.add(1);
        }
        LocalFree(sid.cast());
        acl.extend(")".encode_utf16().chain([0]));
        let mut descriptor = null_mut();
        check(ConvertStringSecurityDescriptorToSecurityDescriptorW(
            acl.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        ))?;
        Ok(SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        })
    }
}

pub struct Listener(File);

impl Listener {
    pub fn bind(name: &str) -> io::Result<Self> {
        let name = wide(&path(name)?);
        let attrs = permissions()?;
        unsafe {
            let handle = CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_REJECT_REMOTE_CLIENTS,
                1,
                128 * 1024,
                8192,
                5000,
                &attrs,
            );
            let err = io::Error::last_os_error();
            LocalFree(attrs.lpSecurityDescriptor);
            if handle == INVALID_HANDLE_VALUE {
                return Err(err);
            }
            Ok(Self(File::from_raw_handle(handle)))
        }
    }

    pub fn run(
        &self,
        mut handle: impl FnMut(&str, &mut BufWriter<&File>) -> io::Result<()>,
    ) -> io::Result<()> {
        let raw = self.0.as_raw_handle();
        loop {
            if let Err(e) = check(unsafe { ConnectNamedPipe(raw, null_mut()) }) {
                match e.raw_os_error().map(|n| n as u32) {
                    Some(ERROR_PIPE_CONNECTED) => (),
                    Some(ERROR_NO_DATA) => {
                        unsafe {
                            DisconnectNamedPipe(raw);
                        }
                        continue;
                    }
                    _ => return Err(e),
                }
            }
            let mut line = String::new();
            let mut out = BufWriter::with_capacity(128 * 1024, &self.0);
            let read = BufReader::new((&self.0).take((LIMIT + 1) as u64)).read_line(&mut line);
            let request = line
                .strip_suffix('\n')
                .filter(|s| read.is_ok() && s.len() <= LIMIT && !s.contains('\r'));
            let stop = request == Some("stop");
            let response = match request {
                Some("stop") => writeln!(out, "ok\t0"),
                Some(s) => handle(s, &mut out),
                None => writeln!(out, "error\tinvalid request"),
            };
            if response.is_ok() && out.flush().is_ok() {
                unsafe {
                    FlushFileBuffers(raw);
                }
            }
            drop(out);
            unsafe {
                DisconnectNamedPipe(raw);
            }
            if stop {
                return Ok(());
            }
        }
    }
}

fn connect(name: &str) -> io::Result<File> {
    let name = path(name)?;
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        match File::options()
            .read(true)
            .write(true)
            .security_qos_flags(SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION)
            .open(&name)
        {
            Ok(file) => return Ok(file),
            Err(e)
                if e.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) && Instant::now() < until =>
            {
                check(unsafe { WaitNamedPipeW(wide(&name).as_ptr(), 5000) })?;
            }
            Err(e) => return Err(e),
        }
    }
}

pub fn request(name: &str, query: &str, mut out: impl Write) -> io::Result<u64> {
    if query.len() > LIMIT || query.contains(['\n', '\r']) {
        return Err(io::Error::other("invalid request line"));
    }
    let mut file = connect(name)?;
    file.write_all(format!("{query}\n").as_bytes())?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut header = String::new();
    loop {
        header.clear();
        reader.read_line(&mut header)?;
        let (key, value) = header
            .strip_suffix('\n')
            .and_then(|s| s.split_once('\t'))
            .ok_or_else(|| io::Error::other("incomplete reply"))?;
        if key == "error" {
            return Err(io::Error::other(value.to_string()));
        }
        let n = value.parse::<u64>().map_err(io::Error::other)?;
        match key {
            "ok" => return Ok(n),
            "data" if (1..=131072).contains(&n) => {
                let mut left = n as usize;
                while left > 0 {
                    let bytes = reader.fill_buf()?;
                    if bytes.is_empty() {
                        return Err(io::ErrorKind::UnexpectedEof.into());
                    }
                    let len = bytes.len().min(left);
                    out.write_all(&bytes[..len])?;
                    reader.consume(len);
                    left -= len;
                }
            }
            _ => return Err(io::Error::other("invalid reply")),
        }
    }
}
