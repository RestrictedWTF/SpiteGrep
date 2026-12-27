mod lines;
pub use lines::{CompletedCopy, CompletedWindow, Lines, PendingCopy, PendingWindow};
mod edit;
pub use edit::{Edit, edit_lines, parse_edits};
mod event;
mod mailbox;
#[cfg(feature = "timing")]
pub mod timing;
use mailbox::Mailbox;
mod shared;
use shared::{CAP, Region};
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

pub struct Patch {
    pub id: u64,
    pub gap: std::ops::Range<usize>,
    pub range: std::ops::Range<usize>,
}

pub fn slices<'a>(bytes: &'a [u8], patch: Option<&Patch>) -> [&'a [u8]; 2] {
    match patch {
        Some(p) if !p.gap.is_empty() => [&bytes[..p.gap.start], &bytes[p.gap.end..]],
        _ => [bytes, &[]],
    }
}

pub type Sink<'a> = dyn FnMut(&[u8], Option<Patch>) -> io::Result<()> + 'a;
pub struct Listener(File, bool);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dispatch<'a> {
    Poll,
    Wake,
    Request(&'a str),
}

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
            Ok(Self(File::from_raw_handle(handle), false))
        }
    }

    pub fn poll_during_overlap(mut self) -> Self {
        self.1 = true;
        self
    }

    pub fn run(
        &self,
        mut handle: impl FnMut(&str, &mut Sink<'_>) -> io::Result<u64>,
    ) -> io::Result<()> {
        self.run_watched(None, |query, out| handle(query.unwrap(), out))
    }

    pub fn run_watched(
        &self,
        event: Option<OwnedHandle>,
        handle: impl FnMut(Option<&str>, &mut Sink<'_>) -> io::Result<u64>,
    ) -> io::Result<()> {
        self.run_events(event.into_iter().collect(), handle)
    }

    pub fn run_events(
        &self,
        event: Vec<OwnedHandle>,
        mut handle: impl FnMut(Option<&str>, &mut Sink<'_>) -> io::Result<u64>,
    ) -> io::Result<()> {
        self.run_interruptible(event, |query, _, out| handle(query, out))
    }

    pub fn run_interruptible(
        &self,
        event: Vec<OwnedHandle>,
        mut handle: impl FnMut(Option<&str>, &dyn Fn() -> bool, &mut Sink<'_>) -> io::Result<u64>,
    ) -> io::Result<()> {
        self.run_dispatch(event, |dispatch, interrupted, out| {
            let query = match dispatch {
                Dispatch::Request(query) => Some(query),
                Dispatch::Poll | Dispatch::Wake => None,
            };
            handle(query, interrupted, out)
        })
    }

    pub fn run_dispatch(
        &self,
        mut event: Vec<OwnedHandle>,
        mut handle: impl FnMut(Dispatch<'_>, &dyn Fn() -> bool, &mut Sink<'_>) -> io::Result<u64>,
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
            let mut reader = BufReader::new(&self.0);
            let mut out = BufWriter::with_capacity(128 * 1024, &self.0);
            let mut line = String::new();
            let mut region: Option<Region> = None;
            let mut stop = false;
            let mut persistent = false;
            let mut split = false;
            let mut mailbox: Option<Mailbox> = None;
            while let Ok(true) = match &mailbox {
                Some(ctrl) => ctrl.next(&mut reader, &mut line, &mut event, self.1, |dispatch| {
                    let activity =
                        handle(dispatch, &|| ctrl.interrupted(), &mut |_, _| Ok(())).ok()?;
                    if activity != 0
                        && split
                        && let Some(view) = &region
                    {
                        view.prefetch();
                    }
                    Some(activity != 0)
                }),
                None => read_line(&mut reader, &mut line, LIMIT),
            } {
                if !persistent
                    && matches!(
                        line.as_str(),
                        "shared-v1"
                            | "stream-v1"
                            | "mailbox-v1"
                            | "park-v1"
                            | "adaptive-v1"
                            | "split-v1"
                            | "burst-v1"
                            | "overlap-v1"
                    )
                {
                    split = line == "split-v1";
                    let hello = if line != "stream-v1" {
                        match Region::create() {
                            Ok((view, id)) => {
                                if matches!(
                                    line.as_str(),
                                    "mailbox-v1"
                                        | "park-v1"
                                        | "adaptive-v1"
                                        | "split-v1"
                                        | "burst-v1"
                                        | "overlap-v1"
                                ) {
                                    let Ok(ctrl) = Mailbox::create(&id, &line) else {
                                        break;
                                    };
                                    mailbox = Some(ctrl);
                                }
                                region = Some(view);
                                writeln!(out, "map\t{id}")
                            }
                            Err(_) => {
                                let _ = writeln!(out, "error\tmapping unavailable");
                                break;
                            }
                        }
                    } else {
                        writeln!(out, "stream-v1")
                    };
                    if hello.and_then(|_| out.flush()).is_err() {
                        break;
                    }
                    persistent = true;
                    continue;
                }
                if !persistent && line == "stop" {
                    stop = true;
                    let _ = writeln!(out, "ok\t0");
                    break;
                }
                let mut len = 0;
                let mut mapped = region.as_mut();
                let mut offset = 0;
                let mut patched = false;
                let mut gap = 0..0;
                let result = handle(Dispatch::Request(&line), &|| false, &mut |bytes, patch| {
                    if let Some(view) = mapped.as_mut() {
                        if patched {
                            return Err(io::Error::other("unexpected data after cached answer"));
                        }
                        if len == 0
                            && bytes.len() <= CAP
                            && let Some(change) = patch.as_ref()
                        {
                            gap = change.gap.clone();
                            (offset, len) = view.patch(bytes, change, split);
                            patched = true;
                            return Ok(());
                        }
                    }
                    if patch.is_some()
                        && let Some(view) = mapped.as_mut()
                    {
                        view.clear();
                    }
                    for bytes in slices(bytes, patch.as_ref()) {
                        if bytes.is_empty() {
                            continue;
                        }
                        if let Some(view) = mapped.as_mut() {
                            if len == 0 {
                                view.clear();
                            }
                            if bytes.len() <= CAP - len {
                                view.write(len, bytes);
                                len += bytes.len();
                                continue;
                            }
                            if let Some(ctrl) = &mailbox {
                                ctrl.frames()?;
                            }
                            frames(&mut out, view.bytes(0, len))?;
                            mapped = None;
                        }
                        frames(&mut out, bytes)?;
                    }
                    Ok(())
                });
                if result.is_err()
                    && mapped.is_some()
                    && let Some(ctrl) = &mailbox
                    && ctrl.frames().is_err()
                {
                    break;
                }
                let response = match result {
                    Ok(n) => {
                        if let Some(view) = mapped {
                            if split {
                                view.set_gap(gap);
                            }
                            view.publish();
                            if let Some(ctrl) = &mailbox {
                                match ctrl.publish(n, offset, len) {
                                    Ok(true) => continue,
                                    Ok(false) => (),
                                    Err(_) => break,
                                }
                            }
                            writeln!(out, "view\t{n}\t{offset}\t{len}")
                        } else {
                            writeln!(out, "ok\t{n}")
                        }
                    }
                    Err(e) => writeln!(
                        out,
                        "error\t{}",
                        e.to_string().replace(['\r', '\n', '\t'], " ")
                    ),
                };
                if response.and_then(|_| out.flush()).is_err() || !persistent {
                    break;
                }
            }
            if !persistent && out.flush().is_ok() {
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

pub fn frames(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    for part in bytes.chunks(128 * 1024) {
        writeln!(out, "data\t{}", part.len())?;
        out.write_all(part)?;
    }
    Ok(())
}

fn read_line(reader: &mut impl BufRead, line: &mut String, max: usize) -> io::Result<bool> {
    line.clear();
    if reader.take((max + 1) as u64).read_line(line)? == 0 {
        return Ok(false);
    }
    if line.pop() != Some('\n') || line.contains('\r') {
        return Err(io::Error::other("invalid line"));
    }
    Ok(true)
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

fn validate(query: &str) -> io::Result<()> {
    if query.len() > LIMIT
        || query.contains(['\n', '\r'])
        || matches!(
            query,
            "shared-v1"
                | "stream-v1"
                | "mailbox-v1"
                | "park-v1"
                | "adaptive-v1"
                | "split-v1"
                | "burst-v1"
                | "overlap-v1"
        )
    {
        return Err(io::Error::other("invalid request line"));
    }
    Ok(())
}

enum Response {
    Data(u64),
    Mapped(u64, usize, usize),
    Error(String),
}

fn reply(reader: &mut impl BufRead, mut out: impl Write) -> io::Result<Response> {
    let mut header = String::new();
    let mut started = false;
    while read_line(reader, &mut header, LIMIT)? {
        let (key, value) = header
            .split_once('\t')
            .ok_or_else(|| io::Error::other("incomplete reply"))?;
        if key == "error" {
            return Ok(Response::Error(value.into()));
        }
        if key == "view" && !started {
            let (n, len) = value
                .split_once('\t')
                .ok_or_else(|| io::Error::other("invalid view"))?;
            let (offset, len) = len
                .split_once('\t')
                .ok_or_else(|| io::Error::other("invalid range"))?;
            return Ok(Response::Mapped(
                n.parse().map_err(io::Error::other)?,
                offset.parse().map_err(io::Error::other)?,
                len.parse().map_err(io::Error::other)?,
            ));
        }
        let n = value.parse::<u64>().map_err(io::Error::other)?;
        match key {
            "ok" => return Ok(Response::Data(n)),
            "data" if (1..=131072).contains(&n) => {
                started = true;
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
    Err(io::ErrorKind::UnexpectedEof.into())
}

pub fn request(name: &str, query: &str, out: impl Write) -> io::Result<u64> {
    validate(query)?;
    let mut file = connect(name)?;
    file.write_all(format!("{query}\n").as_bytes())?;
    match reply(&mut BufReader::with_capacity(64 * 1024, file), out)? {
        Response::Data(n) => Ok(n),
        Response::Error(s) => Err(io::Error::other(s)),
        _ => Err(io::Error::other("unexpected mapped reply")),
    }
}

pub struct Channel {
    identity: std::sync::Arc<()>,
    reader: BufReader<File>,
    region: Option<Region>,
    mailbox: Option<Mailbox>,
    #[cfg(feature = "experimental-staging")]
    window: lines::WindowHistory,
    buffer: Vec<u8>,
    split: bool,
    broken: bool,
}

pub struct Reply<'a> {
    pub matches: u64,
    pub bytes: &'a [u8],
    pub mapped: bool,
}

pub struct Parts<'a> {
    pub matches: u64,
    pub slices: [&'a [u8]; 2],
    pub mapped: bool,
}

impl Parts<'_> {
    pub fn copy_into(&self, output: &mut Vec<u8>) {
        output.clear();
        append_slices(self.slices, output);
    }
}

pub fn append_slices(slices: [&[u8]; 2], output: &mut Vec<u8>) {
    output.reserve(slices[0].len() + slices[1].len());
    for bytes in slices {
        append(bytes, output);
    }
}

fn append(src: &[u8], output: &mut Vec<u8>) {
    append_chunk::<16384, false>(src, output);
}

fn append_chunk<const THRESHOLD: usize, const CACHED: bool>(src: &[u8], output: &mut Vec<u8>) {
    let start = output.len();
    #[cfg(target_arch = "x86_64")]
    if src.len() >= THRESHOLD.max(256)
        && src.len() <= output.capacity() - start
        && std::is_x86_feature_detected!("avx2")
    {
        unsafe {
            copy_large::<CACHED>(src, output.as_mut_ptr().add(start));
            output.set_len(start + src.len());
        }
        return;
    }
    output.extend_from_slice(src);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn copy_large<const CACHED: bool>(src: &[u8], dest: *mut u8) {
    use std::arch::x86_64::*;
    unsafe {
        let mut offset = dest.align_offset(64);
        std::ptr::copy_nonoverlapping(src.as_ptr(), dest, offset);
        while offset + 256 <= src.len() {
            if offset + 1024 + 256 <= src.len() {
                for i in 0..4 {
                    _mm_prefetch::<_MM_HINT_T0>(src.as_ptr().add(offset + 1024 + 64 * i).cast());
                }
            }
            for i in 0..8 {
                let at = offset + 32 * i;
                let value = _mm256_loadu_si256(src.as_ptr().add(at).cast());
                if CACHED {
                    _mm256_store_si256(dest.add(at).cast(), value);
                } else {
                    _mm256_stream_si256(dest.add(at).cast(), value);
                }
            }
            offset += 256;
        }
        if !CACHED {
            _mm_sfence();
        }
        std::ptr::copy_nonoverlapping(
            src.as_ptr().add(offset),
            dest.add(offset),
            src.len() - offset,
        );
    }
}

impl Channel {
    pub fn connect(name: &str, shared: bool) -> io::Result<Self> {
        Self::negotiate(name, if shared { "shared-v1" } else { "stream-v1" })
    }

    pub fn mailbox(name: &str) -> io::Result<Self> {
        Self::negotiate(name, "mailbox-v1")
    }

    pub fn segmented(name: &str) -> io::Result<Self> {
        Self::negotiate(name, "split-v1")
    }

    pub fn parked(name: &str) -> io::Result<Self> {
        Self::negotiate(name, "park-v1")
    }
    pub fn burst(name: &str) -> io::Result<Self> {
        Self::negotiate(name, "burst-v1")
    }
    pub fn overlap(name: &str) -> io::Result<Self> {
        Self::negotiate(name, "overlap-v1")
    }
    pub fn adaptive(name: &str) -> io::Result<Self> {
        Self::negotiate(name, "adaptive-v1")
    }
    pub fn server_sleeping(&self) -> bool {
        self.mailbox.as_ref().is_some_and(Mailbox::sleeping)
    }
    fn negotiate(name: &str, transport: &str) -> io::Result<Self> {
        let shared = transport != "stream-v1";
        let fast = matches!(
            transport,
            "mailbox-v1" | "park-v1" | "adaptive-v1" | "split-v1" | "burst-v1" | "overlap-v1"
        );
        let mut file = connect(name)?;
        file.write_all(format!("{transport}\n").as_bytes())?;
        let mut reader = BufReader::with_capacity(64 * 1024, file);
        let mut line = String::new();
        read_line(&mut reader, &mut line, 256)?;
        let region = match (shared, line.strip_prefix("map\t")) {
            (true, Some(id)) => Some(Region::open(id)?),
            (false, None) if line == "stream-v1" => None,
            _ => return Err(io::Error::other("channel negotiation failed")),
        };
        Ok(Self {
            identity: std::sync::Arc::new(()),
            reader,
            region,
            mailbox: if fast {
                Some(Mailbox::open(
                    line.strip_prefix("map\t").unwrap(),
                    transport,
                )?)
            } else {
                None
            },
            #[cfg(feature = "experimental-staging")]
            window: lines::WindowHistory::default(),
            buffer: vec![],
            split: transport == "split-v1",
            broken: false,
        })
    }

    pub fn request(&mut self, query: &str) -> io::Result<Reply<'_>> {
        let parts = self.exchange(query, true)?;
        Ok(Reply {
            matches: parts.matches,
            bytes: parts.slices[0],
            mapped: parts.mapped,
        })
    }

    pub fn request_parts(&mut self, query: &str) -> io::Result<Parts<'_>> {
        self.exchange(query, false)
    }

    fn exchange(&mut self, query: &str, flat: bool) -> io::Result<Parts<'_>> {
        self.exchange_with(query, flat, |_| {})
    }

    fn exchange_with(
        &mut self,
        query: &str,
        flat: bool,
        prepare: impl FnOnce(&dyn Fn() -> bool),
    ) -> io::Result<Parts<'_>> {
        validate(query)?;
        if self.broken {
            return Err(io::Error::other("channel closed"));
        }
        self.broken = true;
        self.buffer.clear();
        let direct = if let Some(ctrl) = &self.mailbox {
            ctrl.submit(query, self.reader.get_mut(), prepare)?
        } else {
            self.reader
                .get_mut()
                .write_all(format!("{query}\n").as_bytes())?;
            None
        };
        let response = match direct {
            Some(r) => r,
            None => reply(&mut self.reader, &mut self.buffer)?,
        };
        let result = match response {
            Response::Mapped(matches, offset, len) => {
                let view = self
                    .region
                    .as_mut()
                    .ok_or_else(|| io::Error::other("missing mapping"))?;
                let gap = if self.split { view.gap(len)? } else { 0..0 };
                let bytes = view.receive(offset, len)?;
                let mut parts = Parts {
                    matches,
                    slices: if gap.is_empty() {
                        [bytes, &[]]
                    } else {
                        [&bytes[..gap.start], &bytes[gap.end..]]
                    },
                    mapped: true,
                };
                if flat && !gap.is_empty() {
                    parts.copy_into(&mut self.buffer);
                    parts.slices = [&self.buffer, &[]];
                    parts.mapped = false;
                }
                Ok(parts)
            }
            Response::Data(matches) => Ok(Parts {
                matches,
                slices: [&self.buffer, &[]],
                mapped: false,
            }),
            Response::Error(s) => Err(io::Error::other(s)),
        };
        self.broken = false;
        result
    }
}
