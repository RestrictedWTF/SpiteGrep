use super::{
    output::{Show, Style},
    paths::Filter,
};
use std::{
    env,
    ffi::OsString,
    io::{self, IsTerminal, Read},
    path::PathBuf,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum Case {
    #[default]
    Sensitive,
    Fold,
    Smart,
}

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum Binary {
    #[default]
    Detect,
    Text,
    Report,
}

#[derive(Default)]
pub struct Options {
    pub filter: Filter,
    pub style: Style,
    pub binary: Binary,
    pub case: Case,
    pub fixed: bool,
    pub word: bool,
    pub whole: bool,
    pub ascii: bool,
    pub files: bool,
    pub expressions: Vec<String>,
    pub explicit: bool,
    pub one_shot: bool,
    pub numbered: Option<bool>,
    pub names: Option<bool>,
    pub color: Option<bool>,
    pub heading: Option<bool>,
    pub ordered: bool,
    pub count: bool,
    pub multiline: bool,
    pub dotall: bool,
    pub crlf: bool,
    pub zero: bool,
}

fn takes_value(key: &str) -> bool {
    matches!(
        key,
        "-e" | "-f"
            | "-g"
            | "-t"
            | "-T"
            | "-j"
            | "-A"
            | "-B"
            | "-C"
            | "-m"
            | "-M"
            | "-r"
            | "-d"
            | "--regexp"
            | "--file"
            | "--glob"
            | "--iglob"
            | "--type"
            | "--type-not"
            | "--threads"
            | "--after-context"
            | "--before-context"
            | "--context"
            | "--max-count"
            | "--max-columns"
            | "--replace"
            | "--max-depth"
            | "--ignore-file"
            | "--max-filesize"
            | "--color"
            | "--field-match-separator"
            | "--field-context-separator"
            | "--context-separator"
            | "--path-separator"
            | "--sort"
            | "--type-add"
            | "--type-clear"
    )
}

fn number(text: &str) -> Result<u64> {
    let (value, unit) = match text.as_bytes().last() {
        Some(b'K') => (&text[..text.len() - 1], 1024),
        Some(b'M') => (&text[..text.len() - 1], 1024 * 1024),
        Some(b'G') => (&text[..text.len() - 1], 1024 * 1024 * 1024),
        _ => (text, 1),
    };
    value
        .parse::<u64>()?
        .checked_mul(unit)
        .ok_or("size overflow".into())
}

fn expand(args: impl Iterator<Item = OsString>) -> Result<Vec<OsString>> {
    let mut list = Vec::new();
    let mut iter = args;
    while let Some(arg) = iter.next() {
        let text = arg.to_str().ok_or("arguments must be UTF-8")?;
        if text == "--" {
            list.push(arg);
            list.extend(iter);
            break;
        }
        if !text.starts_with('-') || text == "-" {
            list.push(arg);
            continue;
        }
        let mut flag = text;
        if !text.starts_with("--") {
            flag = "";
            for (i, c) in text.char_indices().skip(1) {
                let key = format!("-{c}");
                if takes_value(&key) {
                    let rest = &text[i + c.len_utf8()..];
                    let value = if rest.is_empty() {
                        iter.next()
                            .ok_or_else(|| format!("missing value for {key}"))?
                    } else {
                        OsString::from(rest)
                    };
                    list.push(OsString::from(format!(
                        "{key}={}",
                        value.to_str().ok_or("flag value must be UTF-8")?
                    )));
                    break;
                }
                list.push(OsString::from(key));
            }
        }
        if !flag.is_empty() {
            if takes_value(flag) {
                let value = iter
                    .next()
                    .ok_or_else(|| format!("missing value for {flag}"))?;
                list.push(OsString::from(format!(
                    "{flag}={}",
                    value.to_str().ok_or("flag value must be UTF-8")?
                )));
            } else {
                list.push(arg);
            }
        }
    }
    Ok(list)
}

impl Options {
    pub fn arguments() -> Result<Vec<OsString>> {
        expand(env::args_os().skip(1))
    }

    pub fn parse(&mut self, text: &str) -> Result<()> {
        let (key, value) = text.split_once('=').unwrap_or((text, ""));
        if takes_value(key) != text.contains('=') {
            return Err(format!("invalid option {text}").into());
        }
        self.one_shot = true;
        let f = &mut self.filter;
        let o = &mut self.style;
        match key {
            "-e" | "--regexp" => {
                self.explicit = true;
                self.expressions.push(value.to_string());
            }
            "-f" | "--file" => {
                self.explicit = true;
                let data = if value == "-" {
                    let mut source = String::new();
                    io::stdin().read_to_string(&mut source)?;
                    source
                } else {
                    std::fs::read_to_string(value)?
                };
                self.expressions.extend(data.lines().map(String::from));
            }
            "-i" | "--ignore-case" => self.case = Case::Fold,
            "-s" | "--case-sensitive" => self.case = Case::Sensitive,
            "-S" | "--smart-case" => self.case = Case::Smart,
            "-F" | "--fixed-strings" => self.fixed = true,
            "--no-fixed-strings" => self.fixed = false,
            "-w" | "--word-regexp" => {
                self.word = true;
                self.whole = false
            }
            "-x" | "--line-regexp" => {
                self.whole = true;
                self.word = false
            }
            "--no-unicode" => self.ascii = true,
            "--unicode" => self.ascii = false,
            "--files" => self.files = true,
            "--hidden" => f.hidden = true,
            "--no-hidden" => f.hidden = false,
            "--no-ignore" => f.no_ignore = true,
            "--ignore" => f.no_ignore = false,
            "--no-ignore-vcs" => f.no_vcs = true,
            "--no-ignore-global" => f.no_global = true,
            "--no-ignore-exclude" => f.no_exclude = true,
            "--no-ignore-dot" => f.no_dot = true,
            "--no-ignore-parent" => f.no_parent = true,
            "--no-require-git" => f.no_repo = true,
            "--ignore-file-case-insensitive" => f.fold = true,
            "--ignore-file" => f.external.push(PathBuf::from(value)),
            "--no-ignore-files" => f.external.clear(),
            "-g" | "--glob" | "--iglob" => f.globs.push((value.to_owned(), key == "--iglob")),
            "--glob-case-insensitive" => f.fold_globs = true,
            "-t" | "--type" => f.types.push((value.to_owned(), true)),
            "-T" | "--type-not" => f.types.push((value.to_owned(), false)),
            "--type-add" => f.definitions.push((value.to_owned(), true)),
            "--type-clear" => f.definitions.push((value.to_owned(), false)),
            "-d" | "--max-depth" => f.depth = Some(value.parse()?),
            "--max-filesize" => f.max_bytes = Some(number(value)?),
            "-L" | "--follow" => f.follow = true,
            "--no-follow" => f.follow = false,
            "-u" | "--unrestricted" => {
                f.unrestricted = f.unrestricted.saturating_add(1);
                f.no_ignore = true;
                if f.unrestricted >= 2 {
                    f.hidden = true
                }
                if f.unrestricted >= 3 {
                    self.binary = Binary::Report
                }
            }
            "--sort" => match value {
                "path" => self.ordered = true,
                "none" => self.ordered = false,
                _ => return Err("expected --sort path or none".into()),
            },
            "-a" | "--text" => self.binary = Binary::Text,
            "--binary" => self.binary = Binary::Report,
            "--no-binary" | "--no-text" => self.binary = Binary::Detect,
            "-U" | "--multiline" => self.multiline = true,
            "--multiline-dotall" => self.dotall = true,
            "--crlf" => self.crlf = true,
            "--null-data" => self.zero = true,
            "-N" | "--no-line-number" => self.numbered = Some(false),
            "-H" | "--with-filename" => self.names = Some(true),
            "-I" | "--no-filename" => self.names = Some(false),
            "--column" => o.column = true,
            "--no-column" => o.column = false,
            "-b" | "--byte-offset" => o.offset = true,
            "--heading" => self.heading = Some(true),
            "--no-heading" => self.heading = Some(false),
            "-o" | "--only-matching" => o.only = true,
            "-0" | "--null" => o.null = true,
            "-v" | "--invert-match" => o.invert = true,
            "--include-zero" => o.include_zero = true,
            "--trim" => o.trim = true,
            "--vimgrep" => o.vim = true,
            "-q" | "--quiet" => o.show = Show::Quiet,
            "-l" | "--files-with-matches" => o.show = Show::With,
            "--files-without-match" => o.show = Show::Without,
            "--count-matches" => o.show = Show::Matches,
            "--json" => o.show = Show::Json,
            "--color" => {
                self.color = match value {
                    "always" | "ansi" => Some(true),
                    "never" => Some(false),
                    "auto" => None,
                    _ => return Err("unknown color setting".into()),
                }
            }
            "--pretty" | "-p" => {
                self.color = Some(true);
                self.numbered = Some(true);
                self.heading = Some(true)
            }
            "-A" | "--after-context" => o.after = value.parse()?,
            "-B" | "--before-context" => o.before = value.parse()?,
            "-C" | "--context" => {
                o.before = value.parse()?;
                o.after = o.before;
            }
            "-m" | "--max-count" => o.limit = Some(value.parse()?),
            "-M" | "--max-columns" => o.max_columns = Some(value.parse()?),
            "--max-columns-preview" => o.preview = true,
            "-r" | "--replace" => o.replace = Some(value.as_bytes().to_vec()),
            "--context-separator" => o.context_sep = Some(value.as_bytes().to_vec()),
            "--no-context-separator" => o.no_separator = true,
            "--field-match-separator" => o.match_sep = Some(value.as_bytes().to_vec()),
            "--field-context-separator" => o.field_sep = Some(value.as_bytes().to_vec()),
            "--path-separator" => {
                o.path_sep = match value.as_bytes() {
                    [b] => Some(*b),
                    [] => None,
                    _ => return Err("expected one path separator byte".into()),
                }
            }
            _ => return Err(format!("unsupported flag {text}").into()),
        }
        Ok(())
    }

    pub fn finish(&mut self, args: &mut Vec<OsString>) -> Result<()> {
        if !self.files && !self.explicit {
            if args.is_empty() {
                return Err("expected PATTERN [PATH ...]".into());
            }
            self.expressions.push(
                args.remove(0)
                    .into_string()
                    .map_err(|_| "pattern must be UTF-8")?,
            );
        }
        if args.is_empty() {
            self.filter.implicit_root = self.files || io::stdin().is_terminal();
            args.push(if self.filter.implicit_root { "." } else { "-" }.into());
        }
        if self.files && self.explicit {
            return Err("--files cannot take expressions".into());
        }
        let tty = io::stdout().is_terminal();
        let s = &mut self.style;
        s.color = self
            .color
            .unwrap_or(tty && env::var_os("NO_COLOR").is_none());
        s.heading = self.heading.unwrap_or(tty && !s.vim);
        s.names = self
            .names
            .unwrap_or(s.vim || args.len() > 1 || std::path::Path::new(&args[0]).is_dir());
        s.column |= s.vim;
        s.numbered = self
            .numbered
            .unwrap_or(s.column || (tty && args[0] != "-") || s.show == Show::Json);
        if self.count && s.show == Show::Lines {
            s.show = if s.only { Show::Matches } else { Show::Count };
        }
        if self.zero && self.crlf {
            return Err("--null-data conflicts with --crlf".into());
        }
        Ok(())
    }

    pub fn pattern(&self) -> Option<String> {
        if self.expressions.len() != 1
            || self.word
            || self.whole
            || self.multiline
            || self.zero
            || self.crlf
            || !self.style.plain()
        {
            return None;
        }
        let value = &self.expressions[0];
        if value.contains(['\n', '\0'])
            || (!self.fixed
                && (value.contains("\\n") || value.contains("\\x00") || value.contains("\\x0A")))
        {
            return None;
        }
        let simple = value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" _-".contains(&b));
        if self.case == Case::Smart && !simple {
            return None;
        }
        let fold = self.case == Case::Fold
            || self.case == Case::Smart && !value.bytes().any(|b| b.is_ascii_uppercase());
        let mut expr = String::new();
        if self.ascii {
            expr.push_str("(?-u)");
        }
        if fold {
            expr.push_str("(?i)");
        }
        if self.fixed && !simple {
            expr.push_str(&regex::escape(value))
        } else {
            expr.push_str(value)
        }
        Some(expr)
    }
}
