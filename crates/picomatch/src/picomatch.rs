use fancy_regex::Regex as InnerRegex;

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

impl PicomatchOptions {
    fn to_parse_options(&self) -> crate::parse::ParseOptions {
        crate::parse::ParseOptions {
            bash: self.bash,
            basename: self.basename,
            capture: self.capture,
            contains: self.contains,
            dot: self.dot,
            flags: self.flags.clone().unwrap_or_default(),
            literal_plus_quantifier: false,
            match_base: self.match_base,
            max_extglob_recursion: self.max_extglob_recursion,
            nobrace: self.nobrace,
            nobracket: self.nobracket,
            noextglob: self.noextglob,
            noglobstar: self.noglobstar,
            nocase: self.nocase,
            nonegate: self.nonegate,
            posix: self.posix,
            strict_brackets: self.strict_brackets,
            strict_slashes: self.strict_slashes,
            unescape: self.unescape,
            windows: self.windows.unwrap_or(false),
            regex: self.regex,
            keep_quotes: self.keep_quotes,
            max_length: if self.max_length > 0 { Some(self.max_length) } else { None },
        }
    }
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub glob: String,
    pub input: String,
    pub output: String,
    pub is_match: bool,
    pub match_captures: Option<Vec<Option<String>>>,
}

pub struct Regex {
    source: String,
    inner: InnerRegex,
}

impl Regex {
    pub fn as_str(&self) -> &str {
        &self.source
    }

    pub fn is_match(&self, input: &str) -> bool {
        self.inner.is_match(input).unwrap_or(false)
    }
}

pub type MatcherFn = Box<dyn Fn(&str) -> bool + Send + Sync>;

pub fn picomatch(glob: &str, options: Option<&PicomatchOptions>) -> MatcherFn {
    let regex = match make_re(glob, options) {
        Ok(re) => re,
        Err(_) => return Box::new(|_| false),
    };
    Box::new(move |input| regex.is_match(input))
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
    if str.is_empty() {
        return false;
    }
    let patterns = patterns.as_patterns();
    for pattern in patterns {
        if str == pattern {
            return true;
        }
        if let Ok(regex) = make_re(pattern, options) {
            if regex.is_match(str) {
                return true;
            }
        }
    }
    false
}

fn regex_source(source: &str, flags: &str) -> String {
    if flags.contains('i') {
        format!("(?i){source}")
    } else {
        source.to_string()
    }
}

pub fn make_re(input: &str, options: Option<&PicomatchOptions>) -> Result<Regex, Box<dyn std::error::Error>> {
    let parse_opts = options.map(|o| o.to_parse_options()).unwrap_or_default();
    let descriptor = crate::parse::make_re(input, &parse_opts, false)
        .ok_or("failed to compile pattern")?;
    let source = regex_source(&descriptor.source, &descriptor.flags);
    let inner = InnerRegex::new(&source)?;
    Ok(Regex { source: descriptor.source, inner })
}

pub fn compile_re(
    state: &crate::parse::ParseState,
    options: Option<&PicomatchOptions>,
) -> Result<Regex, Box<dyn std::error::Error>> {
    let parse_opts = options.map(|o| o.to_parse_options()).unwrap_or_default();
    let prepend = if parse_opts.contains { "" } else { "^" };
    let append = if parse_opts.contains { "" } else { "$" };
    let source = format!("{prepend}(?:{}){append}", state.output);
    let inner = InnerRegex::new(&source)?;
    Ok(Regex { source, inner })
}

pub fn test(input: &str, regex: &Regex, options: Option<&PicomatchOptions>) -> MatchResult {
    let is_match = regex.is_match(input);
    MatchResult {
        glob: String::new(),
        input: input.to_string(),
        output: input.to_string(),
        is_match,
        match_captures: None,
    }
}

pub fn match_base(input: &str, glob: &str, options: Option<&PicomatchOptions>) -> bool {
    false
}

pub fn match_list<'a>(list: &[&'a str], pattern: &str, options: Option<&PicomatchOptions>) -> Vec<&'a str> {
    let mut result = Vec::new();
    for item in list {
        if is_match(item, pattern, options) {
            result.push(*item);
        }
    }
    result
}

pub fn scan(input: &str, options: Option<&crate::scan::ScanOptions>) -> crate::scan::ScanResult {
    crate::scan::scan(input, options)
}

pub fn parse(input: &str, options: Option<&crate::parse::ParseOptions>) -> crate::parse::ParseState {
    match options {
        Some(opts) => crate::parse::parse(input, opts).unwrap_or_else(|| crate::parse::ParseState {
            input: input.to_string(),
            output: regex::escape(input),
            negated: false,
            fastpaths: false,
            tokens: Some(vec![]),
        }),
        None => crate::parse::parse(input, &crate::parse::ParseOptions::default()).unwrap_or_else(|| crate::parse::ParseState {
            input: input.to_string(),
            output: regex::escape(input),
            negated: false,
            fastpaths: false,
            tokens: Some(vec![]),
        }),
    }
}
