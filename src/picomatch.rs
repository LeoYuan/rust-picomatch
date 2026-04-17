use regex::Regex;

#[derive(Debug, Clone, Default)]
pub struct PicomatchOptions {
    pub basename: bool,
    pub bash: bool,
    pub capture: bool,
    pub contains: bool,
    pub dot: bool,
    pub expand_range: Option<fn(&str, &str) -> String>,
    pub fastpaths: bool,
    pub flags: Option<String>,
    pub format: Option<fn(&str) -> String>,
    pub ignore: Option<Vec<String>>,
    pub keep_quotes: bool,
    pub literal_brackets: bool,
    pub match_base: bool,
    pub max_length: usize,
    pub max_extglob_recursion: usize,
    pub nobrace: bool,
    pub nobracket: bool,
    pub nocase: bool,
    pub noext: bool,
    pub noextglob: bool,
    pub noglobstar: bool,
    pub nonegate: bool,
    pub on_ignore: Option<fn(&MatchResult)>,
    pub on_match: Option<fn(&MatchResult)>,
    pub on_result: Option<fn(&MatchResult)>,
    pub posix: bool,
    pub prepend: Option<String>,
    pub regex: bool,
    pub strict_brackets: bool,
    pub strict_slashes: bool,
    pub unescape: bool,
    pub windows: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub glob: String,
    pub input: String,
    pub output: String,
    pub is_match: bool,
    pub match_captures: Option<Vec<Option<String>>>,
}

pub type MatcherFn = Box<dyn Fn(&str) -> bool + Send + Sync>;

pub fn picomatch(glob: &str, options: Option<&PicomatchOptions>) -> MatcherFn {
    Box::new(|_input| false)
}

pub trait PatternArg {
    fn as_patterns(&self) -> Vec<&str>;
}

impl PatternArg for &str {
    fn as_patterns(&self) -> Vec<&str> { vec![self] }
}

impl PatternArg for &[&str] {
    fn as_patterns(&self) -> Vec<&str> { self.to_vec() }
}

impl PatternArg for Vec<&str> {
    fn as_patterns(&self) -> Vec<&str> { self.clone() }
}

impl<const N: usize> PatternArg for &[&str; N] {
    fn as_patterns(&self) -> Vec<&str> { self.iter().copied().collect() }
}

pub fn is_match(str: &str, patterns: impl PatternArg, options: Option<&PicomatchOptions>) -> bool {
    false
}

pub fn make_re(input: &str, options: Option<&PicomatchOptions>) -> Result<Regex, regex::Error> {
    Regex::new("$^")
}

pub fn compile_re(
    state: &crate::parse::ParseState,
    options: Option<&PicomatchOptions>,
) -> Result<Regex, regex::Error> {
    Regex::new("$^")
}

pub fn test(input: &str, regex: &Regex, options: Option<&PicomatchOptions>) -> MatchResult {
    MatchResult {
        glob: String::new(),
        input: input.to_string(),
        output: input.to_string(),
        is_match: false,
        match_captures: None,
    }
}

pub fn match_base(input: &str, glob: &str, options: Option<&PicomatchOptions>) -> bool {
    false
}

pub fn match_list(list: &[&str], pattern: &str, options: Option<&PicomatchOptions>) -> Vec<String> {
    vec![]
}

pub fn scan(input: &str, options: Option<&crate::scan::ScanOptions>) -> crate::scan::ScanResult {
    crate::scan::scan(input, options)
}

pub fn parse(input: &str, options: Option<&crate::parse::ParseOptions>) -> crate::parse::ParseState {
    crate::parse::parse(input, options)
}
