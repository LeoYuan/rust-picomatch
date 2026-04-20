use rust_picomatch::*;
use rust_picomatch::picomatch::PicomatchOptions;

fn posix_opts() -> PicomatchOptions {
    PicomatchOptions {
        regex: true,
        posix: true,
        strict_slashes: true,
        ..Default::default()
    }
}

mod posix_classes {
    use super::*;

    #[test]
    fn should_create_regex_character_classes_from_POSIX_bracket_expressions() {
        // SKIP: {
        // SKIP: assert.strictEqual(convert('foo[[:lower:]]bar'), 'foo[a-z]bar');
        // SKIP: assert.strictEqual(convert('foo[[:lower:][:upper:]]bar'), 'foo[a-zA-Z]bar');
        // SKIP: assert.strictEqual(convert('[[:alpha:]123]'), '(?=.)[a-zA-Z123]');
        // SKIP: assert.strictEqual(convert('[[:lower:]]'), '(?=.)[a-z]');
        // SKIP: assert.strictEqual(convert('[![:lower:]]'), '(?=.)[^a-z]');
        // SKIP: assert.strictEqual(convert('[[:digit:][:upper:][:space:]]'), '(?=.)[0-9A-Z \\t\\r\\n\\v\\f]');
        // SKIP: assert.strictEqual(convert('[[:xdigit:]]'), '(?=.)[A-Fa-f0-9]');
        // SKIP: assert.strictEqual(convert('[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:graph:][:lower:][:print:][:punct:][:space:][:upper:][:xdigit:]]'), '(?=.)[a-zA-Z0-9a-zA-Z \\t\\x00-\\x1F\\x7F0-9\\x21-\\x7Ea-z\\x20-\\x7E \\-!"#$%&\'()\\*+,./:;<=>?@[\\]^_`{|}~ \\t\\r\\n\\v\\fA-ZA-Fa-f0-9]');
        // SKIP: assert.strictEqual(convert('[^[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:lower:][:space:][:upper:][:xdigit:]]'), '(?=.)[^a-zA-Z0-9a-zA-Z \\t\\x00-\\x1F\\x7F0-9a-z \\t\\r\\n\\v\\fA-ZA-Fa-f0-9]');
        // SKIP: assert.strictEqual(convert('[a-c[:digit:]x-z]'), '(?=.)[a-c0-9x-z]');
        // SKIP: assert.strictEqual(convert('[_[:alpha:]][_[:alnum:]][_[:alnum:]]*'), '(?=.)[_a-zA-Z][_a-zA-Z0-9][_a-zA-Z0-9]*', []);
        // SKIP: }
    }

