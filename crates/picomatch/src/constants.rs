use std::collections::HashMap;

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

// Regular expressions
pub const REGEX_BACKSLASH: &str = r"\\(?![*+?^${}(|)[\]])";
pub const REGEX_NON_SPECIAL_CHARS: &str = r"^[^@![\].,$*+?^{}()|\\/]+";
pub const REGEX_SPECIAL_CHARS: &str = r"[-*+?.^${}(|[\]]";
pub const REGEX_SPECIAL_CHARS_BACKREF: &str = r"(\\?)((\W)(\3*))";
pub const REGEX_SPECIAL_CHARS_GLOBAL: &str = r"([-*+?.^${}(|[\]])";
pub const REGEX_REMOVE_BACKSLASH: &str = r"(?:\[.*?[^\\]\]|\\(?=.))";

// Replacements
pub const REPLACEMENTS: &[(&str, &str)] = &[
    ("***", "*"),
    ("**/**", "**"),
    ("**/**/**", "**"),
];

// Character constants
pub const CHAR_0: u32 = 48;
pub const CHAR_9: u32 = 57;

pub const CHAR_UPPERCASE_A: u32 = 65;
pub const CHAR_LOWERCASE_A: u32 = 97;
pub const CHAR_UPPERCASE_Z: u32 = 90;
pub const CHAR_LOWERCASE_Z: u32 = 122;

pub const CHAR_LEFT_PARENTHESES: u32 = 40;
pub const CHAR_RIGHT_PARENTHESES: u32 = 41;

pub const CHAR_ASTERISK: u32 = 42;

pub const CHAR_AMPERSAND: u32 = 38;
pub const CHAR_AT: u32 = 64;
pub const CHAR_BACKWARD_SLASH: u32 = 92;
pub const CHAR_CARRIAGE_RETURN: u32 = 13;
pub const CHAR_CIRCUMFLEX_ACCENT: u32 = 94;
pub const CHAR_COLON: u32 = 58;
pub const CHAR_COMMA: u32 = 44;
pub const CHAR_DOT: u32 = 46;
pub const CHAR_DOUBLE_QUOTE: u32 = 34;
pub const CHAR_EQUAL: u32 = 61;
pub const CHAR_EXCLAMATION_MARK: u32 = 33;
pub const CHAR_FORM_FEED: u32 = 12;
pub const CHAR_FORWARD_SLASH: u32 = 47;
pub const CHAR_GRAVE_ACCENT: u32 = 96;
pub const CHAR_HASH: u32 = 35;
pub const CHAR_HYPHEN_MINUS: u32 = 45;
pub const CHAR_LEFT_ANGLE_BRACKET: u32 = 60;
pub const CHAR_LEFT_CURLY_BRACE: u32 = 123;
pub const CHAR_LEFT_SQUARE_BRACKET: u32 = 91;
pub const CHAR_LINE_FEED: u32 = 10;
pub const CHAR_NO_BREAK_SPACE: u32 = 160;
pub const CHAR_PERCENT: u32 = 37;
pub const CHAR_PLUS: u32 = 43;
pub const CHAR_QUESTION_MARK: u32 = 63;
pub const CHAR_RIGHT_ANGLE_BRACKET: u32 = 62;
pub const CHAR_RIGHT_CURLY_BRACE: u32 = 125;
pub const CHAR_RIGHT_SQUARE_BRACKET: u32 = 93;
pub const CHAR_SEMICOLON: u32 = 59;
pub const CHAR_SINGLE_QUOTE: u32 = 39;
pub const CHAR_SPACE: u32 = 32;
pub const CHAR_TAB: u32 = 9;
pub const CHAR_UNDERSCORE: u32 = 95;
pub const CHAR_VERTICAL_LINE: u32 = 124;
pub const CHAR_ZERO_WIDTH_NOBREAK_SPACE: u32 = 65279;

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
    GlobChars {
        dot_literal: "\\.",
        plus_literal: "\\+",
        qmark_literal: "\\?",
        slash_literal: "\\/",
        one_char: "(?=.)",
        qmark: "[^/]",
        end_anchor: "(?:\\/|$)",
        start_anchor: "(?:^|\\/)",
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

pub fn extglob_chars(chars: &GlobChars) -> HashMap<char, ExtglobChar> {
    let mut map = HashMap::new();
    map.insert('!', ExtglobChar {
        typ: "negate",
        open: "(?:(?!(?:".to_string(),
        close: format!("){})", chars.star),
    });
    map.insert('?', ExtglobChar {
        typ: "qmark",
        open: "(?:".to_string(),
        close: ")?".to_string(),
    });
    map.insert('+', ExtglobChar {
        typ: "plus",
        open: "(?:".to_string(),
        close: ")+".to_string(),
    });
    map.insert('*', ExtglobChar {
        typ: "star",
        open: "(?:".to_string(),
        close: ")*".to_string(),
    });
    map.insert('@', ExtglobChar {
        typ: "at",
        open: "(?:".to_string(),
        close: ")".to_string(),
    });
    map
}
