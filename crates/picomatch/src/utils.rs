use regex::Regex;

use crate::constants::{CHAR_BACKWARD_SLASH, CHAR_FORWARD_SLASH, REGEX_REMOVE_BACKSLASH};

pub fn escape_regex(input: &str) -> String {
    regex::escape(input)
}

pub fn is_path_separator(ch: char) -> bool {
    ch == char::from_u32(CHAR_FORWARD_SLASH).unwrap() || ch == char::from_u32(CHAR_BACKWARD_SLASH).unwrap()
}

pub fn basename(input: &str) -> &str {
    input.rsplit(|c| c == '/' || c == '\\').next().unwrap_or(input)
}

pub fn to_posix_slashes(input: &str) -> String {
    input.replace('\\', "/")
}

pub fn is_windows() -> bool {
    std::env::consts::OS == "windows"
}

pub fn remove_backslashes(input: &str) -> String {
    let re = Regex::new(REGEX_REMOVE_BACKSLASH).unwrap();
    re.replace_all(input, |caps: &regex::Captures| {
        let m = caps.get(0).unwrap().as_str();
        if m == "\\" {
            "".to_string()
        } else {
            m.to_string()
        }
    })
    .to_string()
}

pub fn escape_last(input: &str, ch: char, last_idx: Option<usize>) -> String {
    let last_idx = last_idx.unwrap_or(input.len());
    if let Some(idx) = input[..last_idx].rfind(ch) {
        if idx > 0 && input.chars().nth(idx - 1) == Some('\\') {
            return escape_last(input, ch, Some(idx));
        }
        let mut result = input.to_string();
        result.insert(idx, '\\');
        return result;
    }
    input.to_string()
}

pub fn remove_prefix(input: &str, state: &mut ScanState) -> String {
    if input.starts_with("./") {
        state.prefix = "./".to_string();
        input[2..].to_string()
    } else {
        input.to_string()
    }
}

pub fn wrap_output(input: &str, state: &WrapState, options: &WrapOptions) -> String {
    let prepend = if options.contains { "" } else { "^" };
    let append = if options.contains { "" } else { "$" };
    let mut output = format!("{}(?:{}){}", prepend, input, append);
    if state.negated {
        output = format!("(?:^(?!{}).*$)", output);
    }
    output
}

#[derive(Debug, Clone, Default)]
pub struct ScanState {
    pub prefix: String,
}

#[derive(Debug, Clone, Default)]
pub struct WrapState {
    pub negated: bool,
}

#[derive(Debug, Clone, Default)]
pub struct WrapOptions {
    pub contains: bool,
}
