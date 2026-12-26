//! The wide search of `file.redact`: every text literal that names a secret or feeds a data source,
//! whatever is around it, in any text that may hold M or DAX. It reads tokens, never refuses a text,
//! and says what it could not follow. The redaction replaces what it finds; the check of the written
//! copy runs it again over the finished file.
//!
//! Role: find token (vocabulary)
//!
//! [`crate::redact_m`] knows the plain shapes and gives each value its kind. Here a value is followed
//! through names: a step, a parameter, a field of a record, a function's argument, body and result,
//! across every query of the file. A name whose value cannot be read in the file (rows of a table, a
//! number, a name nothing defines) is a doubt, told to the caller.

use std::collections::{HashMap, HashSet};

use crate::redact_find::{is_credential_name, is_placeholder, is_plain_word, is_strong_name, plain};
use crate::redact_m::{classify, is_source};

/// Deepest nesting followed; a deeper text is a doubt.
const MAX_DEPTH: usize = 256;
/// Most comments within comments read.
const MAX_COMMENTS: usize = 16;
/// Most names of a function's parentheses read.
const MAX_PARAMETERS: usize = 256;
/// Longest value put together from pieces.
const MAX_JOINED: usize = 4096;
/// Most rounds of names followed through names.
const MAX_ROUNDS: usize = 32;

/// What the search could not settle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Doubt {
    /// A credential whose value comes from rows, a number or a name nothing defines.
    NotFollowed,
    /// An address read from rows that the file holds.
    AddressInRows,
    /// M put together from pieces and evaluated.
    EvaluatedText,
    /// Nested deeper than is followed.
    TooDeep,
    /// A text shaped like a key where no secret is expected.
    KeyLike,
}

#[derive(Debug, Clone, PartialEq)]
enum Tok<'a> {
    /// A name, dotted or quoted; `#table` with its mark.
    Name(String),
    Text(String),
    Number(&'a str),
    Mark(char),
    Arrow,
    Comment(&'a str),
}

#[derive(Debug, Clone)]
struct Token<'a> {
    tok: Tok<'a>,
    start: usize,
    end: usize,
}

