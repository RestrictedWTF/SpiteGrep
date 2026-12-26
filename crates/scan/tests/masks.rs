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
