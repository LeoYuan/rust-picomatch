use rust_picomatch::*;

mod stars {
    use super::*;

    #[test]
    fn should_respect_dots_defined_in_glob_pattern_micromatch_23() {
        // SKIP: {
        assert!(is_match("z.js", "z*", None));
        assert!(!is_match("zzjs", "z*.js", None));
        assert!(!is_match("zzjs", "*z.js", None));
        // SKIP: }
    }

    #[test]
    fn should_match_anything_except_slashes_and_leading_dots() {
        // SKIP: {
        assert!(!is_match("a/b/c/z.js", "*.js", None));
        assert!(!is_match("a/b/z.js", "*.js", None));
        assert!(!is_match("a/z.js", "*.js", None));
        assert!(is_match("z.js", "*.js", None));
        assert!(!is_match("a/.ab", "*/*", None));
        assert!(!is_match(".ab", "*", None));
        assert!(is_match("z.js", "z*.js", None));
        assert!(is_match("a/z", "*/*", None));
        assert!(is_match("a/z.js", "*/z*.js", None));
        assert!(is_match("a/z.js", "a/z*.js", None));
        assert!(is_match("ab", "*", None));
        assert!(is_match("abc", "*", None));
        assert!(!is_match("bar", "f*", None));
        assert!(!is_match("foo", "*r", None));
        assert!(!is_match("foo", "b*", None));
        assert!(!is_match("foo/bar", "*", None));
        assert!(is_match("abc", "*c", None));
        assert!(is_match("abc", "a*", None));
        assert!(is_match("abc", "a*c", None));
        assert!(is_match("bar", "*r", None));
        assert!(is_match("bar", "b*", None));
        assert!(is_match("foo", "f*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_spaces() {
        // SKIP: {
        assert!(is_match("one abc two", "*abc*", None));
        assert!(is_match("a         b", "a*b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_non_consecutive_stars_in_a_path_segment() {
        // SKIP: {
        assert!(!is_match("foo", "*a*", None));
        assert!(is_match("bar", "*a*", None));
        assert!(is_match("oneabctwo", "*abc*", None));
        assert!(!is_match("a-b.c-d", "*-bc-*", None));
        assert!(is_match("a-b.c-d", "*-*.*-*", None));
        assert!(is_match("a-b.c-d", "*-b*c-*", None));
        assert!(is_match("a-b.c-d", "*-b.c-*", None));
        assert!(is_match("a-b.c-d", "*.*", None));
        assert!(is_match("a-b.c-d", "*.*-*", None));
        assert!(is_match("a-b.c-d", "*.*-d", None));
        assert!(is_match("a-b.c-d", "*.c-*", None));
        assert!(is_match("a-b.c-d", "*b.*d", None));
        assert!(is_match("a-b.c-d", "a*.c*", None));
        assert!(is_match("a-b.c-d", "a-*.*-d", None));
        assert!(is_match("a.b", "*.*", None));
        assert!(is_match("a.b", "*.b", None));
        assert!(is_match("a.b", "a.*", None));
        assert!(is_match("a.b", "a.b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_stars_in_a_segment() {
        // SKIP: {
        assert!(!is_match("a-b.c-d", "**-bc-**", None));
        assert!(is_match("a-b.c-d", "**-**.**-**", None));
        assert!(is_match("a-b.c-d", "**-b**c-**", None));
        assert!(is_match("a-b.c-d", "**-b.c-**", None));
        assert!(is_match("a-b.c-d", "**.**", None));
        assert!(is_match("a-b.c-d", "**.**-**", None));
        assert!(is_match("a-b.c-d", "**.**-d", None));
        assert!(is_match("a-b.c-d", "**.c-**", None));
        assert!(is_match("a-b.c-d", "**b.**d", None));
        assert!(is_match("a-b.c-d", "a**.c**", None));
        assert!(is_match("a-b.c-d", "a-**.**-d", None));
        assert!(is_match("a.b", "**.**", None));
        assert!(is_match("a.b", "**.b", None));
        assert!(is_match("a.b", "a.**", None));
        assert!(is_match("a.b", "a.b", None));
        // SKIP: }
    }

    #[test]
    fn should_return_true_when_one_of_the_given_patterns_matches_the_string() {
        // SKIP: {
        assert!(is_match("/ab", "*/*", None));
        assert!(is_match(".", ".", None));
        assert!(!is_match("a/.b", "a/", None));
        assert!(is_match("/ab", "/*", None));
        assert!(is_match("/ab", "/??", None));
        assert!(is_match("/ab", "/?b", None));
        assert!(is_match("/cd", "/*", None));
        assert!(is_match("a", "a", None));
        assert!(is_match("a/.b", "a/.*", None));
        assert!(is_match("a/b", "?/?", None));
        assert!(is_match("a/b/c/d/e/j/n/p/o/z/c.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/z/c.md", "a/**/z/*.md", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/c/*.md", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/c/*.md", None));
        assert!(is_match("a/b/z/.a", "a/*/z/.a", None));
        assert!(!is_match("a/b/z/.a", "bz", None));
        assert!(is_match("a/bb.bb/aa/b.b/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(is_match("a/bb.bb/aa/bb/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(is_match("a/bb.bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bbbb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("aaa", "*", None));
        assert!(is_match("ab", "*", None));
        assert!(is_match("ab", "ab", None));
        // SKIP: }
    }

    #[test]
    fn should_return_false_when_the_path_does_not_match_the_pattern() {
        // SKIP: {
        assert!(!is_match("/ab", &["*/"], None));
        assert!(!is_match("/ab", &["*/a"], None));
        assert!(!is_match("/ab", &["/"], None));
        assert!(!is_match("/ab", &["/?"], None));
        assert!(!is_match("/ab", &["/a"], None));
        assert!(!is_match("/ab", &["?/?"], None));
        assert!(!is_match("/ab", &["a/*"], None));
        assert!(!is_match("a/.b", &["a/"], None));
        assert!(!is_match("a/b/c", &["a/*"], None));
        assert!(!is_match("a/b/c", &["a/b"], None));
        assert!(!is_match("a/b/c/d/e/z/c.md", &["b/c/d/e"], None));
        assert!(!is_match("a/b/z/.a", &["b/z"], None));
        assert!(!is_match("ab", &["*/*"], None));
        assert!(!is_match("ab", &["/a"], None));
        assert!(!is_match("ab", &["a"], None));
        assert!(!is_match("ab", &["b"], None));
        assert!(!is_match("ab", &["c"], None));
        assert!(!is_match("abcd", &["ab"], None));
        assert!(!is_match("abcd", &["bc"], None));
        assert!(!is_match("abcd", &["c"], None));
        assert!(!is_match("abcd", &["cd"], None));
        assert!(!is_match("abcd", &["d"], None));
        assert!(!is_match("abcd", &["f"], None));
        assert!(!is_match("ef", &["/*"], None));
        // SKIP: }
    }

    #[test]
    fn should_match_a_path_segment_for_each_single_star() {
        // SKIP: {
        assert!(!is_match("aaa", "*/*/*", None));
        assert!(!is_match("aaa/bb/aa/rr", "*/*/*", None));
        assert!(!is_match("aaa/bba/ccc", "aaa*", None));
        assert!(!is_match("aaa/bba/ccc", "aaa**", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/*", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/*ccc", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/*z", None));
        assert!(!is_match("aaa/bbb", "*/*/*", None));
        assert!(!is_match("ab/zzz/ejkl/hi", "*/*jk*/*i", None));
        assert!(is_match("aaa/bba/ccc", "*/*/*", None));
        assert!(is_match("aaa/bba/ccc", "aaa/**", None));
        assert!(is_match("aaa/bbb", "aaa/*", None));
        assert!(is_match("ab/zzz/ejkl/hi", "*/*z*/*/*i", None));
        assert!(is_match("abzzzejklhi", "*j*i", None));
        // SKIP: }
    }

    #[test]
    fn should_support_single_globs() {
        // SKIP: {
        assert!(is_match("a", "*", None));
        assert!(is_match("b", "*", None));
        assert!(!is_match("a/a", "*", None));
        assert!(!is_match("a/a/a", "*", None));
        assert!(!is_match("a/a/b", "*", None));
        assert!(!is_match("a/a/a/a", "*", None));
        assert!(!is_match("a/a/a/a/a", "*", None));
        assert!(!is_match("a", "*/*", None));
        assert!(is_match("a/a", "*/*", None));
        assert!(!is_match("a/a/a", "*/*", None));
        assert!(!is_match("a", "*/*/*", None));
        assert!(!is_match("a/a", "*/*/*", None));
        assert!(is_match("a/a/a", "*/*/*", None));
        assert!(!is_match("a/a/a/a", "*/*/*", None));
        assert!(!is_match("a", "*/*/*/*", None));
        assert!(!is_match("a/a", "*/*/*/*", None));
        assert!(!is_match("a/a/a", "*/*/*/*", None));
        assert!(is_match("a/a/a/a", "*/*/*/*", None));
        assert!(!is_match("a/a/a/a/a", "*/*/*/*", None));
        assert!(!is_match("a", "*/*/*/*/*", None));
        assert!(!is_match("a/a", "*/*/*/*/*", None));
        assert!(!is_match("a/a/a", "*/*/*/*/*", None));
        assert!(!is_match("a/a/b", "*/*/*/*/*", None));
        assert!(!is_match("a/a/a/a", "*/*/*/*/*", None));
        assert!(is_match("a/a/a/a/a", "*/*/*/*/*", None));
        assert!(!is_match("a/a/a/a/a/a", "*/*/*/*/*", None));
        assert!(!is_match("a", "a/*", None));
        assert!(is_match("a/a", "a/*", None));
        assert!(!is_match("a/a/a", "a/*", None));
        assert!(!is_match("a/a/a/a", "a/*", None));
        assert!(!is_match("a/a/a/a/a", "a/*", None));
        assert!(!is_match("a", "a/*/*", None));
        assert!(!is_match("a/a", "a/*/*", None));
        assert!(is_match("a/a/a", "a/*/*", None));
        assert!(!is_match("b/a/a", "a/*/*", None));
        assert!(!is_match("a/a/a/a", "a/*/*", None));
        assert!(!is_match("a/a/a/a/a", "a/*/*", None));
        assert!(!is_match("a", "a/*/*/*", None));
        assert!(!is_match("a/a", "a/*/*/*", None));
        assert!(!is_match("a/a/a", "a/*/*/*", None));
        assert!(is_match("a/a/a/a", "a/*/*/*", None));
        assert!(!is_match("a/a/a/a/a", "a/*/*/*", None));
        assert!(!is_match("a", "a/*/*/*/*", None));
        assert!(!is_match("a/a", "a/*/*/*/*", None));
        assert!(!is_match("a/a/a", "a/*/*/*/*", None));
        assert!(!is_match("a/a/b", "a/*/*/*/*", None));
        assert!(!is_match("a/a/a/a", "a/*/*/*/*", None));
        assert!(is_match("a/a/a/a/a", "a/*/*/*/*", None));
        assert!(!is_match("a", "a/*/a", None));
        assert!(!is_match("a/a", "a/*/a", None));
        assert!(is_match("a/a/a", "a/*/a", None));
        assert!(!is_match("a/a/b", "a/*/a", None));
        assert!(!is_match("a/a/a/a", "a/*/a", None));
        assert!(!is_match("a/a/a/a/a", "a/*/a", None));
        assert!(!is_match("a", "a/*/b", None));
        assert!(!is_match("a/a", "a/*/b", None));
        assert!(!is_match("a/a/a", "a/*/b", None));
        assert!(is_match("a/a/b", "a/*/b", None));
        assert!(!is_match("a/a/a/a", "a/*/b", None));
        assert!(!is_match("a/a/a/a/a", "a/*/b", None));
        // SKIP: }
    }

    #[test]
    fn should_only_match_a_single_folder_per_star_when_globstars_are_used() {
        // SKIP: {
        assert!(!is_match("a", "*/**/a", None));
        assert!(!is_match("a/a/b", "*/**/a", None));
        assert!(is_match("a/a", "*/**/a", None));
        assert!(is_match("a/a/a", "*/**/a", None));
        assert!(is_match("a/a/a/a", "*/**/a", None));
        assert!(is_match("a/a/a/a/a", "*/**/a", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_a_trailing_slash_when_a_star_is_last_char() {
        // SKIP: {
        assert!(!is_match("a", "*/", None));
        assert!(!is_match("a", "*/*", None));
        assert!(!is_match("a", "a/*", None));
        assert!(!is_match("a/", "*/*", None));
        assert!(!is_match("a/", "a/*", None));
        assert!(!is_match("a/a", "*", None));
        assert!(!is_match("a/a", "*/", None));
        assert!(!is_match("a/x/y", "*/", None));
        assert!(!is_match("a/x/y", "*/*", None));
        assert!(!is_match("a/x/y", "a/*", None));
        // SKIP: isMatch with options object
        assert!(is_match("a/", "*", None));
        assert!(is_match("a", "*", None));
        assert!(is_match("a/", "*/", None));
        assert!(is_match("a/", "*{,/}", None));
        assert!(is_match("a/a", "*/*", None));
        assert!(is_match("a/a", "a/*", None));
        // SKIP: }
    }

    #[test]
    fn should_work_with_file_extensions() {
        // SKIP: {
        assert!(!is_match("a.txt", "a/**/*.txt", None));
        assert!(is_match("a/x/y.txt", "a/**/*.txt", None));
        assert!(!is_match("a/x/y/z", "a/**/*.txt", None));
        assert!(!is_match("a.txt", "a/*.txt", None));
        assert!(is_match("a/b.txt", "a/*.txt", None));
        assert!(!is_match("a/x/y.txt", "a/*.txt", None));
        assert!(!is_match("a/x/y/z", "a/*.txt", None));
        assert!(is_match("a.txt", "a*.txt", None));
        assert!(!is_match("a/b.txt", "a*.txt", None));
        assert!(!is_match("a/x/y.txt", "a*.txt", None));
        assert!(!is_match("a/x/y/z", "a*.txt", None));
        assert!(is_match("a.txt", "*.txt", None));
        assert!(!is_match("a/b.txt", "*.txt", None));
        assert!(!is_match("a/x/y.txt", "*.txt", None));
        assert!(!is_match("a/x/y/z", "*.txt", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_when_globstars_are_not_exclusive_in_a_path_segment() {
        // SKIP: {
        assert!(!is_match("foo/baz/bar", "foo**bar", None));
        assert!(is_match("foobazbar", "foo**bar", None));
        // SKIP: }
    }

    #[test]
    fn should_match_slashes_when_defined_in_braces() {
        // SKIP: {
        assert!(is_match("foo", "foo{,/**}", None));
        // SKIP: }
    }

    #[test]
    fn should_correctly_match_slashes() {
        // SKIP: {
        assert!(!is_match("a/b", "a*", None));
        assert!(!is_match("a/a/bb", "a/**/b", None));
        assert!(!is_match("a/bb", "a/**/b", None));
        assert!(!is_match("foo", "*/**", None));
        assert!(!is_match("foo/bar", "**/", None));
        assert!(!is_match("foo/bar", "**/*/", None));
        assert!(!is_match("foo/bar", "*/*/", None));
        // SKIP: isMatch with options object
        assert!(is_match("/home/foo/..", "**/..", None));
        assert!(is_match("a", "**/a", None));
        assert!(is_match("a/a", "**", None));
        assert!(is_match("a/a", "a/**", None));
        assert!(is_match("a/", "a/**", None));
        assert!(is_match("a", "a/**", None));
        assert!(!is_match("a/a", "**/", None));
        assert!(is_match("a", "**/a/**", None));
        assert!(is_match("a", "a/**", None));
        assert!(!is_match("a/a", "**/", None));
        assert!(is_match("a/a", "*/**/a", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("foo/", "*/**", None));
        assert!(is_match("foo/bar", "**/*", None));
        assert!(is_match("foo/bar", "*/*", None));
        assert!(is_match("foo/bar", "*/**", None));
        assert!(is_match("foo/bar/", "**/", None));
        assert!(is_match("foo/bar/", "**/*", None));
        assert!(is_match("foo/bar/", "**/*/", None));
        assert!(is_match("foo/bar/", "*/**", None));
        assert!(is_match("foo/bar/", "*/*/", None));
        assert!(!is_match("bar/baz/foo", "*/foo", None));
        assert!(!is_match("deep/foo/bar", "**/bar/*", None));
        assert!(!is_match("deep/foo/bar/baz/x", "*/bar/**", None));
        assert!(!is_match("ef", "/*", None));
        assert!(!is_match("foo/bar", "foo?bar", None));
        assert!(!is_match("foo/bar/baz", "**/bar*", None));
        assert!(!is_match("foo/bar/baz", "**/bar**", None));
        assert!(!is_match("foo/baz/bar", "foo**bar", None));
        assert!(!is_match("foo/baz/bar", "foo*bar", None));
        assert!(is_match("foo", "foo/**", None));
        assert!(is_match("/ab", "/*", None));
        assert!(is_match("/cd", "/*", None));
        assert!(is_match("/ef", "/*", None));
        assert!(is_match("a/b/j/c/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/j/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("bar/baz/foo", "**/foo", None));
        assert!(is_match("deep/foo/bar/baz", "**/bar/*", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/**", None));
        assert!(is_match("deep/foo/bar/baz/x", "**/bar/*/*", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar/baz/x", "*/bar/**", None));
        assert!(is_match("foo/baz/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/baz/bar", "foo/**/bar", None));
        assert!(is_match("XXX/foo", "**/foo", None));
        // SKIP: }
    }

    #[test]
    fn should_ignore_leading_when_defined_on_pattern() {
        // SKIP: {
        assert!(is_match("ab", "./*", None));
        assert!(!is_match("ab", "./*/", None));
        assert!(is_match("ab/", "./*/", None));
        // SKIP: }
    }

    #[test]
    fn should_optionally_match_trailing_slashes_with_braces() {
        // SKIP: {
        assert!(is_match("foo", "**/*", None));
        assert!(is_match("foo", "**/*{,/}", None));
        assert!(is_match("foo/", "**/*{,/}", None));
        assert!(is_match("foo/bar", "**/*{,/}", None));
        assert!(is_match("foo/bar/", "**/*{,/}", None));
        // SKIP: }
    }

}

mod issue_related {
    use super::*;

    #[test]
    fn should_respect_dots_defined_in_glob_pattern_micromatch_23() {
        // SKIP: {
        assert!(is_match("z.js", "z*", None));
        assert!(!is_match("zzjs", "z*.js", None));
        assert!(!is_match("zzjs", "*z.js", None));
        // SKIP: }
    }

}

mod single_stars {
    use super::*;

    #[test]
    fn should_match_anything_except_slashes_and_leading_dots() {
        // SKIP: {
        assert!(!is_match("a/b/c/z.js", "*.js", None));
        assert!(!is_match("a/b/z.js", "*.js", None));
        assert!(!is_match("a/z.js", "*.js", None));
        assert!(is_match("z.js", "*.js", None));
        assert!(!is_match("a/.ab", "*/*", None));
        assert!(!is_match(".ab", "*", None));
        assert!(is_match("z.js", "z*.js", None));
        assert!(is_match("a/z", "*/*", None));
        assert!(is_match("a/z.js", "*/z*.js", None));
        assert!(is_match("a/z.js", "a/z*.js", None));
        assert!(is_match("ab", "*", None));
        assert!(is_match("abc", "*", None));
        assert!(!is_match("bar", "f*", None));
        assert!(!is_match("foo", "*r", None));
        assert!(!is_match("foo", "b*", None));
        assert!(!is_match("foo/bar", "*", None));
        assert!(is_match("abc", "*c", None));
        assert!(is_match("abc", "a*", None));
        assert!(is_match("abc", "a*c", None));
        assert!(is_match("bar", "*r", None));
        assert!(is_match("bar", "b*", None));
        assert!(is_match("foo", "f*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_spaces() {
        // SKIP: {
        assert!(is_match("one abc two", "*abc*", None));
        assert!(is_match("a         b", "a*b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_non_consecutive_stars_in_a_path_segment() {
        // SKIP: {
        assert!(!is_match("foo", "*a*", None));
        assert!(is_match("bar", "*a*", None));
        assert!(is_match("oneabctwo", "*abc*", None));
        assert!(!is_match("a-b.c-d", "*-bc-*", None));
        assert!(is_match("a-b.c-d", "*-*.*-*", None));
        assert!(is_match("a-b.c-d", "*-b*c-*", None));
        assert!(is_match("a-b.c-d", "*-b.c-*", None));
        assert!(is_match("a-b.c-d", "*.*", None));
        assert!(is_match("a-b.c-d", "*.*-*", None));
        assert!(is_match("a-b.c-d", "*.*-d", None));
        assert!(is_match("a-b.c-d", "*.c-*", None));
        assert!(is_match("a-b.c-d", "*b.*d", None));
        assert!(is_match("a-b.c-d", "a*.c*", None));
        assert!(is_match("a-b.c-d", "a-*.*-d", None));
        assert!(is_match("a.b", "*.*", None));
        assert!(is_match("a.b", "*.b", None));
        assert!(is_match("a.b", "a.*", None));
        assert!(is_match("a.b", "a.b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_stars_in_a_segment() {
        // SKIP: {
        assert!(!is_match("a-b.c-d", "**-bc-**", None));
        assert!(is_match("a-b.c-d", "**-**.**-**", None));
        assert!(is_match("a-b.c-d", "**-b**c-**", None));
        assert!(is_match("a-b.c-d", "**-b.c-**", None));
        assert!(is_match("a-b.c-d", "**.**", None));
        assert!(is_match("a-b.c-d", "**.**-**", None));
        assert!(is_match("a-b.c-d", "**.**-d", None));
        assert!(is_match("a-b.c-d", "**.c-**", None));
        assert!(is_match("a-b.c-d", "**b.**d", None));
        assert!(is_match("a-b.c-d", "a**.c**", None));
        assert!(is_match("a-b.c-d", "a-**.**-d", None));
        assert!(is_match("a.b", "**.**", None));
        assert!(is_match("a.b", "**.b", None));
        assert!(is_match("a.b", "a.**", None));
        assert!(is_match("a.b", "a.b", None));
        // SKIP: }
    }

    #[test]
    fn should_return_true_when_one_of_the_given_patterns_matches_the_string() {
        // SKIP: {
        assert!(is_match("/ab", "*/*", None));
        assert!(is_match(".", ".", None));
        assert!(!is_match("a/.b", "a/", None));
        assert!(is_match("/ab", "/*", None));
        assert!(is_match("/ab", "/??", None));
        assert!(is_match("/ab", "/?b", None));
        assert!(is_match("/cd", "/*", None));
        assert!(is_match("a", "a", None));
        assert!(is_match("a/.b", "a/.*", None));
        assert!(is_match("a/b", "?/?", None));
        assert!(is_match("a/b/c/d/e/j/n/p/o/z/c.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/z/c.md", "a/**/z/*.md", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/c/*.md", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/c/*.md", None));
        assert!(is_match("a/b/z/.a", "a/*/z/.a", None));
        assert!(!is_match("a/b/z/.a", "bz", None));
        assert!(is_match("a/bb.bb/aa/b.b/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(is_match("a/bb.bb/aa/bb/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(is_match("a/bb.bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bbbb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("aaa", "*", None));
        assert!(is_match("ab", "*", None));
        assert!(is_match("ab", "ab", None));
        // SKIP: }
    }

    #[test]
    fn should_return_false_when_the_path_does_not_match_the_pattern() {
        // SKIP: {
        assert!(!is_match("/ab", &["*/"], None));
        assert!(!is_match("/ab", &["*/a"], None));
        assert!(!is_match("/ab", &["/"], None));
        assert!(!is_match("/ab", &["/?"], None));
        assert!(!is_match("/ab", &["/a"], None));
        assert!(!is_match("/ab", &["?/?"], None));
        assert!(!is_match("/ab", &["a/*"], None));
        assert!(!is_match("a/.b", &["a/"], None));
        assert!(!is_match("a/b/c", &["a/*"], None));
        assert!(!is_match("a/b/c", &["a/b"], None));
        assert!(!is_match("a/b/c/d/e/z/c.md", &["b/c/d/e"], None));
        assert!(!is_match("a/b/z/.a", &["b/z"], None));
        assert!(!is_match("ab", &["*/*"], None));
        assert!(!is_match("ab", &["/a"], None));
        assert!(!is_match("ab", &["a"], None));
        assert!(!is_match("ab", &["b"], None));
        assert!(!is_match("ab", &["c"], None));
        assert!(!is_match("abcd", &["ab"], None));
        assert!(!is_match("abcd", &["bc"], None));
        assert!(!is_match("abcd", &["c"], None));
        assert!(!is_match("abcd", &["cd"], None));
        assert!(!is_match("abcd", &["d"], None));
        assert!(!is_match("abcd", &["f"], None));
        assert!(!is_match("ef", &["/*"], None));
        // SKIP: }
    }

    #[test]
    fn should_match_a_path_segment_for_each_single_star() {
        // SKIP: {
        assert!(!is_match("aaa", "*/*/*", None));
        assert!(!is_match("aaa/bb/aa/rr", "*/*/*", None));
        assert!(!is_match("aaa/bba/ccc", "aaa*", None));
        assert!(!is_match("aaa/bba/ccc", "aaa**", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/*", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/*ccc", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/*z", None));
        assert!(!is_match("aaa/bbb", "*/*/*", None));
        assert!(!is_match("ab/zzz/ejkl/hi", "*/*jk*/*i", None));
        assert!(is_match("aaa/bba/ccc", "*/*/*", None));
        assert!(is_match("aaa/bba/ccc", "aaa/**", None));
        assert!(is_match("aaa/bbb", "aaa/*", None));
        assert!(is_match("ab/zzz/ejkl/hi", "*/*z*/*/*i", None));
        assert!(is_match("abzzzejklhi", "*j*i", None));
        // SKIP: }
    }

    #[test]
    fn should_support_single_globs() {
        // SKIP: {
        assert!(is_match("a", "*", None));
        assert!(is_match("b", "*", None));
        assert!(!is_match("a/a", "*", None));
        assert!(!is_match("a/a/a", "*", None));
        assert!(!is_match("a/a/b", "*", None));
        assert!(!is_match("a/a/a/a", "*", None));
        assert!(!is_match("a/a/a/a/a", "*", None));
        assert!(!is_match("a", "*/*", None));
        assert!(is_match("a/a", "*/*", None));
        assert!(!is_match("a/a/a", "*/*", None));
        assert!(!is_match("a", "*/*/*", None));
        assert!(!is_match("a/a", "*/*/*", None));
        assert!(is_match("a/a/a", "*/*/*", None));
        assert!(!is_match("a/a/a/a", "*/*/*", None));
        assert!(!is_match("a", "*/*/*/*", None));
        assert!(!is_match("a/a", "*/*/*/*", None));
        assert!(!is_match("a/a/a", "*/*/*/*", None));
        assert!(is_match("a/a/a/a", "*/*/*/*", None));
        assert!(!is_match("a/a/a/a/a", "*/*/*/*", None));
        assert!(!is_match("a", "*/*/*/*/*", None));
        assert!(!is_match("a/a", "*/*/*/*/*", None));
        assert!(!is_match("a/a/a", "*/*/*/*/*", None));
        assert!(!is_match("a/a/b", "*/*/*/*/*", None));
        assert!(!is_match("a/a/a/a", "*/*/*/*/*", None));
        assert!(is_match("a/a/a/a/a", "*/*/*/*/*", None));
        assert!(!is_match("a/a/a/a/a/a", "*/*/*/*/*", None));
        assert!(!is_match("a", "a/*", None));
        assert!(is_match("a/a", "a/*", None));
        assert!(!is_match("a/a/a", "a/*", None));
        assert!(!is_match("a/a/a/a", "a/*", None));
        assert!(!is_match("a/a/a/a/a", "a/*", None));
        assert!(!is_match("a", "a/*/*", None));
        assert!(!is_match("a/a", "a/*/*", None));
        assert!(is_match("a/a/a", "a/*/*", None));
        assert!(!is_match("b/a/a", "a/*/*", None));
        assert!(!is_match("a/a/a/a", "a/*/*", None));
        assert!(!is_match("a/a/a/a/a", "a/*/*", None));
        assert!(!is_match("a", "a/*/*/*", None));
        assert!(!is_match("a/a", "a/*/*/*", None));
        assert!(!is_match("a/a/a", "a/*/*/*", None));
        assert!(is_match("a/a/a/a", "a/*/*/*", None));
        assert!(!is_match("a/a/a/a/a", "a/*/*/*", None));
        assert!(!is_match("a", "a/*/*/*/*", None));
        assert!(!is_match("a/a", "a/*/*/*/*", None));
        assert!(!is_match("a/a/a", "a/*/*/*/*", None));
        assert!(!is_match("a/a/b", "a/*/*/*/*", None));
        assert!(!is_match("a/a/a/a", "a/*/*/*/*", None));
        assert!(is_match("a/a/a/a/a", "a/*/*/*/*", None));
        assert!(!is_match("a", "a/*/a", None));
        assert!(!is_match("a/a", "a/*/a", None));
        assert!(is_match("a/a/a", "a/*/a", None));
        assert!(!is_match("a/a/b", "a/*/a", None));
        assert!(!is_match("a/a/a/a", "a/*/a", None));
        assert!(!is_match("a/a/a/a/a", "a/*/a", None));
        assert!(!is_match("a", "a/*/b", None));
        assert!(!is_match("a/a", "a/*/b", None));
        assert!(!is_match("a/a/a", "a/*/b", None));
        assert!(is_match("a/a/b", "a/*/b", None));
        assert!(!is_match("a/a/a/a", "a/*/b", None));
        assert!(!is_match("a/a/a/a/a", "a/*/b", None));
        // SKIP: }
    }

    #[test]
    fn should_only_match_a_single_folder_per_star_when_globstars_are_used() {
        // SKIP: {
        assert!(!is_match("a", "*/**/a", None));
        assert!(!is_match("a/a/b", "*/**/a", None));
        assert!(is_match("a/a", "*/**/a", None));
        assert!(is_match("a/a/a", "*/**/a", None));
        assert!(is_match("a/a/a/a", "*/**/a", None));
        assert!(is_match("a/a/a/a/a", "*/**/a", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_a_trailing_slash_when_a_star_is_last_char() {
        // SKIP: {
        assert!(!is_match("a", "*/", None));
        assert!(!is_match("a", "*/*", None));
        assert!(!is_match("a", "a/*", None));
        assert!(!is_match("a/", "*/*", None));
        assert!(!is_match("a/", "a/*", None));
        assert!(!is_match("a/a", "*", None));
        assert!(!is_match("a/a", "*/", None));
        assert!(!is_match("a/x/y", "*/", None));
        assert!(!is_match("a/x/y", "*/*", None));
        assert!(!is_match("a/x/y", "a/*", None));
        // SKIP: isMatch with options object
        assert!(is_match("a/", "*", None));
        assert!(is_match("a", "*", None));
        assert!(is_match("a/", "*/", None));
        assert!(is_match("a/", "*{,/}", None));
        assert!(is_match("a/a", "*/*", None));
        assert!(is_match("a/a", "a/*", None));
        // SKIP: }
    }

    #[test]
    fn should_work_with_file_extensions() {
        // SKIP: {
        assert!(!is_match("a.txt", "a/**/*.txt", None));
        assert!(is_match("a/x/y.txt", "a/**/*.txt", None));
        assert!(!is_match("a/x/y/z", "a/**/*.txt", None));
        assert!(!is_match("a.txt", "a/*.txt", None));
        assert!(is_match("a/b.txt", "a/*.txt", None));
        assert!(!is_match("a/x/y.txt", "a/*.txt", None));
        assert!(!is_match("a/x/y/z", "a/*.txt", None));
        assert!(is_match("a.txt", "a*.txt", None));
        assert!(!is_match("a/b.txt", "a*.txt", None));
        assert!(!is_match("a/x/y.txt", "a*.txt", None));
        assert!(!is_match("a/x/y/z", "a*.txt", None));
        assert!(is_match("a.txt", "*.txt", None));
        assert!(!is_match("a/b.txt", "*.txt", None));
        assert!(!is_match("a/x/y.txt", "*.txt", None));
        assert!(!is_match("a/x/y/z", "*.txt", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_when_globstars_are_not_exclusive_in_a_path_segment() {
        // SKIP: {
        assert!(!is_match("foo/baz/bar", "foo**bar", None));
        assert!(is_match("foobazbar", "foo**bar", None));
        // SKIP: }
    }

    #[test]
    fn should_match_slashes_when_defined_in_braces() {
        // SKIP: {
        assert!(is_match("foo", "foo{,/**}", None));
        // SKIP: }
    }

    #[test]
    fn should_correctly_match_slashes() {
        // SKIP: {
        assert!(!is_match("a/b", "a*", None));
        assert!(!is_match("a/a/bb", "a/**/b", None));
        assert!(!is_match("a/bb", "a/**/b", None));
        assert!(!is_match("foo", "*/**", None));
        assert!(!is_match("foo/bar", "**/", None));
        assert!(!is_match("foo/bar", "**/*/", None));
        assert!(!is_match("foo/bar", "*/*/", None));
        // SKIP: isMatch with options object
        assert!(is_match("/home/foo/..", "**/..", None));
        assert!(is_match("a", "**/a", None));
        assert!(is_match("a/a", "**", None));
        assert!(is_match("a/a", "a/**", None));
        assert!(is_match("a/", "a/**", None));
        assert!(is_match("a", "a/**", None));
        assert!(!is_match("a/a", "**/", None));
        assert!(is_match("a", "**/a/**", None));
        assert!(is_match("a", "a/**", None));
        assert!(!is_match("a/a", "**/", None));
        assert!(is_match("a/a", "*/**/a", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("foo/", "*/**", None));
        assert!(is_match("foo/bar", "**/*", None));
        assert!(is_match("foo/bar", "*/*", None));
        assert!(is_match("foo/bar", "*/**", None));
        assert!(is_match("foo/bar/", "**/", None));
        assert!(is_match("foo/bar/", "**/*", None));
        assert!(is_match("foo/bar/", "**/*/", None));
        assert!(is_match("foo/bar/", "*/**", None));
        assert!(is_match("foo/bar/", "*/*/", None));
        assert!(!is_match("bar/baz/foo", "*/foo", None));
        assert!(!is_match("deep/foo/bar", "**/bar/*", None));
        assert!(!is_match("deep/foo/bar/baz/x", "*/bar/**", None));
        assert!(!is_match("ef", "/*", None));
        assert!(!is_match("foo/bar", "foo?bar", None));
        assert!(!is_match("foo/bar/baz", "**/bar*", None));
        assert!(!is_match("foo/bar/baz", "**/bar**", None));
        assert!(!is_match("foo/baz/bar", "foo**bar", None));
        assert!(!is_match("foo/baz/bar", "foo*bar", None));
        assert!(is_match("foo", "foo/**", None));
        assert!(is_match("/ab", "/*", None));
        assert!(is_match("/cd", "/*", None));
        assert!(is_match("/ef", "/*", None));
        assert!(is_match("a/b/j/c/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/j/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("bar/baz/foo", "**/foo", None));
        assert!(is_match("deep/foo/bar/baz", "**/bar/*", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/**", None));
        assert!(is_match("deep/foo/bar/baz/x", "**/bar/*/*", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar/baz/x", "*/bar/**", None));
        assert!(is_match("foo/baz/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/baz/bar", "foo/**/bar", None));
        assert!(is_match("XXX/foo", "**/foo", None));
        // SKIP: }
    }

    #[test]
    fn should_ignore_leading_when_defined_on_pattern() {
        // SKIP: {
        assert!(is_match("ab", "./*", None));
        assert!(!is_match("ab", "./*/", None));
        assert!(is_match("ab/", "./*/", None));
        // SKIP: }
    }

    #[test]
    fn should_optionally_match_trailing_slashes_with_braces() {
        // SKIP: {
        assert!(is_match("foo", "**/*", None));
        assert!(is_match("foo", "**/*{,/}", None));
        assert!(is_match("foo/", "**/*{,/}", None));
        assert!(is_match("foo/bar", "**/*{,/}", None));
        assert!(is_match("foo/bar/", "**/*{,/}", None));
        // SKIP: }
    }

}

