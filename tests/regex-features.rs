use rust_picomatch::*;

mod regex_features {
    use super::*;

    #[test]
    fn should_support_word_boundaries() {
        // SKIP: {
        assert!(is_match("a", "a\\\\b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_word_boundaries_in_parens() {
        // SKIP: {
        assert!(is_match("a", "(a\\\\b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_lookbehinds() {
        // SKIP: {
        assert!(is_match("foo/cbaz", "foo/*(?<!d)baz", None));
        assert!(!is_match("foo/cbaz", "foo/*(?<!c)baz", None));
        assert!(!is_match("foo/cbaz", "foo/*(?<=d)baz", None));
        assert!(is_match("foo/cbaz", "foo/*(?<=c)baz", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_backreferences() {
        // SKIP: {
        assert!(!is_match("1/2", "(*)/\\\\1", None));
        assert!(is_match("1/1", "(*)/\\\\1", None));
        assert!(is_match("1/1/1/1", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(!is_match("1/11/111/1111", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(is_match("1/11/111/1111", "(*)/(\\\\1)+/(\\\\1)+/(\\\\1)+", None));
        assert!(!is_match("1/2/1/1", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(!is_match("1/1/2/1", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(!is_match("1/1/1/2", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(is_match("1/1/1/1", "(*)/\\\\1/(*)/\\\\2", None));
        assert!(!is_match("1/1/2/1", "(*)/\\\\1/(*)/\\\\2", None));
        assert!(!is_match("1/1/2/1", "(*)/\\\\1/(*)/\\\\2", None));
        assert!(is_match("1/1/2/2", "(*)/\\\\1/(*)/\\\\2", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_with_character_classes_when_disabled() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_match_with_character_classes_by_default() {
        // SKIP: {
        assert!(is_match("a/a", "a/[a-z]", None));
        assert!(is_match("a/b", "a/[a-z]", None));
        assert!(is_match("a/c", "a/[a-z]", None));
        assert!(!is_match("foo/bar", "**/[jkl]*", None));
        assert!(is_match("foo/jar", "**/[jkl]*", None));
        assert!(is_match("foo/bar", "**/[^jkl]*", None));
        assert!(!is_match("foo/jar", "**/[^jkl]*", None));
        assert!(is_match("foo/bar", "**/[abc]*", None));
        assert!(!is_match("foo/jar", "**/[abc]*", None));
        assert!(!is_match("foo/bar", "**/[^abc]*", None));
        assert!(is_match("foo/jar", "**/[^abc]*", None));
        assert!(is_match("foo/bar", "**/[abc]ar", None));
        assert!(!is_match("foo/jar", "**/[abc]ar", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_classes() {
        // SKIP: {
        assert!(!is_match("abc", "a[bc]d", None));
        assert!(is_match("abd", "a[bc]d", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_class_alphabetical_ranges() {
        // SKIP: {
        assert!(!is_match("abc", "a[b-d]e", None));
        assert!(!is_match("abd", "a[b-d]e", None));
        assert!(is_match("abe", "a[b-d]e", None));
        assert!(!is_match("ac", "a[b-d]e", None));
        assert!(!is_match("a-", "a[b-d]e", None));
        assert!(!is_match("abc", "a[b-d]", None));
        assert!(!is_match("abd", "a[b-d]", None));
        assert!(is_match("abd", "a[b-d]+", None));
        assert!(!is_match("abe", "a[b-d]", None));
        assert!(is_match("ac", "a[b-d]", None));
        assert!(!is_match("a-", "a[b-d]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_classes_with_leading_dashes() {
        // SKIP: {
        assert!(!is_match("abc", "a[-c]", None));
        assert!(is_match("ac", "a[-c]", None));
        assert!(is_match("a-", "a[-c]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_classes_with_trailing_dashes() {
        // SKIP: {
        assert!(!is_match("abc", "a[c-]", None));
        assert!(is_match("ac", "a[c-]", None));
        assert!(is_match("a-", "a[c-]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_bracket_literals() {
        // SKIP: {
        assert!(is_match("a]c", "a[]]c", None));
        assert!(is_match("a]c", "a]c", None));
        assert!(is_match("a]", "a]", None));
        assert!(is_match("a[c", "a[\\\\[]c", None));
        assert!(is_match("a[c", "a[c", None));
        assert!(is_match("a[", "a[", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negated_character_classes() {
        // SKIP: {
        assert!(!is_match("a]", "a[^bc]d", None));
        assert!(!is_match("acd", "a[^bc]d", None));
        assert!(is_match("aed", "a[^bc]d", None));
        assert!(is_match("azd", "a[^bc]d", None));
        assert!(!is_match("ac", "a[^bc]d", None));
        assert!(!is_match("a-", "a[^bc]d", None));
        // SKIP: }
    }

    #[test]
    fn should_match_negated_dashes() {
        // SKIP: {
        assert!(!is_match("abc", "a[^-b]c", None));
        assert!(is_match("adc", "a[^-b]c", None));
        assert!(!is_match("a-c", "a[^-b]c", None));
        // SKIP: }
    }

    #[test]
    fn should_match_negated_pm() {
        // SKIP: {
        assert!(is_match("a-c", "a[^\\\\]b]c", None));
        assert!(!is_match("abc", "a[^\\\\]b]c", None));
        assert!(!is_match("a]c", "a[^\\\\]b]c", None));
        assert!(is_match("adc", "a[^\\\\]b]c", None));
        // SKIP: }
    }

    #[test]
    fn should_match_alpha_numeric_characters() {
        // SKIP: {
        assert!(!is_match("0123e45g78", "[\\\\de]+", None));
        assert!(is_match("0123e456", "[\\\\de]+", None));
        assert!(is_match("01234", "[\\\\de]+", None));
        // SKIP: }
    }

    #[test]
    fn should_support_valid_regex_ranges() {
        // SKIP: {
        assert!(!is_match("a/a", "a/[b-c]", None));
        assert!(!is_match("a/z", "a/[b-c]", None));
        assert!(is_match("a/b", "a/[b-c]", None));
        assert!(is_match("a/c", "a/[b-c]", None));
        assert!(is_match("a/b", "[a-z]/[a-z]", None));
        assert!(is_match("a/z", "[a-z]/[a-z]", None));
        assert!(is_match("z/z", "[a-z]/[a-z]", None));
        assert!(!is_match("a/x/y", "a/[a-z]", None));
        assert!(is_match("a.a", "[a-b].[a-b]", None));
        assert!(is_match("a.b", "[a-b].[a-b]", None));
        assert!(!is_match("a.a.a", "[a-b].[a-b]", None));
        assert!(!is_match("c.a", "[a-b].[a-b]", None));
        assert!(!is_match("d.a.d", "[a-b].[a-b]", None));
        assert!(!is_match("a.bb", "[a-b].[a-b]", None));
        assert!(!is_match("a.ccc", "[a-b].[a-b]", None));
        assert!(is_match("a.a", "[a-d].[a-b]", None));
        assert!(is_match("a.b", "[a-d].[a-b]", None));
        assert!(!is_match("a.a.a", "[a-d].[a-b]", None));
        assert!(is_match("c.a", "[a-d].[a-b]", None));
        assert!(!is_match("d.a.d", "[a-d].[a-b]", None));
        assert!(!is_match("a.bb", "[a-d].[a-b]", None));
        assert!(!is_match("a.ccc", "[a-d].[a-b]", None));
        assert!(is_match("a.a", "[a-d]*.[a-b]", None));
        assert!(is_match("a.b", "[a-d]*.[a-b]", None));
        assert!(is_match("a.a.a", "[a-d]*.[a-b]", None));
        assert!(is_match("c.a", "[a-d]*.[a-b]", None));
        assert!(!is_match("d.a.d", "[a-d]*.[a-b]", None));
        assert!(!is_match("a.bb", "[a-d]*.[a-b]", None));
        assert!(!is_match("a.ccc", "[a-d]*.[a-b]", None));
        // SKIP: }
    }

    #[test]
    fn should_support_valid_regex_ranges_with_glob_negation_patterns() {
        // SKIP: {
        assert!(!is_match("a.a", "!*.[a-b]", None));
        assert!(!is_match("a.b", "!*.[a-b]", None));
        assert!(!is_match("a.a.a", "!*.[a-b]", None));
        assert!(!is_match("c.a", "!*.[a-b]", None));
        assert!(is_match("d.a.d", "!*.[a-b]", None));
        assert!(is_match("a.bb", "!*.[a-b]", None));
        assert!(is_match("a.ccc", "!*.[a-b]", None));
        assert!(!is_match("a.a", "!*.[a-b]*", None));
        assert!(!is_match("a.b", "!*.[a-b]*", None));
        assert!(!is_match("a.a.a", "!*.[a-b]*", None));
        assert!(!is_match("c.a", "!*.[a-b]*", None));
        assert!(!is_match("d.a.d", "!*.[a-b]*", None));
        assert!(!is_match("a.bb", "!*.[a-b]*", None));
        assert!(is_match("a.ccc", "!*.[a-b]*", None));
        assert!(!is_match("a.a", "![a-b].[a-b]", None));
        assert!(!is_match("a.b", "![a-b].[a-b]", None));
        assert!(is_match("a.a.a", "![a-b].[a-b]", None));
        assert!(is_match("c.a", "![a-b].[a-b]", None));
        assert!(is_match("d.a.d", "![a-b].[a-b]", None));
        assert!(is_match("a.bb", "![a-b].[a-b]", None));
        assert!(is_match("a.ccc", "![a-b].[a-b]", None));
        assert!(!is_match("a.a", "![a-b]+.[a-b]+", None));
        assert!(!is_match("a.b", "![a-b]+.[a-b]+", None));
        assert!(is_match("a.a.a", "![a-b]+.[a-b]+", None));
        assert!(is_match("c.a", "![a-b]+.[a-b]+", None));
        assert!(is_match("d.a.d", "![a-b]+.[a-b]+", None));
        assert!(!is_match("a.bb", "![a-b]+.[a-b]+", None));
        assert!(is_match("a.ccc", "![a-b]+.[a-b]+", None));
        // SKIP: }
    }

    #[test]
    fn should_support_valid_regex_ranges_in_negated_character_classes() {
        // SKIP: {
        assert!(!is_match("a.a", "*.[^a-b]", None));
        assert!(!is_match("a.b", "*.[^a-b]", None));
        assert!(!is_match("a.a.a", "*.[^a-b]", None));
        assert!(!is_match("c.a", "*.[^a-b]", None));
        assert!(is_match("d.a.d", "*.[^a-b]", None));
        assert!(!is_match("a.bb", "*.[^a-b]", None));
        assert!(!is_match("a.ccc", "*.[^a-b]", None));
        assert!(!is_match("a.a", "a.[^a-b]*", None));
        assert!(!is_match("a.b", "a.[^a-b]*", None));
        assert!(!is_match("a.a.a", "a.[^a-b]*", None));
        assert!(!is_match("c.a", "a.[^a-b]*", None));
        assert!(!is_match("d.a.d", "a.[^a-b]*", None));
        assert!(!is_match("a.bb", "a.[^a-b]*", None));
        assert!(is_match("a.ccc", "a.[^a-b]*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_logical_or() {
        // SKIP: {
        assert!(is_match("a/a", "a/(a|c)", None));
        assert!(!is_match("a/b", "a/(a|c)", None));
        assert!(is_match("a/c", "a/(a|c)", None));
        assert!(is_match("a/a", "a/(a|b|c)", None));
        assert!(is_match("a/b", "a/(a|b|c)", None));
        assert!(is_match("a/c", "a/(a|b|c)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_character_classes_inside_extglobs() {
        // SKIP: {
        assert!(!is_match("foo/bar", "**/!([a-k])*", None));
        assert!(!is_match("foo/jar", "**/!([a-k])*", None));
        assert!(!is_match("foo/bar", "**/!([a-i])*", None));
        assert!(is_match("foo/bar", "**/!([c-i])*", None));
        assert!(is_match("foo/jar", "**/!([a-i])*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_capture_groups() {
        // SKIP: {
        assert!(is_match("a/bb/c/dd/e.md", "a/??/?/(dd)/e.md", None));
        assert!(is_match("a/b/c/d/e.md", "a/?/c/?/(e|f).md", None));
        assert!(is_match("a/b/c/d/f.md", "a/?/c/?/(e|f).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_capture_groups_with_slashes() {
        // SKIP: {
        assert!(!is_match("a/a", "(a/b)", None));
        assert!(is_match("a/b", "(a/b)", None));
        assert!(!is_match("a/c", "(a/b)", None));
        assert!(!is_match("b/a", "(a/b)", None));
        assert!(!is_match("b/b", "(a/b)", None));
        assert!(!is_match("b/c", "(a/b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_non_capture_groups() {
        // SKIP: {
        assert!(is_match("a/bb/c/dd/e.md", "a/**/(?:dd)/e.md", None));
        assert!(is_match("a/b/c/d/e.md", "a/?/c/?/(?:e|f).md", None));
        assert!(is_match("a/b/c/d/f.md", "a/?/c/?/(?:e|f).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_quantifiers_by_escaping_braces() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(!is_match("a   ", "a \\\\{1,2\\\\}", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_with_regex_quantifiers() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(is_match("a   ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a   b", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a  b", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a  ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("aa", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("b", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("bb", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match(" a ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("b  ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("b ", "@(!(a \\\\{1,2\\\\}))*", None));
        // SKIP: }
    }

    #[test]
    fn should_basename_paths() {
        // SKIP: {
        // SKIP: assert.equal(utils.basename('/a/b/c'), 'c');
        // SKIP: assert.equal(utils.basename('/a/b/c/'), 'c');
        // SKIP: assert.equal(utils.basename('/a\\b/c', { windows: true }), 'c');
        // SKIP: assert.equal(utils.basename('/a\\b/c\\', { windows: true }), 'c');
        // SKIP: assert.equal(utils.basename('\\a/b\\c', { windows: true }), 'c');
        // SKIP: assert.equal(utils.basename('\\a/b\\c/', { windows: true }), 'c');
        // SKIP: }
    }

}

mod word_boundaries {
    use super::*;

    #[test]
    fn should_support_word_boundaries() {
        // SKIP: {
        assert!(is_match("a", "a\\\\b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_word_boundaries_in_parens() {
        // SKIP: {
        assert!(is_match("a", "(a\\\\b)", None));
        // SKIP: }
    }

}

mod regex_lookarounds {
    use super::*;

    #[test]
    fn should_support_regex_lookbehinds() {
        // SKIP: {
        assert!(is_match("foo/cbaz", "foo/*(?<!d)baz", None));
        assert!(!is_match("foo/cbaz", "foo/*(?<!c)baz", None));
        assert!(!is_match("foo/cbaz", "foo/*(?<=d)baz", None));
        assert!(is_match("foo/cbaz", "foo/*(?<=c)baz", None));
        // SKIP: }
    }

}

mod regex_back_references {
    use super::*;

    #[test]
    fn should_support_regex_backreferences() {
        // SKIP: {
        assert!(!is_match("1/2", "(*)/\\\\1", None));
        assert!(is_match("1/1", "(*)/\\\\1", None));
        assert!(is_match("1/1/1/1", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(!is_match("1/11/111/1111", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(is_match("1/11/111/1111", "(*)/(\\\\1)+/(\\\\1)+/(\\\\1)+", None));
        assert!(!is_match("1/2/1/1", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(!is_match("1/1/2/1", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(!is_match("1/1/1/2", "(*)/\\\\1/\\\\1/\\\\1", None));
        assert!(is_match("1/1/1/1", "(*)/\\\\1/(*)/\\\\2", None));
        assert!(!is_match("1/1/2/1", "(*)/\\\\1/(*)/\\\\2", None));
        assert!(!is_match("1/1/2/1", "(*)/\\\\1/(*)/\\\\2", None));
        assert!(is_match("1/1/2/2", "(*)/\\\\1/(*)/\\\\2", None));
        // SKIP: }
    }

}

mod regex_character_classes {
    use super::*;

    #[test]
    fn should_not_match_with_character_classes_when_disabled() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_match_with_character_classes_by_default() {
        // SKIP: {
        assert!(is_match("a/a", "a/[a-z]", None));
        assert!(is_match("a/b", "a/[a-z]", None));
        assert!(is_match("a/c", "a/[a-z]", None));
        assert!(!is_match("foo/bar", "**/[jkl]*", None));
        assert!(is_match("foo/jar", "**/[jkl]*", None));
        assert!(is_match("foo/bar", "**/[^jkl]*", None));
        assert!(!is_match("foo/jar", "**/[^jkl]*", None));
        assert!(is_match("foo/bar", "**/[abc]*", None));
        assert!(!is_match("foo/jar", "**/[abc]*", None));
        assert!(!is_match("foo/bar", "**/[^abc]*", None));
        assert!(is_match("foo/jar", "**/[^abc]*", None));
        assert!(is_match("foo/bar", "**/[abc]ar", None));
        assert!(!is_match("foo/jar", "**/[abc]ar", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_classes() {
        // SKIP: {
        assert!(!is_match("abc", "a[bc]d", None));
        assert!(is_match("abd", "a[bc]d", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_class_alphabetical_ranges() {
        // SKIP: {
        assert!(!is_match("abc", "a[b-d]e", None));
        assert!(!is_match("abd", "a[b-d]e", None));
        assert!(is_match("abe", "a[b-d]e", None));
        assert!(!is_match("ac", "a[b-d]e", None));
        assert!(!is_match("a-", "a[b-d]e", None));
        assert!(!is_match("abc", "a[b-d]", None));
        assert!(!is_match("abd", "a[b-d]", None));
        assert!(is_match("abd", "a[b-d]+", None));
        assert!(!is_match("abe", "a[b-d]", None));
        assert!(is_match("ac", "a[b-d]", None));
        assert!(!is_match("a-", "a[b-d]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_classes_with_leading_dashes() {
        // SKIP: {
        assert!(!is_match("abc", "a[-c]", None));
        assert!(is_match("ac", "a[-c]", None));
        assert!(is_match("a-", "a[-c]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_character_classes_with_trailing_dashes() {
        // SKIP: {
        assert!(!is_match("abc", "a[c-]", None));
        assert!(is_match("ac", "a[c-]", None));
        assert!(is_match("a-", "a[c-]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_bracket_literals() {
        // SKIP: {
        assert!(is_match("a]c", "a[]]c", None));
        assert!(is_match("a]c", "a]c", None));
        assert!(is_match("a]", "a]", None));
        assert!(is_match("a[c", "a[\\\\[]c", None));
        assert!(is_match("a[c", "a[c", None));
        assert!(is_match("a[", "a[", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negated_character_classes() {
        // SKIP: {
        assert!(!is_match("a]", "a[^bc]d", None));
        assert!(!is_match("acd", "a[^bc]d", None));
        assert!(is_match("aed", "a[^bc]d", None));
        assert!(is_match("azd", "a[^bc]d", None));
        assert!(!is_match("ac", "a[^bc]d", None));
        assert!(!is_match("a-", "a[^bc]d", None));
        // SKIP: }
    }

    #[test]
    fn should_match_negated_dashes() {
        // SKIP: {
        assert!(!is_match("abc", "a[^-b]c", None));
        assert!(is_match("adc", "a[^-b]c", None));
        assert!(!is_match("a-c", "a[^-b]c", None));
        // SKIP: }
    }

    #[test]
    fn should_match_negated_pm() {
        // SKIP: {
        assert!(is_match("a-c", "a[^\\\\]b]c", None));
        assert!(!is_match("abc", "a[^\\\\]b]c", None));
        assert!(!is_match("a]c", "a[^\\\\]b]c", None));
        assert!(is_match("adc", "a[^\\\\]b]c", None));
        // SKIP: }
    }

    #[test]
    fn should_match_alpha_numeric_characters() {
        // SKIP: {
        assert!(!is_match("0123e45g78", "[\\\\de]+", None));
        assert!(is_match("0123e456", "[\\\\de]+", None));
        assert!(is_match("01234", "[\\\\de]+", None));
        // SKIP: }
    }

    #[test]
    fn should_support_valid_regex_ranges() {
        // SKIP: {
        assert!(!is_match("a/a", "a/[b-c]", None));
        assert!(!is_match("a/z", "a/[b-c]", None));
        assert!(is_match("a/b", "a/[b-c]", None));
        assert!(is_match("a/c", "a/[b-c]", None));
        assert!(is_match("a/b", "[a-z]/[a-z]", None));
        assert!(is_match("a/z", "[a-z]/[a-z]", None));
        assert!(is_match("z/z", "[a-z]/[a-z]", None));
        assert!(!is_match("a/x/y", "a/[a-z]", None));
        assert!(is_match("a.a", "[a-b].[a-b]", None));
        assert!(is_match("a.b", "[a-b].[a-b]", None));
        assert!(!is_match("a.a.a", "[a-b].[a-b]", None));
        assert!(!is_match("c.a", "[a-b].[a-b]", None));
        assert!(!is_match("d.a.d", "[a-b].[a-b]", None));
        assert!(!is_match("a.bb", "[a-b].[a-b]", None));
        assert!(!is_match("a.ccc", "[a-b].[a-b]", None));
        assert!(is_match("a.a", "[a-d].[a-b]", None));
        assert!(is_match("a.b", "[a-d].[a-b]", None));
        assert!(!is_match("a.a.a", "[a-d].[a-b]", None));
        assert!(is_match("c.a", "[a-d].[a-b]", None));
        assert!(!is_match("d.a.d", "[a-d].[a-b]", None));
        assert!(!is_match("a.bb", "[a-d].[a-b]", None));
        assert!(!is_match("a.ccc", "[a-d].[a-b]", None));
        assert!(is_match("a.a", "[a-d]*.[a-b]", None));
        assert!(is_match("a.b", "[a-d]*.[a-b]", None));
        assert!(is_match("a.a.a", "[a-d]*.[a-b]", None));
        assert!(is_match("c.a", "[a-d]*.[a-b]", None));
        assert!(!is_match("d.a.d", "[a-d]*.[a-b]", None));
        assert!(!is_match("a.bb", "[a-d]*.[a-b]", None));
        assert!(!is_match("a.ccc", "[a-d]*.[a-b]", None));
        // SKIP: }
    }

    #[test]
    fn should_support_valid_regex_ranges_with_glob_negation_patterns() {
        // SKIP: {
        assert!(!is_match("a.a", "!*.[a-b]", None));
        assert!(!is_match("a.b", "!*.[a-b]", None));
        assert!(!is_match("a.a.a", "!*.[a-b]", None));
        assert!(!is_match("c.a", "!*.[a-b]", None));
        assert!(is_match("d.a.d", "!*.[a-b]", None));
        assert!(is_match("a.bb", "!*.[a-b]", None));
        assert!(is_match("a.ccc", "!*.[a-b]", None));
        assert!(!is_match("a.a", "!*.[a-b]*", None));
        assert!(!is_match("a.b", "!*.[a-b]*", None));
        assert!(!is_match("a.a.a", "!*.[a-b]*", None));
        assert!(!is_match("c.a", "!*.[a-b]*", None));
        assert!(!is_match("d.a.d", "!*.[a-b]*", None));
        assert!(!is_match("a.bb", "!*.[a-b]*", None));
        assert!(is_match("a.ccc", "!*.[a-b]*", None));
        assert!(!is_match("a.a", "![a-b].[a-b]", None));
        assert!(!is_match("a.b", "![a-b].[a-b]", None));
        assert!(is_match("a.a.a", "![a-b].[a-b]", None));
        assert!(is_match("c.a", "![a-b].[a-b]", None));
        assert!(is_match("d.a.d", "![a-b].[a-b]", None));
        assert!(is_match("a.bb", "![a-b].[a-b]", None));
        assert!(is_match("a.ccc", "![a-b].[a-b]", None));
        assert!(!is_match("a.a", "![a-b]+.[a-b]+", None));
        assert!(!is_match("a.b", "![a-b]+.[a-b]+", None));
        assert!(is_match("a.a.a", "![a-b]+.[a-b]+", None));
        assert!(is_match("c.a", "![a-b]+.[a-b]+", None));
        assert!(is_match("d.a.d", "![a-b]+.[a-b]+", None));
        assert!(!is_match("a.bb", "![a-b]+.[a-b]+", None));
        assert!(is_match("a.ccc", "![a-b]+.[a-b]+", None));
        // SKIP: }
    }

    #[test]
    fn should_support_valid_regex_ranges_in_negated_character_classes() {
        // SKIP: {
        assert!(!is_match("a.a", "*.[^a-b]", None));
        assert!(!is_match("a.b", "*.[^a-b]", None));
        assert!(!is_match("a.a.a", "*.[^a-b]", None));
        assert!(!is_match("c.a", "*.[^a-b]", None));
        assert!(is_match("d.a.d", "*.[^a-b]", None));
        assert!(!is_match("a.bb", "*.[^a-b]", None));
        assert!(!is_match("a.ccc", "*.[^a-b]", None));
        assert!(!is_match("a.a", "a.[^a-b]*", None));
        assert!(!is_match("a.b", "a.[^a-b]*", None));
        assert!(!is_match("a.a.a", "a.[^a-b]*", None));
        assert!(!is_match("c.a", "a.[^a-b]*", None));
        assert!(!is_match("d.a.d", "a.[^a-b]*", None));
        assert!(!is_match("a.bb", "a.[^a-b]*", None));
        assert!(is_match("a.ccc", "a.[^a-b]*", None));
        // SKIP: }
    }

}

mod regex_capture_groups {
    use super::*;

    #[test]
    fn should_support_regex_logical_or() {
        // SKIP: {
        assert!(is_match("a/a", "a/(a|c)", None));
        assert!(!is_match("a/b", "a/(a|c)", None));
        assert!(is_match("a/c", "a/(a|c)", None));
        assert!(is_match("a/a", "a/(a|b|c)", None));
        assert!(is_match("a/b", "a/(a|b|c)", None));
        assert!(is_match("a/c", "a/(a|b|c)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_character_classes_inside_extglobs() {
        // SKIP: {
        assert!(!is_match("foo/bar", "**/!([a-k])*", None));
        assert!(!is_match("foo/jar", "**/!([a-k])*", None));
        assert!(!is_match("foo/bar", "**/!([a-i])*", None));
        assert!(is_match("foo/bar", "**/!([c-i])*", None));
        assert!(is_match("foo/jar", "**/!([a-i])*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_capture_groups() {
        // SKIP: {
        assert!(is_match("a/bb/c/dd/e.md", "a/??/?/(dd)/e.md", None));
        assert!(is_match("a/b/c/d/e.md", "a/?/c/?/(e|f).md", None));
        assert!(is_match("a/b/c/d/f.md", "a/?/c/?/(e|f).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_capture_groups_with_slashes() {
        // SKIP: {
        assert!(!is_match("a/a", "(a/b)", None));
        assert!(is_match("a/b", "(a/b)", None));
        assert!(!is_match("a/c", "(a/b)", None));
        assert!(!is_match("b/a", "(a/b)", None));
        assert!(!is_match("b/b", "(a/b)", None));
        assert!(!is_match("b/c", "(a/b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_non_capture_groups() {
        // SKIP: {
        assert!(is_match("a/bb/c/dd/e.md", "a/**/(?:dd)/e.md", None));
        assert!(is_match("a/b/c/d/e.md", "a/?/c/?/(?:e|f).md", None));
        assert!(is_match("a/b/c/d/f.md", "a/?/c/?/(?:e|f).md", None));
        // SKIP: }
    }

}

mod quantifiers {
    use super::*;

    #[test]
    fn should_support_regex_quantifiers_by_escaping_braces() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(!is_match("a   ", "a \\\\{1,2\\\\}", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_with_regex_quantifiers() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(is_match("a   ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a   b", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a  b", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a  ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("a", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("aa", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("b", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("bb", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match(" a ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("b  ", "@(!(a \\\\{1,2\\\\}))*", None));
        assert!(is_match("b ", "@(!(a \\\\{1,2\\\\}))*", None));
        // SKIP: }
    }

    #[test]
    fn should_basename_paths() {
        // SKIP: {
        // SKIP: assert.equal(utils.basename('/a/b/c'), 'c');
        // SKIP: assert.equal(utils.basename('/a/b/c/'), 'c');
        // SKIP: assert.equal(utils.basename('/a\\b/c', { windows: true }), 'c');
        // SKIP: assert.equal(utils.basename('/a\\b/c\\', { windows: true }), 'c');
        // SKIP: assert.equal(utils.basename('\\a/b\\c', { windows: true }), 'c');
        // SKIP: assert.equal(utils.basename('\\a/b\\c/', { windows: true }), 'c');
        // SKIP: }
    }

}

