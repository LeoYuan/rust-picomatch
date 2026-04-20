use crate::constants::{
    CHAR_ASTERISK, CHAR_AT, CHAR_BACKWARD_SLASH, CHAR_COMMA, CHAR_DOT,
    CHAR_EXCLAMATION_MARK, CHAR_FORWARD_SLASH, CHAR_LEFT_CURLY_BRACE,
    CHAR_LEFT_PARENTHESES, CHAR_LEFT_SQUARE_BRACKET, CHAR_PLUS, CHAR_QUESTION_MARK,
    CHAR_RIGHT_CURLY_BRACE, CHAR_RIGHT_PARENTHESES, CHAR_RIGHT_SQUARE_BRACKET,
};
use crate::utils::remove_backslashes;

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

#[derive(Debug, Clone, Default)]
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
    pub noext: bool,
    pub nonegate: bool,
    pub noparen: bool,
    pub unescape: bool,
}

fn is_path_separator(code: u8) -> bool {
    code == CHAR_FORWARD_SLASH as u8 || code == CHAR_BACKWARD_SLASH as u8
}

fn depth(token: &mut Token) {
    if !token.is_prefix {
        token.depth = if token.is_globstar { usize::MAX } else { 1 };
    }
}

pub fn scan(input: &str, options: Option<&ScanOptions>) -> ScanResult {
    let opts = options.cloned().unwrap_or_default();
    let length = if input.is_empty() { -1isize } else { (input.len() - 1) as isize };
    let mut slashes: Vec<usize> = Vec::new();
    let mut tokens: Vec<Token> = Vec::new();
    let mut parts: Vec<String> = Vec::new();

    let mut str = input.to_string();
    let mut index: isize = -1;
    let mut start: usize = 0;
    let mut last_index: usize = 0;
    let mut is_brace = false;
    let mut is_bracket = false;
    let mut is_glob = false;
    let mut is_extglob = false;
    let mut is_globstar = false;
    let mut brace_escaped = false;
    let mut backslashes = false;
    let mut negated = false;
    let mut negated_extglob = false;
    let mut finished = false;
    let mut braces: isize = 0;
    let mut prev: u8 = 0;
    let mut code: u8 = 0;
    let mut token = Token::default();

    let bytes = input.as_bytes();

    while index < length as isize {
        prev = code;
        index += 1;
        code = bytes[index as usize];
        let mut next;

        if code == CHAR_BACKWARD_SLASH as u8 {
            backslashes = true;
            prev = code;
            index += 1;
            code = bytes[index as usize];

            if code == CHAR_LEFT_CURLY_BRACE as u8 {
                brace_escaped = true;
            }
            continue;
        }

        if brace_escaped || code == CHAR_LEFT_CURLY_BRACE as u8 {
            braces += 1;

            loop {
                if index >= length as isize {
                    break;
                }
                prev = code;
                index += 1;
                code = bytes[index as usize];

                if code == CHAR_BACKWARD_SLASH as u8 {
                    backslashes = true;
                    if index >= length as isize {
                        break;
                    }
                    prev = code;
                    index += 1;
                    code = bytes[index as usize];
                    continue;
                }

                if code == CHAR_LEFT_CURLY_BRACE as u8 {
                    braces += 1;
                    continue;
                }

                if !brace_escaped && code == CHAR_DOT as u8 {
                    if index >= length as isize {
                        break;
                    }
                    prev = code;
                    index += 1;
                    code = bytes[index as usize];
                    if code == CHAR_DOT as u8 {
                        is_brace = true;
                        is_glob = true;
                        token.is_glob = true;
                        finished = true;

                        if opts.scan_to_end || opts.parts {
                            continue;
                        }
                        break;
                    }
                }

                if !brace_escaped && code == CHAR_COMMA as u8 {
                    is_brace = true;
                    is_glob = true;
                    token.is_glob = true;
                    finished = true;

                    if opts.scan_to_end || opts.parts {
                        continue;
                    }
                    break;
                }

                if code == CHAR_RIGHT_CURLY_BRACE as u8 {
                    braces -= 1;

                    if braces == 0 {
                        brace_escaped = false;
                        is_brace = true;
                        finished = true;
                        break;
                    }
                }
            }

            if opts.scan_to_end || opts.parts {
                continue;
            }
            break;
        }

        if code == CHAR_FORWARD_SLASH as u8 {
            slashes.push(index as usize);
            tokens.push(token);
            token = Token::default();

            if finished {
                continue;
            }
            if prev == CHAR_DOT as u8 && index as usize == start + 1 {
                start += 2;
                continue;
            }

            last_index = index as usize + 1;
            continue;
        }

        if !opts.noext {
            let is_extglob_char = code == CHAR_PLUS as u8
                || code == CHAR_AT as u8
                || code == CHAR_ASTERISK as u8
                || code == CHAR_QUESTION_MARK as u8
                || code == CHAR_EXCLAMATION_MARK as u8;

            let peek = if index + 1 <= length as isize {
                bytes[(index + 1) as usize]
            } else {
                0
            };

            if is_extglob_char && peek == CHAR_LEFT_PARENTHESES as u8 {
                is_glob = true;
                token.is_glob = true;
                is_extglob = true;
                finished = true;
                if code == CHAR_EXCLAMATION_MARK as u8 && index as usize == start {
                    negated_extglob = true;
                }

                if opts.scan_to_end || opts.parts {
                    loop {
                        if index >= length as isize {
                            break;
                        }
                        prev = code;
                        index += 1;
                        code = bytes[index as usize];
                        if code == CHAR_BACKWARD_SLASH as u8 {
                            backslashes = true;
                            if index >= length as isize {
                                break;
                            }
                            prev = code;
                            index += 1;
                            code = bytes[index as usize];
                            continue;
                        }

                        if code == CHAR_RIGHT_PARENTHESES as u8 {
                            is_glob = true;
                            token.is_glob = true;
                            finished = true;
                            break;
                        }
                    }
                    continue;
                }
                break;
            }
        }

        if code == CHAR_ASTERISK as u8 {
            if prev == CHAR_ASTERISK as u8 {
                is_globstar = true;
                token.is_globstar = true;
            }
            is_glob = true;
            token.is_glob = true;
            finished = true;

            if opts.scan_to_end || opts.parts {
                continue;
            }
            break;
        }

        if code == CHAR_QUESTION_MARK as u8 {
            is_glob = true;
            token.is_glob = true;
            finished = true;

            if opts.scan_to_end || opts.parts {
                continue;
            }
            break;
        }

        if code == CHAR_LEFT_SQUARE_BRACKET as u8 {
            loop {
                if index >= length as isize {
                    break;
                }
                prev = code;
                index += 1;
                next = bytes[index as usize];
                if next == CHAR_BACKWARD_SLASH as u8 {
                    backslashes = true;
                    if index >= length as isize {
                        break;
                    }
                    prev = next;
                    index += 1;
                    next = bytes[index as usize];
                    continue;
                }

                if next == CHAR_RIGHT_SQUARE_BRACKET as u8 {
                    is_bracket = true;
                    is_glob = true;
                    token.is_glob = true;
                    finished = true;
                    break;
                }
            }

            if opts.scan_to_end || opts.parts {
                continue;
            }
            break;
        }

        if !opts.nonegate && code == CHAR_EXCLAMATION_MARK as u8 && index as usize == start {
            negated = true;
            token.negated = true;
            start += 1;
            continue;
        }

        if !opts.noparen && code == CHAR_LEFT_PARENTHESES as u8 {
            is_glob = true;
            token.is_glob = true;

            if opts.scan_to_end || opts.parts {
                loop {
                    if index >= length as isize {
                        break;
                    }
                    prev = code;
                    index += 1;
                    code = bytes[index as usize];
                    if code == CHAR_LEFT_PARENTHESES as u8 {
                        backslashes = true;
                        if index >= length as isize {
                            break;
                        }
                        prev = code;
                        index += 1;
                        code = bytes[index as usize];
                        continue;
                    }

                    if code == CHAR_RIGHT_PARENTHESES as u8 {
                        finished = true;
                        break;
                    }
                }
                continue;
            }
            break;
        }

        if is_glob {
            finished = true;

            if opts.scan_to_end || opts.parts {
                continue;
            }
            break;
        }
    }

    if opts.noext {
        is_extglob = false;
        is_glob = false;
    }

    let mut base = str.clone();
    let mut prefix = String::new();
    let mut glob = String::new();

    if start > 0 {
        prefix = str[..start].to_string();
        str = str[start..].to_string();
        if last_index >= start {
            last_index -= start;
        } else {
            last_index = 0;
        }
    }

    if !base.is_empty() && is_glob && last_index > 0 {
        base = str[..last_index].to_string();
        glob = str[last_index..].to_string();
    } else if is_glob {
        base = String::new();
        glob = str.clone();
    } else {
        base = str.clone();
    }

    if !base.is_empty() && base != "/" && base != str {
        if is_path_separator(base.as_bytes()[base.len() - 1]) {
            base.pop();
        }
    }

    if opts.unescape {
        if !glob.is_empty() {
            glob = remove_backslashes(&glob);
        }
        if !base.is_empty() && backslashes {
            base = remove_backslashes(&base);
        }
    }

    let mut result = ScanResult {
        prefix,
        input: input.to_string(),
        start,
        base,
        glob,
        is_brace,
        is_bracket,
        is_glob,
        is_extglob,
        is_globstar,
        negated,
        negated_extglob,
        ..Default::default()
    };

    if opts.tokens {
        result.tokens = tokens.clone();
        if !is_path_separator(code) {
            result.tokens.push(token);
        }
    }

    if opts.parts || opts.tokens {
        let mut prev_index: Option<usize> = None;

        for idx in 0..slashes.len() {
            let n = prev_index.map(|p| p + 1).unwrap_or(start);
            let i = slashes[idx];
            let value = if n <= i {
                input[n..i].to_string()
            } else {
                String::new()
            };

            if opts.tokens {
                if idx == 0 && start != 0 {
                    result.tokens[idx].is_prefix = true;
                    result.tokens[idx].value = result.prefix.clone();
                } else if idx < result.tokens.len() {
                    result.tokens[idx].value = value.clone();
                }
                if idx < result.tokens.len() {
                    depth(&mut result.tokens[idx]);
                }
            }

            if idx != 0 || !value.is_empty() {
                parts.push(value);
            }
            prev_index = Some(i);
        }

        if let Some(pi) = prev_index {
            if pi + 1 < input.len() {
                let value = input[pi + 1..].to_string();
                parts.push(value.clone());

                if opts.tokens {
                    if let Some(last) = result.tokens.last_mut() {
                        last.value = value;
                        depth(last);
                    }
                }
            }
        }

        result.slashes = slashes;
        result.parts = parts;
    }

    result
}

pub fn base(input: &str) -> String {
    scan(input, None).base
}

pub fn both(input: &str) -> (String, String) {
    let r = scan(input, None);
    (r.base, r.glob)
}

