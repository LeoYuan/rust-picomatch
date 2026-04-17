use rust_picomatch::*;

mod non_globs {
    use super::*;

    #[test]
    fn should_match_non_globs() {
        // SKIP: {
        assert!(!is_match("/ab", "/a", None));
        assert!(!is_match("a/a", "a/b", None));
        assert!(!is_match("a/a", "a/c", None));
        assert!(!is_match("a/b", "a/c", None));
        assert!(!is_match("a/c", "a/b", None));
        assert!(!is_match("aaa", "aa", None));
        assert!(!is_match("ab", "/a", None));
        assert!(!is_match("ab", "a", None));
        assert!(is_match("/a", "/a", None));
        assert!(is_match("/a/", "/a/", None));
        assert!(is_match("/a/a", "/a/a", None));
        assert!(is_match("/a/a/", "/a/a/", None));
        assert!(is_match("/a/a/a", "/a/a/a", None));
        assert!(is_match("/a/a/a/", "/a/a/a/", None));
        assert!(is_match("/a/a/a/a", "/a/a/a/a", None));
        assert!(is_match("/a/a/a/a/a", "/a/a/a/a/a", None));
        assert!(is_match("a", "a", None));
        assert!(is_match("a/", "a/", None));
        assert!(is_match("a/a", "a/a", None));
        assert!(is_match("a/a/", "a/a/", None));
        assert!(is_match("a/a/a", "a/a/a", None));
        assert!(is_match("a/a/a/", "a/a/a/", None));
        assert!(is_match("a/a/a/a", "a/a/a/a", None));
        assert!(is_match("a/a/a/a/a", "a/a/a/a/a", None));
        // SKIP: }
    }

    #[test]
    fn should_match_literal_dots() {
        // SKIP: {
        assert!(is_match(".", ".", None));
        assert!(is_match("..", "..", None));
        assert!(!is_match("...", "..", None));
        assert!(is_match("...", "...", None));
        assert!(is_match("....", "....", None));
        assert!(!is_match("....", "...", None));
        // SKIP: }
    }

    #[test]
    fn should_handle_escaped_characters_as_literals() {
        // SKIP: {
        assert!(!is_match("abc", "abc\\\\*", None));
        assert!(is_match("abc*", "abc\\\\*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_windows_paths() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

