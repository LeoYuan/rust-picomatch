use rust_picomatch::*;

mod special_characters {
    use super::*;

    #[test]
    fn should_match_numbers_in_the_input_string() {
        // SKIP: {
        assert!(!is_match("1", "*/*", None));
        assert!(is_match("1/1", "*/*", None));
        assert!(is_match("1/2", "*/*", None));
        assert!(!is_match("1/1/1", "*/*", None));
        assert!(!is_match("1/1/2", "*/*", None));
        assert!(!is_match("1", "*/*/1", None));
        assert!(!is_match("1/1", "*/*/1", None));
        assert!(!is_match("1/2", "*/*/1", None));
        assert!(is_match("1/1/1", "*/*/1", None));
        assert!(!is_match("1/1/2", "*/*/1", None));
        assert!(!is_match("1", "*/*/2", None));
        assert!(!is_match("1/1", "*/*/2", None));
        assert!(!is_match("1/2", "*/*/2", None));
        assert!(!is_match("1/1/1", "*/*/2", None));
        assert!(is_match("1/1/2", "*/*/2", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_in_the_input_string() {
        // SKIP: {
        assert!(is_match("?", "*", None));
        assert!(is_match("/?", "/*", None));
        assert!(is_match("?/?", "*/*", None));
        assert!(is_match("?/?/", "*/*/", None));
        assert!(is_match("/?", "/?", None));
        assert!(is_match("?/?", "?/?", None));
        assert!(is_match("foo?/bar?", "*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_qmarks() {
        // SKIP: {
        assert!(!is_match("aaa/bbb", "aaa?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_with_qmarks() {
        // SKIP: {
        assert!(!is_match("?", "??", None));
        assert!(!is_match("?", "???", None));
        assert!(!is_match("??", "?", None));
        assert!(!is_match("??", "???", None));
        assert!(!is_match("???", "?", None));
        assert!(!is_match("???", "??", None));
        assert!(!is_match("ac?", "ab?", None));
        assert!(is_match("?", "?*", None));
        assert!(is_match("??", "?*", None));
        assert!(is_match("???", "?*", None));
        assert!(is_match("????", "?*", None));
        assert!(is_match("?", "?", None));
        assert!(is_match("??", "??", None));
        assert!(is_match("???", "???", None));
        assert!(is_match("ab?", "ab?", None));
        // SKIP: }
    }

    #[test]
    fn should_match_other_non_slash_characters_with_qmarks() {
        // SKIP: {
        assert!(!is_match("/a/", "?", None));
        assert!(!is_match("/a/", "??", None));
        assert!(!is_match("/a/", "???", None));
        assert!(!is_match("/a/b/", "??", None));
        assert!(!is_match("aaa/bbb", "aaa?bbb", None));
        assert!(!is_match("aaa//bbb", "aaa?bbb", None));
        assert!(!is_match("aaa\\\\\\\\bbb", "aaa?bbb", None));
        assert!(is_match("acb/", "a?b/", None));
        assert!(is_match("acdb/", "a??b/", None));
        assert!(is_match("/acb", "/a?b", None));
        // SKIP: }
    }

    #[test]
    fn should_match_non_slash_characters_when_is_escaped() {
        // SKIP: {
        assert!(!is_match("acb/", "a\\\\?b/", None));
        assert!(!is_match("acdb/", "a\\\\?\\\\?b/", None));
        assert!(!is_match("/acb", "/a\\\\?b", None));
        // SKIP: }
    }

    #[test]
    fn should_match_one_character_per_question_mark() {
        // SKIP: {
        assert!(is_match("a", "?", None));
        assert!(!is_match("aa", "?", None));
        assert!(!is_match("ab", "?", None));
        assert!(!is_match("aaa", "?", None));
        assert!(!is_match("abcdefg", "?", None));
        assert!(!is_match("a", "??", None));
        assert!(is_match("aa", "??", None));
        assert!(is_match("ab", "??", None));
        assert!(!is_match("aaa", "??", None));
        assert!(!is_match("abcdefg", "??", None));
        assert!(!is_match("a", "???", None));
        assert!(!is_match("aa", "???", None));
        assert!(!is_match("ab", "???", None));
        assert!(is_match("aaa", "???", None));
        assert!(!is_match("abcdefg", "???", None));
        assert!(!is_match("aaa", "a?c", None));
        assert!(is_match("aac", "a?c", None));
        assert!(is_match("abc", "a?c", None));
        assert!(!is_match("a", "ab?", None));
        assert!(!is_match("aa", "ab?", None));
        assert!(!is_match("ab", "ab?", None));
        assert!(!is_match("ac", "ab?", None));
        assert!(!is_match("abcd", "ab?", None));
        assert!(!is_match("abbb", "ab?", None));
        assert!(is_match("acb", "a?b", None));
        assert!(!is_match("a/bb/c/dd/e.md", "a/?/c/?/e.md", None));
        assert!(is_match("a/bb/c/dd/e.md", "a/??/c/??/e.md", None));
        assert!(!is_match("a/bbb/c.md", "a/??/c.md", None));
        assert!(is_match("a/b/c.md", "a/?/c.md", None));
        assert!(is_match("a/b/c/d/e.md", "a/?/c/?/e.md", None));
        assert!(!is_match("a/b/c/d/e.md", "a/?/c/???/e.md", None));
        assert!(is_match("a/b/c/zzz/e.md", "a/?/c/???/e.md", None));
        assert!(!is_match("a/bb/c.md", "a/?/c.md", None));
        assert!(is_match("a/bb/c.md", "a/??/c.md", None));
        assert!(is_match("a/bbb/c.md", "a/???/c.md", None));
        assert!(is_match("a/bbbb/c.md", "a/????/c.md", None));
        // SKIP: }
    }

    #[test]
    fn should_enforce_one_character_per_qmark_even_when_preceded_by_stars() {
        // SKIP: {
        assert!(!is_match("a", "*??", None));
        assert!(!is_match("aa", "*???", None));
        assert!(is_match("aaa", "*???", None));
        assert!(!is_match("a", "*****??", None));
        assert!(!is_match("aa", "*****???", None));
        assert!(is_match("aaa", "*****???", None));
        // SKIP: }
    }

    #[test]
    fn should_support_qmarks_and_stars() {
        // SKIP: {
        assert!(!is_match("aaa", "a*?c", None));
        assert!(is_match("aac", "a*?c", None));
        assert!(is_match("abc", "a*?c", None));
        assert!(is_match("abc", "a**?c", None));
        assert!(!is_match("abb", "a**?c", None));
        assert!(is_match("acc", "a**?c", None));
        assert!(is_match("abc", "a*****?c", None));
        assert!(is_match("a", "*****?", None));
        assert!(is_match("aa", "*****?", None));
        assert!(is_match("abc", "*****?", None));
        assert!(is_match("zzz", "*****?", None));
        assert!(is_match("bbb", "*****?", None));
        assert!(is_match("aaaa", "*****?", None));
        assert!(!is_match("a", "*****??", None));
        assert!(is_match("aa", "*****??", None));
        assert!(is_match("abc", "*****??", None));
        assert!(is_match("zzz", "*****??", None));
        assert!(is_match("bbb", "*****??", None));
        assert!(is_match("aaaa", "*****??", None));
        assert!(!is_match("a", "?*****??", None));
        assert!(!is_match("aa", "?*****??", None));
        assert!(is_match("abc", "?*****??", None));
        assert!(is_match("zzz", "?*****??", None));
        assert!(is_match("bbb", "?*****??", None));
        assert!(is_match("aaaa", "?*****??", None));
        assert!(is_match("abc", "?*****?c", None));
        assert!(!is_match("abb", "?*****?c", None));
        assert!(!is_match("zzz", "?*****?c", None));
        assert!(is_match("abc", "?***?****c", None));
        assert!(!is_match("bbb", "?***?****c", None));
        assert!(!is_match("zzz", "?***?****c", None));
        assert!(is_match("abc", "?***?****?", None));
        assert!(is_match("bbb", "?***?****?", None));
        assert!(is_match("zzz", "?***?****?", None));
        assert!(is_match("abc", "?***?****", None));
        assert!(is_match("abc", "*******c", None));
        assert!(is_match("abc", "*******?", None));
        assert!(is_match("abcdecdhjk", "a*cd**?**??k", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??k", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??k***", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??***k", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??***k**", None));
        assert!(is_match("abcdecdhjk", "a****c**?**??*****", None));
        // SKIP: }
    }

    #[test]
    fn should_support_qmarks_stars_and_slashes() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/e.md", "a/?/c/?/*/e.md", None));
        assert!(is_match("a/b/c/d/e/e.md", "a/?/c/?/*/e.md", None));
        assert!(is_match("a/b/c/d/efghijk/e.md", "a/?/c/?/*/e.md", None));
        assert!(is_match("a/b/c/d/efghijk/e.md", "a/?/**/e.md", None));
        assert!(!is_match("a/bb/e.md", "a/?/e.md", None));
        assert!(is_match("a/bb/e.md", "a/??/e.md", None));
        assert!(!is_match("a/bb/e.md", "a/?/**/e.md", None));
        assert!(is_match("a/b/ccc/e.md", "a/?/**/e.md", None));
        assert!(is_match("a/b/c/d/efghijk/e.md", "a/*/?/**/e.md", None));
        assert!(is_match("a/b/c/d/efgh.ijk/e.md", "a/*/?/**/e.md", None));
        assert!(is_match("a/b.bb/c/d/efgh.ijk/e.md", "a/*/?/**/e.md", None));
        assert!(is_match("a/bbb/c/d/efgh.ijk/e.md", "a/*/?/**/e.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_non_leading_dots() {
        // SKIP: {
        assert!(is_match("aaa.bbb", "aaa?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_leading_dots() {
        // SKIP: {
        assert!(!is_match(".aaa/bbb", "?aaa/bbb", None));
        assert!(!is_match("aaa/.bbb", "aaa/?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_match_characters_preceding_a_dot() {
        // SKIP: {
        assert!(is_match("a/bbb/abcd.md", "a/*/ab??.md", None));
        assert!(is_match("a/bbb/abcd.md", "a/bbb/ab??.md", None));
        assert!(is_match("a/bbb/abcd.md", "a/bbb/ab???md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_parentheses_in_the_input_string() {
        // SKIP: {
        assert!(!is_match("my/folder (Work, Accts)", "/*", None));
        assert!(is_match("my/folder (Work, Accts)", "*/*", None));
        assert!(is_match("my/folder (Work, Accts)", "*/*,*", None));
        assert!(is_match("my/folder (Work, Accts)", "*/*(W*, *)*", None));
        assert!(is_match("my/folder/(Work, Accts)", "**/*(W*, *)*", None));
        assert!(!is_match("my/folder/(Work, Accts)", "*/*(W*, *)*", None));
        assert!(is_match("foo(bar)baz", "foo*baz", None));
        // SKIP: }
    }

    #[test]
    fn should_throw_an_error_on_imbalanced_unescaped_parens() {
        // SKIP: {
        // SKIP: const opts = { strictBrackets: true };
        // SKIP: assert.throws(() => makeRe('*)', opts), /Missing opening: "\("/);
        // SKIP: assert.throws(() => makeRe('*(', opts), /Missing closing: "\)"/);
        // SKIP: }
    }

    #[test]
    fn should_throw_an_error_on_imbalanced_unescaped_brackets() {
        // SKIP: {
        // SKIP: const opts = { strictBrackets: true };
        // SKIP: assert.throws(() => makeRe('*]', opts), /Missing opening: "\["/);
        // SKIP: assert.throws(() => makeRe('*[', opts), /Missing closing: "\]"/);
        // SKIP: }
    }

    #[test]
    fn should_match_windows_drives_with_globstars() {
        // SKIP: {
        assert!(is_match("bar/", "**", None));
        assert!(is_match("A://", "**", None));
        assert!(is_match("B:foo/a/b/c/d", "**", None));
        assert!(is_match("C:/Users/", "**", None));
        assert!(is_match("c:\\\\", "**", None));
        assert!(is_match("C:\\\\Users\\\\", "**", None));
        assert!(is_match("C:cwd/another", "**", None));
        assert!(is_match("C:cwd\\\\another", "**", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_multiple_windows_directories_with_a_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_match_mixed_slashes_on_windows() {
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
        // SKIP: }
    }

    #[test]
    fn should_match_mixed_slashes_when_options_windows_is_true() {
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
        // SKIP: isMatch with options object
        assert!(is_match("//*:/**", "**", None));
        assert!(!is_match("//server/file", "//*", None));
        assert!(is_match("//server/file", "/**", None));
        assert!(is_match("//server/file", "//**", None));
        assert!(is_match("//server/file", "**", None));
        assert!(is_match("//UNC//Server01//user//docs//Letter.txt", "**", None));
        assert!(is_match("/foo", "**", None));
        assert!(is_match("/foo/a/b/c/d", "**", None));
        assert!(is_match("/foo/bar", "**", None));
        assert!(is_match("/home/foo", "**", None));
        assert!(is_match("/home/foo/..", "**/..", None));
        assert!(is_match("/user/docs/Letter.txt", "**", None));
        assert!(is_match("directory\\\\directory", "**", None));
        assert!(is_match("a/b/c.js", "**", None));
        assert!(is_match("directory/directory", "**", None));
        assert!(is_match("foo/bar", "**", None));
        // SKIP: }
    }

    #[test]
    fn should_match_any_character_zero_or_more_times_except_for() {
        // SKIP: {
        assert!(!is_match("foo", "*a*", None));
        assert!(!is_match("foo", "*r", None));
        assert!(!is_match("foo", "b*", None));
        assert!(!is_match("foo/bar", "*", None));
        assert!(is_match("foo/bar", "*/*", None));
        assert!(!is_match("foo/bar/baz", "*/*", None));
        assert!(is_match("bar", "*a*", None));
        assert!(is_match("bar", "*r", None));
        assert!(is_match("bar", "b*", None));
        assert!(is_match("foo/bar/baz", "*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dashes_surrounded_by_spaces() {
        // SKIP: {
        assert!(is_match("my/folder - 1", "*/*", None));
        assert!(is_match("my/folder - copy (1)", "*/*", None));
        assert!(is_match("my/folder - copy [1]", "*/*", None));
        assert!(is_match("my/folder - foo + bar - copy [1]", "*/*", None));
        assert!(!is_match("my/folder - foo + bar - copy [1]", "*", None));
        assert!(is_match("my/folder - 1", "*/*-*", None));
        assert!(is_match("my/folder - copy (1)", "*/*-*", None));
        assert!(is_match("my/folder - copy [1]", "*/*-*", None));
        assert!(is_match("my/folder - foo + bar - copy [1]", "*/*-*", None));
        assert!(is_match("my/folder - 1", "*/*1", None));
        assert!(!is_match("my/folder - copy (1)", "*/*1", None));
        // SKIP: }
    }

    #[test]
    fn should_support_square_brackets_in_globs() {
        // SKIP: {
        assert!(is_match("foo/bar - 1", "**/*[1]", None));
        assert!(!is_match("foo/bar - copy (1)", "**/*[1]", None));
        assert!(!is_match("foo/bar (1)", "**/*[1]", None));
        assert!(!is_match("foo/bar (4)", "**/*[1]", None));
        assert!(!is_match("foo/bar (7)", "**/*[1]", None));
        assert!(!is_match("foo/bar (42)", "**/*[1]", None));
        assert!(is_match("foo/bar - copy [1]", "**/*[1]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "**/*[1]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_escaped_bracket_literals() {
        // SKIP: {
        assert!(is_match("a [b]", "a \\\\[b\\\\]", None));
        assert!(is_match("a [b] c", "a [b] c", None));
        assert!(is_match("a [b]", "a \\\\[b\\\\]*", None));
        assert!(is_match("a [bc]", "a \\\\[bc\\\\]*", None));
        assert!(!is_match("a [b]", "a \\\\[b\\\\].*", None));
        assert!(is_match("a [b].js", "a \\\\[b\\\\].*", None));
        assert!(!is_match("foo/bar - 1", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar - copy (1)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (1)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (4)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (7)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (42)", "**/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - copy [1]", "**/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar - 1", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar - copy (1)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (1)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (4)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (7)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (42)", "**/*\\\\[1\\\\]", None));
        assert!(is_match("foo/bar - copy [1]", "**/*\\\\[1\\\\]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar - 1", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar - copy (1)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (1)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (4)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (7)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (42)", "*/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - copy [1]", "*/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "*/*\\\\[*\\\\]", None));
        assert!(is_match("a [b]", "a \\\\[b\\\\]", None));
        assert!(is_match("a [b] c", "a [b] c", None));
        assert!(is_match("a [b]", "a \\\\[b\\\\]*", None));
        assert!(is_match("a [bc]", "a \\\\[bc\\\\]*", None));
        assert!(!is_match("a [b]", "a \\\\[b\\\\].*", None));
        assert!(is_match("a [b].js", "a \\\\[b\\\\].*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal() {
        // SKIP: {
        assert!(is_match("*", "*", None));
        assert!(is_match("*/*", "*/*", None));
        assert!(is_match("*/*", "?/?", None));
        assert!(is_match("*/*/", "*/*/", None));
        assert!(is_match("/*", "/*", None));
        assert!(is_match("/*", "/?", None));
        assert!(is_match("foo*/bar*", "*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_following_brackets() {
        // SKIP: {
        assert!(is_match("a", "[a]*", None));
        assert!(is_match("aa", "[a]*", None));
        assert!(is_match("aaa", "[a]*", None));
        assert!(is_match("az", "[a-z]*", None));
        assert!(is_match("zzz", "[a-z]*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_following_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)*", None));
        assert!(is_match("ab", "(a|b)*", None));
        assert!(is_match("aa", "(a)*", None));
        assert!(is_match("aaab", "(a|b)*", None));
        assert!(is_match("aaabbb", "(a|b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_single_stars() {
        // SKIP: {
        assert!(!is_match("a/b", "(a)*", None));
        assert!(!is_match("a/b", "[a]*", None));
        assert!(!is_match("a/b", "a*", None));
        assert!(!is_match("a/b", "(a|b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dots_with_stars_by_default() {
        // SKIP: {
        assert!(!is_match(".a", "(a)*", None));
        assert!(!is_match(".a", "*[a]*", None));
        assert!(!is_match(".a", "*[a]", None));
        assert!(!is_match(".a", "*a*", None));
        assert!(!is_match(".a", "*a", None));
        assert!(!is_match(".a", "*(a|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_1() {
        // SKIP: {
        assert!(is_match("+", "*", None));
        assert!(is_match("/+", "/*", None));
        assert!(is_match("+/+", "*/*", None));
        assert!(is_match("+/+/", "*/*/", None));
        assert!(is_match("/+", "/+", None));
        assert!(is_match("/+", "/?", None));
        assert!(is_match("+/+", "?/?", None));
        assert!(is_match("+/+", "+/+", None));
        assert!(is_match("foo+/bar+", "*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_plus_signs_that_follow_brackets_and_not_escape_them() {
        // SKIP: {
        assert!(is_match("a", "[a]+", None));
        assert!(is_match("aa", "[a]+", None));
        assert!(is_match("aaa", "[a]+", None));
        assert!(is_match("az", "[a-z]+", None));
        assert!(is_match("zzz", "[a-z]+", None));
        // SKIP: }
    }

    #[test]
    fn should_not_escape_plus_signs_that_follow_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)+", None));
        assert!(is_match("ab", "(a|b)+", None));
        assert!(is_match("aa", "(a)+", None));
        assert!(is_match("aaab", "(a|b)+", None));
        assert!(is_match("aaabbb", "(a|b)+", None));
        // SKIP: }
    }

    #[test]
    fn should_escape_plus_signs_to_match_string_literals() {
        // SKIP: {
        assert!(is_match("a+b/src/glimini.js", "a+b/src/*.js", None));
        assert!(is_match("+b/src/glimini.js", "+b/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_escape_following_brackets() {
        // SKIP: {
        assert!(is_match("a", "[a]+", None));
        assert!(is_match("aa", "[a]+", None));
        assert!(is_match("aaa", "[a]+", None));
        assert!(is_match("az", "[a-z]+", None));
        assert!(is_match("zzz", "[a-z]+", None));
        // SKIP: }
    }

    #[test]
    fn should_not_escape_following_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)+", None));
        assert!(is_match("ab", "(a|b)+", None));
        assert!(is_match("aa", "(a)+", None));
        assert!(is_match("aaab", "(a|b)+", None));
        assert!(is_match("aaabbb", "(a|b)+", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dollar_signs() {
        // SKIP: {
        assert!(!is_match("$", "!($)", None));
        assert!(!is_match("$", "!$", None));
        assert!(is_match("$$", "!$", None));
        assert!(is_match("$$", "!($)", None));
        assert!(is_match("$$$", "!($)", None));
        assert!(is_match("^", "!($)", None));
        assert!(is_match("$", "!($$)", None));
        assert!(!is_match("$$", "!($$)", None));
        assert!(is_match("$$$", "!($$)", None));
        assert!(is_match("^", "!($$)", None));
        assert!(!is_match("$", "!($*)", None));
        assert!(!is_match("$$", "!($*)", None));
        assert!(!is_match("$$$", "!($*)", None));
        assert!(is_match("^", "!($*)", None));
        assert!(is_match("$", "*", None));
        assert!(is_match("$$", "*", None));
        assert!(is_match("$$$", "*", None));
        assert!(is_match("^", "*", None));
        assert!(is_match("$", "$*", None));
        assert!(is_match("$$", "$*", None));
        assert!(is_match("$$$", "$*", None));
        assert!(!is_match("^", "$*", None));
        assert!(is_match("$", "*$*", None));
        assert!(is_match("$$", "*$*", None));
        assert!(is_match("$$$", "*$*", None));
        assert!(!is_match("^", "*$*", None));
        assert!(is_match("$", "*$", None));
        assert!(is_match("$$", "*$", None));
        assert!(is_match("$$$", "*$", None));
        assert!(!is_match("^", "*$", None));
        assert!(!is_match("$", "?$", None));
        assert!(is_match("$$", "?$", None));
        assert!(!is_match("$$$", "?$", None));
        assert!(!is_match("^", "?$", None));
        // SKIP: }
    }

    #[test]
    fn should_match_carets() {
        // SKIP: {
        assert!(is_match("^", "^", None));
        assert!(is_match("^/foo", "^/*", None));
        assert!(is_match("^/foo", "^/*", None));
        assert!(is_match("foo^", "*^", None));
        assert!(is_match("^foo/foo", "^foo/*", None));
        assert!(is_match("foo^/foo", "foo^/*", None));
        assert!(!is_match("^", "!(^)", None));
        assert!(is_match("^^", "!(^)", None));
        assert!(is_match("^^^", "!(^)", None));
        assert!(is_match("&", "!(^)", None));
        assert!(is_match("^", "!(^^)", None));
        assert!(!is_match("^^", "!(^^)", None));
        assert!(is_match("^^^", "!(^^)", None));
        assert!(is_match("&", "!(^^)", None));
        assert!(!is_match("^", "!(^*)", None));
        assert!(!is_match("^^", "!(^*)", None));
        assert!(!is_match("^^^", "!(^*)", None));
        assert!(is_match("&", "!(^*)", None));
        assert!(is_match("^", "*", None));
        assert!(is_match("^^", "*", None));
        assert!(is_match("^^^", "*", None));
        assert!(is_match("&", "*", None));
        assert!(is_match("^", "^*", None));
        assert!(is_match("^^", "^*", None));
        assert!(is_match("^^^", "^*", None));
        assert!(!is_match("&", "^*", None));
        assert!(is_match("^", "*^*", None));
        assert!(is_match("^^", "*^*", None));
        assert!(is_match("^^^", "*^*", None));
        assert!(!is_match("&", "*^*", None));
        assert!(is_match("^", "*^", None));
        assert!(is_match("^^", "*^", None));
        assert!(is_match("^^^", "*^", None));
        assert!(!is_match("&", "*^", None));
        assert!(!is_match("^", "?^", None));
        assert!(is_match("^^", "?^", None));
        assert!(!is_match("^^^", "?^", None));
        assert!(!is_match("&", "?^", None));
        // SKIP: }
    }

    #[test]
    fn should_match_special_characters_in_paths() {
        // SKIP: {
        assert!(is_match("my/folder +1", "*/*", None));
        assert!(is_match("my/folder -1", "*/*", None));
        assert!(is_match("my/folder *1", "*/*", None));
        assert!(is_match("my/folder", "*/*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/*", None));
        assert!(is_match("my/folder - $1.00", "*/*", None));
        assert!(is_match("my/folder - ^1.00", "*/*", None));
        assert!(is_match("my/folder - %1.00", "*/*", None));
        assert!(is_match("my/folder +1", "*/!(*%)*", None));
        assert!(is_match("my/folder -1", "*/!(*%)*", None));
        assert!(is_match("my/folder *1", "*/!(*%)*", None));
        assert!(is_match("my/folder", "*/!(*%)*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/!(*%)*", None));
        assert!(is_match("my/folder - $1.00", "*/!(*%)*", None));
        assert!(is_match("my/folder - ^1.00", "*/!(*%)*", None));
        assert!(!is_match("my/folder - %1.00", "*/!(*%)*", None));
        assert!(!is_match("my/folder +1", "*/*$*", None));
        assert!(!is_match("my/folder -1", "*/*$*", None));
        assert!(!is_match("my/folder *1", "*/*$*", None));
        assert!(!is_match("my/folder", "*/*$*", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*$*", None));
        assert!(is_match("my/folder - $1.00", "*/*$*", None));
        assert!(!is_match("my/folder - ^1.00", "*/*$*", None));
        assert!(!is_match("my/folder - %1.00", "*/*$*", None));
        assert!(!is_match("my/folder +1", "*/*^*", None));
        assert!(!is_match("my/folder -1", "*/*^*", None));
        assert!(!is_match("my/folder *1", "*/*^*", None));
        assert!(!is_match("my/folder", "*/*^*", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*^*", None));
        assert!(!is_match("my/folder - $1.00", "*/*^*", None));
        assert!(is_match("my/folder - ^1.00", "*/*^*", None));
        assert!(!is_match("my/folder - %1.00", "*/*^*", None));
        assert!(!is_match("my/folder +1", "*/*&*", None));
        assert!(!is_match("my/folder -1", "*/*&*", None));
        assert!(!is_match("my/folder *1", "*/*&*", None));
        assert!(!is_match("my/folder", "*/*&*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/*&*", None));
        assert!(!is_match("my/folder - $1.00", "*/*&*", None));
        assert!(!is_match("my/folder - ^1.00", "*/*&*", None));
        assert!(!is_match("my/folder - %1.00", "*/*&*", None));
        assert!(is_match("my/folder +1", "*/*+*", None));
        assert!(!is_match("my/folder -1", "*/*+*", None));
        assert!(!is_match("my/folder *1", "*/*+*", None));
        assert!(!is_match("my/folder", "*/*+*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/*+*", None));
        assert!(!is_match("my/folder - $1.00", "*/*+*", None));
        assert!(!is_match("my/folder - ^1.00", "*/*+*", None));
        assert!(!is_match("my/folder - %1.00", "*/*+*", None));
        assert!(!is_match("my/folder +1", "*/*-*", None));
        assert!(is_match("my/folder -1", "*/*-*", None));
        assert!(!is_match("my/folder *1", "*/*-*", None));
        assert!(!is_match("my/folder", "*/*-*", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*-*", None));
        assert!(is_match("my/folder - $1.00", "*/*-*", None));
        assert!(is_match("my/folder - ^1.00", "*/*-*", None));
        assert!(is_match("my/folder - %1.00", "*/*-*", None));
        assert!(!is_match("my/folder +1", "*/*\\\\**", None));
        assert!(!is_match("my/folder -1", "*/*\\\\**", None));
        assert!(is_match("my/folder *1", "*/*\\\\**", None));
        assert!(!is_match("my/folder", "*/*\\\\**", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*\\\\**", None));
        assert!(!is_match("my/folder - $1.00", "*/*\\\\**", None));
        assert!(!is_match("my/folder - ^1.00", "*/*\\\\**", None));
        assert!(!is_match("my/folder - %1.00", "*/*\\\\**", None));
        // SKIP: }
    }

}

mod numbers {
    use super::*;

    #[test]
    fn should_match_numbers_in_the_input_string() {
        // SKIP: {
        assert!(!is_match("1", "*/*", None));
        assert!(is_match("1/1", "*/*", None));
        assert!(is_match("1/2", "*/*", None));
        assert!(!is_match("1/1/1", "*/*", None));
        assert!(!is_match("1/1/2", "*/*", None));
        assert!(!is_match("1", "*/*/1", None));
        assert!(!is_match("1/1", "*/*/1", None));
        assert!(!is_match("1/2", "*/*/1", None));
        assert!(is_match("1/1/1", "*/*/1", None));
        assert!(!is_match("1/1/2", "*/*/1", None));
        assert!(!is_match("1", "*/*/2", None));
        assert!(!is_match("1/1", "*/*/2", None));
        assert!(!is_match("1/2", "*/*/2", None));
        assert!(!is_match("1/1/1", "*/*/2", None));
        assert!(is_match("1/1/2", "*/*/2", None));
        // SKIP: }
    }

}

mod qmarks {
    use super::*;

    #[test]
    fn should_match_literal_in_the_input_string() {
        // SKIP: {
        assert!(is_match("?", "*", None));
        assert!(is_match("/?", "/*", None));
        assert!(is_match("?/?", "*/*", None));
        assert!(is_match("?/?/", "*/*/", None));
        assert!(is_match("/?", "/?", None));
        assert!(is_match("?/?", "?/?", None));
        assert!(is_match("foo?/bar?", "*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_qmarks() {
        // SKIP: {
        assert!(!is_match("aaa/bbb", "aaa?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_with_qmarks() {
        // SKIP: {
        assert!(!is_match("?", "??", None));
        assert!(!is_match("?", "???", None));
        assert!(!is_match("??", "?", None));
        assert!(!is_match("??", "???", None));
        assert!(!is_match("???", "?", None));
        assert!(!is_match("???", "??", None));
        assert!(!is_match("ac?", "ab?", None));
        assert!(is_match("?", "?*", None));
        assert!(is_match("??", "?*", None));
        assert!(is_match("???", "?*", None));
        assert!(is_match("????", "?*", None));
        assert!(is_match("?", "?", None));
        assert!(is_match("??", "??", None));
        assert!(is_match("???", "???", None));
        assert!(is_match("ab?", "ab?", None));
        // SKIP: }
    }

    #[test]
    fn should_match_other_non_slash_characters_with_qmarks() {
        // SKIP: {
        assert!(!is_match("/a/", "?", None));
        assert!(!is_match("/a/", "??", None));
        assert!(!is_match("/a/", "???", None));
        assert!(!is_match("/a/b/", "??", None));
        assert!(!is_match("aaa/bbb", "aaa?bbb", None));
        assert!(!is_match("aaa//bbb", "aaa?bbb", None));
        assert!(!is_match("aaa\\\\\\\\bbb", "aaa?bbb", None));
        assert!(is_match("acb/", "a?b/", None));
        assert!(is_match("acdb/", "a??b/", None));
        assert!(is_match("/acb", "/a?b", None));
        // SKIP: }
    }

    #[test]
    fn should_match_non_slash_characters_when_is_escaped() {
        // SKIP: {
        assert!(!is_match("acb/", "a\\\\?b/", None));
        assert!(!is_match("acdb/", "a\\\\?\\\\?b/", None));
        assert!(!is_match("/acb", "/a\\\\?b", None));
        // SKIP: }
    }

    #[test]
    fn should_match_one_character_per_question_mark() {
        // SKIP: {
        assert!(is_match("a", "?", None));
        assert!(!is_match("aa", "?", None));
        assert!(!is_match("ab", "?", None));
        assert!(!is_match("aaa", "?", None));
        assert!(!is_match("abcdefg", "?", None));
        assert!(!is_match("a", "??", None));
        assert!(is_match("aa", "??", None));
        assert!(is_match("ab", "??", None));
        assert!(!is_match("aaa", "??", None));
        assert!(!is_match("abcdefg", "??", None));
        assert!(!is_match("a", "???", None));
        assert!(!is_match("aa", "???", None));
        assert!(!is_match("ab", "???", None));
        assert!(is_match("aaa", "???", None));
        assert!(!is_match("abcdefg", "???", None));
        assert!(!is_match("aaa", "a?c", None));
        assert!(is_match("aac", "a?c", None));
        assert!(is_match("abc", "a?c", None));
        assert!(!is_match("a", "ab?", None));
        assert!(!is_match("aa", "ab?", None));
        assert!(!is_match("ab", "ab?", None));
        assert!(!is_match("ac", "ab?", None));
        assert!(!is_match("abcd", "ab?", None));
        assert!(!is_match("abbb", "ab?", None));
        assert!(is_match("acb", "a?b", None));
        assert!(!is_match("a/bb/c/dd/e.md", "a/?/c/?/e.md", None));
        assert!(is_match("a/bb/c/dd/e.md", "a/??/c/??/e.md", None));
        assert!(!is_match("a/bbb/c.md", "a/??/c.md", None));
        assert!(is_match("a/b/c.md", "a/?/c.md", None));
        assert!(is_match("a/b/c/d/e.md", "a/?/c/?/e.md", None));
        assert!(!is_match("a/b/c/d/e.md", "a/?/c/???/e.md", None));
        assert!(is_match("a/b/c/zzz/e.md", "a/?/c/???/e.md", None));
        assert!(!is_match("a/bb/c.md", "a/?/c.md", None));
        assert!(is_match("a/bb/c.md", "a/??/c.md", None));
        assert!(is_match("a/bbb/c.md", "a/???/c.md", None));
        assert!(is_match("a/bbbb/c.md", "a/????/c.md", None));
        // SKIP: }
    }

    #[test]
    fn should_enforce_one_character_per_qmark_even_when_preceded_by_stars() {
        // SKIP: {
        assert!(!is_match("a", "*??", None));
        assert!(!is_match("aa", "*???", None));
        assert!(is_match("aaa", "*???", None));
        assert!(!is_match("a", "*****??", None));
        assert!(!is_match("aa", "*****???", None));
        assert!(is_match("aaa", "*****???", None));
        // SKIP: }
    }

    #[test]
    fn should_support_qmarks_and_stars() {
        // SKIP: {
        assert!(!is_match("aaa", "a*?c", None));
        assert!(is_match("aac", "a*?c", None));
        assert!(is_match("abc", "a*?c", None));
        assert!(is_match("abc", "a**?c", None));
        assert!(!is_match("abb", "a**?c", None));
        assert!(is_match("acc", "a**?c", None));
        assert!(is_match("abc", "a*****?c", None));
        assert!(is_match("a", "*****?", None));
        assert!(is_match("aa", "*****?", None));
        assert!(is_match("abc", "*****?", None));
        assert!(is_match("zzz", "*****?", None));
        assert!(is_match("bbb", "*****?", None));
        assert!(is_match("aaaa", "*****?", None));
        assert!(!is_match("a", "*****??", None));
        assert!(is_match("aa", "*****??", None));
        assert!(is_match("abc", "*****??", None));
        assert!(is_match("zzz", "*****??", None));
        assert!(is_match("bbb", "*****??", None));
        assert!(is_match("aaaa", "*****??", None));
        assert!(!is_match("a", "?*****??", None));
        assert!(!is_match("aa", "?*****??", None));
        assert!(is_match("abc", "?*****??", None));
        assert!(is_match("zzz", "?*****??", None));
        assert!(is_match("bbb", "?*****??", None));
        assert!(is_match("aaaa", "?*****??", None));
        assert!(is_match("abc", "?*****?c", None));
        assert!(!is_match("abb", "?*****?c", None));
        assert!(!is_match("zzz", "?*****?c", None));
        assert!(is_match("abc", "?***?****c", None));
        assert!(!is_match("bbb", "?***?****c", None));
        assert!(!is_match("zzz", "?***?****c", None));
        assert!(is_match("abc", "?***?****?", None));
        assert!(is_match("bbb", "?***?****?", None));
        assert!(is_match("zzz", "?***?****?", None));
        assert!(is_match("abc", "?***?****", None));
        assert!(is_match("abc", "*******c", None));
        assert!(is_match("abc", "*******?", None));
        assert!(is_match("abcdecdhjk", "a*cd**?**??k", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??k", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??k***", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??***k", None));
        assert!(is_match("abcdecdhjk", "a**?**cd**?**??***k**", None));
        assert!(is_match("abcdecdhjk", "a****c**?**??*****", None));
        // SKIP: }
    }

    #[test]
    fn should_support_qmarks_stars_and_slashes() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/e.md", "a/?/c/?/*/e.md", None));
        assert!(is_match("a/b/c/d/e/e.md", "a/?/c/?/*/e.md", None));
        assert!(is_match("a/b/c/d/efghijk/e.md", "a/?/c/?/*/e.md", None));
        assert!(is_match("a/b/c/d/efghijk/e.md", "a/?/**/e.md", None));
        assert!(!is_match("a/bb/e.md", "a/?/e.md", None));
        assert!(is_match("a/bb/e.md", "a/??/e.md", None));
        assert!(!is_match("a/bb/e.md", "a/?/**/e.md", None));
        assert!(is_match("a/b/ccc/e.md", "a/?/**/e.md", None));
        assert!(is_match("a/b/c/d/efghijk/e.md", "a/*/?/**/e.md", None));
        assert!(is_match("a/b/c/d/efgh.ijk/e.md", "a/*/?/**/e.md", None));
        assert!(is_match("a/b.bb/c/d/efgh.ijk/e.md", "a/*/?/**/e.md", None));
        assert!(is_match("a/bbb/c/d/efgh.ijk/e.md", "a/*/?/**/e.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_non_leading_dots() {
        // SKIP: {
        assert!(is_match("aaa.bbb", "aaa?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_leading_dots() {
        // SKIP: {
        assert!(!is_match(".aaa/bbb", "?aaa/bbb", None));
        assert!(!is_match("aaa/.bbb", "aaa/?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_match_characters_preceding_a_dot() {
        // SKIP: {
        assert!(is_match("a/bbb/abcd.md", "a/*/ab??.md", None));
        assert!(is_match("a/bbb/abcd.md", "a/bbb/ab??.md", None));
        assert!(is_match("a/bbb/abcd.md", "a/bbb/ab???md", None));
        // SKIP: }
    }

}

mod parentheses {
    use super::*;

    #[test]
    fn should_match_literal_parentheses_in_the_input_string() {
        // SKIP: {
        assert!(!is_match("my/folder (Work, Accts)", "/*", None));
        assert!(is_match("my/folder (Work, Accts)", "*/*", None));
        assert!(is_match("my/folder (Work, Accts)", "*/*,*", None));
        assert!(is_match("my/folder (Work, Accts)", "*/*(W*, *)*", None));
        assert!(is_match("my/folder/(Work, Accts)", "**/*(W*, *)*", None));
        assert!(!is_match("my/folder/(Work, Accts)", "*/*(W*, *)*", None));
        assert!(is_match("foo(bar)baz", "foo*baz", None));
        // SKIP: }
    }

    #[test]
    fn should_throw_an_error_on_imbalanced_unescaped_parens() {
        // SKIP: {
        // SKIP: const opts = { strictBrackets: true };
        // SKIP: assert.throws(() => makeRe('*)', opts), /Missing opening: "\("/);
        // SKIP: assert.throws(() => makeRe('*(', opts), /Missing closing: "\)"/);
        // SKIP: }
    }

    #[test]
    fn should_throw_an_error_on_imbalanced_unescaped_brackets() {
        // SKIP: {
        // SKIP: const opts = { strictBrackets: true };
        // SKIP: assert.throws(() => makeRe('*]', opts), /Missing opening: "\["/);
        // SKIP: assert.throws(() => makeRe('*[', opts), /Missing closing: "\]"/);
        // SKIP: }
    }

}

mod path_characters {
    use super::*;

    #[test]
    fn should_match_windows_drives_with_globstars() {
        // SKIP: {
        assert!(is_match("bar/", "**", None));
        assert!(is_match("A://", "**", None));
        assert!(is_match("B:foo/a/b/c/d", "**", None));
        assert!(is_match("C:/Users/", "**", None));
        assert!(is_match("c:\\\\", "**", None));
        assert!(is_match("C:\\\\Users\\\\", "**", None));
        assert!(is_match("C:cwd/another", "**", None));
        assert!(is_match("C:cwd\\\\another", "**", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_multiple_windows_directories_with_a_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_match_mixed_slashes_on_windows() {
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
        // SKIP: }
    }

    #[test]
    fn should_match_mixed_slashes_when_options_windows_is_true() {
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
        // SKIP: isMatch with options object
        assert!(is_match("//*:/**", "**", None));
        assert!(!is_match("//server/file", "//*", None));
        assert!(is_match("//server/file", "/**", None));
        assert!(is_match("//server/file", "//**", None));
        assert!(is_match("//server/file", "**", None));
        assert!(is_match("//UNC//Server01//user//docs//Letter.txt", "**", None));
        assert!(is_match("/foo", "**", None));
        assert!(is_match("/foo/a/b/c/d", "**", None));
        assert!(is_match("/foo/bar", "**", None));
        assert!(is_match("/home/foo", "**", None));
        assert!(is_match("/home/foo/..", "**/..", None));
        assert!(is_match("/user/docs/Letter.txt", "**", None));
        assert!(is_match("directory\\\\directory", "**", None));
        assert!(is_match("a/b/c.js", "**", None));
        assert!(is_match("directory/directory", "**", None));
        assert!(is_match("foo/bar", "**", None));
        // SKIP: }
    }

    #[test]
    fn should_match_any_character_zero_or_more_times_except_for() {
        // SKIP: {
        assert!(!is_match("foo", "*a*", None));
        assert!(!is_match("foo", "*r", None));
        assert!(!is_match("foo", "b*", None));
        assert!(!is_match("foo/bar", "*", None));
        assert!(is_match("foo/bar", "*/*", None));
        assert!(!is_match("foo/bar/baz", "*/*", None));
        assert!(is_match("bar", "*a*", None));
        assert!(is_match("bar", "*r", None));
        assert!(is_match("bar", "b*", None));
        assert!(is_match("foo/bar/baz", "*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dashes_surrounded_by_spaces() {
        // SKIP: {
        assert!(is_match("my/folder - 1", "*/*", None));
        assert!(is_match("my/folder - copy (1)", "*/*", None));
        assert!(is_match("my/folder - copy [1]", "*/*", None));
        assert!(is_match("my/folder - foo + bar - copy [1]", "*/*", None));
        assert!(!is_match("my/folder - foo + bar - copy [1]", "*", None));
        assert!(is_match("my/folder - 1", "*/*-*", None));
        assert!(is_match("my/folder - copy (1)", "*/*-*", None));
        assert!(is_match("my/folder - copy [1]", "*/*-*", None));
        assert!(is_match("my/folder - foo + bar - copy [1]", "*/*-*", None));
        assert!(is_match("my/folder - 1", "*/*1", None));
        assert!(!is_match("my/folder - copy (1)", "*/*1", None));
        // SKIP: }
    }

}

mod brackets {
    use super::*;

    #[test]
    fn should_support_square_brackets_in_globs() {
        // SKIP: {
        assert!(is_match("foo/bar - 1", "**/*[1]", None));
        assert!(!is_match("foo/bar - copy (1)", "**/*[1]", None));
        assert!(!is_match("foo/bar (1)", "**/*[1]", None));
        assert!(!is_match("foo/bar (4)", "**/*[1]", None));
        assert!(!is_match("foo/bar (7)", "**/*[1]", None));
        assert!(!is_match("foo/bar (42)", "**/*[1]", None));
        assert!(is_match("foo/bar - copy [1]", "**/*[1]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "**/*[1]", None));
        // SKIP: }
    }

    #[test]
    fn should_match_escaped_bracket_literals() {
        // SKIP: {
        assert!(is_match("a [b]", "a \\\\[b\\\\]", None));
        assert!(is_match("a [b] c", "a [b] c", None));
        assert!(is_match("a [b]", "a \\\\[b\\\\]*", None));
        assert!(is_match("a [bc]", "a \\\\[bc\\\\]*", None));
        assert!(!is_match("a [b]", "a \\\\[b\\\\].*", None));
        assert!(is_match("a [b].js", "a \\\\[b\\\\].*", None));
        assert!(!is_match("foo/bar - 1", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar - copy (1)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (1)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (4)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (7)", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (42)", "**/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - copy [1]", "**/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "**/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar - 1", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar - copy (1)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (1)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (4)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (7)", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar (42)", "**/*\\\\[1\\\\]", None));
        assert!(is_match("foo/bar - copy [1]", "**/*\\\\[1\\\\]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "**/*\\\\[1\\\\]", None));
        assert!(!is_match("foo/bar - 1", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar - copy (1)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (1)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (4)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (7)", "*/*\\\\[*\\\\]", None));
        assert!(!is_match("foo/bar (42)", "*/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - copy [1]", "*/*\\\\[*\\\\]", None));
        assert!(is_match("foo/bar - foo + bar - copy [1]", "*/*\\\\[*\\\\]", None));
        assert!(is_match("a [b]", "a \\\\[b\\\\]", None));
        assert!(is_match("a [b] c", "a [b] c", None));
        assert!(is_match("a [b]", "a \\\\[b\\\\]*", None));
        assert!(is_match("a [bc]", "a \\\\[bc\\\\]*", None));
        assert!(!is_match("a [b]", "a \\\\[b\\\\].*", None));
        assert!(is_match("a [b].js", "a \\\\[b\\\\].*", None));
        // SKIP: }
    }

}

mod star {
    use super::*;

    #[test]
    fn should_match_literal() {
        // SKIP: {
        assert!(is_match("*", "*", None));
        assert!(is_match("*/*", "*/*", None));
        assert!(is_match("*/*", "?/?", None));
        assert!(is_match("*/*/", "*/*/", None));
        assert!(is_match("/*", "/*", None));
        assert!(is_match("/*", "/?", None));
        assert!(is_match("foo*/bar*", "*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_following_brackets() {
        // SKIP: {
        assert!(is_match("a", "[a]*", None));
        assert!(is_match("aa", "[a]*", None));
        assert!(is_match("aaa", "[a]*", None));
        assert!(is_match("az", "[a-z]*", None));
        assert!(is_match("zzz", "[a-z]*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_following_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)*", None));
        assert!(is_match("ab", "(a|b)*", None));
        assert!(is_match("aa", "(a)*", None));
        assert!(is_match("aaab", "(a|b)*", None));
        assert!(is_match("aaabbb", "(a|b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_single_stars() {
        // SKIP: {
        assert!(!is_match("a/b", "(a)*", None));
        assert!(!is_match("a/b", "[a]*", None));
        assert!(!is_match("a/b", "a*", None));
        assert!(!is_match("a/b", "(a|b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dots_with_stars_by_default() {
        // SKIP: {
        assert!(!is_match(".a", "(a)*", None));
        assert!(!is_match(".a", "*[a]*", None));
        assert!(!is_match(".a", "*[a]", None));
        assert!(!is_match(".a", "*a*", None));
        assert!(!is_match(".a", "*a", None));
        assert!(!is_match(".a", "*(a|b)", None));
        // SKIP: }
    }

}

mod plus {
    use super::*;

    #[test]
    fn should_match_literal() {
        // SKIP: {
        assert!(is_match("+", "*", None));
        assert!(is_match("/+", "/*", None));
        assert!(is_match("+/+", "*/*", None));
        assert!(is_match("+/+/", "*/*/", None));
        assert!(is_match("/+", "/+", None));
        assert!(is_match("/+", "/?", None));
        assert!(is_match("+/+", "?/?", None));
        assert!(is_match("+/+", "+/+", None));
        assert!(is_match("foo+/bar+", "*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_plus_signs_that_follow_brackets_and_not_escape_them() {
        // SKIP: {
        assert!(is_match("a", "[a]+", None));
        assert!(is_match("aa", "[a]+", None));
        assert!(is_match("aaa", "[a]+", None));
        assert!(is_match("az", "[a-z]+", None));
        assert!(is_match("zzz", "[a-z]+", None));
        // SKIP: }
    }

    #[test]
    fn should_not_escape_plus_signs_that_follow_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)+", None));
        assert!(is_match("ab", "(a|b)+", None));
        assert!(is_match("aa", "(a)+", None));
        assert!(is_match("aaab", "(a|b)+", None));
        assert!(is_match("aaabbb", "(a|b)+", None));
        // SKIP: }
    }

    #[test]
    fn should_escape_plus_signs_to_match_string_literals() {
        // SKIP: {
        assert!(is_match("a+b/src/glimini.js", "a+b/src/*.js", None));
        assert!(is_match("+b/src/glimini.js", "+b/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_escape_following_brackets() {
        // SKIP: {
        assert!(is_match("a", "[a]+", None));
        assert!(is_match("aa", "[a]+", None));
        assert!(is_match("aaa", "[a]+", None));
        assert!(is_match("az", "[a-z]+", None));
        assert!(is_match("zzz", "[a-z]+", None));
        // SKIP: }
    }

    #[test]
    fn should_not_escape_following_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)+", None));
        assert!(is_match("ab", "(a|b)+", None));
        assert!(is_match("aa", "(a)+", None));
        assert!(is_match("aaab", "(a|b)+", None));
        assert!(is_match("aaabbb", "(a|b)+", None));
        // SKIP: }
    }

}

mod dollar {
    use super::*;

    #[test]
    fn should_match_dollar_signs() {
        // SKIP: {
        assert!(!is_match("$", "!($)", None));
        assert!(!is_match("$", "!$", None));
        assert!(is_match("$$", "!$", None));
        assert!(is_match("$$", "!($)", None));
        assert!(is_match("$$$", "!($)", None));
        assert!(is_match("^", "!($)", None));
        assert!(is_match("$", "!($$)", None));
        assert!(!is_match("$$", "!($$)", None));
        assert!(is_match("$$$", "!($$)", None));
        assert!(is_match("^", "!($$)", None));
        assert!(!is_match("$", "!($*)", None));
        assert!(!is_match("$$", "!($*)", None));
        assert!(!is_match("$$$", "!($*)", None));
        assert!(is_match("^", "!($*)", None));
        assert!(is_match("$", "*", None));
        assert!(is_match("$$", "*", None));
        assert!(is_match("$$$", "*", None));
        assert!(is_match("^", "*", None));
        assert!(is_match("$", "$*", None));
        assert!(is_match("$$", "$*", None));
        assert!(is_match("$$$", "$*", None));
        assert!(!is_match("^", "$*", None));
        assert!(is_match("$", "*$*", None));
        assert!(is_match("$$", "*$*", None));
        assert!(is_match("$$$", "*$*", None));
        assert!(!is_match("^", "*$*", None));
        assert!(is_match("$", "*$", None));
        assert!(is_match("$$", "*$", None));
        assert!(is_match("$$$", "*$", None));
        assert!(!is_match("^", "*$", None));
        assert!(!is_match("$", "?$", None));
        assert!(is_match("$$", "?$", None));
        assert!(!is_match("$$$", "?$", None));
        assert!(!is_match("^", "?$", None));
        // SKIP: }
    }

}

mod caret {
    use super::*;

    #[test]
    fn should_match_carets() {
        // SKIP: {
        assert!(is_match("^", "^", None));
        assert!(is_match("^/foo", "^/*", None));
        assert!(is_match("^/foo", "^/*", None));
        assert!(is_match("foo^", "*^", None));
        assert!(is_match("^foo/foo", "^foo/*", None));
        assert!(is_match("foo^/foo", "foo^/*", None));
        assert!(!is_match("^", "!(^)", None));
        assert!(is_match("^^", "!(^)", None));
        assert!(is_match("^^^", "!(^)", None));
        assert!(is_match("&", "!(^)", None));
        assert!(is_match("^", "!(^^)", None));
        assert!(!is_match("^^", "!(^^)", None));
        assert!(is_match("^^^", "!(^^)", None));
        assert!(is_match("&", "!(^^)", None));
        assert!(!is_match("^", "!(^*)", None));
        assert!(!is_match("^^", "!(^*)", None));
        assert!(!is_match("^^^", "!(^*)", None));
        assert!(is_match("&", "!(^*)", None));
        assert!(is_match("^", "*", None));
        assert!(is_match("^^", "*", None));
        assert!(is_match("^^^", "*", None));
        assert!(is_match("&", "*", None));
        assert!(is_match("^", "^*", None));
        assert!(is_match("^^", "^*", None));
        assert!(is_match("^^^", "^*", None));
        assert!(!is_match("&", "^*", None));
        assert!(is_match("^", "*^*", None));
        assert!(is_match("^^", "*^*", None));
        assert!(is_match("^^^", "*^*", None));
        assert!(!is_match("&", "*^*", None));
        assert!(is_match("^", "*^", None));
        assert!(is_match("^^", "*^", None));
        assert!(is_match("^^^", "*^", None));
        assert!(!is_match("&", "*^", None));
        assert!(!is_match("^", "?^", None));
        assert!(is_match("^^", "?^", None));
        assert!(!is_match("^^^", "?^", None));
        assert!(!is_match("&", "?^", None));
        // SKIP: }
    }

}

mod mixed_special_characters {
    use super::*;

    #[test]
    fn should_match_special_characters_in_paths() {
        // SKIP: {
        assert!(is_match("my/folder +1", "*/*", None));
        assert!(is_match("my/folder -1", "*/*", None));
        assert!(is_match("my/folder *1", "*/*", None));
        assert!(is_match("my/folder", "*/*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/*", None));
        assert!(is_match("my/folder - $1.00", "*/*", None));
        assert!(is_match("my/folder - ^1.00", "*/*", None));
        assert!(is_match("my/folder - %1.00", "*/*", None));
        assert!(is_match("my/folder +1", "*/!(*%)*", None));
        assert!(is_match("my/folder -1", "*/!(*%)*", None));
        assert!(is_match("my/folder *1", "*/!(*%)*", None));
        assert!(is_match("my/folder", "*/!(*%)*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/!(*%)*", None));
        assert!(is_match("my/folder - $1.00", "*/!(*%)*", None));
        assert!(is_match("my/folder - ^1.00", "*/!(*%)*", None));
        assert!(!is_match("my/folder - %1.00", "*/!(*%)*", None));
        assert!(!is_match("my/folder +1", "*/*$*", None));
        assert!(!is_match("my/folder -1", "*/*$*", None));
        assert!(!is_match("my/folder *1", "*/*$*", None));
        assert!(!is_match("my/folder", "*/*$*", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*$*", None));
        assert!(is_match("my/folder - $1.00", "*/*$*", None));
        assert!(!is_match("my/folder - ^1.00", "*/*$*", None));
        assert!(!is_match("my/folder - %1.00", "*/*$*", None));
        assert!(!is_match("my/folder +1", "*/*^*", None));
        assert!(!is_match("my/folder -1", "*/*^*", None));
        assert!(!is_match("my/folder *1", "*/*^*", None));
        assert!(!is_match("my/folder", "*/*^*", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*^*", None));
        assert!(!is_match("my/folder - $1.00", "*/*^*", None));
        assert!(is_match("my/folder - ^1.00", "*/*^*", None));
        assert!(!is_match("my/folder - %1.00", "*/*^*", None));
        assert!(!is_match("my/folder +1", "*/*&*", None));
        assert!(!is_match("my/folder -1", "*/*&*", None));
        assert!(!is_match("my/folder *1", "*/*&*", None));
        assert!(!is_match("my/folder", "*/*&*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/*&*", None));
        assert!(!is_match("my/folder - $1.00", "*/*&*", None));
        assert!(!is_match("my/folder - ^1.00", "*/*&*", None));
        assert!(!is_match("my/folder - %1.00", "*/*&*", None));
        assert!(is_match("my/folder +1", "*/*+*", None));
        assert!(!is_match("my/folder -1", "*/*+*", None));
        assert!(!is_match("my/folder *1", "*/*+*", None));
        assert!(!is_match("my/folder", "*/*+*", None));
        assert!(is_match("my/folder+foo+bar&baz", "*/*+*", None));
        assert!(!is_match("my/folder - $1.00", "*/*+*", None));
        assert!(!is_match("my/folder - ^1.00", "*/*+*", None));
        assert!(!is_match("my/folder - %1.00", "*/*+*", None));
        assert!(!is_match("my/folder +1", "*/*-*", None));
        assert!(is_match("my/folder -1", "*/*-*", None));
        assert!(!is_match("my/folder *1", "*/*-*", None));
        assert!(!is_match("my/folder", "*/*-*", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*-*", None));
        assert!(is_match("my/folder - $1.00", "*/*-*", None));
        assert!(is_match("my/folder - ^1.00", "*/*-*", None));
        assert!(is_match("my/folder - %1.00", "*/*-*", None));
        assert!(!is_match("my/folder +1", "*/*\\\\**", None));
        assert!(!is_match("my/folder -1", "*/*\\\\**", None));
        assert!(is_match("my/folder *1", "*/*\\\\**", None));
        assert!(!is_match("my/folder", "*/*\\\\**", None));
        assert!(!is_match("my/folder+foo+bar&baz", "*/*\\\\**", None));
        assert!(!is_match("my/folder - $1.00", "*/*\\\\**", None));
        assert!(!is_match("my/folder - ^1.00", "*/*\\\\**", None));
        assert!(!is_match("my/folder - %1.00", "*/*\\\\**", None));
        // SKIP: }
    }

}

