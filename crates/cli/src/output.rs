use super::flags::{Binary, Case, Options};
use grep_matcher::{LineTerminator, Match, Matcher, NoCaptures};
use grep_printer::{ColorSpecs, JSONBuilder, StandardBuilder, Stats, SummaryBuilder, SummaryKind};
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{BinaryDetection, Searcher, SearcherBuilder};
use std::{
    io::{self, Read, Write},
    path::Path,
    sync::Mutex,
    time::Instant,
};
use termcolor::{Ansi, NoColor, WriteColor};

#[derive(Clone, Copy, Eq, PartialEq, Default)]
pub enum Show {
    #[default]
    Lines,
    Count,
    With,
    Without,
    Matches,
    Quiet,
    Json,
}

#[derive(Clone, Default, Eq, PartialEq)]
pub struct Style {
    pub show: Show,
    pub numbered: bool,
    pub names: bool,
    pub heading: bool,
    pub color: bool,
    pub offset: bool,
    pub column: bool,
    pub only: bool,
    pub null: bool,
    pub trim: bool,
    pub include_zero: bool,
    pub invert: bool,
    pub vim: bool,
    pub before: usize,
    pub after: usize,
    pub limit: Option<u64>,
    pub max_columns: Option<u64>,
    pub preview: bool,
    pub match_sep: Option<Vec<u8>>,
    pub field_sep: Option<Vec<u8>>,
    pub context_sep: Option<Vec<u8>>,
    pub no_separator: bool,
    pub path_sep: Option<u8>,
    pub replace: Option<Vec<u8>>,
}

impl Style {
    pub fn plain(&self) -> bool {
        matches!(self.show, Show::Count | Show::Lines)
            && *self
                == Self {
                    show: self.show,
                    names: self.names,
                    numbered: self.numbered,
                    ..Self::default()
                }
    }

    pub fn separate(&self) -> bool {
        self.show == Show::Lines
            && (self.heading || (!self.no_separator && (self.before != 0 || self.after != 0)))
    }

    pub fn between(&self, out: &mut impl Write) -> io::Result<()> {
        if self.separate() {
            if !self.heading {
                out.write_all(self.context_sep.as_deref().unwrap_or(b"--"))?;
            }
            out.write_all(b"\n")?;
        }
        Ok(())
    }

    pub fn file(&self, path: &Path, out: &mut impl Write) -> io::Result<()> {
        if self.color {
            return grep_printer::PathPrinterBuilder::new()
                .color_specs(ColorSpecs::default_with_color())
                .separator(self.path_sep)
                .terminator(if self.null { 0 } else { 10 })
                .build(Ansi::new(out))
                .write(path);
        }
        let path = path.to_string_lossy();
        if let Some(sep) = self.path_sep {
            for b in path.bytes() {
                out.write_all(&[if b == b'\\' || b == b'/' { sep } else { b }])?
            }
        } else {
            out.write_all(path.as_bytes())?;
        }
        out.write_all(if self.null { b"\0" } else { b"\n" })
    }
}

struct LineMatcher<'a>(&'a RegexMatcher);

impl Matcher for LineMatcher<'_> {
    type Error = <RegexMatcher as Matcher>::Error;
    type Captures = NoCaptures;
    fn new_captures(&self) -> Result<NoCaptures, Self::Error> {
        Ok(NoCaptures::new())
    }
    fn find_at(&self, haystack: &[u8], at: usize) -> Result<Option<Match>, Self::Error> {
        self.0.find_at(haystack, at)
    }
}

pub struct Rich {
    matcher: RegexMatcher,
    builder: SearcherBuilder,
    standard: StandardBuilder,
    summary: SummaryBuilder,
    json: JSONBuilder,
    stats: Mutex<Stats>,
    start: Instant,
    binary: Binary,
    pub style: Style,
}

