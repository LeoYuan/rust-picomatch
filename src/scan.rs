#[derive(Debug, Clone, Default)]
pub struct ScanResult {
    pub prefix: String,
    pub input: String,
    pub start: usize,
    pub base: String,
    pub glob: String,
    pub is_brace: bool,
    pub is_bracket: bool,
    pub is_glob: bool,
    pub is_extglob: bool,
    pub is_globstar: bool,
    pub negated: bool,
    pub negated_extglob: bool,
    pub tokens: Vec<Token>,
    pub parts: Vec<String>,
    pub slashes: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub value: String,
    pub depth: usize,
    pub is_glob: bool,
    pub negated: bool,
    pub is_prefix: bool,
    pub is_globstar: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    pub parts: bool,
    pub tokens: bool,
    pub scan_to_end: bool,
}

pub fn scan(input: &str, options: Option<&ScanOptions>) -> ScanResult {
    todo!("scan not implemented yet")
}
