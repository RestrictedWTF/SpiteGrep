use std::{
    fs,
    io::{BufRead, BufReader},
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
};

const EXE: &str = env!("CARGO_BIN_EXE_spitegrep");

struct Server {
    name: String,
    child: Child,
    path: PathBuf,
}

impl Server {
    fn start() -> Self {
        Self::with_options("base", &[])
    }

    fn with_options(tag: &str, options: &[&str]) -> Self {
        let name = format!("b9-{tag}-{}", std::process::id());
        let path = std::env::temp_dir().join(&name);
        fs::create_dir(&path).unwrap();
        fs::write(path.join("a"), b"a\n").unwrap();
        let mut child = Command::new(EXE)
            .args([&format!("--serve={name}"), "--cache-counts", "-j4"])
            .args(options)
            .arg(&path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut ready = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut ready)
            .unwrap();
        assert_eq!(ready, "ready\n");
        Self { name, child, path }
    }

    fn invoke(&self, args: &[&str]) -> Output {
        Command::new(EXE)
            .arg(format!("--connect={}", self.name))
            .args(args)
            .output()
            .unwrap()
    }

    fn check(&self, args: &[&str], status: i32, expected: &[u8]) {
        let out = self.invoke(args);
        assert_eq!(out.status.code(), Some(status), "{:?}", out.stderr);
        assert_eq!(out.stderr.is_empty(), status != 2);
        assert!(out.stdout == expected);
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        for file in ["a", "b"] {
            let _ = fs::remove_file(self.path.join(file));
        }
        let _ = fs::remove_dir(&self.path);
    }
}

#[test]
fn independent_clients_share_one_snapshot() {
    let mut server = Server::start();
    let a = server.path.join("a");
    let b = server.path.join("b");
    let count = format!("{}:1\n", a.display());
    server.check(&["-c", "a"], 0, count.as_bytes());
    fs::write(&a, b"b\n").unwrap();
    server.check(&["--cached", "-c", "a"], 0, count.as_bytes());
    server.check(&["--changed=a", "-c", "a"], 1, b"");
    server.check(&["-c", "b"], 0, count.as_bytes());
    server.check(&["-c", "("], 2, b"");
    server.check(&["--changed=..\\a", "-c", "b"], 2, b"");
    server.check(&["--changed=absent", "-c", "b"], 2, b"");
    server.check(&["--cached", "--changed=a", "b"], 2, b"");
    fs::write(&b, b"b\nb\n").unwrap();
    server.check(
        &["-c", "b"],
        0,
        format!("{count}{}:2\n", b.display()).as_bytes(),
    );
    fs::remove_file(&b).unwrap();
    server.check(&["-c", "b"], 0, count.as_bytes());
    for i in 0..12 {
        server.check(&["--cached", "-c", &format!("bad{i}")], 1, b"");
    }
    server.check(&["--cached", "-c", "b"], 0, count.as_bytes());
    let mut data = vec![b'b'; 275000];
    data.extend_from_slice(b"\xff\0");
    fs::write(&a, &data).unwrap();
    let mut expected = format!("{}:", a.display()).into_bytes();
    expected.extend_from_slice(&data);
    expected.push(10);
    server.check(&["b"], 0, &expected);
    let second = Command::new(EXE)
        .arg(format!("--serve={}", server.name))
        .arg(&server.path)
        .output()
        .unwrap();
    assert_eq!(second.status.code(), Some(2));
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| server.check(&["--cached", "-c", "b"], 0, count.as_bytes()));
        }
    });
    server.check(&["--stop"], 0, b"");
    assert!(server.child.wait().unwrap().success());
    server.check(&["-c", "b"], 2, b"");
}

