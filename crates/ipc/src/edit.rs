use std::{fmt::Write, io};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Edit {
    pub offset: usize,
    pub remove: usize,
    pub insert: Vec<u8>,
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid edit")
}

pub fn edit_lines(revision: u64, path: &str, edits: &[Edit], pattern: &str) -> io::Result<String> {
    if path.is_empty() || path.contains('\t') || edits.is_empty() || edits.len() > 1024 {
        return Err(invalid());
    }
    let mut line = format!("edit\t{revision}\t{path}\t");
    const HEX: &[u8] = b"0123456789abcdef";
    for (i, edit) in edits.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        write!(line, "{}:{}:", edit.offset, edit.remove).unwrap();
        if edit.insert.len() > super::LIMIT.saturating_sub(line.len()) / 2 {
            return Err(invalid());
        }
        for &b in &edit.insert {
            line.push(HEX[(b >> 4) as usize] as char);
            line.push(HEX[(b & 15) as usize] as char);
        }
    }
    line.push_str("\tlines\t");
    line.push_str(pattern);
    super::validate(&line)?;
    Ok(line)
}

pub fn parse_edits(payload: &str) -> io::Result<Vec<Edit>> {
    let mut changes = vec![];
    for part in payload.split(',') {
        if changes.len() >= 1024 {
            return Err(invalid());
        }
        let (offset, rest) = part.split_once(':').ok_or_else(invalid)?;
        let (remove, hex) = rest.split_once(':').ok_or_else(invalid)?;
        let (pairs, rem) = hex.as_bytes().as_chunks::<2>();
        if !rem.is_empty() {
            return Err(invalid());
        }
        let mut insert = Vec::with_capacity(pairs.len());
        for pair in pairs {
            let [a, b] = pair.map(|n| (n as char).to_digit(16));
            insert.push((a.ok_or_else(invalid)? * 16 + b.ok_or_else(invalid)?) as u8);
        }
        changes.push(Edit {
            offset: offset.parse().map_err(|_| invalid())?,
            remove: remove.parse().map_err(|_| invalid())?,
            insert,
        });
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn binary_batch_round_trip_and_limits() {
        let changes = [
            Edit {
                offset: 0,
                remove: 1,
                insert: (0..=255).collect(),
            },
            Edit {
                offset: 4,
                remove: 3,
                insert: vec![],
            },
        ];
        let cmd = edit_lines(1, "name", &changes, "a\tb").unwrap();
        assert_eq!(
            parse_edits(cmd.split('\t').nth(3).unwrap()).unwrap(),
            changes
        );
        for s in ["", "0:1:f", "0:1:zz", "0:1:00,", "1:x:", "0:0::"] {
            assert!(parse_edits(s).is_err());
        }
        assert!(edit_lines(1, "a\tb", &changes, "x").is_err());
        assert!(edit_lines(1, "a", &changes, "x\n").is_err());
        assert!(edit_lines(1, "a", &vec![changes[1].clone(); 1025], "x").is_err());
        assert!(edit_lines(1, "a", &changes, &"x".repeat(super::super::LIMIT)).is_err());
    }
}