/// `s` with its `#(…)` escapes read.
pub(crate) fn unescaped(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = rest.find("#(") {
        out.push_str(rest.get(..at).unwrap_or_default());
        let tail = rest.get(at.saturating_add(2)..).unwrap_or_default();
        let near = tail.bytes().take(64).position(|b| b == b')');
        let read = near.and_then(|n| {
            let mut t = String::new();
            for part in tail.get(..n)?.split(',') {
                match part.trim() {
                    "cr" => t.push('\r'),
                    "lf" => t.push('\n'),
                    "tab" => t.push('\t'),
                    "#" => t.push('#'),
                    hex => t.push(char::from_u32(u32::from_str_radix(hex, 16).ok()?)?),
                }
            }
            Some((t, n.saturating_add(1)))
        });
        match read {
            Some((t, n)) => {
                out.push_str(&t);
                rest = tail.get(n..).unwrap_or_default();
            }
            None => {
                out.push_str("#(");
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

/// A text opened by the quote before `from`: its value and the place after its closing quote.
fn text_at(src: &str, from: usize) -> Option<(String, usize)> {
    let mut at = from;
    loop {
        let end = at.checked_add(src.get(at..)?.find('"')?)?;
        let after = end.checked_add(1)?;
        if src.get(after..)?.starts_with('"') {
            at = after.checked_add(1)?;
            continue;
        }
        return Some((unescaped(&src.get(from..end)?.replace("\"\"", "\"")), after));
    }
}

fn tokens(src: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    let word = |c: char| c.is_alphanumeric() || c == '_';
    while let Some(rest) = src.get(at..).filter(|r| !r.is_empty()) {
        let Some(c) = rest.chars().next() else { break };
        let after = at.saturating_add(c.len_utf8());
        if c.is_whitespace() {
            at = after;
            continue;
        }
        let upto = |n: Option<usize>| at.saturating_add(n.unwrap_or(rest.len()));
        let (tok, end) = if rest.starts_with("//") {
            let end = upto(rest.find('\n'));
            (Tok::Comment(src.get(at..end).unwrap_or_default()), end)
        } else if rest.starts_with("/*") {
            let end = upto(rest.find("*/").map(|n| n.saturating_add(2)));
            (Tok::Comment(src.get(at..end).unwrap_or_default()), end)
        } else if c == '"' {
            match text_at(src, after) {
                Some((v, end)) => (Tok::Text(v), end),
                None => (Tok::Mark('"'), after),
            }
        } else if rest.starts_with("#\"") {
            match text_at(src, after.saturating_add(1)) {
                Some((v, end)) => (Tok::Name(v), end),
                None => (Tok::Mark('#'), after),
            }
        } else if c.is_numeric() {
            let end = upto(rest.find(|c: char| !(word(c) || c == '.')));
            (Tok::Number(src.get(at..end).unwrap_or_default()), end)
        } else if word(c) || c == '#' && rest.chars().nth(1).is_some_and(word) {
            let mut end = after;
            while let Some(n) = src.get(end..).and_then(|r| r.chars().next()) {
                let dot = n == '.'
                    && src
                        .get(end..)
                        .and_then(|r| r.chars().nth(1))
                        .is_some_and(|c| c.is_alphabetic() || c == '_');
                if !(word(n) || dot) {
                    break;
                }
                end = end.saturating_add(n.len_utf8());
            }
            (Tok::Name(src.get(at..end).unwrap_or_default().to_string()), end)
        } else if rest.starts_with("=>") {
            (Tok::Arrow, at.saturating_add(2))
        } else if ["<=", ">=", "<>", "=="].iter().any(|o| rest.starts_with(o)) {
            (Tok::Mark('~'), at.saturating_add(2))
        } else {
            (Tok::Mark(c), after)
        };
        out.push(Token { tok, start: at, end });
        at = end.max(after);
    }
    out
}

/// What a text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A query.
    M,
    /// Any other text (a formula, a script, a description): only names that always name a
    /// credential count, and a formula's calls are no address.
    Free,
}

/// Where a value goes, as far as a secret is concerned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sink {
    kind: &'static str,
    how: How,
    /// It reaches a credential's field or a data source, not only a name that sounds like one.
    certain: bool,
    /// The name it goes to always names a credential (`Password`, where `Key` may be another thing).
    strong: bool,
    /// It is all of what goes there, not a piece of it.
    whole: bool,
}

impl Sink {
    /// How much is known of the value; a name that has two sinks keeps the one that says more.
    fn weight(&self) -> (u8, bool, bool, bool) {
        let how = match self.how {
            How::Trace => 0,
            How::Native => 1,
            How::Evaluated => 2,
            _ if self.kind == "text" => 3,
            _ if self.kind != CREDENTIAL => 4,
            _ => 5,
        };
        (how, self.certain, self.strong, self.whole)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum How {
    /// The value of a credential's field, at any depth.
    Field,
    /// The value of a name that is a credential's, or that a secret is read from.
    Named,
    /// An argument of a source function.
    Argument,
    /// An option of a source function; `true`: a field of the option's own record.
    Option(bool),
    /// The text of a native query.
    Native,
    /// M evaluated from a text.
    Evaluated,
    /// Something a secret is computed from through a table: its texts are names of columns.
    Trace,
}

const CREDENTIAL: &str = "credential";

/// The field of a credential whose name says so.
const FIELD: Sink = Sink {
    kind: CREDENTIAL,
    how: How::Field,
    certain: true,
    strong: true,
    whole: true,
};

impl Sink {
    /// Whether it is the whole address of a source.
    fn is_address(&self) -> bool {
        let of = matches!(self.kind, "server" | "url" | "path" | "connection");
        of && self.certain && self.whole && matches!(self.how, How::Argument | How::Named)
    }

    /// Whether it is a credential's, without a doubt on what the name means.
    fn is_sure(&self) -> bool {
        self.kind == CREDENTIAL && self.strong && self.how != How::Trace
    }
}

/// What the names of the queries stand for.
#[derive(Debug, Default, Clone)]
pub(crate) struct Flow {
    names: HashMap<String, Sink>,
    /// The parameters of the functions of a name: one query's `f` is not another's.
    functions: HashMap<String, HashSet<Vec<String>>>,
    /// Where the arguments of the functions go, by position: for a call that names none
    /// (`library[f]("…")`).
    any: Vec<Option<Sink>>,
    /// The same for each function by its name.
    args: HashMap<String, Vec<Option<Sink>>>,
    defined: HashSet<String>,
    /// The names of the queries themselves.
    queries: HashSet<String>,
    /// The parameters of functions written as an argument of another.
    passed: HashSet<String>,
    /// A record takes its names from a step, and the name of a credential stands in a list.
    named_apart: (bool, bool),
    /// The names of values read from rows written in the file.
    rows: HashSet<String>,
    /// The steps and parameters of each text, which others may use for something else (`Source`).
    locals: HashMap<u64, HashSet<String>>,
    /// Names lead through more names than are followed.
    unfinished: bool,
}

/// What tells a text from another.
fn scope_of(src: &str) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    src.hash(&mut h);
    h.finish()
}

/// A query of the file: the shared name or the table it is, when it is one.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Query<'a> {
    pub own: Option<&'a str>,
    pub table: Option<&'a str>,
    pub text: &'a str,
}

/// A secret literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    pub value: String,
    pub kind: &'static str,
    pub span: (usize, usize),
    /// Replaced at its place only (as [`crate::redact_m::Secret::local`]).
    pub local: bool,
}

/// Everything a text holds, in its order.
#[derive(Debug, Default)]
pub(crate) struct Seen {
    pub found: Vec<Found>,
    /// Every text literal, those of the comments too.
    pub texts: Vec<(String, (usize, usize))>,
    /// The literals that are M themselves, evaluated by the query.
    pub evaluated: HashSet<(usize, usize)>,
    /// Credentials written in pieces, whole.
    pub joined: Vec<String>,
    pub doubts: Vec<Doubt>,
}

#[derive(Debug, Default, Clone)]
struct Frame {
    /// `(`, `[`, `{`; `l`: the bindings of a `let`.
    open: char,
    start: usize,
    call: Option<String>,
    arg: usize,
    name: Option<String>,
    meta: bool,
    /// The record of an item access (`x{[Name = "…"]}`).
    selector: bool,
    /// Holds the name of a credential as a text (`Record.AddField(r, "Password", …)`).
    named: bool,
    /// Its value is a credential's: `[Name = "Password", Value = …]`, `{"Password", …}` in rows.
    keyed: bool,
    /// The arguments of a call that names no function (`f(a)(…)`).
    unnamed: bool,
    /// The values a formula compares with (`IN {…}`).
    compared: bool,
}

#[derive(Debug)]
enum What {
    Text(String),
    Name {
        name: String,
        called: bool,
    },
    /// A number; `true`: one of the codes of a text or a binary.
    Number(bool),
    /// The row or item an `each` reads (`_`, `[Column]`).
    Row,
}

#[derive(Debug)]
struct Event {
    what: What,
    sink: Option<Sink>,
    span: (usize, usize),
    /// Follows a `&` and a text.
    joined: bool,
    comment: bool,
    /// Joined to something else.
    piece: bool,
    /// The rows of an entered table, packed: data, whatever it looks like.
    packed: bool,
    /// The value of a field called so (`[Name = …, Value = …]`).
    value: bool,
    /// Compared with something, in a formula.
    compared: bool,
    /// It names what is beside it, whatever it says.
    naming: bool,
}

/// Library functions whose texts are names of columns, formats and separators, not values.
const NOT_VALUES: &[&str] = &[
    "table.",
    "#table",
    "csv.",
    "excel.",
    "xml.",
    "html.",
    "splitter.",
    "date.",
    "datetime.",
    "datetimezone.",
    "time.",
    "duration.",
    "number.",
    "type.",
    "comparer.",
    "replacer.",
    "pdf.",
    "parquet.",
    "cube.",
    "currency.",
    "int64.",
    "double.",
    "decimal.",
];
/// Functions that hold rows written in the query.
const ROWS: &[&str] = &[
    "#table",
    "table.fromrows",
    "table.fromrecords",
    "table.fromlist",
    "table.fromcolumns",
    "table.fromvalue",
    "binary.decompress",
];
/// Functions of these that read the text they are given.
const PARSERS: &[&str] = &["csv.document", "xml.document", "xml.tables", "html.table"];
/// Functions of these that write a number or a date as a text.
const FORMATS: &[&str] = &[
    "number.",
    "date.",
    "datetime.",
    "datetimezone.",
    "time.",
    "duration.",
];
/// Functions of a formula whose texts are the value.
const DAX_VALUES: &[&str] = &[
    "if",
    "if.eager",
    "switch",
    "coalesce",
    "iferror",
    "concatenate",
    "trim",
    "upper",
    "lower",
    "substitute",
    "left",
    "right",
    "mid",
];
/// Functions of a formula that take a name, then its value.
const DAX_NAMED: &[&str] = &["row", "addcolumns", "selectcolumns"];
/// Functions of a record that take the names of its fields as a text.
const NAMING: &[(&str, usize)] = &[
    ("record.fromlist", 1),
    ("record.addfield", 1),
    ("record.renamefields", 1),
    ("record.fromtable", 0),
];
/// Fields that hold a name, whose value is beside it.
const NAME_FIELDS: &[&str] = &["name", "key", "setting", "parameter", "property", "field"];
const VALUE_FIELDS: &[&str] = &["value", "val", "defaultvalue", "currentvalue"];
/// Options of source functions that say how they read, never with what.
const PLAIN_OPTIONS: &[&str] = &[
    "implementation",
    "encoding",
    "culture",
    "timeout",
    "commandtimeout",
    "connectiontimeout",
    "hierarchicalnavigation",
    "createnavigationproperties",
    "navigationpropertynamegenerator",
    "multisubnetfailover",
    "unsafetypeconversions",
    "contexttypeinfo",
    "apiversion",
    "viewmode",
    "odataomitvalues",
    "omitvalues",
    "excludedfromcachekey",
    "manualstatushandling",
    "manualcredentials",
    "isretry",
    "oldguids",
    "returnsinglerecordastable",
    "typedmeasurecolumns",
    "sqlcompatiblewindowsauth",
    "enablebulkload",
    "enablefolding",
    "enablebatch",
    "retryrequest",
    "defaulttypes",
];
/// Fields of a request that say what is asked, never by whom.
const PLAIN_FIELDS: &[&str] = &[
    "accept",
    "acceptlanguage",
    "acceptencoding",
    "acceptcharset",
    "contenttype",
    "contentlength",
    "cachecontrol",
    "connection",
    "useragent",
    "prefer",
    "consistencylevel",
    "odataversion",
    "odatamaxversion",
    "dataserviceversion",
    "maxdataserviceversion",
    "format",
    "outputformat",
    "apiversion",
    "version",
    "lang",
    "language",
    "locale",
    "culture",
    "timezone",
    "units",
    "top",
    "limit",
    "page",
    "pagesize",
    "perpage",
    "pagenumber",
    "offset",
    "skip",
    "count",
    "order",
    "orderby",
    "sort",
    "sortby",
    "select",
    "fields",
    "expand",
    "granttype",
    "responsetype",
    "method",
    "type",
];

/// Words of a sign-in's scheme, which stand beside a credential.
fn is_scheme(v: &str) -> bool {
    !v.chars().any(char::is_alphanumeric)
        || [
            "true",
            "false",
            "null",
            "basic",
            "bearer",
            "digest",
            "negotiate",
            "token",
            "apikey",
            "oauth",
        ]
        .iter()
        .any(|w| v.eq_ignore_ascii_case(w))
}

fn is_keyword(s: &str) -> bool {
    [
        "and",
        "as",
        "each",
        "else",
        "error",
        "false",
        "if",
        "in",
        "is",
        "let",
        "meta",
        "not",
        "null",
        "or",
        "otherwise",
        "section",
        "shared",
        "then",
        "true",
        "try",
        "type",
        "_",
        "nullable",
        "optional",
        "catch",
    ]
    .contains(&s)
}

fn starts(call: &str, list: &[&str]) -> bool {
    let c = call.to_ascii_lowercase();
    list.iter().any(|p| {
        if p.ends_with('.') {
            c.starts_with(p)
        } else {
            c == *p
        }
    })
}

/// Whether a text ends with the name of a credential that what is joined to it gives (`"…&token="`).
fn asks_for(text: &str) -> bool {
    let t = text.trim_end_matches([' ', '"', '\'', '{']);
    let Some(t) = t.strip_suffix(['=', ':']) else {
        return false;
    };
    let t = t.trim_end_matches([' ', '"', '\'']);
    let from = t.char_indices().rev().take(40);
    let from = from
        .take_while(|(_, c)| c.is_alphanumeric() || matches!(c, '_' | '-'))
        .last();
    let name = from.and_then(|(i, _)| t.get(i..)).unwrap_or_default();
    is_strong_name(name) || plain(name) == "sig"
}

/// Whether a text is a number's format.
fn is_format(v: &str) -> bool {
    v.contains(['0', '#'])
        && v.chars()
            .all(|c| matches!(c, '0' | '#' | '.' | ',' | '%' | ';' | ' ' | '-' | '(' | ')'))
}

fn is_evaluate(call: &str) -> bool {
    call.eq_ignore_ascii_case("Expression.Evaluate")
}

struct Walk<'f> {
    kind: Kind,
    own: Option<&'f str>,
    flow: &'f Flow,
    scope: u64,
    frames: Vec<Frame>,
}

