use rust_picomatch::*;

mod issue_related_tests {
    use super::*;

    #[test]
    fn should_match_with_braces_see_picomatch_issues_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(!is_match("directory/.test.txt", "{file.txt,directory/**/*}", None));
        assert!(is_match("directory/test.txt", "{file.txt,directory/**/*}", None));
        // SKIP: }
    }

    #[test]
    fn should_match_Japanese_characters_see_micromatch_issues_127() {
        // SKIP: {
        assert!(is_match("フォルダ/aaa.js", "フ*/**/*", None));
        assert!(is_match("フォルダ/aaa.js", "フォ*/**/*", None));
        assert!(is_match("フォルダ/aaa.js", "フォル*/**/*", None));
        assert!(is_match("フォルダ/aaa.js", "フ*ル*/**/*", None));
        assert!(is_match("フォルダ/aaa.js", "フォルダ/**/*", None));
        // SKIP: }
    }

    #[test]
    fn micromatch_issue_15() {
        // SKIP: {
        assert!(is_match("a/b-c/d/e/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("z.js", "z*", None));
        assert!(is_match("z.js", "**/z*", None));
        assert!(is_match("z.js", "**/z*.js", None));
        assert!(is_match("z.js", "**/*.js", None));
        assert!(is_match("foo", "**/foo", None));
        // SKIP: }
    }

    #[test]
    fn micromatch_issue_23() {
        // SKIP: {
        assert!(!is_match("zzjs", "z*.js", None));
        assert!(!is_match("zzjs", "*z.js", None));
        // SKIP: }
    }

    #[test]
    fn micromatch_issue_24() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/", "a/b/**/f", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d/", "**", None));
        assert!(is_match("a/b/c/d/", "**/**", None));
        assert!(is_match("a/b/c/d/", "**/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**/", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/*.*", None));
        assert!(is_match("a/b/c/d/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/g/e.f", "a/b/**/d/**/*.*", None));
        // SKIP: }
    }

    #[test]
    fn micromatch_issue_58_only_match_nested_dirs_when_is_the_only_thing_in_a_segment() {
        // SKIP: {
        assert!(!is_match("a/b/c", "a/b**", None));
        assert!(!is_match("a/c/b", "a/**b", None));
        // SKIP: }
    }

    #[test]
    fn micromatch_issue_79() {
        // SKIP: {
        assert!(is_match("a/foo.js", "**/foo.js", None));
        assert!(is_match("foo.js", "**/foo.js", None));
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