impl Rich {
    pub fn new(options: &Options) -> Result<Self, grep_regex::Error> {
        let style = options.style.clone();
        let byte = if options.zero { 0 } else { b'\n' };
        let mut regex = RegexMatcherBuilder::new();
        regex
            .case_insensitive(options.case == Case::Fold)
            .case_smart(options.case == Case::Smart)
            .fixed_strings(options.fixed)
            .word(options.word)
            .whole_line(options.whole)
            .unicode(!options.ascii)
            .multi_line(true)
            .dot_matches_new_line(options.multiline && options.dotall);
        if options.crlf {
            regex.crlf(true);
        }
        if !options.multiline && !options.crlf {
            regex.line_terminator(Some(byte));
        }
        let binary = if options.zero {
            Binary::Text
        } else {
            options.binary
        };
        if binary != Binary::Text {
            regex.ban_byte(Some(0));
        }
        let matcher = regex.build_many(&options.expressions)?;
        let mut builder = SearcherBuilder::new();
        builder
            .line_number(style.numbered)
            .line_terminator(if options.crlf {
                LineTerminator::crlf()
            } else {
                LineTerminator::byte(byte)
            })
            .multi_line(options.multiline)
            .before_context(style.before)
            .after_context(style.after)
            .invert_match(style.invert)
            .max_matches(style.limit);
        let mut standard = StandardBuilder::new();
        let colors = ColorSpecs::default_with_color();
        let term = style.null.then_some(0);
        standard
            .color_specs(colors.clone())
            .path(style.names)
            .heading(style.heading)
            .path_terminator(term)
            .separator_path(style.path_sep)
            .only_matching(style.only)
            .byte_offset(style.offset)
            .column(style.column)
            .per_match(style.vim)
            .per_match_one_line(style.vim)
            .replacement(style.replace.clone())
            .trim_ascii(style.trim)
            .max_columns(style.max_columns)
            .max_columns_preview(style.preview);
        if let Some(sep) = &style.match_sep {
            standard.separator_field_match(sep.clone());
        }
        if let Some(sep) = &style.field_sep {
            standard.separator_field_context(sep.clone());
        }
        if style.no_separator || style.context_sep.is_some() {
            standard.separator_context(if style.no_separator {
                None
            } else {
                style.context_sep.clone()
            });
        }
        let mut summary = SummaryBuilder::new();
        summary
            .kind(match style.show {
                Show::With => SummaryKind::PathWithMatch,
                Show::Without => SummaryKind::PathWithoutMatch,
                Show::Matches => SummaryKind::CountMatches,
                Show::Quiet => SummaryKind::QuietWithMatch,
                _ => SummaryKind::Count,
            })
            .path(style.names)
            .color_specs(colors)
            .path_terminator(term)
            .separator_path(style.path_sep)
            .exclude_zero(!style.include_zero);
        if let Some(sep) = &style.match_sep {
            summary.separator_field(sep.clone());
        }
        let mut json = JSONBuilder::new();
        json.replacement(style.replace.clone());
        Ok(Self {
            style,
            matcher,
            builder,
            standard,
            summary,
            json,
            stats: Mutex::new(Stats::new()),
            start: Instant::now(),
            binary,
        })
    }

    pub fn worker(&self) -> Searcher {
        self.builder.build()
    }

    pub fn stream(
        &self,
        search: &mut Searcher,
        path: &Path,
        explicit: bool,
        reader: impl Read,
        out: &mut impl Write,
    ) -> io::Result<bool> {
        let binary = match self.binary {
            Binary::Text => BinaryDetection::none(),
            Binary::Detect if !explicit => BinaryDetection::quit(0),
            _ => BinaryDetection::convert(0),
        };
        search.set_binary_detection(binary);
        if self.style.show == Show::Json {
            let mut printer = self.json.build(out);
            let mut sink = printer.sink_with_path(&self.matcher, path);
            self.search(search, reader, &mut sink)?;
            *self
                .stats
                .lock()
                .map_err(|_| io::Error::other("statistics lock"))? += sink.stats().clone();
            return Ok(sink.has_match());
        }
        if self.style.color {
            self.print(search, path, reader, Ansi::new(out))
        } else {
            self.print(search, path, reader, NoColor::new(out))
        }
    }

    fn search(
        &self,
        search: &mut Searcher,
        reader: impl Read,
        sink: impl grep_searcher::Sink<Error = io::Error>,
    ) -> io::Result<()> {
        if self.style.invert && self.style.limit.is_some() && self.style.after > 0 {
            search.search_reader(LineMatcher(&self.matcher), reader, sink)
        } else {
            search.search_reader(&self.matcher, reader, sink)
        }
    }

    fn print(
        &self,
        search: &mut Searcher,
        path: &Path,
        reader: impl Read,
        out: impl WriteColor,
    ) -> io::Result<bool> {
        if self.style.show == Show::Lines {
            let mut printer = self.standard.build(out);
            let mut sink = printer.sink_with_path(&self.matcher, path);
            self.search(search, reader, &mut sink)?;
            Ok(sink.has_match())
        } else {
            let mut printer = self.summary.build(out);
            let mut sink = printer.sink_with_path(&self.matcher, path);
            self.search(search, reader, &mut sink)?;
            Ok(sink.has_match())
        }
    }

    pub fn finish(&self, out: &mut impl Write) -> io::Result<()> {
        if self.style.show == Show::Json {
            let elapsed = self.start.elapsed();
            let stats = self
                .stats
                .lock()
                .map_err(|_| io::Error::other("statistics lock"))?;
            let row = serde_json::json!({"type":"summary","data":{"stats":&*stats,"elapsed_total":{"human":format!("{:.6}s",elapsed.as_secs_f64()),"secs":elapsed.as_secs(),"nanos":elapsed.subsec_nanos()}}});
            writeln!(out, "{row}")?;
        }
        Ok(())
    }
}