impl Walk<'_> {
    fn is_credential(&self, name: &str) -> bool {
        match self.kind {
            Kind::M => is_credential_name(name),
            Kind::Free => is_strong_name(name),
        }
    }

    fn named(&self, name: &str) -> Option<Sink> {
        let known = self.flow.names.get(&self.flow.key(self.scope, name)).copied();
        // (a trace says less than the name itself)
        let known = known.filter(|s| s.how != How::Trace || !self.is_credential(name));
        known.or_else(|| {
            self.is_credential(name).then_some(Sink {
                kind: CREDENTIAL,
                how: How::Named,
                certain: false,
                strong: is_strong_name(name),
                whole: true,
            })
        })
    }

    /// Where a value at the present place goes; `number`: it is one.
    fn sink(&self, number: bool) -> Option<Sink> {
        let mut at = self.own.and_then(|n| self.named(n));
        let mut in_call = false;
        for f in &self.frames {
            if f.unnamed && at.is_none() {
                at = self.flow.any.get(f.arg).copied().flatten();
            }
            if let Some(c) = &f.call {
                if is_source(c) && self.source_here(c) {
                    at = Some(Sink {
                        kind: classify("", Some((c, f.arg))),
                        how: How::Argument,
                        certain: true,
                        strong: false,
                        whole: true,
                    });
                } else if at.is_some_and(|s| s.how == How::Field)
                    || f.arg == 0 && starts(c, PARSERS)
                    || number && starts(c, FORMATS)
                    || self.kind == Kind::Free && starts(c, DAX_VALUES)
                {
                } else if starts(c, NOT_VALUES) || self.kind == Kind::Free {
                    at = at.map(|s| Sink { how: How::Trace, ..s });
                } else if is_evaluate(c) && f.arg == 0 {
                    at = Some(Sink {
                        kind: "text",
                        how: How::Evaluated,
                        certain: true,
                        strong: false,
                        whole: true,
                    });
                } else if at.is_none()
                    && let Some(args) = self.flow.args.get(&c.to_lowercase())
                {
                    at = args.get(f.arg).copied().flatten();
                }
            }
            if f.selector && at.is_some_and(|s| s.how != How::Field) {
                at = None;
            }
            if let Some(n) = &f.name {
                let field = f.open == '[';
                at = match at {
                    _ if field && !f.selector && self.is_credential(n) => Some(Sink {
                        strong: is_strong_name(n),
                        ..FIELD
                    }),
                    _ if f.meta => at.filter(|_| {
                        ["list", "defaultvalue", "currentvalue", "allowedvalues"].contains(&plain(n).as_str())
                    }),
                    Some(s) if s.how == How::Field => Some(s),
                    // (a `VAR` of a measure called as a credential is a part of it)
                    _ if !field && self.kind == Kind::Free => self.named(n).or(at),
                    _ if !field => self.named(n),
                    Some(s) => match (s.how, plain(n).as_str()) {
                        (How::Argument, "query") => Some(Sink {
                            how: How::Native,
                            ..s
                        }),
                        (How::Argument, "headers") => Some(Sink {
                            kind: "text",
                            how: How::Option(false),
                            ..s
                        }),
                        (How::Argument, n) if PLAIN_OPTIONS.contains(&n) => None,
                        (How::Argument, _) => Some(Sink {
                            kind: "text",
                            how: How::Option(false),
                            ..s
                        }),
                        (How::Native | How::Option(_), n) if PLAIN_FIELDS.contains(&n) => None,
                        (How::Native | How::Option(_), _) => Some(Sink {
                            kind: "text",
                            how: How::Option(true),
                            ..s
                        }),
                        // the options of a library function
                        (How::Named, _) if in_call => None,
                        _ => Some(s),
                    },
                    None => None,
                };
            }
            in_call = f.call.as_deref().is_some_and(|c| self.source_here(c));
        }
        at
    }

    /// Whether a call is a data source's here: a formula's functions have no dots.
    fn source_here(&self, call: &str) -> bool {
        !self.flow.functions.contains_key(&call.to_lowercase())
    }

    /// The name whose value is being read.
    fn holder(&self) -> Option<&str> {
        let bound = |f: &&Frame| f.open != '[' && f.name.is_some();
        self.frames
            .iter()
            .rev()
            .find(bound)
            .and_then(|f| f.name.as_deref())
            .or(self.own)
    }
}

