use super::tracked::Tracked;
use crate::{Catalog, Item, View, Words, invalid};
use engine::{Backend, Query, Strategy};
use spitegrep_watch::{Changes, ReadSignals, Stamp, Watch};
#[cfg(feature = "phases")]
use std::time::Instant;
use std::{
    borrow::Cow,
    fs::File,
    io,
    os::windows::fs::FileExt,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Refresh {
    pub notifications: usize,
    pub changed: usize,
    pub rescanned: bool,
    #[cfg(feature = "phases")]
    pub drain_ns: u128,
    #[cfg(feature = "phases")]
    pub duplicate_writes: usize,
    #[cfg(feature = "phases")]
    pub read_ns: u128,
    #[cfg(feature = "phases")]
    pub read_cycles: u64,
    #[cfg(feature = "phases")]
    pub transfer_ns: u128,
    #[cfg(feature = "phases")]
    pub first_ns: u128,
    #[cfg(feature = "phases")]
    pub last_ns: u128,
    #[cfg(feature = "phases")]
    pub copy_ns: u128,
}

struct Reader {
    name: Box<str>,
    rank: usize,
    original: Option<usize>,
    file: Option<File>,
    bytes: Vec<u8>,
    spare: Vec<u8>,
    delta: Vec<super::patch::Patch>,
}

impl Reader {
    fn load(
        &mut self,
        watch: &Watch,
        path: &Path,
        retain: bool,
        #[cfg(feature = "phases")] stats: &mut Refresh,
    ) -> io::Result<()> {
        let temporary;
        let file = if retain {
            if self.file.is_none() {
                self.file = Some(watch.open_file(path, true)?);
            }
            self.file.as_ref().unwrap()
        } else {
            temporary = watch.open_relative(path)?;
            &temporary
        };
        #[cfg(feature = "phases")]
        let first = Instant::now();
        let size = Stamp::query(file, true)?;
        #[cfg(feature = "phases")]
        {
            stats.first_ns += first.elapsed().as_nanos();
        }
        let len = usize::try_from(size.len).map_err(io::Error::other)?;
        self.bytes.resize(len, 0);
        #[cfg(feature = "phases")]
        let start = Instant::now();
        let mut done = 0;
        while done < len {
            let n = file.seek_read(&mut self.bytes[done..], done as u64)?;
            if n == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            done += n;
        }
        #[cfg(feature = "phases")]
        {
            stats.transfer_ns += start.elapsed().as_nanos();
        }
        #[cfg(feature = "phases")]
        let last = Instant::now();
        if retain && size != Stamp::query(file, true)? {
            return Err(io::Error::other("file changed during refresh"));
        }
        #[cfg(feature = "phases")]
        if retain {
            stats.last_ns += last.elapsed().as_nanos();
        }
        Ok(())
    }
}

pub struct Watched<'a> {
    watch: Watch,
    signals: Option<ReadSignals>,
    root: PathBuf,
    index: Words<'a>,
    view: View<'a>,
    retry: bool,
    readers: Vec<Reader>,
    retain: bool,
    streaming: bool,
    revision: u64,
    tracked: Vec<Tracked>,
}

impl<'a> Words<'a> {
    pub fn watch(self, root: &Path) -> io::Result<Watched<'a>> {
        let root = root.canonicalize()?;
        let watch = Watch::queued(&root, 5)?;
        let view = Catalog {
            digest: self.digest,
            store: self.store,
        }
        .snapshot();
        let mut live = Watched {
            watch,
            signals: None,
            root,
            index: self,
            view,
            retry: false,
            readers: vec![],
            retain: false,
            streaming: false,
            revision: 0,
            tracked: vec![],
        };
        live.resync()?;
        live.refresh()?;
        Ok(live)
    }
}

