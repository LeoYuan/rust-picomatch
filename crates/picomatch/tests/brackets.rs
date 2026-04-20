use rust_picomatch::*;

mod brackets {
    use super::*;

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
    fn should_match_slashes_defined_in_brackets() {
        // SKIP: {
        assert!(is_match("foo/bar", "foo[/]bar", None));
        assert!(is_match("foo/bar/", "foo[/]bar[/]", None));
        assert!(is_match("foo/bar/baz", "foo[/]bar[/]baz", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_following_brackets() {
        // SKIP: {
        assert!(!is_match("a/b", "[a]*", None));
        // SKIP: }
    }

}

mod trailing_stars {
    use super::*;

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
    fn should_match_slashes_defined_in_brackets() {
        // SKIP: {
        assert!(is_match("foo/bar", "foo[/]bar", None));
        assert!(is_match("foo/bar/", "foo[/]bar[/]", None));
        assert!(is_match("foo/bar/baz", "foo[/]bar[/]baz", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_following_brackets() {
        // SKIP: {
        assert!(!is_match("a/b", "[a]*", None));
        // SKIP: }
    }

}