/// What a walk learns of the names.
#[derive(Default)]
struct Learnt {
    passed: Vec<String>,
    named_apart: (bool, bool),
    defined: Vec<String>,
    functions: Vec<(String, Vec<String>)>,
    rows: Vec<String>,
    deep: bool,
}

/// `scope`: the text whose steps it uses; `within`: how many comments it is in.
fn walk(
    src: &str,
    own: Option<&str>,
    kind: Kind,
    flow: &Flow,
    scope: u64,
    within: usize,
) -> (Vec<Event>, Learnt) {
    let all = tokens(src);
    let (comments, toks): (Vec<Token<'_>>, Vec<Token<'_>>) =
        all.into_iter().partition(|t| matches!(t.tok, Tok::Comment(_)));
    let mut w = Walk {
        kind,
        own,
        flow,
        scope,
        frames: vec![Frame::default()],
    };
    let mut events: Vec<Event> = Vec::new();
    let mut learnt = Learnt::default();
    // calls that hold a credential's name as a text
    let mut named: Vec<(usize, usize)> = Vec::new();
    // names beside their values: where each starts and ends, and whether every text is one
    let mut keyed: Vec<(usize, usize, bool)> = Vec::new();
    let event = |what: What, t: &Token<'_>, sink: Option<Sink>, piece: bool| Event {
        what,
        sink,
        span: (t.start, t.end),
        joined: false,
        comment: false,
        piece,
        packed: false,
        value: false,
        compared: false,
        naming: false,
    };
    let is = |t: Option<&Token<'_>>, c: char| t.is_some_and(|t| t.tok == Tok::Mark(c));
    let word = |t: Option<&Token<'_>>, w: &str| matches!(t.map(|t| &t.tok), Some(Tok::Name(n)) if n == w);
    for (i, t) in toks.iter().enumerate() {
        let prev = i.checked_sub(1).and_then(|j| toks.get(j));
        let next = toks.get(i.saturating_add(1));
        let piece = is(prev, '&') || is(next, '&');
        // (`"…&token=" & x`)
        let asked = is(prev, '&')
            && matches!(i.checked_sub(2).and_then(|j| toks.get(j)).map(|t| &t.tok), Some(Tok::Text(v)) if asks_for(v));
        // where the value goes, and whether it is all of what goes there
        let sink = |w: &Walk<'_>| {
            let at = w.sink(false);
            let at = if asked && at.is_none_or(|s| s.how != How::Field) {
                Some(FIELD)
            } else {
                at
            };
            let begins = prev.is_none_or(|p| match &p.tok {
                Tok::Mark(c) => matches!(c, '(' | ',' | '=' | '{'),
                Tok::Name(k) => is_keyword(k),
                Tok::Arrow => true,
                _ => false,
            });
            let own = w.frames.last().is_some_and(|f| {
                f.call
                    .as_deref()
                    .is_none_or(|c| is_source(c) || w.flow.functions.contains_key(&c.to_lowercase()))
            });
            at.map(|s| Sink {
                whole: s.whole && begins && own && !piece,
                ..s
            })
        };
        match &t.tok {
            Tok::Mark(c @ ('(' | '[' | '{')) => {
                if w.frames.len() >= MAX_DEPTH {
                    learnt.deep = true;
                    break;
                }
                let call = match prev.map(|p| &p.tok) {
                    Some(Tok::Name(n)) if *c == '(' && !is_keyword(n) => Some(n.clone()),
                    _ => None,
                };
                if let (Some(call), Some(h)) = (&call, w.holder())
                    && starts(call, ROWS)
                {
                    learnt.rows.push(h.to_lowercase());
                }
                let top = w.frames.last();
                let compared = kind == Kind::Free
                    && matches!(prev.map(|p| &p.tok), Some(Tok::Name(n)) if n.eq_ignore_ascii_case("in"));
                w.frames.push(Frame {
                    open: *c,
                    start: t.start,
                    unnamed: *c == '(' && [')', ']', '}'].iter().any(|c| is(prev, *c)),
                    compared,
                    call,
                    meta: *c == '[' && word(prev, "meta"),
                    selector: *c == '['
                        && is(prev, '{')
                        && top.is_some_and(|f| f.selector || f.arg == usize::MAX),
                    // `x{`, `x){`, `x]{`: an item access
                    arg: match prev.map(|p| &p.tok) {
                        Some(Tok::Name(n)) if *c == '{' && !is_keyword(n) => usize::MAX,
                        Some(Tok::Mark(')' | ']' | '}')) if *c == '{' => usize::MAX,
                        _ => 0,
                    },
                    ..Frame::default()
                });
            }
            Tok::Mark(')' | ']' | '}') => {
                while w.frames.len() > 1 && w.frames.last().is_some_and(|f| f.open == 'l') {
                    w.frames.pop();
                }
                if w.frames.len() > 1
                    && let Some(f) = w.frames.pop()
                {
                    if f.named {
                        named.push((f.start, t.end));
                    }
                    if f.keyed {
                        keyed.push((f.start, t.end, f.open == '{'));
                    }
                }
            }
            Tok::Mark(c @ (',' | ';')) => {
                while *c == ';' && w.frames.len() > 1 && w.frames.last().is_some_and(|f| f.open == 'l') {
                    w.frames.pop();
                }
                if let Some(f) = w.frames.last_mut() {
                    f.name = None;
                    f.arg = f.arg.saturating_add(1);
                }
            }
            Tok::Arrow => {
                // the names in the parentheses before it
                let mut j = i;
                while j > 0 && !is(toks.get(j), ')') {
                    j = j.saturating_sub(1);
                    // (`(x) as text =>`)
                    if i.saturating_sub(j) > 4 {
                        break;
                    }
                }
                let mut params = Vec::new();
                if !is(toks.get(j), ')') {
                    j = 0;
                }
                let far = i.saturating_sub(MAX_PARAMETERS * 3);
                while let Some(p) = j.checked_sub(1).filter(|k| *k >= far).and_then(|k| toks.get(k)) {
                    j = j.saturating_sub(1);
                    match &p.tok {
                        Tok::Mark('(') => break,
                        Tok::Name(n) if !is_keyword(n) => {
                            let before = j.checked_sub(1).and_then(|k| toks.get(k));
                            if is(before, '(') || is(before, ',') || word(before, "optional") {
                                params.push(n.to_lowercase());
                            }
                        }
                        _ => {}
                    }
                }
                params.reverse();
                learnt.defined.extend(params.iter().cloned());
                if w.frames.iter().any(|f| f.call.is_some()) {
                    learnt.passed.extend(params.iter().cloned());
                }
                if let Some(h) = w.holder() {
                    learnt.functions.push((h.to_lowercase(), params));
                }
            }
            Tok::Name(n) if n == "let" && !is(next, '=') && !is(next, ']') => {
                if w.frames.len() >= MAX_DEPTH {
                    learnt.deep = true;
                    break;
                }
                w.frames.push(Frame {
                    open: 'l',
                    start: t.start,
                    ..Frame::default()
                });
            }
            Tok::Name(n) if n == "in" => {
                if w.frames.len() > 1 && w.frames.last().is_some_and(|f| f.open == 'l') {
                    w.frames.pop();
                } else if let Some(f) = w.frames.last_mut() {
                    f.name = None;
                }
            }
            // a formula's `VAR` ends where the next begins
            Tok::Name(n)
                if kind == Kind::Free && ["return", "var"].iter().any(|k| n.eq_ignore_ascii_case(k)) =>
            {
                if let Some(f) = w.frames.last_mut() {
                    f.name = None;
                }
            }
            Tok::Name(n) if n == "_" && !is(next, '=') && kind == Kind::M => {
                events.push(event(What::Row, t, sink(&w), piece));
            }
            Tok::Name(n) if is(next, '=') => {
                let begins = match prev.map(|p| &p.tok) {
                    None | Some(Tok::Mark(',' | '[' | ';' | ']')) => true,
                    Some(Tok::Name(k)) => k == "let" || k == "shared" || kind == Kind::Free && !is_keyword(k),
                    _ => kind == Kind::Free,
                };
                if begins && !is_keyword(n) {
                    if let Some(f) = w.frames.last_mut() {
                        f.name = Some(n.clone());
                        if f.open != '[' {
                            learnt.defined.push(n.to_lowercase());
                        }
                    }
                } else {
                    let what = What::Name {
                        name: n.clone(),
                        called: false,
                    };
                    events.push(event(what, t, sink(&w), piece));
                }
            }
            Tok::Name(n) if !is_keyword(n) => {
                // `x[Field]` and `x[[A], [B]]` read a field; `as text` is a type
                let field = is(prev, '[') && (is(next, ']') || is(next, '?'));
                let of_type = ["as", "is", "type", "nullable"].iter().any(|k| word(prev, k));
                if of_type {
                    continue;
                }
                if field {
                    if kind == Kind::Free {
                        continue;
                    }
                    match field_of(&toks, i) {
                        Of::Row => {
                            let first = i.checked_sub(2).and_then(|j| toks.get(j));
                            let at = w.sink(false).map(|s| Sink {
                                whole: s.whole && !is(first, '&'),
                                ..s
                            });
                            events.push(event(What::Row, t, at, false));
                        }
                        // `#shared[Name]`
                        Of::Shared => {
                            let what = What::Name {
                                name: n.clone(),
                                called: false,
                            };
                            events.push(event(what, t, sink(&w), piece));
                        }
                        Of::Value => {}
                    }
                    continue;
                }
                if let Some(f) = w.frames.last()
                    && let Some(c) = &f.call
                    && NAMING
                        .iter()
                        .any(|(n, at)| *at == f.arg && c.eq_ignore_ascii_case(n))
                {
                    learnt.named_apart.0 = true;
                }
                let what = What::Name {
                    name: n.clone(),
                    called: is(next, '('),
                };
                events.push(event(what, t, sink(&w), piece));
            }
            Tok::Text(v) => {
                let before = i.checked_sub(2).and_then(|j| toks.get(j));
                let called = |f: &Frame, l: &[&str]| f.call.as_deref().is_some_and(|c| starts(c, l));
                let mut naming = false;
                if v.len() <= 40 && is_strong_name(v) {
                    let depth = w.frames.len();
                    let in_rows = w.frames.iter().any(|f| called(f, ROWS));
                    let in_list = depth
                        .checked_sub(2)
                        .and_then(|d| w.frames.get(d))
                        .is_some_and(|f| f.open == '{');
                    let of_columns = w.frames.iter().any(|f| called(f, NOT_VALUES) || f.selector);
                    let list = w.frames.last().map(|f| (f.open, f.arg));
                    if let Some(f) = w.frames.iter_mut().rev().find(|f| called(f, &["record."])) {
                        // (a value may read as a name: `Record.AddField(r, "Password", "Password1")`)
                        let c = f.call.as_deref().unwrap_or_default().to_ascii_lowercase();
                        naming = match c.as_str() {
                            "record.addfield" | "record.fromlist" | "record.renamefields" => f.arg == 1,
                            "record.transformfields" => f.arg == 1 && list == Some(('{', 0)),
                            "record.fromtable" => list == Some(('{', 0)),
                            _ => true,
                        };
                        f.named |= naming;
                    } else if let Some(f) = w.frames.last_mut().filter(|f| !f.selector)
                        && (f.open == '['
                            && f.name
                                .as_deref()
                                .is_some_and(|n| NAME_FIELDS.contains(&plain(n).as_str()))
                            || f.open == '{' && f.arg == 0 && in_list && in_rows)
                    {
                        f.keyed = true;
                        naming = true;
                    } else if !of_columns {
                        learnt.named_apart.1 = true;
                    }
                }
                // `ROW("Password", "…")`
                let valued = kind == Kind::Free
                    && is(prev, ',')
                    && w.frames.last().is_some_and(|f| called(f, DAX_NAMED))
                    && matches!(before.map(|b| &b.tok), Some(Tok::Text(n)) if is_strong_name(n));
                let mark = |t: Option<&Token<'_>>| ['=', '~', '<', '>'].iter().any(|c| is(t, *c));
                // (`VAR x = "…"` is no comparison)
                let given = matches!(before.map(|b| &b.tok), Some(Tok::Name(n))
                    if w.frames.last().is_some_and(|f| f.name.as_deref() == Some(n)))
                    && !w.frames.last().is_some_and(|f| f.call.is_some());
                let compared = kind == Kind::Free
                    && (mark(prev) && !given || mark(next) || w.frames.iter().any(|f| f.compared));
                let after_text = matches!(before.map(|b| &b.tok), Some(Tok::Text(_)));
                let combined = w.frames.iter().rev().take(2).any(|f| {
                    f.call
                        .as_deref()
                        .is_some_and(|c| c.eq_ignore_ascii_case("Text.Combine"))
                });
                let field = w
                    .frames
                    .iter()
                    .rev()
                    .find(|f| f.open == '[')
                    .and_then(|f| f.name.as_deref());
                events.push(Event {
                    joined: after_text && (is(prev, '&') || is(prev, ',') && combined),
                    value: field.is_some_and(|n| VALUE_FIELDS.contains(&plain(n).as_str())),
                    naming,
                    compared,
                    packed: w
                        .frames
                        .iter()
                        .any(|f| f.call.as_deref().is_some_and(|c| c == "Binary.Decompress")),
                    ..event(
                        What::Text(v.clone()),
                        t,
                        if valued { Some(FIELD) } else { sink(&w) },
                        piece,
                    )
                });
            }
            Tok::Number(n) => {
                let coded = w.frames.iter().rev().take(2).any(|f| {
                    let c = f.call.as_deref().unwrap_or_default();
                    ["#binary", "Character.FromNumber", "Binary.FromList"]
                        .iter()
                        .any(|x| c.eq_ignore_ascii_case(x))
                });
                if coded || n.len() >= 4 {
                    events.push(event(What::Number(coded), t, w.sink(true), piece));
                }
            }
            _ => {}
        }
    }
    let outer = |mut of: Vec<(usize, usize)>| {
        // (one after the other, or one in the other: the outer ones do)
        of.sort_unstable();
        let mut end = 0;
        of.retain(|(_, b)| {
            let outer = *b > end;
            end = end.max(*b);
            outer
        });
        of
    };
    let part = |rows: bool| keyed.iter().filter(move |k| k.2 == rows).map(|k| (k.0, k.1));
    let (records, rows) = (outer(part(false).collect()), outer(part(true).collect()));
    let named = outer(named);
    let within_one = |of: &[(usize, usize)], span: (usize, usize)| {
        let before = of.partition_point(|(a, _)| *a < span.0);
        let around = before.checked_sub(1).and_then(|i| of.get(i));
        around.is_some_and(|(_, b)| span.1 < *b)
    };
    for e in &mut events {
        if !e.naming
            && e.sink.is_none_or(|s| s.how != How::Field)
            && (within_one(&named, e.span)
                || within_one(&rows, e.span)
                || e.value && within_one(&records, e.span))
        {
            e.sink = Some(FIELD);
        }
    }
    // an older version of the query, kept in a comment
    for c in comments {
        let Tok::Comment(text) = c.tok else { continue };
        if within >= MAX_COMMENTS {
            learnt.deep = true;
            break;
        }
        // (a line of slashes is an ornament)
        let skip = text
            .len()
            .saturating_sub(text.trim_start_matches(['/', '*']).len());
        let (inner, more) = walk(
            text.get(skip..).unwrap_or_default().trim_end_matches("*/"),
            None,
            kind,
            flow,
            scope,
            within + 1,
        );
        learnt.deep |= more.deep;
        let moved = c.start.saturating_add(skip);
        events.extend(inner.into_iter().map(|e| Event {
            span: (e.span.0.saturating_add(moved), e.span.1.saturating_add(moved)),
            comment: true,
            ..e
        }));
    }
    (events, learnt)
}

