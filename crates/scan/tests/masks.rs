use scan::{Backend, TILE, classify};

fn verify<const F: bool>() {
    let src: Vec<u8> = (0..TILE + 34)
        .map(|n| b"ae\nb=\xff=\x008ab=9a"[n % 14])
        .collect();
    for key in [*b"abba", *b"=8=9", [61, 255, 61, 0], *b"\nae\n"] {
        for width in (0..=130).chain([TILE - 1, TILE, TILE + 1]) {
            for offset in 0..32 {
                let bytes = &src[offset..offset + width];
                let mut expected = vec![0; width.min(TILE).div_ceil(32)];
                classify::<F>(Backend::Scalar, bytes, &mut expected, key);
                for name in ["archmage", "ispc", "highway"] {
                    if let Some(be) = Backend::select(name) {
                        let mut actual = vec![u64::MAX; expected.len()];
                        classify::<F>(be, bytes, &mut actual, key);
                        assert_eq!(actual, expected, "{name} {width} {offset}");
                    }
                }
            }
        }
    }
}

#[test]
fn mask_parity() {
    verify::<true>();
    verify::<false>();
}

#[test]
fn start_offsets() {
    let Some(Backend::Archmage(token)) = Backend::select("archmage") else {
        return;
    };
    let src = b"abbcd\x00a\xff".repeat(40);
    for offset in 0..32 {
        for len in 0..=256 {
            let buf = &src[offset..offset + len];
            for first in [*b"aa", *b"bc", [0, 255]] {
                let mut hits = vec![];
                scan::starts(token, buf, first, |at| {
                    hits.push(at);
                    Ok::<_, ()>(())
                })
                .unwrap();
                let expected: Vec<_> = buf
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| first.contains(c).then_some(i))
                    .collect();
                assert_eq!(hits, expected);
            }
        }
    }
}

#[test]
fn shifted_probes() {
    use scan::Probe;
    let Some(Backend::Archmage(token)) = Backend::select("archmage") else {
        return;
    };
    let src = b"ab\x00cd\xff".repeat(130);
    for i in 0..31 {
        for j in i + 1..32 {
            for len in [0, 1, j, j + 1, j + 31, j + 32, j + 33, 127, 512] {
                for key in [*b"abac", *b"acac", [0, 255, 255, 0]] {
                    let mut offsets = vec![];
                    Probe::Pair(i, j, key)
                        .visit(token, &src[..len], |at| {
                            offsets.push(at);
                            Ok::<_, ()>(())
                        })
                        .unwrap();
                    let expected: Vec<_> = (0..len.saturating_sub(j))
                        .filter(|k| {
                            let pair = [src[k + i], src[k + j]];
                            key[..2] == pair || key[2..] == pair
                        })
                        .collect();
                    assert_eq!(offsets, expected);
                }
            }
        }
    }
    assert!(matches!(
        Probe::choose(&[b'x'; 1024], b"abc", b"xyz"),
        Probe::Pair(..)
    ));
    assert!(matches!(
        Probe::choose(&[b'_'; 1024], b"abc", b"xyz"),
        Probe::First(_)
    ));
    assert_ne!(
        Probe::choose(&[b'a'; 1024], b"abc", b"axc"),
        Probe::choose(&[b'c'; 1024], b"abc", b"axc")
    );
}
