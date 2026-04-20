use napi_derive::napi;
use rust_picomatch::picomatch::PicomatchOptions;

#[napi(object)]
#[derive(Default)]
pub struct Options {
    pub basename: Option<bool>,
    pub bash: Option<bool>,
    pub capture: Option<bool>,
    pub contains: Option<bool>,
    pub dot: Option<bool>,
    pub fastpaths: Option<bool>,
    pub ignore: Option<Vec<String>>,
    pub keep_quotes: Option<bool>,
    pub literal_brackets: Option<bool>,
    pub match_base: Option<bool>,
    pub max_length: Option<u32>,
    pub max_extglob_recursion: Option<u32>,
    pub nobrace: Option<bool>,
    pub nobracket: Option<bool>,
    pub nocase: Option<bool>,
    pub noext: Option<bool>,
    pub noextglob: Option<bool>,
    pub noglobstar: Option<bool>,
    pub nonegate: Option<bool>,
    pub posix: Option<bool>,
    pub prepend: Option<String>,
    pub regex: Option<bool>,
    pub strict_brackets: Option<bool>,
    pub strict_slashes: Option<bool>,
    pub unescape: Option<bool>,
    pub windows: Option<bool>,
}

fn to_rust_options(options: Option<Options>) -> PicomatchOptions {
    let mut opts = PicomatchOptions::default();
    if let Some(o) = options {
        if let Some(v) = o.bash { opts.bash = v; }
        if let Some(v) = o.basename { opts.basename = v; }
        if let Some(v) = o.capture { opts.capture = v; }
        if let Some(v) = o.contains { opts.contains = v; }
        if let Some(v) = o.dot { opts.dot = v; }
        if let Some(v) = o.fastpaths { opts.fastpaths = v; }
        if let Some(v) = o.ignore { opts.ignore = Some(v); }
        if let Some(v) = o.keep_quotes { opts.keep_quotes = v; }
        if let Some(v) = o.literal_brackets { opts.literal_brackets = v; }
        if let Some(v) = o.match_base { opts.match_base = v; }
        if let Some(v) = o.max_length { opts.max_length = v as usize; }
        if let Some(v) = o.max_extglob_recursion { opts.max_extglob_recursion = v as usize; }
        if let Some(v) = o.nobrace { opts.nobrace = v; }
        if let Some(v) = o.nobracket { opts.nobracket = v; }
        if let Some(v) = o.nocase { opts.nocase = v; }
        if let Some(v) = o.noext { opts.noext = v; }
        if let Some(v) = o.noextglob { opts.noextglob = v; }
        if let Some(v) = o.noglobstar { opts.noglobstar = v; }
        if let Some(v) = o.nonegate { opts.nonegate = v; }
        if let Some(v) = o.posix { opts.posix = v; }
        if let Some(v) = o.prepend { opts.prepend = Some(v); }
        if let Some(v) = o.regex { opts.regex = v; }
        if let Some(v) = o.strict_brackets { opts.strict_brackets = v; }
        if let Some(v) = o.strict_slashes { opts.strict_slashes = v; }
        if let Some(v) = o.unescape { opts.unescape = v; }
        if let Some(v) = o.windows { opts.windows = Some(v); }
    }
    opts
}

#[napi]
pub fn is_match(input: String, pattern: String, options: Option<Options>) -> bool {
    let opts = to_rust_options(options);
    rust_picomatch::is_match(&input, pattern.as_str(), Some(&opts))
}

#[napi]
pub fn make_re(pattern: String, options: Option<Options>) -> Option<String> {
    let opts = to_rust_options(options);
    rust_picomatch::make_re(&pattern, Some(&opts))
        .ok()
        .map(|re| re.as_str().to_string())
}

#[napi]
pub fn parse(pattern: String, options: Option<Options>) -> ParseState {
    let parse_opts = to_parse_options(&to_rust_options(options));
    let state = rust_picomatch::picomatch_parse(&pattern, Some(&parse_opts));
    ParseState {
        input: state.input,
        output: state.output,
        negated: state.negated,
    }
}

#[napi]
pub fn scan(input: String, options: Option<ScanOptions>) -> ScanResult {
    let scan_opts = to_scan_options(options);
    let r = rust_picomatch::scan::scan(&input, Some(&scan_opts));
    ScanResult {
        input: r.input,
        prefix: r.prefix,
        start: r.start as u32,
        base: r.base,
        glob: r.glob,
        is_glob: r.is_glob,
        is_globstar: r.is_globstar,
        is_brace: r.is_brace,
        is_extglob: r.is_extglob,
        is_negated: r.negated,
        negated_extglob: r.negated_extglob,
    }
}

#[napi(object)]
#[derive(Default)]
pub struct ScanOptions {
    pub scan_to_end: Option<bool>,
    pub noext: Option<bool>,
    pub nonegate: Option<bool>,
    pub noparen: Option<bool>,
    pub unescape: Option<bool>,
    pub parts: Option<bool>,
}

fn to_scan_options(options: Option<ScanOptions>) -> rust_picomatch::scan::ScanOptions {
    let mut opts = rust_picomatch::scan::ScanOptions::default();
    if let Some(o) = options {
        if let Some(v) = o.scan_to_end { opts.scan_to_end = v; }
        if let Some(v) = o.noext { opts.noext = v; }
        if let Some(v) = o.nonegate { opts.nonegate = v; }
        if let Some(v) = o.noparen { opts.noparen = v; }
        if let Some(v) = o.unescape { opts.unescape = v; }
        if let Some(v) = o.parts { opts.parts = v; }
    }
    opts
}

fn to_parse_options(opts: &PicomatchOptions) -> rust_picomatch::parse::ParseOptions {
    rust_picomatch::parse::ParseOptions {
        bash: opts.bash,
        basename: opts.basename,
        capture: opts.capture,
        contains: opts.contains,
        dot: opts.dot,
        flags: opts.flags.clone().unwrap_or_default(),
        literal_plus_quantifier: false,
        match_base: opts.match_base,
        max_extglob_recursion: opts.max_extglob_recursion,
        nobrace: opts.nobrace,
        nobracket: opts.nobracket,
        noextglob: opts.noextglob,
        noglobstar: opts.noglobstar,
        nocase: opts.nocase,
        nonegate: opts.nonegate,
        posix: opts.posix,
        strict_brackets: opts.strict_brackets,
        strict_slashes: opts.strict_slashes,
        unescape: opts.unescape,
        windows: opts.windows.unwrap_or(false),
        regex: opts.regex,
        keep_quotes: opts.keep_quotes,
        max_length: if opts.max_length > 0 { Some(opts.max_length) } else { None },
    }
}

#[napi(object)]
pub struct ParseState {
    pub input: String,
    pub output: String,
    pub negated: bool,
}

#[napi(object)]
pub struct ScanResult {
    pub input: String,
    pub prefix: String,
    pub start: u32,
    pub base: String,
    pub glob: String,
    pub is_glob: bool,
    pub is_globstar: bool,
    pub is_brace: bool,
    pub is_extglob: bool,
    pub is_negated: bool,
    pub negated_extglob: bool,
}