/// What the field at `i` (`[Name]`) is read from.
enum Of {
    /// The row or item of an `each`.
    Row,
    /// The queries of the file (`#shared`, `#sections`).
    Shared,
    /// A step or another value.
    Value,
}

fn field_of(toks: &[Token<'_>], i: usize) -> Of {
    let tok = |j: Option<usize>| j.and_then(|j| toks.get(j)).map(|t| &t.tok);
    let mut at = i.checked_sub(2);
    // (`#sections[Section1][Name]`)
    for _ in 0..4 {
        match tok(at) {
            Some(Tok::Name(n)) if n == "#shared" || n == "#sections" => return Of::Shared,
            Some(Tok::Mark(']')) => at = at.and_then(|a| a.checked_sub(3)),
            _ => break,
        }
    }
    match tok(i.checked_sub(2)) {
        // (`x[[A], [B]]` keeps fields)
        Some(Tok::Mark('[' | ')' | ']' | '}' | '?') | Tok::Text(_)) => Of::Value,
        Some(Tok::Name(n)) if !is_keyword(n) || n == "_" => Of::Value,
        _ => Of::Row,
    }
}

impl Flow {
    /// What the `VAR`s of a formula stand for.
    fn of_formula(text: &str) -> Self {
        let query = Query {
            own: None,
            table: None,
            text,
        };
        Flow::default().followed(&[query], Kind::Free)
    }

    /// What the names of `queries` stand for, followed through each other.
    pub(crate) fn of(queries: &[Query<'_>]) -> Self {
        Flow::default().with(queries)
    }

    /// The same with `queries` too, which are not among those of the file.
    pub(crate) fn with(&self, queries: &[Query<'_>]) -> Self {
        self.clone().followed(queries, Kind::M)
    }

    fn followed(self, queries: &[Query<'_>], kind: Kind) -> Self {
        let mut flow = self;
        for q in queries {
            flow.queries.extend(q.own.map(str::to_lowercase));
            flow.defined
                .extend(q.own.iter().chain(&q.table).map(|n| n.to_lowercase()));
            flow.rows.extend(q.table.map(str::to_lowercase));
        }
        flow.unfinished = true;
        for _ in 0..MAX_ROUNDS {
            let mut more = false;
            for q in queries {
                let scope = scope_of(q.text);
                let (events, learnt) = walk(q.text, q.own, kind, &flow, scope, 0);
                let locals = flow.locals.entry(scope).or_default();
                locals.extend(learnt.defined.iter().cloned());
                let passed: Vec<String> = learnt.passed.iter().map(|n| flow.key(scope, n)).collect();
                flow.passed.extend(passed);
                flow.named_apart.0 |= learnt.named_apart.0;
                flow.named_apart.1 |= learnt.named_apart.1;
                let shared = q.text.contains("#shared") || q.text.contains("#sections");
                let defined: Vec<String> = learnt.defined.iter().map(|n| flow.key(scope, n)).collect();
                flow.defined.extend(defined);
                flow.defined.extend(learnt.defined);
                let rows: Vec<String> = learnt.rows.iter().map(|n| flow.key(scope, n)).collect();
                flow.rows.extend(rows);
                for (name, params) in learnt.functions {
                    let params = params.iter().map(|n| flow.key(scope, n)).collect();
                    more |= flow.functions.entry(name).or_default().insert(params);
                }
                for e in events.into_iter().filter(|e| !e.comment) {
                    match (e.what, e.sink) {
                        (What::Name { name, called }, Some(sink)) => {
                            more |= flow.follow(scope, &name, called, sink);
                        }
                        // a query read by its name (`Record.Field(#shared, "Name")`)
                        (What::Text(name), Some(sink))
                            if shared && sink.is_sure() && flow.queries.contains(&name.to_lowercase()) =>
                        {
                            more |= flow.follow(scope, &name, false, sink);
                        }
                        _ => {}
                    }
                }
            }
            flow.place_arguments();
            if !more {
                flow.unfinished = false;
                break;
            }
        }
        flow
    }

    /// What a name used in the text `scope` is known by: a step's is the text's own.
    fn key(&self, scope: u64, name: &str) -> String {
        let name = name.to_lowercase();
        match self.locals.get(&scope) {
            Some(l) if l.contains(&name) => format!("{scope:x}\n{name}"),
            _ => name,
        }
    }

    /// Notes where the arguments of each function go, by position.
    fn place_arguments(&mut self) {
        fn put(to: &mut Vec<Option<Sink>>, i: usize, s: Sink) {
            if to.len() <= i {
                to.resize(i.saturating_add(1), None);
            }
            if let Some(slot) = to.get_mut(i)
                && slot.is_none_or(|old| old.weight() < s.weight())
            {
                *slot = Some(s);
            }
        }
        self.any.clear();
        self.args.clear();
        for (name, all) in &self.functions {
            for (i, p) in all.iter().flat_map(|params| params.iter().enumerate()) {
                let Some(s) = self.names.get(p) else { continue };
                put(self.args.entry(name.clone()).or_default(), i, *s);
                if s.certain {
                    put(&mut self.any, i, *s);
                }
            }
        }
    }

    /// Notes that the value of `name` goes to `sink`. `true`: it was not known.
    fn follow(&mut self, scope: u64, name: &str, called: bool, sink: Sink) -> bool {
        let key = self.key(scope, name);
        // a library's function or constant
        if name.starts_with('#') || (name.contains('.') || called) && !self.defined.contains(&key) {
            return false;
        }
        let sink = Sink {
            how: match sink.how {
                How::Native | How::Evaluated | How::Trace => sink.how,
                _ => How::Named,
            },
            ..sink
        };
        // the surest word stays
        match self.names.get(&key) {
            Some(old) if old.weight() >= sink.weight() => false,
            _ => {
                self.names.insert(key, sink);
                true
            }
        }
    }

    /// The credentials and addresses the names lead to that no text of the queries gives.
    pub(crate) fn doubts(&self) -> Vec<Doubt> {
        let mut out = Vec::new();
        for (name, s) in self.names.iter().filter(|(_, s)| s.certain) {
            let credential = s.kind == CREDENTIAL;
            if self.rows.contains(name) {
                out.push(if credential {
                    Doubt::NotFollowed
                } else {
                    Doubt::AddressInRows
                });
            } else if credential && !self.defined.contains(name) {
                out.push(Doubt::NotFollowed);
            } else if self.passed.contains(name) {
                // (whoever calls it, with what)
                if s.is_sure() {
                    out.push(Doubt::NotFollowed);
                } else if s.is_address() {
                    out.push(Doubt::AddressInRows);
                }
            }
        }
        if self.unfinished {
            out.push(Doubt::TooDeep);
        }
        if self.named_apart == (true, true) {
            out.push(Doubt::NotFollowed);
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// The names (lower case) whose value is the text of a native query.
    pub(crate) fn native(&self) -> impl Iterator<Item = &str> {
        self.names
            .iter()
            .filter(|(_, s)| s.how == How::Native)
            .map(|(n, _)| n.rsplit('\n').next().unwrap_or_default())
    }
}

/// Whether a text has the shape of a key: long, without spaces, letters mixed with digits, and no
/// address, name or identifier.
fn key_like(v: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=' | '_' | '-' | '.' | '~');
    if !(24..=4096).contains(&v.len()) || !v.chars().all(word) {
        return false;
    }
    // a GUID, or words and numbers joined by marks
    let longest = v
        .split(['-', '_', '.', '/', '='])
        .max_by_key(|p| p.len())
        .unwrap_or_default();
    let digits = longest.bytes().filter(u8::is_ascii_digit).count();
    let upper = longest.bytes().filter(u8::is_ascii_uppercase).count();
    let lower = longest.bytes().filter(u8::is_ascii_lowercase).count();
    longest.len() >= 20 && digits >= 3 && upper.saturating_add(lower) >= 6
}

/// Every secret literal of `src`, and what could not be settled in it.
pub(crate) fn search(src: &str, own: Option<&str>, kind: Kind, flow: &Flow) -> Seen {
    let mut seen = Seen::default();
    let (events, learnt) = walk(src, own, kind, flow, scope_of(src), 0);
    if learnt.deep {
        seen.doubts.push(Doubt::TooDeep);
    }
    let mut run = String::new();
    for e in events {
        let credential = e
            .sink
            .is_some_and(|s| s.kind == CREDENTIAL && s.how != How::Trace);
        let value = match e.what {
            What::Text(v) => v,
            What::Number(coded) => {
                let field = |s: Sink| s.certain && (coded || s.how == How::Field);
                if credential && kind == Kind::M && e.sink.is_some_and(|s| s.is_sure() || field(s)) {
                    seen.doubts.push(Doubt::NotFollowed);
                }
                continue;
            }
            What::Row => {
                if e.sink.is_some_and(|s| s.is_sure()) {
                    seen.doubts.push(Doubt::NotFollowed);
                } else if e.sink.is_some_and(|s| s.is_address()) {
                    seen.doubts.push(Doubt::AddressInRows);
                }
                continue;
            }
            // a function called somewhere this does not see, with a secret as its argument
            What::Name { name, called } => {
                let args = flow.args.get(&name.to_lowercase());
                let secret = |s: &Sink| s.kind == CREDENTIAL;
                // (codes given to a function that makes a text of them, a value kept beside another)
                let apart = !called && name.eq_ignore_ascii_case("Character.FromNumber")
                    || called && name.eq_ignore_ascii_case("Value.Metadata");
                if apart && e.sink.is_some_and(|s| s.is_sure()) {
                    seen.doubts.push(Doubt::NotFollowed);
                }
                if !called && !e.comment && args.is_some_and(|a| a.iter().flatten().any(secret)) {
                    seen.doubts.push(Doubt::NotFollowed);
                }
                continue;
            }
        };
        let span = e.span;
        seen.texts.push((value.clone(), span));
        if is_placeholder(&value) {
            // (two of them together are no secret)
            run.clear();
        } else if credential && e.joined && !run.is_empty() && run.len() < MAX_JOINED {
            run.push_str(&value);
            seen.joined.pop();
            seen.joined.push(run.clone());
        } else {
            run.clear();
            if credential {
                run.push_str(&value);
                // (a first piece alone is found as it is)
                seen.joined.push(String::new());
            }
        }
        let v = value.trim();
        let compared = e.compared || kind == Kind::Free && is_format(v);
        let sink = e.sink.filter(|s| !matches!(s.how, How::Trace | How::Native));
        let Some(s) = sink.filter(|_| !compared) else {
            if key_like(v) && !e.packed && !is_placeholder(v) && kind == Kind::M {
                seen.doubts.push(Doubt::KeyLike);
            }
            continue;
        };
        if s.how == How::Evaluated {
            seen.evaluated.insert(span);
            if e.piece {
                seen.doubts.push(Doubt::EvaluatedText);
            }
            continue;
        }
        let word = s.kind == CREDENTIAL && s.certain;
        // (a password may have no letter)
        let marks = word && s.how == How::Field && v.len() >= 6 && !v.chars().any(char::is_alphanumeric);
        if !marks && is_scheme(v) || is_placeholder(v) || !word && is_plain_word(v) {
            continue;
        }
        // what the value says of itself is truer than its place
        let kind = match classify(v, None) {
            "text" if s.kind == "url" => "server",
            "text" if s.kind == "path" => "text",
            "text" => s.kind,
            own if s.kind == CREDENTIAL && own != "connection" => s.kind,
            own => own,
        };
        let whole = matches!(kind, "url" | "path" | "connection") || kind == CREDENTIAL && !is_plain_word(v);
        seen.found.push(Found {
            value: v.to_string(),
            kind,
            span,
            local: !whole,
        });
    }
    seen.joined.retain(|j| !j.is_empty());
    seen.doubts.sort_unstable();
    seen.doubts.dedup();
    seen
}

/// The text literals and the comments of a query or a formula, each by itself.
pub(crate) fn pieces(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in tokens(src) {
        match t.tok {
            Tok::Text(v) => out.push(v),
            Tok::Comment(c) => out.push(c.trim_matches(['/', '*', ' ']).to_string()),
            _ => {}
        }
    }
    // (a formula's other mark of a comment)
    let dashes = src.lines().filter_map(|l| l.split_once("--"));
    out.extend(dashes.map(|(_, c)| c.trim().to_string()));
    out
}

/// [`search`] of a formula, with what its `VAR`s stand for.
pub(crate) fn search_formula(src: &str, own: Option<&str>, flow: &Flow) -> Seen {
    let mut seen = search(src, own, Kind::Free, flow);
    let vars = Flow::of_formula(src);
    if !vars.names.is_empty() {
        let more = search(src, own, Kind::Free, &vars);
        seen.found.extend(more.found);
        seen.found.sort_by_key(|f| f.span);
        seen.found.dedup_by_key(|f| f.span);
        seen.joined.extend(more.joined);
    }
    seen
}

/// Whether a text that is no query may hold a literal at a secret's place.
pub(crate) fn may_hold(s: &str) -> bool {
    s.contains('"') && s.contains(['=', '('])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(texts: &[(Option<&str>, &str)]) -> (Vec<String>, Vec<Doubt>) {
        let q: Vec<Query<'_>> = texts
            .iter()
            .map(|(own, text)| Query {
                own: *own,
                table: None,
                text,
            })
            .collect();
        let flow = Flow::of(&q);
        let mut doubts = flow.doubts();
        let mut out = Vec::new();
        for (own, text) in texts {
            let seen = search(text, *own, Kind::M, &flow);
            out.extend(seen.found.into_iter().map(|f| f.value));
            doubts.extend(seen.doubts);
        }
        (out, doubts)
    }

    /// Each query holds `S3CRET` once or in the pieces `S3C` and `RET`, at a place of its own.
    #[test]
    fn a_secret_is_found_wherever_it_is_written() {
        for m in [
            r#"[Password = let a = 1 in "S3CRET"]"#,
            r#"[Headers = [Authorization = let b = 2, c = [d = "x"] in "Bearer S3CRET"]]"#,
            r#"[Password = let a = "S3CRET" in a]"#,
            r#"let Password = let a = let b = "S3CRET" in b in a in Password"#,
            r#"let p = "S3CRET", S = Sql.Database("s", "d", [User = "u", Password = p]) in S"#,
            r#"[Password = if x then "S3CRET" else null]"#,
            r#"[Password = try Text.From(x) otherwise "S3CRET"]"#,
            r#"let f = () => "S3CRET", o = [Password = f()] in o"#,
            r#"let f = (p) => [Password = p], o = f("S3CRET") in o"#,
            r#"let f = (optional p) => let q = if p = null then "S3CRET" else p in [Password = q] in f()"#,
            r#"let c = [a = [b = "S3CRET"]], o = [Password = c[a][b]] in o"#,
            r#"let c = {"S3CRET"}, o = [Password = c{0}] in o"#,
            r#"[Password = "S3C" & "RET"]"#,
            r#"[Password = Text.Combine({"S3C", "RET"})]"#,
            r##"let #"my pass word" = "S3CRET", o = [Password = #"my pass word"] in o"##,
            r##"[#"Pass word" = "S3CRET"]"##,
            r##"[Password = "#(0053)3CRET"]"##,
            r#"let a = 1 /* [Password = let b = 1 in "S3CRET"] */ in a"#,
            r#"Record.AddField([], "Password", "S3CRET")"#,
            r#"Record.FromList({"S3CRET"}, {"Password"})"#,
            r#"Web.Contents("https://x.example", [Headers = [#"X-Mine" = "S3CRET"]])"#,
            r#"Web.Contents("https://x.example", [Query = [code = "S3CRET"]])"#,
            r#"Web.Contents("https://x.example", [RelativePath = "S3CRET"])"#,
            r#"Sql.Database(if a then "S3CRET" else "o", "d")"#,
            r#"let h = [s = "S3CRET"], S = Sql.Database(h[s], "d") in S"#,
            r#"[Password = "S3CRET"] meta [Password = "S3CRET"]"#,
        ] {
            let (got, _) = values(&[(None, m)]);
            let whole = got.iter().any(|v| v.contains("S3CRET"));
            let pieces = got.iter().any(|v| v == "S3C") && got.iter().any(|v| v == "RET");
            assert!(whole || pieces, "{m}: {got:?}");
        }
        // across queries, and a parameter's list of values
        let (got, doubts) = values(&[
            (
                Some("Pw"),
                r#""S3CRET" meta [IsParameterQuery = true, Type = "Text", List = {"S3CRET", "other1"}]"#,
            ),
            (Some("Q"), r#"let o = [Password = Pw] in o"#),
        ]);
        assert_eq!(got, ["S3CRET", "S3CRET", "other1"]);
        assert_eq!(doubts, []);
    }

    /// The names of columns, the comparisons and the options of an ordinary query are no secret.
    #[test]
    fn ordinary_texts_are_left() {
        let (got, doubts) = values(&[
            (
                Some("Orders"),
                r##"let Source = Web.Contents(Root, [Headers = [Accept = "application/json", #"Content-Type" = "text/plain"], Query = [format = "json"]]),
                    J = Json.Document(Source), T = Table.FromRecords(J[items]), Key = Table.AddColumn(T, "Key", each "k" & [City]),
                    R = Table.SelectRows(Key, each [City] = "Paris" and [Key] <> "kLyon"),
                    N = Table.NestedJoin(R, {"City"}, Other, {"City"}, "New", JoinKind.LeftOuter) in N"##,
            ),
            (
                Some("Root"),
                r#""https://x.example" meta [IsParameterQuery = true, Type = "Text"]"#,
            ),
            // a step called as another query's, over rows; pages asked one by one; columns by their names
            (Some("Addr"), r#"let Source = Root in Source"#),
            (Some("Uses"), "Web.Contents(Addr)"),
            (
                Some("Typed"),
                r##"let Source = #table({"Token", "City"}, {{"1", "Oslo"}}), K = Table.SelectColumns(Source, {"Token"}),
                    P = Table.AddColumn(K, "Page", each Web.Contents(Root, [Query = [page = Text.From([Token])]])),
                    R = Table.AddColumn(P, "Pair", each [Key = [City], Value = [Token]]) in R"##,
            ),
        ]);
        assert_eq!(got, ["https://x.example"]);
        assert_eq!(doubts, []);
        let flow = Flow::default();
        for dax in [
            r#"CALCULATE([Sales], 'T'[Token] = "a", T[City] IN {"Paris"})"#,
            r#"FORMAT(SUM(T[Password]), "0.0")"#,
        ] {
            assert_eq!(search(dax, None, Kind::Free, &flow).found, [], "{dax}");
        }
        let dax = search(
            r#"VAR apiKey = "S3CRET" RETURN T[x] & apiKey"#,
            None,
            Kind::Free,
            &flow,
        );
        assert_eq!(dax.found.len(), 1);
    }

    /// What cannot be read in the texts is a doubt.
    #[test]
    fn what_is_not_followed_is_said() {
        for m in [
            r##"let t = #table({"p"}, {{"x"}}), o = [Password = t{0}[p]] in o"##,
            r##"let t = Table.FromRows({{"x"}}), u = Table.Skip(t, 0), o = [Password = u{0}[p]] in o"##,
            r#"[Password = Elsewhere]"#,
            r#"[Password = Text.From(481516)]"#,
            r#"[Password = Text.FromBinary(#binary({83, 51}))]"#,
            r#"let f = (p) => [Password = p], o = List.Transform({"x"}, f) in o"#,
            r#"Expression.Evaluate("[Password = """ & x & """]")"#,
            r#"let a = "Zm9vYmFyQmF6MTIzNDU2Nzg5MGFiY2Rl" in Text.Length(a)"#,
        ] {
            assert!(!values(&[(None, m)]).1.is_empty(), "{m}");
        }
        let deep = "(".repeat(100_000);
        assert_eq!(values(&[(None, &deep)]).1, [Doubt::TooDeep]);
        // long texts of one shape are read in a time that follows their length, on this stack
        for piece in [
            "//",
            "/*",
            "#(",
            "\"#(",
            "x => ",
            "(x) => ",
            "\"a\" & ",
            "[Password = \"a\" & ",
            "let ",
            "in ",
            "Record.AddField([], \"Password\", ",
            "Record.F(\"Password\"), ",
            "f(\"a\"), ",
            "a = b, ",
        ] {
            let _ = values(&[(None, &piece.repeat(50_000))]);
        }
    }
}