impl<'a> Watched<'a> {
    fn clear_readers(&mut self) {
        if let Some(signals) = &mut self.signals {
            signals.clear();
        }
        self.readers.clear();
    }
    pub fn retain_handles(&mut self, enabled: bool) {
        self.clear_readers();
        self.retain = enabled;
    }
    pub fn stream_copies(&mut self, enabled: bool) {
        self.streaming = enabled;
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn unindexed(&self) -> usize {
        self.view.unindexed()
    }
    pub fn resync(&mut self) -> io::Result<()> {
        self.retry = true;
        self.clear_readers();
        let docs = crate::read(&self.root)?;
        let base = self.index.store;
        let mut view = View {
            store: base,
            docs: Vec::with_capacity(docs.len()),
            ranks: vec![usize::MAX; base.docs.len()],
            extra: vec![],
            patches: vec![],
        };
        let mut old = 0;
        for (rank, doc) in docs.into_iter().enumerate() {
            while old < base.docs.len() && base.docs[old].name.as_str() < doc.name.as_str() {
                old += 1
            }
            if let Some(saved) = base.docs.get(old)
                && saved.name.as_str() == doc.name
                && saved.data.as_slice() == doc.data
            {
                view.ranks[old] = rank;
                view.docs.push(Item {
                    name: Cow::Borrowed(&saved.name),
                    data: Cow::Borrowed(&saved.data),
                });
            } else {
                view.extra.push(rank);
                let prior = if let Some(saved) = base.docs.get(old)
                    && saved.name.as_str() == doc.name
                {
                    view.ranks[old] = rank;
                    saved.data.as_slice()
                } else {
                    &[]
                };
                super::patch::replace(&mut view.patches, rank, prior, &doc.data);
                view.docs.push(Item {
                    name: Cow::Owned(doc.name),
                    data: Cow::Owned(doc.data),
                });
            }
        }
        self.view = view;
        for slot in &mut self.tracked {
            slot.invalidate();
        }
        self.retry = false;
        self.revision += 1;
        Ok(())
    }

    fn reader(&self, name: &str) -> Option<&Reader> {
        self.readers.iter().find(|r| r.name.as_ref() == name)
    }

    fn original(&self, name: &str) -> Option<usize> {
        self.index
            .store
            .docs
            .binary_search_by(|d| d.name.as_str().cmp(name))
            .ok()
    }

    fn rank(&self, name: &str) -> Option<usize> {
        self.reader(name).map(|r| r.rank).or_else(|| {
            self.view
                .docs
                .binary_search_by(|d| d.name.as_ref().cmp(name))
                .ok()
        })
    }

    fn update(
        &mut self,
        rank: usize,
        path: &Path,
        #[cfg(feature = "phases")] stats: &mut Refresh,
    ) -> io::Result<bool> {
        let slot = self
            .readers
            .iter()
            .position(|r| r.rank == rank)
            .unwrap_or_else(|| {
                if self.readers.len() >= 8 {
                    if let Some(s) = &mut self.signals {
                        s.clear();
                    }
                    self.readers.remove(0);
                }
                let name = self.view.docs[rank].name.as_ref();
                let original = self.original(name);
                self.readers.push(Reader {
                    name: name.into(),
                    rank,
                    original,
                    file: None,
                    bytes: vec![],
                    spare: vec![],
                    delta: vec![],
                });
                self.readers.len() - 1
            });
        let reader = &mut self.readers[slot];
        #[cfg(feature = "phases")]
        let start = Instant::now();
        #[cfg(feature = "phases")]
        let cycles = super::timeline::cycles();
        reader.load(
            &self.watch,
            path,
            self.retain,
            #[cfg(feature = "phases")]
            stats,
        )?;
        #[cfg(feature = "phases")]
        {
            stats.read_cycles += super::timeline::cycles() - cycles;
            stats.read_ns += start.elapsed().as_nanos();
        }
        let item = &mut self.view.docs[rank];
        let base = self.index.store;
        let original = reader.original;
        let extra = self.view.extra.binary_search(&rank);
        let prior = original.map_or(&[][..], |old| base.docs[old].data.as_slice());
        let span = super::patch::spans(&self.view.patches, rank);
        let delta = &mut reader.delta;
        delta.clear();
        super::patch::replace(delta, rank, prior, &reader.bytes);
        if item.data.len() == reader.bytes.len()
            && self.view.patches[span.clone()] == **delta
            && delta
                .iter()
                .all(|p| p.slice(&item.data) == p.slice(&reader.bytes))
        {
            return Ok(false);
        }
        self.view.patches.splice(span, delta.iter().copied());
        let restored = original.is_some() && delta.is_empty();
        let new = if restored {
            if let Ok(i) = extra {
                self.view.extra.remove(i);
            }
            Cow::Borrowed(prior)
        } else {
            if let Err(i) = extra {
                self.view.extra.insert(i, rank);
            }
            Cow::Owned(std::mem::replace(
                &mut reader.bytes,
                std::mem::take(&mut reader.spare),
            ))
        };
        if let Cow::Owned(previous) = std::mem::replace(&mut item.data, new) {
            if restored {
                reader.spare = previous;
            } else {
                reader.bytes = previous;
            }
        }
        for slot in &mut self.tracked {
            slot.changed(rank);
        }
        Ok(true)
    }

    pub fn refresh(&mut self) -> io::Result<Refresh> {
        self.refresh_from(Changes::default())
    }
    fn refresh_from(&mut self, mut changes: Changes) -> io::Result<Refresh> {
        let retry = std::mem::replace(&mut self.retry, true);
        #[cfg(feature = "phases")]
        let start = Instant::now();
        self.watch.drain(&mut changes)?;
        let mut refresh = Refresh {
            #[cfg(feature = "phases")]
            drain_ns: start.elapsed().as_nanos(),
            #[cfg(feature = "phases")]
            duplicate_writes: changes.duplicate_writes,
            notifications: changes.paths.len(),
            ..Default::default()
        };
        let mut rebuild = retry || changes.lost;
        if !changes.structural.is_empty() {
            self.clear_readers();
        }
        if !rebuild {
            for path in changes.paths {
                let name = path.to_str().ok_or_else(invalid)?;
                let Some(rank) = self.rank(name) else {
                    if !changes.structural.contains(&path)
                        && changes.structural.iter().any(|p| p.parent() == Some(&path))
                        && self.root.join(&path).symlink_metadata().is_ok_and(|m| {
                            use std::os::windows::fs::MetadataExt;
                            m.is_dir() && m.file_attributes() & 0x400 == 0
                        })
                    {
                        continue;
                    }
                    if changes.structural.contains(&path) {
                        let prefix = format!("{name}\\");
                        let i = self
                            .view
                            .docs
                            .partition_point(|d| d.name.as_ref() < prefix.as_str());
                        if !self
                            .view
                            .docs
                            .get(i)
                            .is_some_and(|d| d.name.starts_with(&prefix))
                            && self
                                .watch
                                .open_file(&path, true)
                                .is_err_and(|e| e.kind() == io::ErrorKind::NotFound)
                        {
                            continue;
                        }
                    }
                    rebuild = true;
                    break;
                };
                match self.update(
                    rank,
                    &path,
                    #[cfg(feature = "phases")]
                    &mut refresh,
                ) {
                    Ok(changed) => refresh.changed += usize::from(changed),
                    Err(e)
                        if e.kind() == io::ErrorKind::NotFound
                            || changes.structural.contains(&path) =>
                    {
                        rebuild = true;
                        break;
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        if rebuild {
            self.resync()?;
            refresh.rescanned = true;
        } else if refresh.changed != 0 {
            self.revision += 1;
        }
        self.retry = false;
        Ok(refresh)
    }
    fn prepare_read(
        &self,
        changes: &Changes,
        interrupted: &dyn Fn() -> bool,
        archive: Option<&File>,
        #[cfg(feature = "phases")] sample: &mut super::timeline::Sample,
    ) {
        use std::arch::x86_64::{_MM_HINT_T0, _mm_prefetch};
        if changes.lost
            || !changes.structural.is_empty()
            || changes.paths.len() != 1
            || interrupted()
        {
            return;
        }
        let Some(name) = changes.paths.first().and_then(|path| path.to_str()) else {
            return;
        };
        let (index, buffer) = match self.reader(name) {
            Some(reader) => (reader.original, reader.bytes.as_slice()),
            None => (self.original(name), &[][..]),
        };
        let Some(index) = index else { return };
        let source = self.index.store.docs[index].data.as_slice();
        if let Some(file) = archive
            && !buffer.is_empty()
            && !source.is_empty()
            && !interrupted()
        {
            #[cfg(feature = "phases")]
            let start = super::timeline::now();
            let _ok = Stamp::query(file, true).is_ok();
            #[cfg(feature = "phases")]
            {
                sample.probe = start;
                sample.probed = super::timeline::now();
                sample.success = u64::from(_ok);
            }
        }
        for page in 0..source
            .len()
            .max(buffer.len())
            .min(256 * 1024)
            .div_ceil(4096)
        {
            if interrupted() {
                break;
            }
            for bytes in [source, buffer] {
                if let Some(data) = bytes.get(page * 4096..) {
                    for line in data[..data.len().min(4096)].chunks(64) {
                        unsafe {
                            _mm_prefetch::<_MM_HINT_T0>(line.as_ptr().cast());
                        }
                    }
                }
            }
        }
    }

    pub fn serve_signaled(
        mut self,
        name: &str,
        ready: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        self.retain_handles(true);
        self.signals = Some(ReadSignals::new(&self.watch)?);
        self.serve(name, ready)
    }
    pub fn serve_primed(
        mut self,
        source: &crate::Mapping,
        name: &str,
        ready: impl FnOnce() -> io::Result<()>,
    ) -> io::Result<()> {
        self.retain_handles(true);
        self.signals = Some(ReadSignals::new(&self.watch)?);
        self.run_service(name, ready, Some(&source._file))
    }
    pub fn serve(self, name: &str, ready: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        self.run_service(name, ready, None)
    }
    fn run_service(
        mut self,
        name: &str,
        ready: impl FnOnce() -> io::Result<()>,
        archive: Option<&File>,
    ) -> io::Result<()> {
        let listener = ipc::Listener::bind(name)?.poll_during_overlap();
        let mut events = self.watch.events()?;
        if let Some(s) = &self.signals {
            events.extend(s.events()?);
        }
        let mut arm_at = None::<std::time::Instant>;
        self.clear_tracked();
        let mut ids = std::collections::HashMap::new();
        let mut versions = [0u64; 64];
        let mut serial = 0u64;
        let mut pending = Changes::default();
        let mut changes = vec![];
        #[cfg(feature = "phases")]
        use super::timeline::{self, Sample, Trace};
        #[cfg(feature = "phases")]
        let mut trace = Trace::open()?;
        #[cfg(feature = "phases")]
        let mut sample = Sample::default();
        ready()?;
        listener.run_dispatch(events, |dispatch, interrupted, out| {
            let ipc::Dispatch::Request(request) = dispatch else {
                #[cfg(feature = "phases")]
                let wake = timeline::now();
                let count = pending.paths.len();
                let (_arrivals, breaks) = self
                    .signals
                    .as_mut()
                    .map_or((0, 0), |s| s.collect_breaks(&mut pending));
                let parked_break = dispatch == ipc::Dispatch::Wake && breaks == 1 && _arrivals == 1;
                #[cfg(feature = "phases")]
                {
                    sample.signals += _arrivals as u64;
                    sample.wakes += u64::from(dispatch == ipc::Dispatch::Wake);
                    sample.parked_breaks += u64::from(parked_break);
                }
                if let Err(e) = self
                    .watch
                    .collect(&mut pending)
                    .and_then(|_| self.watch.fill())
                {
                    self.retry = true;
                    return Err(e);
                }
                if let Some(start) = arm_at
                    && start.elapsed().as_micros() >= 480
                    && pending.paths.is_empty()
                    && !pending.lost
                    && pending.structural.is_empty()
                    && let Some(s) = &mut self.signals
                {
                    arm_at = None;
                    let paths = self.readers.iter().map(|r| Path::new(r.name.as_ref()));
                    let _armed = s.arm(paths, interrupted);
                    #[cfg(feature = "phases")]
                    {
                        sample.armed = _armed as u64;
                    }
                }
                if pending.paths.len() > 4096 {
                    pending = Changes {
                        lost: true,
                        ..Default::default()
                    };
                }
                if pending.paths.len() != count {
                    #[cfg(feature = "phases")]
                    {
                        if sample.callbacks == 0 {
                            sample.wake = wake;
                        }
                        sample.callbacks = sample.callbacks.saturating_add(1);
                        sample.collected = timeline::now();
                    }
                    self.prepare_read(
                        &pending,
                        interrupted,
                        archive.filter(|_| parked_break && count == 0),
                        #[cfg(feature = "phases")]
                        &mut sample,
                    );
                    #[cfg(feature = "phases")]
                    {
                        if let Some(trace) = &trace {
                            sample.prep_switches = trace.profile.switches()?;
                        }
                        sample.prepared = timeline::now();
                    }
                }
                return Ok(u64::from(pending.paths.len() != count || pending.lost));
            };
            #[cfg(feature = "phases")]
            {
                sample.enter = timeline::now();
                sample.receipt = ipc::timing::receipt();
                sample.first_cpu = timeline::cpu();
            }
            #[cfg(feature = "phases")]
            let initial = trace.as_ref().map(|t| t.profile.snapshot()).transpose()?;
            if request == "resync" {
                self.resync()?;
                return Ok(0);
            }
            let (version, pattern) = request
                .strip_prefix("auto\tblocks-v1\t")
                .and_then(|s| s.split_once('\t'))
                .ok_or(io::ErrorKind::InvalidInput)?;
            let base = version
                .parse::<u64>()
                .map_err(|_| io::ErrorKind::InvalidInput)?;
            if let Some(s) = &mut self.signals {
                let _arrivals = s.collect(&mut pending);
                #[cfg(feature = "phases")]
                {
                    sample.signals += _arrivals as u64;
                }
            }
            let _report = self.refresh_from(std::mem::take(&mut pending))?;
            #[cfg(feature = "phases")]
            {
                sample.refresh = _report;
                sample.refreshed = timeline::now();
            }
            let id = if let Some(&id) = ids.get(pattern) {
                id
            } else {
                if ids.len() == versions.len() {
                    ids.clear();
                    self.clear_tracked();
                    versions.fill(0);
                }
                let id = self.track(pattern)?;
                ids.insert(pattern.to_owned(), id);
                id
            };
            serial = serial.checked_add(1).ok_or_else(invalid)?;
            let tracked = &mut self.tracked[id];
            let reset = base == 0 || versions[id] != base || !tracked.pending(&mut changes);
            versions[id] = 0;
            tracked.update(&mut self.index, &self.view)?;
            #[cfg(feature = "phases")]
            {
                sample.updated = timeline::now();
            }
            let hits = tracked.publish(serial, (!reset).then_some(&changes), out)?;
            versions[id] = serial;
            #[cfg(feature = "phases")]
            if let Some(trace) = &mut trace {
                let last = trace.profile.snapshot()?;
                let initial = initial.unwrap();
                if sample.prepared != 0 {
                    sample.prep_switches = initial.switches.wrapping_sub(sample.prep_switches);
                }
                sample.host_cycles = last.cycles - initial.cycles;
                sample.host_switches = last.switches.wrapping_sub(initial.switches);
                sample.published = timeline::now();
                sample.last_cpu = timeline::cpu();
                sample.serial = serial;
                trace.push(std::mem::take(&mut sample));
            }
            if self.signals.is_some() && !self.readers.is_empty() {
                arm_at = Some(std::time::Instant::now());
            }
            Ok(hits)
        })?;
        #[cfg(feature = "phases")]
        if let Some(trace) = trace {
            trace.finish()?;
        }
        Ok(())
    }
    pub fn clear_tracked(&mut self) {
        self.tracked.clear();
    }
    pub fn track(&mut self, pattern: &str) -> io::Result<usize> {
        let mut entry = Tracked::new(
            Query::new(pattern, Backend::default(), Strategy::Auto)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?,
        );
        self.refresh()?;
        entry.update(&mut self.index, &self.view)?;
        let id = self.tracked.len();
        self.tracked.push(entry);
        Ok(id)
    }
    pub fn batch(&mut self) -> io::Result<Batch<'_, 'a>> {
        let refresh = self.refresh()?;
        Ok(Batch {
            refresh,
            session: self,
        })
    }
    pub fn tracked(&mut self, id: usize, out: Option<&mut Vec<u8>>) -> io::Result<u64> {
        self.batch()?.tracked(id, out)
    }
    pub fn count(&mut self, q: &Query) -> io::Result<u64> {
        self.batch()?.count(q)
    }
    pub fn lines_into(&mut self, q: &Query, out: &mut Vec<u8>) -> io::Result<u64> {
        out.clear();
        self.batch()?.lines_into(q, out)
    }
}

pub struct Batch<'s, 'a> {
    pub refresh: Refresh,
    session: &'s mut Watched<'a>,
}

impl Batch<'_, '_> {
    pub fn tracked(&mut self, id: usize, out: Option<&mut Vec<u8>>) -> io::Result<u64> {
        let live = &mut self.session;
        let slot = live
            .tracked
            .get_mut(id)
            .ok_or(io::ErrorKind::InvalidInput)?;
        let count = slot.update(&mut live.index, &live.view)?;
        if let Some(dst) = out {
            #[cfg(feature = "phases")]
            let start = Instant::now();
            slot.copy(dst, live.streaming);
            #[cfg(feature = "phases")]
            {
                self.refresh.copy_ns += start.elapsed().as_nanos();
            }
        }
        Ok(count)
    }
    pub fn count(&mut self, q: &Query) -> io::Result<u64> {
        self.session.index.count(&self.session.view, q)
    }
    pub fn lines_into(&mut self, q: &Query, out: &mut Vec<u8>) -> io::Result<u64> {
        self.session.index.lines_into(&self.session.view, q, out)
    }
}
