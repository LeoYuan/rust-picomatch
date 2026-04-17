#[derive(Debug, Clone, Default)]
pub struct ParseState {
    pub input: String,
    pub output: String,
    pub negated: bool,
    pub tokens: Vec<Token>,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub typ: String,
    pub value: String,
}

#[derive(Debug, Clone, Default)]
pub struct ParseOptions {
    pub fastpaths: bool,
    pub windows: Option<bool>,
    pub dot: bool,
    pub nobrace: bool,
    pub nobracket: bool,
    pub noextglob: bool,
    pub noglobstar: bool,
    pub nonegate: bool,
    pub nocase: bool,
    pub posix: bool,
    pub max_extglob_recursion: usize,
    pub bash: bool,
    pub strict_brackets: bool,
    pub literal_brackets: bool,
    pub regex: bool,
    pub keep_quotes: bool,
    pub unescape: bool,
    pub capture: bool,
    pub contains: bool,
    pub prepend: Option<String>,
    pub flags: Option<String>,
    pub expand_range: Option<fn(&str, &str) -> String>,
    pub format: Option<fn(&str) -> String>,
}

pub fn parse(input: &str, options: Option<&ParseOptions>) -> ParseState {
    todo!("parse not implemented yet")
}

pub fn fastpaths(input: &str, options: Option<&ParseOptions>) -> Option<String> {
    todo!("fastpaths not implemented yet")
}
