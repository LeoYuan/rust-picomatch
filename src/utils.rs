pub fn escape_regex(input: &str) -> String {
    regex::escape(input)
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
