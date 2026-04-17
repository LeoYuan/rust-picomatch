pub const DEFAULT_MAX_EXTGLOB_RECURSION: usize = 0;
pub const MAX_LENGTH: usize = 1024 * 64;

pub const POSIX_REGEX_SOURCE: &[(&str, &str)] = &[
    ("alnum", "a-zA-Z0-9"),
    ("alpha", "a-zA-Z"),
    ("ascii", "\\x00-\\x7F"),
    ("blank", " \\t"),
    ("cntrl", "\\x00-\\x1F\\x7F"),
    ("digit", "0-9"),
    ("graph", "\\x21-\\x7E"),
    ("lower", "a-z"),
    ("print", "\\x20-\\x7E "),
    ("punct", "\\-!\"#$%&'()\\*+,./:;<=>?@[\\]^_`{|}~"),
    ("space", " \\t\\r\\n\\v\\f"),
    ("upper", "A-Z"),
    ("word", "A-Za-z0-9_"),
    ("xdigit", "A-Fa-f0-9"),
];

#[derive(Debug, Clone)]
pub struct GlobChars {
    pub dot_literal: &'static str,
    pub plus_literal: &'static str,
    pub qmark_literal: &'static str,
    pub slash_literal: &'static str,
    pub one_char: &'static str,
    pub qmark: &'static str,
    pub end_anchor: &'static str,
    pub start_anchor: &'static str,
    pub dots_slash: &'static str,
    pub no_dot: &'static str,
    pub no_dots: &'static str,
    pub no_dot_slash: &'static str,
    pub no_dots_slash: &'static str,
    pub qmark_no_dot: &'static str,
    pub star: &'static str,
    pub sep: &'static str,
}

pub fn posix_chars() -> GlobChars {
    let dot_literal = "\\.";
    let plus_literal = "\\+";
    let qmark_literal = "\\?";
    let slash_literal = "\\/";
    let one_char = "(?=.)";
    let qmark = "[^/]";
    let end_anchor = "(?:\\/|$)";
    let start_anchor = "(?:^|\\/)";
    let dots_slash = format!("{}{}{}", dot_literal, "{1,2}", end_anchor);
    let no_dot = format!("(?!") + dot_literal + ")";
    GlobChars {
        dot_literal,
        plus_literal,
        qmark_literal,
        slash_literal,
        one_char,
        qmark,
        end_anchor,
        start_anchor,
        dots_slash: "\\.{1,2}(?:\\/|$)",
        no_dot: "(?!\\.)",
        no_dots: "(?!(?:^|\\/)\\.{1,2}(?:\\/|$))",
        no_dot_slash: "(?!\\.{0,1}(?:\\/|$))",
        no_dots_slash: "(?!\\.{1,2}(?:\\/|$))",
        qmark_no_dot: "[^.\\/]",
        star: "[^/]*?",
        sep: "/",
    }
}

pub fn windows_chars() -> GlobChars {
    GlobChars {
        dot_literal: "\\.",
        plus_literal: "\\+",
        qmark_literal: "\\?",
        slash_literal: "[\\\\\\/]",
        one_char: "(?=.)",
        qmark: "[^\\\\\\/]",
        end_anchor: "(?:[\\\\\\/]|$)",
        start_anchor: "(?:^|[\\\\\\/])",
        dots_slash: "\\.{1,2}(?:[\\\\\\/]|$)",
        no_dot: "(?!\\.)",
        no_dots: "(?!(?:^|[\\\\\\/])\\.{1,2}(?:[\\\\\\/]|$))",
        no_dot_slash: "(?!\\.{0,1}(?:[\\\\\\/]|$))",
        no_dots_slash: "(?!\\.{1,2}(?:[\\\\\\/]|$))",
        qmark_no_dot: "[^.\\\\\\/]",
        star: "[^\\\\\\/]*?",
        sep: "\\",
    }
}

pub fn glob_chars(win32: bool) -> GlobChars {
    if win32 {
        windows_chars()
    } else {
        posix_chars()
    }
}

#[derive(Debug, Clone)]
pub struct ExtglobChar {
    pub typ: &'static str,
    pub open: String,
    pub close: String,
}

pub fn extglob_chars(chars: &GlobChars) -> std::collections::HashMap<char, ExtglobChar> {
    let mut map = std::collections::HashMap::new();
    map.insert('!', ExtglobChar { typ: "negate", open: "(?:(?!(?:".to_string(), close: format!(")){})", chars.star) });
    map.insert('?', ExtglobChar { typ: "qmark", open: "(?:".to_string(), close: ")?".to_string() });
    map.insert('+', ExtglobChar { typ: "plus", open: "(?:".to_string(), close: ")+".to_string() });
    map.insert('*', ExtglobChar { typ: "star", open: "(?:".to_string(), close: ")*".to_string() });
    map.insert('@', ExtglobChar { typ: "at", open: "(?:".to_string(), close: ")".to_string() });
    map
}
