use rust_picomatch::*;

mod braces {
    use super::*;

    #[test]
    fn should_not_match_with_brace_patterns_when_disabled() {
        // SKIP: {
        assert_eq!(match_list(&["a", "b", "c"], "{a,b,c,d}", None), &["a", "b", "c"]);
        assert_eq!(match_list(&["a", "b", "c"], "{a,b,c,d}", None), &[]);
        assert_eq!(match_list(&["1", "2", "3"], "{1..2}", None), &[]);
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
    fn should_treat_single_set_braces_as_literals() {
        // SKIP: {
        assert!(is_match("a {abc} b", "a {abc} b", None));
        assert!(is_match("a {a-b-c} b", "a {a-b-c} b", None));
        assert!(is_match("a {a.c} b", "a {a.c} b", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_braces_when_escaped() {
        // SKIP: {
        assert!(is_match("a {1,2}", "a \\\\{1,2\\\\}", None));
        assert!(is_match("a {a..b}", "a \\\\{a..b\\\\}", None));
        // SKIP: }
    }

    #[test]
    fn should_match_using_brace_patterns() {
        // SKIP: {
        assert!(!is_match("a/c", "a/{a,b}", None));
        assert!(!is_match("b/b", "a/{a,b,c}", None));
        assert!(!is_match("b/b", "a/{a,b}", None));
        assert!(is_match("a/a", "a/{a,b}", None));
        assert!(is_match("a/b", "a/{a,b}", None));
        assert!(is_match("a/c", "a/{a,b,c}", None));
        // SKIP: }
    }

    #[test]
    fn should_support_brace_ranges() {
        // SKIP: {
        assert!(is_match("a/a", "a/{a..c}", None));
        assert!(is_match("a/b", "a/{a..c}", None));
        assert!(is_match("a/c", "a/{a..c}", None));
        // SKIP: }
    }

    #[test]
    fn should_support_Kleene_stars() {
        // SKIP: {
        assert!(is_match("ab", "{ab,c}*", None));
        assert!(is_match("abab", "{ab,c}*", None));
        assert!(is_match("abc", "{ab,c}*", None));
        assert!(is_match("c", "{ab,c}*", None));
        assert!(is_match("cab", "{ab,c}*", None));
        assert!(is_match("cc", "{ab,c}*", None));
        assert!(is_match("ababab", "{ab,c}*", None));
        assert!(is_match("ababc", "{ab,c}*", None));
        assert!(is_match("abcab", "{ab,c}*", None));
        assert!(is_match("abcc", "{ab,c}*", None));
        assert!(is_match("cabab", "{ab,c}*", None));
        assert!(is_match("cabc", "{ab,c}*", None));
        assert!(is_match("ccab", "{ab,c}*", None));
        assert!(is_match("ccc", "{ab,c}*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_convert_braces_inside_brackets() {
        // SKIP: {
        assert!(is_match("foo{}baz", "foo[{a,b}]+baz", None));
        assert!(is_match("{a}{b}{c}", "[abc{}]+", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_containing_slashes() {
        // SKIP: {
        assert!(is_match("a", "{/,}a/**", None));
        assert!(is_match("aa.txt", "a{a,b/}*.txt", None));
        assert!(is_match("ab/.txt", "a{a,b/}*.txt", None));
        assert!(is_match("ab/a.txt", "a{a,b/}*.txt", None));
        assert!(is_match("a/", "a/**{/,}", None));
        assert!(is_match("a/a", "a/**{/,}", None));
        assert!(is_match("a/a/", "a/**{/,}", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_with_empty_elements() {
        // SKIP: {
        assert!(!is_match("abc.txt", "a{,b}.txt", None));
        assert!(!is_match("abc.txt", "a{a,b,}.txt", None));
        assert!(!is_match("abc.txt", "a{b,}.txt", None));
        assert!(is_match("a.txt", "a{,b}.txt", None));
        assert!(is_match("a.txt", "a{b,}.txt", None));
        assert!(is_match("aa.txt", "a{a,b,}.txt", None));
        assert!(is_match("aa.txt", "a{a,b,}.txt", None));
        assert!(is_match("ab.txt", "a{,b}.txt", None));
        assert!(is_match("ab.txt", "a{b,}.txt", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_with_slashes_and_empty_elements() {
        // SKIP: {
        assert!(is_match("a.txt", "a{,/}*.txt", None));
        assert!(is_match("ab.txt", "a{,/}*.txt", None));
        assert!(is_match("a/b.txt", "a{,/}*.txt", None));
        assert!(is_match("a/ab.txt", "a{,/}*.txt", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_with_stars() {
        // SKIP: {
        assert!(is_match("a.txt", "a{,.*{foo,db},\\\\(bar\\\\)}.txt", None));
        assert!(!is_match("adb.txt", "a{,.*{foo,db},\\\\(bar\\\\)}.txt", None));
        assert!(is_match("a.db.txt", "a{,.*{foo,db},\\\\(bar\\\\)}.txt", None));
        assert!(is_match("a.txt", "a{,*.{foo,db},\\\\(bar\\\\)}.txt", None));
        assert!(!is_match("adb.txt", "a{,*.{foo,db},\\\\(bar\\\\)}.txt", None));
        assert!(is_match("a.db.txt", "a{,*.{foo,db},\\\\(bar\\\\)}.txt", None));
        assert!(is_match("a", "a{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("adb", "a{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(is_match("a.db", "a{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(is_match("a", "a{,*.{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("adb", "a{,*.{foo,db},\\\\(bar\\\\)}", None));
        assert!(is_match("a.db", "a{,*.{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("a", "{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("adb", "{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("a.db", "{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(is_match(".db", "{,.*{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("a", "{,*.{foo,db},\\\\(bar\\\\)}", None));
        assert!(is_match("a", "{*,*.{foo,db},\\\\(bar\\\\)}", None));
        assert!(!is_match("adb", "{,*.{foo,db},\\\\(bar\\\\)}", None));
        assert!(is_match("a.db", "{,*.{foo,db},\\\\(bar\\\\)}", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_in_patterns_with_globstars() {
        // SKIP: {
        assert!(!is_match("a/b/c/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(!is_match("a/b/d/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(is_match("a/b/cd/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/**/{c,d,e}/**/xyz.md", None));
        assert!(is_match("a/b/d/xyz.md", "a/b/**/{c,d,e}/**/xyz.md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_with_globstars_slashes_and_empty_elements() {
        // SKIP: {
        assert!(is_match("a.txt", "a{,/**/}*.txt", None));
        assert!(is_match("a/b.txt", "a{,/**/,/}*.txt", None));
        assert!(is_match("a/x/y.txt", "a{,/**/}*.txt", None));
        assert!(!is_match("a/x/y/z", "a{,/**/}*.txt", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces_with_globstars_and_empty_elements() {
        // SKIP: {
        assert!(is_match("a/b/foo/bar/baz.qux", "a/b{,/**}/bar{,/**}/*.*", None));
        assert!(is_match("a/b/bar/baz.qux", "a/b{,/**}/bar{,/**}/*.*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_Kleene_plus() {
        // SKIP: {
        assert!(is_match("ab", "{ab,c}+", None));
        assert!(is_match("abab", "{ab,c}+", None));
        assert!(is_match("abc", "{ab,c}+", None));
        assert!(is_match("c", "{ab,c}+", None));
        assert!(is_match("cab", "{ab,c}+", None));
        assert!(is_match("cc", "{ab,c}+", None));
        assert!(is_match("ababab", "{ab,c}+", None));
        assert!(is_match("ababc", "{ab,c}+", None));
        assert!(is_match("abcab", "{ab,c}+", None));
        assert!(is_match("abcc", "{ab,c}+", None));
        assert!(is_match("cabab", "{ab,c}+", None));
        assert!(is_match("cabc", "{ab,c}+", None));
        assert!(is_match("ccab", "{ab,c}+", None));
        assert!(is_match("ccc", "{ab,c}+", None));
        assert!(is_match("ccc", "{a,b,c}+", None));
        assert!(is_match("a", "{a,b,c}+", None));
        assert!(is_match("b", "{a,b,c}+", None));
        assert!(is_match("c", "{a,b,c}+", None));
        assert!(is_match("aa", "{a,b,c}+", None));
        assert!(is_match("ab", "{a,b,c}+", None));
        assert!(is_match("ac", "{a,b,c}+", None));
        assert!(is_match("ba", "{a,b,c}+", None));
        assert!(is_match("bb", "{a,b,c}+", None));
        assert!(is_match("bc", "{a,b,c}+", None));
        assert!(is_match("ca", "{a,b,c}+", None));
        assert!(is_match("cb", "{a,b,c}+", None));
        assert!(is_match("cc", "{a,b,c}+", None));
        assert!(is_match("aaa", "{a,b,c}+", None));
        assert!(is_match("aab", "{a,b,c}+", None));
        assert!(is_match("abc", "{a,b,c}+", None));
        // SKIP: }
    }

    #[test]
    fn should_support_braces() {
        // SKIP: {
        assert!(is_match("a", "{a,b,c}", None));
        assert!(is_match("b", "{a,b,c}", None));
        assert!(is_match("c", "{a,b,c}", None));
        assert!(!is_match("aa", "{a,b,c}", None));
        assert!(!is_match("bb", "{a,b,c}", None));
        assert!(!is_match("cc", "{a,b,c}", None));
        // SKIP: }
    }

    #[test]
    fn should_match_special_chars_and_expand_ranges_in_parentheses() {
        // SKIP: {
        // SKIP: const expandRange = (a, b) => `(${fill(a, b, { toRegex: true })})`;
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: isMatch with raw arg: { expandRange }
        // SKIP: }
    }

}

