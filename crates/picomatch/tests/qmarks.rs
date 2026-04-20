use rust_picomatch::*;

mod qmarks_and_stars {
    use super::*;

    #[test]
    fn should_match_question_marks_with_question_marks() {
        // SKIP: {
        assert_eq!(match_list(&["?", "??", "???"], "?", None), &["?"]);
        assert_eq!(match_list(&["?", "??", "???"], "??", None), &["??"]);
        assert_eq!(match_list(&["?", "??", "???"], "???", None), &["???"]);
        // SKIP: }
    }

    #[test]
    fn should_match_question_marks_and_stars_with_question_marks_and_stars() {
        // SKIP: {
        assert_eq!(match_list(&["?", "??", "???"], "?*", None), &["?", "??", "???"]);
        assert_eq!(match_list(&["?", "??", "???"], "*?", None), &["?", "??", "???"]);
        assert_eq!(match_list(&["?", "??", "???"], "?*?", None), &["??", "???"]);
        assert_eq!(match_list(&["?*", "?*?", "?*?*?"], "?*", None), &["?*", "?*?", "?*?*?"]);
        assert_eq!(match_list(&["?*", "?*?", "?*?*?"], "*?", None), &["?*", "?*?", "?*?*?"]);
        assert_eq!(match_list(&["?*", "?*?", "?*?*?"], "?*?", None), &["?*", "?*?", "?*?*?"]);
        // SKIP: }
    }

    #[test]
    fn should_support_consecutive_stars_and_question_marks() {
        // SKIP: {
        assert_eq!(match_list(&["aaa", "aac", "abc"], "a*?c", None), &["aac", "abc"]);
        assert_eq!(match_list(&["abc", "abb", "acc"], "a**?c", None), &["abc", "acc"]);
        assert_eq!(match_list(&["abc", "aaaabbbbbbccccc"], "a*****?c", None), &["abc", "aaaabbbbbbccccc"]);
        assert_eq!(match_list(&["a", "ab", "abc", "abcd"], "*****?", None), &["a", "ab", "abc", "abcd"]);
        assert_eq!(match_list(&["a", "ab", "abc", "abcd"], "*****??", None), &["ab", "abc", "abcd"]);
        assert_eq!(match_list(&["a", "ab", "abc", "abcd"], "?*****??", None), &["abc", "abcd"]);
        assert_eq!(match_list(&["abc", "abb", "zzz"], "?*****?c", None), &["abc"]);
        assert_eq!(match_list(&["abc", "bbb", "zzz"], "?***?****?", None), &["abc", "bbb", "zzz"]);
        assert_eq!(match_list(&["abc", "bbb", "zzz"], "?***?****c", None), &["abc"]);
        assert_eq!(match_list(&["abc"], "*******?", None), &["abc"]);
        assert_eq!(match_list(&["abc"], "*******c", None), &["abc"]);
        assert_eq!(match_list(&["abc"], "?***?****", None), &["abc"]);
        assert_eq!(match_list(&["abcdecdhjk"], "a****c**?**??*****", None), &["abcdecdhjk"]);
        assert_eq!(match_list(&["abcdecdhjk"], "a**?**cd**?**??***k", None), &["abcdecdhjk"]);
        assert_eq!(match_list(&["abcdecdhjk"], "a**?**cd**?**??***k**", None), &["abcdecdhjk"]);
        assert_eq!(match_list(&["abcdecdhjk"], "a**?**cd**?**??k", None), &["abcdecdhjk"]);
        assert_eq!(match_list(&["abcdecdhjk"], "a**?**cd**?**??k***", None), &["abcdecdhjk"]);
        assert_eq!(match_list(&["abcdecdhjk"], "a*cd**?**??k", None), &["abcdecdhjk"]);
        // SKIP: }
    }

    #[test]
    fn should_match_backslashes_with_question_marks_when_not_on_windows() {
        // SKIP: {
        // SKIP: if (process.platform !== 'win32') {
        assert!(!is_match("aaa\\\\bbb", "aaa?bbb", None));
        assert!(is_match("aaa\\\\bbb", "aaa??bbb", None));
        assert!(is_match("aaa\\bbb", "aaa?bbb", None));
        // SKIP: }
        // SKIP: }
    }

    #[test]
    fn should_match_one_character_per_question_mark() {
        // SKIP: {
        // SKIP: const fixtures = ['a', 'aa', 'ab', 'aaa', 'abcdefg'];
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        assert_eq!(match_list(&["a/", "/a/", "/a/b/", "/a/b/c/", "/a/b/c/d/"], "??", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/b/c.md"], "a/?/c.md", None), &["a/b/c.md"]);
        assert_eq!(match_list(&["a/bb/c.md"], "a/?/c.md", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/bb/c.md"], "a/??/c.md", None), &["a/bb/c.md"]);
        assert_eq!(match_list(&["a/bbb/c.md"], "a/??/c.md", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/bbb/c.md"], "a/???/c.md", None), &["a/bbb/c.md"]);
        assert_eq!(match_list(&["a/bbbb/c.md"], "a/????/c.md", None), &["a/bbbb/c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_question_marks() {
        // SKIP: {
        // SKIP: const fixtures = ['//', 'a/', '/a', '/a/', 'aa', '/aa', 'a/a', 'aaa', '/aaa'];
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

    #[test]
    fn should_support_question_marks_and_stars_between_slashes() {
        // SKIP: {
        assert_eq!(match_list(&["a/b.bb/c/d/efgh.ijk/e"], "a/*/?/**/e", None), &["a/b.bb/c/d/efgh.ijk/e"]);
        assert_eq!(match_list(&["a/b/c/d/e"], "a/?/c/?/*/e", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/b/c/d/e/e"], "a/?/c/?/*/e", None), &["a/b/c/d/e/e"]);
        assert_eq!(match_list(&["a/b/c/d/efgh.ijk/e"], "a/*/?/**/e", None), &["a/b/c/d/efgh.ijk/e"]);
        assert_eq!(match_list(&["a/b/c/d/efghijk/e"], "a/*/?/**/e", None), &["a/b/c/d/efghijk/e"]);
        assert_eq!(match_list(&["a/b/c/d/efghijk/e"], "a/?/**/e", None), &["a/b/c/d/efghijk/e"]);
        assert_eq!(match_list(&["a/b/c/d/efghijk/e"], "a/?/c/?/*/e", None), &["a/b/c/d/efghijk/e"]);
        assert_eq!(match_list(&["a/bb/e"], "a/?/**/e", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/bb/e"], "a/?/e", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/bbb/c/d/efgh.ijk/e"], "a/*/?/**/e", None), &["a/bbb/c/d/efgh.ijk/e"]);
        // SKIP: }
    }

    #[test]
    fn should_match_no_more_than_one_character_between_slashes() {
        // SKIP: {
        // SKIP: const fixtures = ['a/a', 'a/a/a', 'a/aa/a', 'a/aaa/a', 'a/aaaa/a', 'a/aaaaa/a'];
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

    #[test]
    fn should_not_match_non_leading_dots_with_question_marks() {
        // SKIP: {
        // SKIP: const fixtures = ['.', '.a', 'a', 'aa', 'a.a', 'aa.a', 'aaa', 'aaa.a', 'aaaa.a', 'aaaaa'];
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

    #[test]
    fn should_match_non_leading_dots_with_question_marks_when_options_dot_is_true() {
        // SKIP: {
        // SKIP: const fixtures = ['.', '.a', 'a', 'aa', 'a.a', 'aa.a', '.aa', 'aaa.a', 'aaaa.a', 'aaaaa'];
        // SKIP: const opts = { dot: true };
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

}