    #[test]
    fn should_support_POSIX_2_character_classes() {
        // SKIP: {
        assert!(is_match("e", "[[:xdigit:]]", None));
        assert!(is_match("a", "[[:alpha:]123]", None));
        assert!(is_match("1", "[[:alpha:]123]", None));
        assert!(!is_match("5", "[[:alpha:]123]", None));
        assert!(is_match("A", "[[:alpha:]123]", None));
        assert!(is_match("A", "[[:alpha:]]", None));
        assert!(!is_match("9", "[[:alpha:]]", None));
        assert!(is_match("b", "[[:alpha:]]", None));
        assert!(!is_match("A", "[![:alpha:]]", None));
        assert!(is_match("9", "[![:alpha:]]", None));
        assert!(!is_match("b", "[![:alpha:]]", None));
        assert!(!is_match("A", "[^[:alpha:]]", None));
        assert!(is_match("9", "[^[:alpha:]]", None));
        assert!(!is_match("b", "[^[:alpha:]]", None));
        assert!(!is_match("A", "[[:digit:]]", None));
        assert!(is_match("9", "[[:digit:]]", None));
        assert!(!is_match("b", "[[:digit:]]", None));
        assert!(is_match("A", "[^[:digit:]]", None));
        assert!(!is_match("9", "[^[:digit:]]", None));
        assert!(is_match("b", "[^[:digit:]]", None));
        assert!(is_match("A", "[![:digit:]]", None));
        assert!(!is_match("9", "[![:digit:]]", None));
        assert!(is_match("b", "[![:digit:]]", None));
        assert!(is_match("a", "[[:lower:]]", None));
        assert!(!is_match("A", "[[:lower:]]", None));
        assert!(!is_match("9", "[[:lower:]]", None));
        assert!(is_match("a", "[:alpha:]", None));
        assert!(is_match("l", "[:alpha:]", None));
        assert!(is_match("p", "[:alpha:]", None));
        assert!(is_match("h", "[:alpha:]", None));
        assert!(is_match(":", "[:alpha:]", None));
        assert!(!is_match("b", "[:alpha:]", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_posix_brackets_in_one_character_class() {
        // SKIP: {
        assert!(is_match("9", "[[:lower:][:digit:]]", None));
        assert!(is_match("a", "[[:lower:][:digit:]]", None));
        assert!(!is_match("A", "[[:lower:][:digit:]]", None));
        assert!(!is_match("aa", "[[:lower:][:digit:]]", None));
        assert!(!is_match("99", "[[:lower:][:digit:]]", None));
        assert!(!is_match("a9", "[[:lower:][:digit:]]", None));
        assert!(!is_match("9a", "[[:lower:][:digit:]]", None));
        assert!(!is_match("aA", "[[:lower:][:digit:]]", None));
        assert!(!is_match("9A", "[[:lower:][:digit:]]", None));
        assert!(is_match("aa", "[[:lower:][:digit:]]+", None));
        assert!(is_match("99", "[[:lower:][:digit:]]+", None));
        assert!(is_match("a9", "[[:lower:][:digit:]]+", None));
        assert!(is_match("9a", "[[:lower:][:digit:]]+", None));
        assert!(!is_match("aA", "[[:lower:][:digit:]]+", None));
        assert!(!is_match("9A", "[[:lower:][:digit:]]+", None));
        assert!(is_match("a", "[[:lower:][:digit:]]*", None));
        assert!(!is_match("A", "[[:lower:][:digit:]]*", None));
        assert!(!is_match("AA", "[[:lower:][:digit:]]*", None));
        assert!(is_match("aa", "[[:lower:][:digit:]]*", None));
        assert!(is_match("aaa", "[[:lower:][:digit:]]*", None));
        assert!(is_match("999", "[[:lower:][:digit:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_word_characters() {
        // SKIP: {
        assert!(!is_match("a c", "a[[:word:]]+c", None));
        assert!(!is_match("a.c", "a[[:word:]]+c", None));
        assert!(!is_match("a.xy.zc", "a[[:word:]]+c", None));
        assert!(!is_match("a.zc", "a[[:word:]]+c", None));
        assert!(!is_match("abq", "a[[:word:]]+c", None));
        assert!(!is_match("axy zc", "a[[:word:]]+c", None));
        assert!(!is_match("axy", "a[[:word:]]+c", None));
        assert!(!is_match("axy.zc", "a[[:word:]]+c", None));
        assert!(is_match("a123c", "a[[:word:]]+c", None));
        assert!(is_match("a1c", "a[[:word:]]+c", None));
        assert!(is_match("abbbbc", "a[[:word:]]+c", None));
        assert!(is_match("abbbc", "a[[:word:]]+c", None));
        assert!(is_match("abbc", "a[[:word:]]+c", None));
        assert!(is_match("abc", "a[[:word:]]+c", None));
        assert!(!is_match("a c", "a[[:word:]]+", None));
        assert!(!is_match("a.c", "a[[:word:]]+", None));
        assert!(!is_match("a.xy.zc", "a[[:word:]]+", None));
        assert!(!is_match("a.zc", "a[[:word:]]+", None));
        assert!(!is_match("axy zc", "a[[:word:]]+", None));
        assert!(!is_match("axy.zc", "a[[:word:]]+", None));
        assert!(is_match("a123c", "a[[:word:]]+", None));
        assert!(is_match("a1c", "a[[:word:]]+", None));
        assert!(is_match("abbbbc", "a[[:word:]]+", None));
        assert!(is_match("abbbc", "a[[:word:]]+", None));
        assert!(is_match("abbc", "a[[:word:]]+", None));
        assert!(is_match("abc", "a[[:word:]]+", None));
        assert!(is_match("abq", "a[[:word:]]+", None));
        assert!(is_match("axy", "a[[:word:]]+", None));
        assert!(is_match("axyzc", "a[[:word:]]+", None));
        assert!(is_match("axyzc", "a[[:word:]]+", None));
        // SKIP: }
    }

    #[test]
    fn should_not_create_an_invalid_posix_character_class() {
        // SKIP: {
        // SKIP: assert.strictEqual(convert('[:al:]'), '(?:\\[:al:\\]|[:al:])');
        // SKIP: assert.strictEqual(convert('[abc[:punct:][0-9]'), '(?=.)[abc\\-!"#$%&\'()\\*+,./:;<=>?@[\\]^_`{|}~\\[0-9]');
        // SKIP: }
    }

    #[test]
    fn should_return_true_when_the_pattern_matches() {
        // SKIP: {
        assert!(is_match("a", "[[:lower:]]", None));
        assert!(is_match("A", "[[:upper:]]", None));
        assert!(is_match("A", "[[:digit:][:upper:][:space:]]", None));
        assert!(is_match("1", "[[:digit:][:upper:][:space:]]", None));
        assert!(is_match(" ", "[[:digit:][:upper:][:space:]]", None));
        assert!(is_match("5", "[[:xdigit:]]", None));
        assert!(is_match("f", "[[:xdigit:]]", None));
        assert!(is_match("D", "[[:xdigit:]]", None));
        assert!(is_match("_", "[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:graph:][:lower:][:print:][:punct:][:space:][:upper:][:xdigit:]]", None));
        assert!(is_match("_", "[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:graph:][:lower:][:print:][:punct:][:space:][:upper:][:xdigit:]]", None));
        assert!(is_match(".", "[^[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:lower:][:space:][:upper:][:xdigit:]]", None));
        assert!(is_match("5", "[a-c[:digit:]x-z]", None));
        assert!(is_match("b", "[a-c[:digit:]x-z]", None));
        assert!(is_match("y", "[a-c[:digit:]x-z]", None));
        // SKIP: }
    }

    #[test]
    fn should_return_false_when_the_pattern_does_not_match() {
        // SKIP: {
        assert!(!is_match("A", "[[:lower:]]", None));
        assert!(is_match("A", "[![:lower:]]", None));
        assert!(!is_match("a", "[[:upper:]]", None));
        assert!(!is_match("a", "[[:digit:][:upper:][:space:]]", None));
        assert!(!is_match(".", "[[:digit:][:upper:][:space:]]", None));
        assert!(!is_match(".", "[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:lower:][:space:][:upper:][:xdigit:]]", None));
        assert!(!is_match("q", "[a-c[:digit:]x-z]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_brackets_when_escaped() {
        // SKIP: {
        assert!(is_match("a [b]", "a [b]", None));
        assert!(is_match("a b", "a [b]", None));
        assert!(is_match("a [b] c", "a [b] c", None));
        assert!(is_match("a b c", "a [b] c", None));
        assert!(is_match("a [b]", "a \\[b\\]", None));
        assert!(!is_match("a b", "a \\[b\\]", None));
        assert!(is_match("a [b]", "a ([b])", None));
        assert!(is_match("a b", "a ([b])", None));
        assert!(is_match("a b", "a (\\[b\\]|[b])", None));
        assert!(is_match("a [b]", "a (\\[b\\]|[b])", None));
        // SKIP: }
    }

    #[test]
    fn should_make_a_regular_expression_for_the_given_pattern() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(makeRe('[[:alpha:]123]', opts), /^(?:(?=.)[a-zA-Z123])$/);
        // SKIP: assert.deepStrictEqual(makeRe('[![:lower:]]', opts), /^(?:(?=.)[^a-z])$/);
        // SKIP: }
    }

    #[test]
    fn First_test_POSIX_2_character_classes() {
        // SKIP: {
        assert!(is_match("e", "[[:xdigit:]]", None));
        assert!(is_match("1", "[[:xdigit:]]", None));
        assert!(is_match("a", "[[:alpha:]123]", None));
        assert!(is_match("1", "[[:alpha:]123]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_using_POSIX_2_negation_patterns() {
        // SKIP: {
        assert!(is_match("9", "[![:alpha:]]", None));
        assert!(is_match("9", "[^[:alpha:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_word_characters_1() {
        // SKIP: {
        assert!(is_match("A", "[[:word:]]", None));
        assert!(is_match("B", "[[:word:]]", None));
        assert!(is_match("a", "[[:word:]]", None));
        assert!(is_match("b", "[[:word:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_digits_with_word_class() {
        // SKIP: {
        assert!(is_match("1", "[[:word:]]", None));
        assert!(is_match("2", "[[:word:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_digits() {
        // SKIP: {
        assert!(is_match("1", "[[:digit:]]", None));
        assert!(is_match("2", "[[:digit:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_word_characters_with_digit_class() {
        // SKIP: {
        assert!(!is_match("a", "[[:digit:]]", None));
        assert!(!is_match("A", "[[:digit:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_uppercase_alpha_characters() {
        // SKIP: {
        assert!(is_match("A", "[[:upper:]]", None));
        assert!(is_match("B", "[[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_lowercase_alpha_characters() {
        // SKIP: {
        assert!(!is_match("a", "[[:upper:]]", None));
        assert!(!is_match("b", "[[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_digits_with_upper_class() {
        // SKIP: {
        assert!(!is_match("1", "[[:upper:]]", None));
        assert!(!is_match("2", "[[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_lowercase_alpha_characters() {
        // SKIP: {
        assert!(is_match("a", "[[:lower:]]", None));
        assert!(is_match("b", "[[:lower:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_uppercase_alpha_characters() {
        // SKIP: {
        assert!(!is_match("A", "[[:lower:]]", None));
        assert!(!is_match("B", "[[:lower:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_one_lower_and_one_upper_character() {
        // SKIP: {
        assert!(is_match("aA", "[[:lower:]][[:upper:]]", None));
        assert!(!is_match("AA", "[[:lower:]][[:upper:]]", None));
        assert!(!is_match("Aa", "[[:lower:]][[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_hexadecimal_digits() {
        // SKIP: {
        assert!(is_match("ababab", "[[:xdigit:]]*", None));
        assert!(is_match("020202", "[[:xdigit:]]*", None));
        assert!(is_match("900", "[[:xdigit:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_punctuation_characters() {
        // SKIP: {
        assert!(is_match("!", "[[:punct:]]", None));
        assert!(is_match("?", "[[:punct:]]", None));
        assert!(is_match("#", "[[:punct:]]", None));
        assert!(is_match("&", "[[:punct:]]", None));
        assert!(is_match("@", "[[:punct:]]", None));
        assert!(is_match("+", "[[:punct:]]", None));
        assert!(is_match("*", "[[:punct:]]", None));
        assert!(is_match(":", "[[:punct:]]", None));
        assert!(is_match("=", "[[:punct:]]", None));
        assert!(is_match("|", "[[:punct:]]", None));
        assert!(is_match("|++", "[[:punct:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_only_match_one_character() {
        // SKIP: {
        assert!(!is_match("?*+", "[[:punct:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_only_match_zero_or_more_punctuation_characters() {
        let opts = posix_opts();
        // SKIP: {
        assert!(is_match("?*+", "[[:punct:]]*", Some(&opts)));
        assert!(is_match("foo", "foo[[:punct:]]*", Some(&opts)));
        assert!(is_match("foo?*+", "foo[[:punct:]]*", Some(&opts)));
        // SKIP: }
    }

    #[test]
    fn invalid_character_class_expressions_are_just_characters_to_be_matched() {
        // SKIP: {
        assert!(is_match("a", "[:al:]", None));
        assert!(is_match("a", "[[:al:]", None));
        assert!(is_match("!", "[abc[:punct:][0-9]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_the_start_of_a_valid_sh_identifier() {
        // SKIP: {
        assert!(is_match("PATH", "[_[:alpha:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_the_first_two_characters_of_a_valid_sh_identifier() {
        // SKIP: {
        assert!(is_match("PATH", "[_[:alpha:]][_[:alnum:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_multiple_posix_classses() {
        // SKIP: {
        assert!(is_match("a1B", "[[:alpha:]][[:digit:]][[:upper:]]", None));
        assert!(!is_match("a1b", "[[:alpha:]][[:digit:]][[:upper:]]", None));
        assert!(is_match(".", "[[:digit:][:punct:][:space:]]", None));
        assert!(!is_match("a", "[[:digit:][:punct:][:space:]]", None));
        assert!(is_match("!", "[[:digit:][:punct:][:space:]]", None));
        assert!(!is_match("!", "[[:digit:]][[:punct:]][[:space:]]", None));
        assert!(is_match("1! ", "[[:digit:]][[:punct:]][[:space:]]", None));
        assert!(!is_match("1!  ", "[[:digit:]][[:punct:]][[:space:]]", None));
        // SKIP: }
    }

    #[test]
    fn how_about_A() {
        // SKIP: {
        assert!(is_match("9", "[[:digit:]]", None));
        assert!(!is_match("X", "[[:digit:]]", None));
        assert!(is_match("aB", "[[:lower:]][[:upper:]]", None));
        assert!(is_match("a", "[[:alpha:][:digit:]]", None));
        assert!(is_match("3", "[[:alpha:][:digit:]]", None));
        assert!(!is_match("aa", "[[:alpha:][:digit:]]", None));
        assert!(!is_match("a3", "[[:alpha:][:digit:]]", None));
        assert!(!is_match("a", "[[:alpha:]\\]", None));
        assert!(!is_match("b", "[[:alpha:]\\]", None));
        // SKIP: }
    }

    #[test]
    fn OK_what_s_a_tab_is_it_a_blank_a_space() {
        // SKIP: {
        assert!(is_match("\t", "[[:blank:]]", None));
        assert!(is_match("\t", "[[:space:]]", None));
        assert!(is_match(" ", "[[:space:]]", None));
        // SKIP: }
    }

    #[test]
    fn let_s_check_out_characters_in_the_ASCII_range() {
        // SKIP: {
        assert!(!is_match("\\377", "[[:ascii:]]", None));
        assert!(!is_match("9", "[1[:alpha:]123]", None));
        // SKIP: }
    }

    #[test]
    fn punctuation() {
        // SKIP: {
        assert!(!is_match(" ", "[[:punct:]]", None));
        // SKIP: }
    }

    #[test]
    fn graph() {
        // SKIP: {
        assert!(is_match("A", "[[:graph:]]", None));
        assert!(!is_match("\\b", "[[:graph:]]", None));
        assert!(!is_match("\\n", "[[:graph:]]", None));
        assert!(!is_match("\\s", "[[:graph:]]", None));
        // SKIP: }
    }

}

mod posix_bracket_type_conversion {
    use super::*;

    #[test]
    fn should_create_regex_character_classes_from_POSIX_bracket_expressions() {
        // SKIP: {
        // SKIP: assert.strictEqual(convert('foo[[:lower:]]bar'), 'foo[a-z]bar');
        // SKIP: assert.strictEqual(convert('foo[[:lower:][:upper:]]bar'), 'foo[a-zA-Z]bar');
        // SKIP: assert.strictEqual(convert('[[:alpha:]123]'), '(?=.)[a-zA-Z123]');
        // SKIP: assert.strictEqual(convert('[[:lower:]]'), '(?=.)[a-z]');
        // SKIP: assert.strictEqual(convert('[![:lower:]]'), '(?=.)[^a-z]');
        // SKIP: assert.strictEqual(convert('[[:digit:][:upper:][:space:]]'), '(?=.)[0-9A-Z \\t\\r\\n\\v\\f]');
        // SKIP: assert.strictEqual(convert('[[:xdigit:]]'), '(?=.)[A-Fa-f0-9]');
        // SKIP: assert.strictEqual(convert('[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:graph:][:lower:][:print:][:punct:][:space:][:upper:][:xdigit:]]'), '(?=.)[a-zA-Z0-9a-zA-Z \\t\\x00-\\x1F\\x7F0-9\\x21-\\x7Ea-z\\x20-\\x7E \\-!"#$%&\'()\\*+,./:;<=>?@[\\]^_`{|}~ \\t\\r\\n\\v\\fA-ZA-Fa-f0-9]');
        // SKIP: assert.strictEqual(convert('[^[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:lower:][:space:][:upper:][:xdigit:]]'), '(?=.)[^a-zA-Z0-9a-zA-Z \\t\\x00-\\x1F\\x7F0-9a-z \\t\\r\\n\\v\\fA-ZA-Fa-f0-9]');
        // SKIP: assert.strictEqual(convert('[a-c[:digit:]x-z]'), '(?=.)[a-c0-9x-z]');
        // SKIP: assert.strictEqual(convert('[_[:alpha:]][_[:alnum:]][_[:alnum:]]*'), '(?=.)[_a-zA-Z][_a-zA-Z0-9][_a-zA-Z0-9]*', []);
        // SKIP: }
    }

}

mod isMatch {
    use super::*;

    #[test]
    fn should_support_POSIX_2_character_classes() {
        // SKIP: {
        assert!(is_match("e", "[[:xdigit:]]", None));
        assert!(is_match("a", "[[:alpha:]123]", None));
        assert!(is_match("1", "[[:alpha:]123]", None));
        assert!(!is_match("5", "[[:alpha:]123]", None));
        assert!(is_match("A", "[[:alpha:]123]", None));
        assert!(is_match("A", "[[:alpha:]]", None));
        assert!(!is_match("9", "[[:alpha:]]", None));
        assert!(is_match("b", "[[:alpha:]]", None));
        assert!(!is_match("A", "[![:alpha:]]", None));
        assert!(is_match("9", "[![:alpha:]]", None));
        assert!(!is_match("b", "[![:alpha:]]", None));
        assert!(!is_match("A", "[^[:alpha:]]", None));
        assert!(is_match("9", "[^[:alpha:]]", None));
        assert!(!is_match("b", "[^[:alpha:]]", None));
        assert!(!is_match("A", "[[:digit:]]", None));
        assert!(is_match("9", "[[:digit:]]", None));
        assert!(!is_match("b", "[[:digit:]]", None));
        assert!(is_match("A", "[^[:digit:]]", None));
        assert!(!is_match("9", "[^[:digit:]]", None));
        assert!(is_match("b", "[^[:digit:]]", None));
        assert!(is_match("A", "[![:digit:]]", None));
        assert!(!is_match("9", "[![:digit:]]", None));
        assert!(is_match("b", "[![:digit:]]", None));
        assert!(is_match("a", "[[:lower:]]", None));
        assert!(!is_match("A", "[[:lower:]]", None));
        assert!(!is_match("9", "[[:lower:]]", None));
        assert!(is_match("a", "[:alpha:]", None));
        assert!(is_match("l", "[:alpha:]", None));
        assert!(is_match("p", "[:alpha:]", None));
        assert!(is_match("h", "[:alpha:]", None));
        assert!(is_match(":", "[:alpha:]", None));
        assert!(!is_match("b", "[:alpha:]", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_posix_brackets_in_one_character_class() {
        // SKIP: {
        assert!(is_match("9", "[[:lower:][:digit:]]", None));
        assert!(is_match("a", "[[:lower:][:digit:]]", None));
        assert!(!is_match("A", "[[:lower:][:digit:]]", None));
        assert!(!is_match("aa", "[[:lower:][:digit:]]", None));
        assert!(!is_match("99", "[[:lower:][:digit:]]", None));
        assert!(!is_match("a9", "[[:lower:][:digit:]]", None));
        assert!(!is_match("9a", "[[:lower:][:digit:]]", None));
        assert!(!is_match("aA", "[[:lower:][:digit:]]", None));
        assert!(!is_match("9A", "[[:lower:][:digit:]]", None));
        assert!(is_match("aa", "[[:lower:][:digit:]]+", None));
        assert!(is_match("99", "[[:lower:][:digit:]]+", None));
        assert!(is_match("a9", "[[:lower:][:digit:]]+", None));
        assert!(is_match("9a", "[[:lower:][:digit:]]+", None));
        assert!(!is_match("aA", "[[:lower:][:digit:]]+", None));
        assert!(!is_match("9A", "[[:lower:][:digit:]]+", None));
        assert!(is_match("a", "[[:lower:][:digit:]]*", None));
        assert!(!is_match("A", "[[:lower:][:digit:]]*", None));
        assert!(!is_match("AA", "[[:lower:][:digit:]]*", None));
        assert!(is_match("aa", "[[:lower:][:digit:]]*", None));
        assert!(is_match("aaa", "[[:lower:][:digit:]]*", None));
        assert!(is_match("999", "[[:lower:][:digit:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_word_characters() {
        // SKIP: {
        assert!(!is_match("a c", "a[[:word:]]+c", None));
        assert!(!is_match("a.c", "a[[:word:]]+c", None));
        assert!(!is_match("a.xy.zc", "a[[:word:]]+c", None));
        assert!(!is_match("a.zc", "a[[:word:]]+c", None));
        assert!(!is_match("abq", "a[[:word:]]+c", None));
        assert!(!is_match("axy zc", "a[[:word:]]+c", None));
        assert!(!is_match("axy", "a[[:word:]]+c", None));
        assert!(!is_match("axy.zc", "a[[:word:]]+c", None));
        assert!(is_match("a123c", "a[[:word:]]+c", None));
        assert!(is_match("a1c", "a[[:word:]]+c", None));
        assert!(is_match("abbbbc", "a[[:word:]]+c", None));
        assert!(is_match("abbbc", "a[[:word:]]+c", None));
        assert!(is_match("abbc", "a[[:word:]]+c", None));
        assert!(is_match("abc", "a[[:word:]]+c", None));
        assert!(!is_match("a c", "a[[:word:]]+", None));
        assert!(!is_match("a.c", "a[[:word:]]+", None));
        assert!(!is_match("a.xy.zc", "a[[:word:]]+", None));
        assert!(!is_match("a.zc", "a[[:word:]]+", None));
        assert!(!is_match("axy zc", "a[[:word:]]+", None));
        assert!(!is_match("axy.zc", "a[[:word:]]+", None));
        assert!(is_match("a123c", "a[[:word:]]+", None));
        assert!(is_match("a1c", "a[[:word:]]+", None));
        assert!(is_match("abbbbc", "a[[:word:]]+", None));
        assert!(is_match("abbbc", "a[[:word:]]+", None));
        assert!(is_match("abbc", "a[[:word:]]+", None));
        assert!(is_match("abc", "a[[:word:]]+", None));
        assert!(is_match("abq", "a[[:word:]]+", None));
        assert!(is_match("axy", "a[[:word:]]+", None));
        assert!(is_match("axyzc", "a[[:word:]]+", None));
        assert!(is_match("axyzc", "a[[:word:]]+", None));
        // SKIP: }
    }

    #[test]
    fn should_not_create_an_invalid_posix_character_class() {
        // SKIP: {
        // SKIP: assert.strictEqual(convert('[:al:]'), '(?:\\[:al:\\]|[:al:])');
        // SKIP: assert.strictEqual(convert('[abc[:punct:][0-9]'), '(?=.)[abc\\-!"#$%&\'()\\*+,./:;<=>?@[\\]^_`{|}~\\[0-9]');
        // SKIP: }
    }

    #[test]
    fn should_return_true_when_the_pattern_matches() {
        // SKIP: {
        assert!(is_match("a", "[[:lower:]]", None));
        assert!(is_match("A", "[[:upper:]]", None));
        assert!(is_match("A", "[[:digit:][:upper:][:space:]]", None));
        assert!(is_match("1", "[[:digit:][:upper:][:space:]]", None));
        assert!(is_match(" ", "[[:digit:][:upper:][:space:]]", None));
        assert!(is_match("5", "[[:xdigit:]]", None));
        assert!(is_match("f", "[[:xdigit:]]", None));
        assert!(is_match("D", "[[:xdigit:]]", None));
        assert!(is_match("_", "[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:graph:][:lower:][:print:][:punct:][:space:][:upper:][:xdigit:]]", None));
        assert!(is_match("_", "[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:graph:][:lower:][:print:][:punct:][:space:][:upper:][:xdigit:]]", None));
        assert!(is_match(".", "[^[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:lower:][:space:][:upper:][:xdigit:]]", None));
        assert!(is_match("5", "[a-c[:digit:]x-z]", None));
        assert!(is_match("b", "[a-c[:digit:]x-z]", None));
        assert!(is_match("y", "[a-c[:digit:]x-z]", None));
        // SKIP: }
    }

    #[test]
    fn should_return_false_when_the_pattern_does_not_match() {
        // SKIP: {
        assert!(!is_match("A", "[[:lower:]]", None));
        assert!(is_match("A", "[![:lower:]]", None));
        assert!(!is_match("a", "[[:upper:]]", None));
        assert!(!is_match("a", "[[:digit:][:upper:][:space:]]", None));
        assert!(!is_match(".", "[[:digit:][:upper:][:space:]]", None));
        assert!(!is_match(".", "[[:alnum:][:alpha:][:blank:][:cntrl:][:digit:][:lower:][:space:][:upper:][:xdigit:]]", None));
        assert!(!is_match("q", "[a-c[:digit:]x-z]", None));
        // SKIP: }
    }

}

mod literals {
    use super::*;

    #[test]
    fn should_match_literal_brackets_when_escaped() {
        // SKIP: {
        assert!(is_match("a [b]", "a [b]", None));
        assert!(is_match("a b", "a [b]", None));
        assert!(is_match("a [b] c", "a [b] c", None));
        assert!(is_match("a b c", "a [b] c", None));
        assert!(is_match("a [b]", "a \\[b\\]", None));
        assert!(!is_match("a b", "a \\[b\\]", None));
        assert!(is_match("a [b]", "a ([b])", None));
        assert!(is_match("a b", "a ([b])", None));
        assert!(is_match("a b", "a (\\[b\\]|[b])", None));
        assert!(is_match("a [b]", "a (\\[b\\]|[b])", None));
        // SKIP: }
    }

}

mod makeRe {
    use super::*;

    #[test]
    fn should_make_a_regular_expression_for_the_given_pattern() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(makeRe('[[:alpha:]123]', opts), /^(?:(?=.)[a-zA-Z123])$/);
        // SKIP: assert.deepStrictEqual(makeRe('[![:lower:]]', opts), /^(?:(?=.)[^a-z])$/);
        // SKIP: }
    }

}

mod POSIX_From_the_test_suite_for_the_POSIX_2_BRE_pattern_matching_code {
    use super::*;

    #[test]
    fn First_test_POSIX_2_character_classes() {
        // SKIP: {
        assert!(is_match("e", "[[:xdigit:]]", None));
        assert!(is_match("1", "[[:xdigit:]]", None));
        assert!(is_match("a", "[[:alpha:]123]", None));
        assert!(is_match("1", "[[:alpha:]123]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_using_POSIX_2_negation_patterns() {
        // SKIP: {
        assert!(is_match("9", "[![:alpha:]]", None));
        assert!(is_match("9", "[^[:alpha:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_word_characters() {
        // SKIP: {
        assert!(is_match("A", "[[:word:]]", None));
        assert!(is_match("B", "[[:word:]]", None));
        assert!(is_match("a", "[[:word:]]", None));
        assert!(is_match("b", "[[:word:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_digits_with_word_class() {
        // SKIP: {
        assert!(is_match("1", "[[:word:]]", None));
        assert!(is_match("2", "[[:word:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_digits() {
        // SKIP: {
        assert!(is_match("1", "[[:digit:]]", None));
        assert!(is_match("2", "[[:digit:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_word_characters_with_digit_class() {
        // SKIP: {
        assert!(!is_match("a", "[[:digit:]]", None));
        assert!(!is_match("A", "[[:digit:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_uppercase_alpha_characters() {
        // SKIP: {
        assert!(is_match("A", "[[:upper:]]", None));
        assert!(is_match("B", "[[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_lowercase_alpha_characters() {
        // SKIP: {
        assert!(!is_match("a", "[[:upper:]]", None));
        assert!(!is_match("b", "[[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_digits_with_upper_class() {
        // SKIP: {
        assert!(!is_match("1", "[[:upper:]]", None));
        assert!(!is_match("2", "[[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_lowercase_alpha_characters() {
        // SKIP: {
        assert!(is_match("a", "[[:lower:]]", None));
        assert!(is_match("b", "[[:lower:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_uppercase_alpha_characters() {
        // SKIP: {
        assert!(!is_match("A", "[[:lower:]]", None));
        assert!(!is_match("B", "[[:lower:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_one_lower_and_one_upper_character() {
        // SKIP: {
        assert!(is_match("aA", "[[:lower:]][[:upper:]]", None));
        assert!(!is_match("AA", "[[:lower:]][[:upper:]]", None));
        assert!(!is_match("Aa", "[[:lower:]][[:upper:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_hexadecimal_digits() {
        // SKIP: {
        assert!(is_match("ababab", "[[:xdigit:]]*", None));
        assert!(is_match("020202", "[[:xdigit:]]*", None));
        assert!(is_match("900", "[[:xdigit:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_punctuation_characters() {
        // SKIP: {
        assert!(is_match("!", "[[:punct:]]", None));
        assert!(is_match("?", "[[:punct:]]", None));
        assert!(is_match("#", "[[:punct:]]", None));
        assert!(is_match("&", "[[:punct:]]", None));
        assert!(is_match("@", "[[:punct:]]", None));
        assert!(is_match("+", "[[:punct:]]", None));
        assert!(is_match("*", "[[:punct:]]", None));
        assert!(is_match(":", "[[:punct:]]", None));
        assert!(is_match("=", "[[:punct:]]", None));
        assert!(is_match("|", "[[:punct:]]", None));
        assert!(is_match("|++", "[[:punct:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_only_match_one_character() {
        // SKIP: {
        assert!(!is_match("?*+", "[[:punct:]]", None));
        // SKIP: }
    }

    #[test]
    fn should_only_match_zero_or_more_punctuation_characters() {
        let opts = posix_opts();
        // SKIP: {
        assert!(is_match("?*+", "[[:punct:]]*", Some(&opts)));
        assert!(is_match("foo", "foo[[:punct:]]*", Some(&opts)));
        assert!(is_match("foo?*+", "foo[[:punct:]]*", Some(&opts)));
        // SKIP: }
    }

    #[test]
    fn invalid_character_class_expressions_are_just_characters_to_be_matched() {
        // SKIP: {
        assert!(is_match("a", "[:al:]", None));
        assert!(is_match("a", "[[:al:]", None));
        assert!(is_match("!", "[abc[:punct:][0-9]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_the_start_of_a_valid_sh_identifier() {
        // SKIP: {
        assert!(is_match("PATH", "[_[:alpha:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_the_first_two_characters_of_a_valid_sh_identifier() {
        // SKIP: {
        assert!(is_match("PATH", "[_[:alpha:]][_[:alnum:]]*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_multiple_posix_classses() {
        // SKIP: {
        assert!(is_match("a1B", "[[:alpha:]][[:digit:]][[:upper:]]", None));
        assert!(!is_match("a1b", "[[:alpha:]][[:digit:]][[:upper:]]", None));
        assert!(is_match(".", "[[:digit:][:punct:][:space:]]", None));
        assert!(!is_match("a", "[[:digit:][:punct:][:space:]]", None));
        assert!(is_match("!", "[[:digit:][:punct:][:space:]]", None));
        assert!(!is_match("!", "[[:digit:]][[:punct:]][[:space:]]", None));
        assert!(is_match("1! ", "[[:digit:]][[:punct:]][[:space:]]", None));
        assert!(!is_match("1!  ", "[[:digit:]][[:punct:]][[:space:]]", None));
        // SKIP: }
    }

    #[test]
    fn how_about_A() {
        // SKIP: {
        assert!(is_match("9", "[[:digit:]]", None));
        assert!(!is_match("X", "[[:digit:]]", None));
        assert!(is_match("aB", "[[:lower:]][[:upper:]]", None));
        assert!(is_match("a", "[[:alpha:][:digit:]]", None));
        assert!(is_match("3", "[[:alpha:][:digit:]]", None));
        assert!(!is_match("aa", "[[:alpha:][:digit:]]", None));
        assert!(!is_match("a3", "[[:alpha:][:digit:]]", None));
        assert!(!is_match("a", "[[:alpha:]\\]", None));
        assert!(!is_match("b", "[[:alpha:]\\]", None));
        // SKIP: }
    }

    #[test]
    fn OK_what_s_a_tab_is_it_a_blank_a_space() {
        // SKIP: {
        assert!(is_match("\t", "[[:blank:]]", None));
        assert!(is_match("\t", "[[:space:]]", None));
        assert!(is_match(" ", "[[:space:]]", None));
        // SKIP: }
    }

    #[test]
    fn let_s_check_out_characters_in_the_ASCII_range() {
        // SKIP: {
        assert!(!is_match("\\377", "[[:ascii:]]", None));
        assert!(!is_match("9", "[1[:alpha:]123]", None));
        // SKIP: }
    }

    #[test]
    fn punctuation() {
        // SKIP: {
        assert!(!is_match(" ", "[[:punct:]]", None));
        // SKIP: }
    }

    #[test]
    fn graph() {
        // SKIP: {
        assert!(is_match("A", "[[:graph:]]", None));
        assert!(!is_match("\\b", "[[:graph:]]", None));
        assert!(!is_match("\\n", "[[:graph:]]", None));
        assert!(!is_match("\\s", "[[:graph:]]", None));
        // SKIP: }
    }

}