#[test]
fn invalid_service_flags() {
    for args in [
        vec!["--connect=bad/name", "x"],
        vec!["--cached", "x"],
        vec!["--cache-lines", "x"],
        vec!["--watch", "x"],
        vec!["--retain", "x"],
        vec!["--serve=test", "--boost", "."],
        vec!["--serve=test", "--no-watch", "--eager", "."],
        vec!["--serve=test", "--editor", "--retain", "."],
        vec!["--session", "--tree", "--mmap", "--watch", "."],
        vec!["--serve=test", "--cache-lines", "--cache-mib=0", "."],
        vec!["--serve=test", "--cache-mib=12", "."],
        vec!["--cache-counts", "x"],
        vec!["--schedule=bytes", "x"],
        vec!["--serve=test", "--mmap", "."],
        vec!["--serve=test", "--session", "."],
    ] {
        let out = Command::new(EXE).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn watch_tracks_contents_membership_and_retries() {
    use std::os::windows::fs::OpenOptionsExt;
    let server = Server::with_options("events", &["--cache-lines"]);
    let a = server.path.join("a");
    let b = server.path.join("b");
    let nested = server.path.join("sub");
    let c = nested.join("c");
    let ask = |request: &str, expected: &[(&PathBuf, &str)]| {
        let mut out = vec![];
        let n = ipc::request(&server.name, request, &mut out).unwrap();
        let bytes = expected
            .iter()
            .map(|(p, text)| format!("{}:{text}\n", p.display()))
            .collect::<String>();
        assert_eq!(out, bytes.as_bytes());
        assert_eq!(n, expected.len() as u64);
    };
    let lines = "auto\tlines\t[axy]";
    ask(lines, &[(&a, "a")]);
    let stamp = fs::metadata(&a).unwrap().modified().unwrap();
    fs::write(&a, b"x\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&a)
        .unwrap()
        .set_modified(stamp)
        .unwrap();
    ask("lines\t[axy]", &[(&a, "a")]);
    ask(lines, &[(&a, "x")]);
    ask("auto\tcount\tx", &[(&a, "1")]);
    fs::write(&b, b"y\n").unwrap();
    fs::rename(&b, &a).unwrap();
    ask(lines, &[(&a, "y")]);
    ask("auto\tcount\tx", &[]);
    fs::create_dir(&nested).unwrap();
    fs::write(&c, b"ax\n").unwrap();
    fs::write(&b, b"b\n").unwrap();
    ask(lines, &[(&a, "y"), (&c, "ax")]);
    fs::write(&a, b"z").unwrap();
    fs::write(&b, b"xxy\n").unwrap();
    ask(lines, &[(&b, "xxy"), (&c, "ax")]);
    fs::write(&a, b"ay\n").unwrap();
    let guard = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&a)
        .unwrap();
    assert!(ipc::request(&server.name, lines, Vec::new()).is_err());
    ask("lines\t[axy]", &[(&b, "xxy"), (&c, "ax")]);
    drop(guard);
    ask(lines, &[(&a, "ay"), (&b, "xxy"), (&c, "ax")]);
    fs::remove_file(&b).unwrap();
    fs::rename(&c, &b).unwrap();
    fs::remove_dir(&nested).unwrap();
    ask(lines, &[(&a, "ay"), (&b, "ax")]);
    fs::remove_file(&a).unwrap();
    fs::remove_file(&b).unwrap();
    ask(lines, &[]);
}

#[test]
fn oversized_lines_remain_complete() {
    let server = Server::with_options("large", &["--cache-lines", "--cache-mib=1"]);
    let path = server.path.join("a");
    for size in [5, 1_100_000, 1_100_000, 7] {
        let bytes = vec![b'a'; size];
        fs::write(&path, &bytes).unwrap();
        let mut expected = format!("{}:", path.display()).into_bytes();
        expected.extend(bytes);
        expected.push(10);
        for _ in 0..2 {
            let mut data = vec![];
            assert_eq!(
                ipc::request(&server.name, "auto\tlines\ta", &mut data).unwrap(),
                1
            );
            assert_eq!(data.len(), expected.len());
            assert!(data == expected);
        }
    }
}

#[test]
fn channels_publish_complete_replies_and_recover() {
    let server = Server::with_options("channel", &["--cache-lines"]);
    let a = server.path.join("a");
    let b = server.path.join("b");
    let prefix = format!("{}:", a.display());
    for mode in ["shared", "stream", "mailbox", "park", "adaptive", "shared"] {
        let shared = mode != "stream";
        let mut channel = if mode == "adaptive" {
            ipc::Channel::adaptive(&server.name)
        } else if mode == "park" {
            ipc::Channel::parked(&server.name)
        } else if mode == "mailbox" {
            ipc::Channel::mailbox(&server.name)
        } else {
            ipc::Channel::connect(&server.name, shared)
        }
        .unwrap();
        for size in [9, 4 * 1024 * 1024 - prefix.len() - 1, 4 * 1024 * 1024, 7] {
            let mut data = vec![b'x'; size];
            data[2] = 0;
            data[3] = 255;
            fs::write(&a, &data).unwrap();
            let reply = channel.request("auto\tlines\tx").unwrap();
            assert_eq!(reply.matches, 1);
            assert_eq!(
                reply.mapped,
                shared && size + prefix.len() < (4 * 1024 * 1024)
            );
            assert_eq!(reply.bytes.len(), size + prefix.len() + 1);
            assert!(reply.bytes.starts_with(prefix.as_bytes()) && reply.bytes.ends_with(b"\n"));
            assert!(reply.bytes[prefix.len()..reply.bytes.len() - 1] == data);
            assert!(channel.request("auto\tlines\t(").is_err());
            assert!(channel.request("lines\tx\nstop").is_err());
            let empty = channel.request("auto\tlines\tabsent").unwrap();
            assert_eq!(
                (empty.matches, empty.bytes, empty.mapped),
                (0, &[][..], shared)
            );
            let count = channel.request("auto\tcount\tx").unwrap();
            assert_eq!(count.bytes, format!("{prefix}1\n").as_bytes());
        }
        fs::write(&a, vec![b'y'; 2_500_000]).unwrap();
        fs::write(&b, vec![b'y'; 2_500_000]).unwrap();
        let reply = channel.request("auto\tlines\ty").unwrap();
        assert!(!reply.mapped);
        assert_eq!(reply.matches, 2);
        let expected = [a.clone(), b.clone()]
            .map(|p| format!("{}:{}\n", p.display(), "y".repeat(2_500_000)))
            .concat();
        assert!(reply.bytes == expected.as_bytes());
        fs::remove_file(&b).unwrap();
    }
    fs::write(&a, b"xyz").unwrap();
    server.check(&["--shared", "xyz"], 0, format!("{prefix}xyz\n").as_bytes());
    server.check(&["--shared", "none"], 1, b"");
    server.check(&["--shared", "--stop"], 2, b"");
    server.check(&["xyz"], 0, format!("{prefix}xyz\n").as_bytes());
}

#[test]
fn failed_batch_keeps_all_old_answers() {
    use std::os::windows::fs::OpenOptionsExt;
    let server = Server::with_options("batch", &["--cache-lines", "--cache-queries=2"]);
    let a = server.path.join("a");
    let b = server.path.join("b");
    fs::write(&b, b"b").unwrap();
    let mut channel = ipc::Channel::connect(&server.name, true).unwrap();
    let records = |x: &str, y: &str| format!("{}:{x}\n{}:{y}\n", a.display(), b.display());
    assert_eq!(
        channel.request("auto\tlines\t.").unwrap().bytes,
        records("a", "b").as_bytes()
    );
    fs::write(&a, b"aaaa").unwrap();
    fs::write(&b, b"bb").unwrap();
    let lock = fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&b)
        .unwrap();
    assert!(channel.request("auto\tlines\t.").is_err());
    assert_eq!(
        channel.request("lines\t.").unwrap().bytes,
        records("a", "b").as_bytes()
    );
    drop(lock);
    assert_eq!(
        channel.request("auto\tlines\t.").unwrap().bytes,
        records("aaaa", "bb").as_bytes()
    );
    for p in ["a", "b", "bb", "x", "aaaa"] {
        let reply = channel.request(&format!("auto\tlines\t{p}")).unwrap();
        assert_eq!(reply.matches, u64::from(p != "x"));
    }
    assert_eq!(
        channel.request("auto\tlines\t.").unwrap().bytes,
        records("aaaa", "bb").as_bytes()
    );
}

#[test]
fn pipe_client_session_refreshes_and_releases() {
    use std::io::{Read, Write};
    let server = Server::with_options("shared-cli", &["--cache-lines"]);
    let file = server.path.join("a");
    let mut child = Command::new(EXE)
        .arg(format!("--connect={}", server.name))
        .args(["--shared", "--session"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut header = String::new();
    reader.read_line(&mut header).unwrap();
    assert_eq!(header, "ready\n");
    for size in [1, 4200, 11, 12, 12, 5900, 2] {
        let text = "x".repeat(size);
        fs::write(&file, &text).unwrap();
        writeln!(input, "lines\tx").unwrap();
        let expected = format!("{}:{text}\n", file.display());
        let frame = format!("data\t{}\n{expected}ok\t1\n", expected.len());
        let mut data = vec![0; frame.len()];
        reader.read_exact(&mut data).unwrap();
        assert!(data == frame.as_bytes());
    }
    writeln!(input, "quit").unwrap();
    assert!(child.wait().unwrap().success());
    server.check(
        &["--cached", "xx"],
        0,
        format!("{}:xx\n", file.display()).as_bytes(),
    );
}

#[test]
fn mailbox_sleeps_recovers_and_reconnects() {
    let server = Server::with_options("mailbox", &["--cache-lines"]);
    let file = server.path.join("a");
    let expected = format!("{}:a\n", file.display());
    for mode in ["park", "mailbox", "adaptive"] {
        let mut channel = if mode == "adaptive" {
            ipc::Channel::adaptive(&server.name)
        } else if mode == "park" {
            ipc::Channel::parked(&server.name)
        } else {
            ipc::Channel::mailbox(&server.name)
        }
        .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(8));
        assert!(channel.request("auto\tlines\t[").is_err());
        assert!(channel.request("mailbox-v1").is_err());
        assert!(channel.request("park-v1").is_err());
        assert!(channel.request("adaptive-v1").is_err());
        for length in [4085, 4086, 8192, 32768] {
            let q = format!("auto\tlines\t{}", "x".repeat(length));
            assert_eq!(channel.request(&q).unwrap().matches, 0);
        }
        for i in 0..500 {
            let q = if i % 2 == 0 { "a" } else { "ø" };
            let ans = channel.request(&format!("auto\tlines\t{q}")).unwrap();
            assert_eq!(
                ans.bytes,
                if i % 2 == 0 { expected.as_bytes() } else { b"" }
            );
        }
    }
    server.check(&["--adaptive", "a"], 0, expected.as_bytes());
    server.check(&["--adaptive", "--park", "a"], 2, b"");
    server.check(&["--park", "a"], 0, expected.as_bytes());
    server.check(&["--mailbox", "--park", "a"], 2, b"");
    server.check(&["--park", "--stop"], 2, b"");
    server.check(&["--mailbox", "a"], 0, expected.as_bytes());
    server.check(&["--mailbox", "--shared", "a"], 2, b"");
    server.check(&["--mailbox", "--stop"], 2, b"");
}

#[test]
fn parked_client_exit_releases_idle_server() {
    use std::time::{Duration, Instant};
    let server = Server::with_options("parked-exit", &["--cache-lines"]);
    let mut child = Command::new(EXE)
        .arg(format!("--connect={}", server.name))
        .args(["--park", "--session"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready, "ready\n");
    child.kill().unwrap();
    child.wait().unwrap();
    let mut client = ipc::Channel::parked(&server.name).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while !client.server_sleeping() {
        assert!(Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(client.request("auto\tcount\ta").unwrap().matches, 1);
    drop(client);
    server.check(
        &["--shared", "a"],
        0,
        format!("{}:a\n", server.path.join("a").display()).as_bytes(),
    );
}

#[test]
fn adaptive_wakes_across_poll_boundary() {
    use std::time::{Duration, Instant};
    let server = Server::with_options("adaptive-timing", &["--cache-lines"]);
    let a = server.path.join("a");
    let mut channel = ipc::Channel::adaptive(&server.name).unwrap();
    for i in 0..120 {
        if i % 4 == 0 {
            let limit = Instant::now() + Duration::from_secs(2);
            while !channel.server_sleeping() {
                assert!(Instant::now() < limit);
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let value = format!("row{i}");
        fs::write(&a, &value).unwrap();
        let reply = channel.request("auto\tlines\trow").unwrap();
        assert!(reply.mapped);
        assert_eq!(reply.bytes, format!("{}:{value}\n", a.display()).as_bytes());
        if i % 9 == 0 {
            assert!(channel.request("auto\tlines\t[").is_err());
        }
        assert_eq!(channel.request("auto\tcount\trow").unwrap().matches, 1);
    }
}

#[test]
fn editor_transactions_validate_before_commit() {
    let server = Server::with_options("editor", &["--editor", "--cache-lines"]);
    let mut channel = ipc::Channel::parked(&server.name).unwrap();
    for request in [
        "auto\tlines\ta",
        "changed\ta\tlines\ta",
        "edit\t0\t..\\a\t0:1:62\tlines\tb",
        "edit\t0\ta\t0:1:62\tlines\t[",
        "edit\t0\ta\t0:1:62,3:0:78\tlines\tb",
        "edit\t0\ta\t0:1:ff\tunknown\tb",
    ] {
        assert!(channel.request(request).is_err());
        assert_eq!(channel.request("revision").unwrap().matches, 0);
        assert_eq!(channel.request("lines\ta").unwrap().matches, 1);
    }
    let cmd = ipc::edit_lines(
        0,
        "a",
        &[ipc::Edit {
            offset: 0,
            remove: 1,
            insert: b"b\nb".to_vec(),
        }],
        "b",
    )
    .unwrap();
    let row = format!("{}:b\n", server.path.join("a").display());
    assert_eq!(
        channel.request(&cmd).unwrap().bytes,
        row.repeat(2).as_bytes()
    );
    assert!(channel.request(&cmd).is_err());
    assert_eq!(channel.request("revision").unwrap().matches, 1);
    assert_eq!(channel.request("count\tb").unwrap().matches, 2);
    assert_eq!(channel.request("lines\ta").unwrap().matches, 0);
    assert_eq!(fs::read(server.path.join("a")).unwrap(), b"a\n");
}

#[test]
fn watched_replacements_drop_retained_handles() {
    use std::os::windows::fs::OpenOptionsExt;
    for flag in ["--retain", "--eager"] {
        let server = Server::with_options(flag, &[flag, "--cache-lines"]);
        let mut client = ipc::Channel::segmented(&server.name).unwrap();
        let path = server.path.join("a");
        let temp = server.path.join("b");
        let mut output = vec![];
        let mut check = |client: &mut ipc::Channel, value: &str| {
            let reply = client.request_parts("auto\tlines\t.").unwrap();
            reply.copy_into(&mut output);
            assert_eq!(reply.matches, 1);
            assert_eq!(output, format!("{}:{value}\n", path.display()).as_bytes());
        };
        check(&mut client, "a");
        fs::write(&path, b"b\n").unwrap();
        check(&mut client, "b");
        assert_eq!(
            fs::File::options()
                .read(true)
                .share_mode(0)
                .open(&path)
                .unwrap_err()
                .raw_os_error(),
            Some(32)
        );
        fs::write(&temp, b"c\n").unwrap();
        fs::rename(&temp, &path).unwrap();
        check(&mut client, "c");
        fs::write(&path, b"d\n").unwrap();
        check(&mut client, "d");
        fs::remove_file(&path).unwrap();
        assert_eq!(client.request("auto\tlines\t.").unwrap().matches, 0);
        fs::write(&path, b"e\n").unwrap();
        check(&mut client, "e");
    }
}

#[test]
fn moving_gap_matches_reference_on_both_transports() {
    let server = Server::with_options("gap", &["--editor", "--cache-lines"]);
    let path = server.path.join("a");
    let mut data = b"x\n".repeat(32000);
    let mut output = vec![];
    let mut revision = 0;
    let mut seed = 1601u32;
    let mut both = false;
    for segmented in [true, false, true] {
        let mut client = if segmented {
            ipc::Channel::segmented(&server.name)
        } else {
            ipc::Channel::parked(&server.name)
        }
        .unwrap();
        for _ in 0..50 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut changes = vec![];
            if revision == 0 {
                changes.push(ipc::Edit {
                    offset: 0,
                    remove: 2,
                    insert: data.clone(),
                });
            } else {
                for (slot, anchor) in [8000, 24000, 48000].iter().enumerate() {
                    let value = (seed >> (slot * 8)) as usize;
                    let offset = anchor + value % 256;
                    let remove = value % 7;
                    let insert = [b"x\n" as &[u8], b"", b"xx\nx\n", b"\n\nx"][value % 4].to_vec();
                    changes.push(ipc::Edit {
                        offset,
                        remove,
                        insert,
                    });
                }
                for edit in changes.iter().rev() {
                    data.splice(
                        edit.offset..edit.offset + edit.remove,
                        edit.insert.iter().copied(),
                    );
                }
            }
            let cmd = ipc::edit_lines(revision, "a", &changes, "x").unwrap();
            revision += 1;
            let mut expected = vec![];
            let prefix = format!("{}:", path.display());
            for line in data.split(|&c| c == 10).filter(|row| row.contains(&b'x')) {
                expected.extend_from_slice(prefix.as_bytes());
                expected.extend_from_slice(line);
                expected.push(10);
            }
            let answer = client.request_parts(&cmd).unwrap();
            assert!(answer.mapped);
            both |= !answer.slices[0].is_empty() && !answer.slices[1].is_empty();
            answer.copy_into(&mut output);
            assert!(output == expected, "revision {revision}");
            assert!(client.request("lines\tx").unwrap().bytes == expected);
        }
    }
    assert!(both);
    let mut channel = ipc::Channel::segmented(&server.name).unwrap();
    let expected = output.clone();
    let mut large = vec![b'x'; 4 * 1024 * 1024];
    large.push(10);
    for chunk in large.rchunks(256 * 1024) {
        let cmd = ipc::edit_lines(
            revision,
            "a",
            &[ipc::Edit {
                offset: 0,
                remove: 0,
                insert: chunk.to_vec(),
            }],
            "x",
        )
        .unwrap();
        let _ = channel.request_parts(&cmd).unwrap();
        revision += 1;
    }
    let answer = channel.request_parts("lines\tx").unwrap();
    assert!(!answer.mapped);
    answer.copy_into(&mut output);
    let mut full = format!("{}:", path.display()).into_bytes();
    full.extend_from_slice(&large);
    full.extend_from_slice(&expected);
    assert!(output == full);
    assert_eq!(channel.request("lines\tnot-present").unwrap().matches, 0);
}

#[test]
fn copying_segments_covers_streaming_edges() {
    let bytes: Vec<u8> = (0..250000).map(|i| (i % 251) as u8).collect();
    let mut output = Vec::new();
    for i in 0..=64 {
        for n in [0, 1, 16383, 16384, 16385, 17001, 103111] {
            let answer = ipc::Parts {
                matches: 0,
                slices: [&bytes[..i], &bytes[i..i + n]],
                mapped: true,
            };
            answer.copy_into(&mut output);
            assert!(output == bytes[..i + n]);
        }
    }
}

#[test]
fn owned_updates_recover_from_eviction_replacement_and_reconnection() {
    for flat in [true, false] {
        let server =
            Server::with_options("owned", &["--eager", "--cache-lines", "--cache-queries=2"]);
        let mut client = ipc::Channel::segmented(&server.name).unwrap();
        let path = server.path.join("a");
        let other = server.path.join("b");
        let mut lines = if flat {
            ipc::Lines::contiguous()
        } else {
            ipc::Lines::default()
        };
        let mut alternate = ipc::Lines::default();
        let mut output = vec![];
        for i in 0..20 {
            let input = if i % 5 == 4 {
                b"skip".to_vec()
            } else {
                b"hit\xff\n".repeat(i * 400 + 1)
            };
            if i % 3 == 0 {
                fs::write(&other, &input).unwrap();
                fs::rename(&other, &path).unwrap();
            } else {
                fs::write(&path, &input).unwrap();
            }
            if i % 4 == 1 {
                client.update_lines("hit", &mut alternate).unwrap();
            }
            let expected = if i % 5 == 4 { 0 } else { i * 400 + 1 };
            assert_eq!(
                client.update_lines("hit", &mut lines).unwrap(),
                expected as u64
            );
            lines.copy_into(&mut output);
            let mut row = format!("{}:hit", path.display()).into_bytes();
            row.extend_from_slice(b"\xff\n");
            assert_eq!(output, row.repeat(expected));
            if flat {
                assert_eq!(lines.as_bytes(), Some(output.as_slice()));
            }
            client.update_lines("hit", &mut lines).unwrap();
            assert_eq!(lines.transferred(), 16);
            if i % 4 == 2 {
                client.update_lines("a", &mut alternate).unwrap();
                client.update_lines("skip", &mut alternate).unwrap();
            }
        }
        fs::write(&path, b"after\n").unwrap();
        assert_eq!(client.update_lines("after", &mut lines).unwrap(), 1);
        drop(client);
        fs::remove_file(&path).unwrap();
        assert_eq!(lines.matches(), 1);
        let mut again = ipc::Channel::segmented(&server.name).unwrap();
        assert_eq!(again.update_lines("after", &mut lines).unwrap(), 0);
        assert!(lines.is_empty());
    }
}

#[test]
fn owned_updates_cross_frame_limit_and_coexist_with_mapped_queries() {
    let server = Server::with_options("oversize-lines", &["--cache-lines"]);
    let path = server.path.join("a");
    let mut client = ipc::Channel::segmented(&server.name).unwrap();
    let mut lines = ipc::Lines::contiguous();
    let line = format!("{}:hit\n", path.display());
    let n = (4 * 1024 * 1024 / line.len()) + 1;
    fs::write(&path, b"hit\n".repeat(n)).unwrap();
    assert_eq!(client.update_lines("hit", &mut lines).unwrap(), n as u64);
    assert!(lines.transferred() > 4 * 1024 * 1024);
    assert!(lines.as_bytes().unwrap() == line.repeat(n).as_bytes());
    assert_eq!(client.update_lines("hit", &mut lines).unwrap(), n as u64);
    assert_eq!(lines.transferred(), 16);
    fs::write(&path, b"hit\n").unwrap();
    let ordinary = client.request("auto\tlines\thit").unwrap();
    assert!(ordinary.mapped);
    assert_eq!(ordinary.bytes, line.as_bytes());
    assert_eq!(client.update_lines("hit", &mut lines).unwrap(), 1);
    assert_eq!(lines.as_bytes().unwrap(), line.as_bytes());
    assert!(client.update_lines("[", &mut lines).is_err());
    assert_eq!(lines.as_bytes().unwrap(), line.as_bytes());
    assert_eq!(
        client.request("auto\tlines\thit").unwrap().bytes,
        line.as_bytes()
    );
}

#[test]
fn burst_wakes_on_edits_and_preserves_private_copies() {
    use std::time::Duration;
    let server = Server::with_options("burst", &["--eager", "--cache-lines"]);
    let mut client = ipc::Channel::burst(&server.name).unwrap();
    let a = server.path.join("a");
    let b = server.path.join("b");
    let mut lines = ipc::Lines::default();
    let mut out = Vec::new();
    for i in 0..120 {
        let n = if i % 7 == 0 { 0 } else { 17 * i + 1 };
        let row = format!("hit-{i}\n");
        let bytes = row.repeat(n);
        if i % 3 == 0 {
            fs::write(&b, bytes).unwrap();
            fs::rename(&b, &a).unwrap();
        } else {
            fs::write(&a, bytes).unwrap();
        }
        if i % 4 == 0 {
            std::thread::sleep(Duration::from_millis(2));
        }
        out.clear();
        out.push(0xff);
        assert_eq!(
            client.update_for_copy("hit", &mut lines, &mut out).unwrap(),
            n as u64
        );
        assert_eq!(out, [0xff]);
        lines.copy_into(&mut out);
        let expected = format!("{}:{row}", a.display()).repeat(n);
        assert!(out == expected.as_bytes());
        if i % 5 == 0 {
            assert!(client.update_for_copy("[", &mut lines, &mut out).is_err());
            assert!(out == expected.as_bytes());
            assert_eq!(lines.matches(), n as u64);
        }
    }
    drop(client);
    let mut again = ipc::Channel::burst(&server.name).unwrap();
    fs::remove_file(a).unwrap();
    assert_eq!(again.update_lines("hit", &mut lines).unwrap(), 0);
    assert!(lines.is_empty());
}

#[test]
fn burst_falls_back_to_frames_and_reuses_the_connection() {
    let server = Server::with_options("burst-frames", &["--cache-lines"]);
    let path = server.path.join("a");
    let mut channel = ipc::Channel::burst(&server.name).unwrap();
    let mut lines = ipc::Lines::contiguous();
    let row = format!("{}:hit\n", path.display());
    let n = 4 * 1024 * 1024 / row.len() + 1;
    fs::write(&path, b"hit\n".repeat(n)).unwrap();
    let mut out = Vec::with_capacity(1);
    assert_eq!(
        channel
            .update_for_copy("hit", &mut lines, &mut out)
            .unwrap(),
        n as u64
    );
    lines.copy_into(&mut out);
    assert!(out == row.repeat(n).as_bytes());
    assert!(channel.request(&"x".repeat(5000)).is_err());
    assert_eq!(channel.update_lines("hit", &mut lines).unwrap(), n as u64);
    assert_eq!(lines.transferred(), 16);
    assert!(channel.request("burst-v1").is_err());
    assert_eq!(
        channel.request("auto\tcount\thit").unwrap().matches,
        n as u64
    );
}

#[test]
fn burst_rereads_every_edit_during_preparation() {
    let server = Server::with_options("burst-preempt", &["--eager", "--cache-lines"]);
    let path = server.path.join("a");
    let mut client = ipc::Channel::burst(&server.name).unwrap();
    let mut lines = ipc::Lines::default();
    let mut out = Vec::new();
    let mut body = b"unmatched\n".repeat(48000);
    for round in 0..96 {
        let offset = (round * 379 % 47000) * 10;
        let row = format!("hit-{round:05}\n");
        body[offset..offset + 10].copy_from_slice(row.as_bytes());
        fs::write(&path, &body).unwrap();
        if round % 3 == 0 {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(
            client
                .update_for_copy("hit-", &mut lines, &mut out)
                .unwrap(),
            1
        );
        lines.copy_into(&mut out);
        assert_eq!(out, format!("{}:{row}", path.display()).as_bytes());
        assert_eq!(client.request("auto\tcount\thit-").unwrap().matches, 1);
        body[offset..offset + 10].copy_from_slice(b"unmatched\n");
    }
}

#[test]
fn staged_copy_survives_disconnect_errors_and_revisions() {
    let server = Server::with_options("stage", &["--eager", "--cache-lines"]);
    let path = server.path.join("a");
    let mut lines = ipc::Lines::default();
    let mut scratch = Vec::with_capacity(550000);
    for connection in 0..3 {
        let mut channel = ipc::Channel::burst(&server.name).unwrap();
        for n in [7000, 7001, 7000, 7000, 1, 0, 5000] {
            let body = format!("hit {connection} {n}\n");
            fs::write(&path, body.repeat(n)).unwrap();
            let row = format!("{}:{body}", path.display());
            let answer = channel.stage_copy("hit", &mut lines, scratch).unwrap();
            assert_eq!(answer.matches(), n as u64);
            let result = answer.finish();
            assert!(result.bytes == row.repeat(n).as_bytes());
            if n == 7000 {
                assert!(
                    channel
                        .stage_copy("[", &mut lines, Vec::with_capacity(512 * 1024))
                        .is_err()
                );
            }
            scratch = result.bytes;
            scratch.fill(255);
            let mut independent = Vec::new();
            lines.copy_into(&mut independent);
            assert!(independent == row.repeat(n).as_bytes());
        }
    }
}
