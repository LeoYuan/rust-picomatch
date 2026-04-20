use rust_picomatch::*;

mod dotfiles {
    use super::*;

    #[test]
    fn should_not_match_dotfiles_by_default() {
        // SKIP: {
        assert_eq!(match_list(&[".dotfile"], "*", None), Vec::<&str>::new());
        assert_eq!(match_list(&[".dotfile"], "**", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/b/c/.dotfile.md"], "*.md", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/b", "a/.b", ".a/b", ".a/.b"], "**", None), &["a/b"]);
        assert_eq!(match_list(&["a/b/c/.dotfile"], "*.*", None), Vec::<&str>::new());
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_a_leading_dot_is_defined_in_the_path() {
        // SKIP: {
        assert_eq!(match_list(&["a/b/c/.dotfile.md"], "**/.*", None), &["a/b/c/.dotfile.md"]);
        assert_eq!(match_list(&["a/b/c/.dotfile.md"], "**/.*.md", None), &["a/b/c/.dotfile.md"]);
        // SKIP: }
    }

    #[test]
    fn should_use_negation_patterns_on_dotfiles() {
        // SKIP: {
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!.*", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!.b", None), &[".a", "c", "c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_there_is_a_leading_dot() {
        // SKIP: {
        // SKIP: const opts = { dot: true };
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with options object
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_there_is_not_a_leading_dot() {
        // SKIP: {
        // SKIP: const opts = { dot: true };
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: }
    }

    #[test]
    fn should_use_negation_patterns_on_dotfiles_1() {
        // SKIP: {
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!.*", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!(.*)", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!(.*)*", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!*.*", None), &[".a", ".b", "c"]);
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_options_dot_is_true() {
        // SKIP: {
        // SKIP: const fixtures = ['a/./b', 'a/../b', 'a/c/b', 'a/.d/b'];
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_options_dot_is_true_1() {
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
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_options_dot_is_false() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_dot_is_not_defined_and_a_dot_is_not_in_the_glob_pattern() {
        // SKIP: {
        assert!(!is_match("a/b/.dot", "**/*dot", None));
        assert!(!is_match("a/b/.dot", "**/?dot", None));
        // SKIP: }
    }

    #[test]
    fn micromatch_issue_63_dots() {
        // SKIP: {
        assert!(!is_match("/aaa/.git/foo", "/aaa/**/*", None));
        assert!(!is_match("/aaa/bbb/.git", "/aaa/bbb/*", None));
        assert!(!is_match("/aaa/bbb/.git", "/aaa/bbb/**", None));
        assert!(!is_match("/aaa/bbb/ccc/.git", "/aaa/bbb/**", None));
        assert!(!is_match("aaa/bbb/.git", "aaa/bbb/**", None));
        assert!(is_match("/aaa/bbb/", "/aaa/bbb/**", None));
        assert!(is_match("/aaa/bbb/foo", "/aaa/bbb/**", None));
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_with_single_stars_by_default() {
        // SKIP: {
        assert!(is_match("foo", "*", None));
        assert!(is_match("foo/bar", "*/*", None));
        assert!(!is_match(".foo", "*", None));
        assert!(!is_match(".foo/bar", "*/*", None));
        assert!(!is_match(".foo/.bar", "*/*", None));
        assert!(!is_match("foo/.bar", "*/*", None));
        assert!(!is_match("foo/.bar/baz", "*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_work_with_dots_in_the_path() {
        // SKIP: {
        assert!(is_match("../test.js", "../*.js", None));
        // SKIP: isMatch with options object
        assert!(!is_match("../.test.js", "../*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_with_globstar_by_default() {
        // SKIP: {
        assert!(!is_match(".foo", "**/**", None));
        assert!(!is_match(".foo", "**", None));
        assert!(!is_match(".foo", "**/*", None));
        assert!(!is_match("bar/.foo", "**/*", None));
        assert!(!is_match(".bar", "**/*", None));
        assert!(!is_match("foo/.bar", "**/*", None));
        assert!(!is_match("foo/.bar", "**/*a*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_a_leading_dot_is_in_the_pattern() {
        // SKIP: {
        assert!(!is_match("foo", "**/.*a*", None));
        assert!(is_match(".bar", "**/.*a*", None));
        assert!(is_match("foo/.bar", "**/.*a*", None));
        assert!(is_match(".foo", "**/.*", None));
        assert!(!is_match("foo", ".*a*", None));
        assert!(is_match(".bar", ".*a*", None));
        assert!(!is_match("bar", ".*a*", None));
        assert!(!is_match("foo", ".b*", None));
        assert!(is_match(".bar", ".b*", None));
        assert!(!is_match("bar", ".b*", None));
        assert!(!is_match("foo", ".*r", None));
        assert!(is_match(".bar", ".*r", None));
        assert!(!is_match("bar", ".*r", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_a_dot_when_the_dot_is_not_explicitly_defined() {
        // SKIP: {
        assert!(!is_match(".dot", "**/*dot", None));
        assert!(!is_match(".dot", "**/?dot", None));
        assert!(!is_match(".dot", "*/*dot", None));
        assert!(!is_match(".dot", "*/?dot", None));
        assert!(!is_match(".dot", "*dot", None));
        assert!(!is_match(".dot", "/*dot", None));
        assert!(!is_match(".dot", "/?dot", None));
        assert!(!is_match("/.dot", "**/*dot", None));
        assert!(!is_match("/.dot", "**/?dot", None));
        assert!(!is_match("/.dot", "*/*dot", None));
        assert!(!is_match("/.dot", "*/?dot", None));
        assert!(!is_match("/.dot", "/*dot", None));
        assert!(!is_match("/.dot", "/?dot", None));
        assert!(!is_match("abc/.dot", "*/*dot", None));
        assert!(!is_match("abc/.dot", "*/?dot", None));
        assert!(!is_match("abc/.dot", "abc/*dot", None));
        assert!(!is_match("abc/abc/.dot", "**/*dot", None));
        assert!(!is_match("abc/abc/.dot", "**/?dot", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_leading_dots_with_question_marks() {
        // SKIP: {
        assert!(!is_match(".dot", "?dot", None));
        assert!(!is_match("/.dot", "/?dot", None));
        assert!(!is_match("abc/.dot", "abc/?dot", None));
        // SKIP: }
    }

    #[test]
    fn should_match_double_dots_when_defined_in_pattern() {
        // SKIP: {
        assert!(!is_match("../../b", "**/../*", None));
        assert!(!is_match("../../b", "*/../*", None));
        assert!(!is_match("../../b", "../*", None));
        assert!(!is_match("../abc", "*/../*", None));
        assert!(!is_match("../abc", "*/../*", None));
        assert!(!is_match("../c/d", "**/../*", None));
        assert!(!is_match("../c/d", "*/../*", None));
        assert!(!is_match("../c/d", "../*", None));
        assert!(!is_match("abc", "**/../*", None));
        assert!(!is_match("abc", "*/../*", None));
        assert!(!is_match("abc", "../*", None));
        assert!(!is_match("abc/../abc", "../*", None));
        assert!(!is_match("abc/../abc", "../*", None));
        assert!(!is_match("abc/../", "**/../*", None));
        assert!(is_match("..", "..", None));
        assert!(is_match("../b", "../*", None));
        assert!(is_match("../../b", "../../*", None));
        assert!(is_match("../../..", "../../..", None));
        assert!(is_match("../abc", "**/../*", None));
        assert!(is_match("../abc", "../*", None));
        assert!(is_match("abc/../abc", "**/../*", None));
        assert!(is_match("abc/../abc", "*/../*", None));
        assert!(is_match("abc/../abc", "**/../*", None));
        assert!(is_match("abc/../abc", "*/../*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_leading_dots_in_root_path_when_glob_is_prefixed_with() {
        // SKIP: {
        assert!(!is_match(".abc/.abc", "**/.abc/**", None));
        assert!(is_match(".abc", "**/.abc/**", None));
        assert!(is_match(".abc/", "**/.abc/**", None));
        assert!(is_match(".abc/abc", "**/.abc/**", None));
        assert!(is_match(".abc/abc/b", "**/.abc/**", None));
        assert!(is_match("abc/.abc/b", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc", "**/.abc", None));
        assert!(is_match("abc/abc/.abc", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/abc", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/c/d", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/c/d/e", "**/.abc/**", None));
        // SKIP: }
    }

    #[test]
    fn should_match_a_dot_when_the_dot_is_explicitly_defined() {
        // SKIP: {
        assert!(is_match("/.dot", "**/.dot*", None));
        assert!(is_match("aaa/bbb/.dot", "**/.dot*", None));
        assert!(is_match("aaa/.dot", "*/.dot*", None));
        assert!(is_match(".aaa.bbb", ".*.*", None));
        assert!(is_match(".aaa.bbb", ".*.*", None));
        // SKIP: isMatch with options object
        assert!(!is_match(".aaa.bbb", ".*.*/", None));
        assert!(is_match(".aaa.bbb/", ".*.*/", None));
        assert!(is_match(".aaa.bbb/", ".*.*{,/}", None));
        assert!(is_match(".aaa.bbb", ".*.bbb", None));
        assert!(is_match(".dotfile.js", ".*.js", None));
        assert!(is_match(".dot", ".*ot", None));
        assert!(is_match(".dot.bbb.ccc", ".*ot.*.*", None));
        assert!(is_match(".dot", ".d?t", None));
        assert!(is_match(".dot", ".dot*", None));
        assert!(is_match("/.dot", "/.dot*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dots_defined_in_brackets() {
        // SKIP: {
        assert!(is_match("/.dot", "**/.[d]ot", None));
        assert!(is_match("aaa/.dot", "**/.[d]ot", None));
        assert!(is_match("aaa/bbb/.dot", "**/.[d]ot", None));
        assert!(is_match("aaa/.dot", "*/.[d]ot", None));
        assert!(is_match(".dot", ".[d]ot", None));
        assert!(is_match(".dot", ".[d]ot", None));
        assert!(is_match("/.dot", "/.[d]ot", None));
        // SKIP: }
    }

}

mod normal {
    use super::*;

    #[test]
    fn should_not_match_dotfiles_by_default() {
        // SKIP: {
        assert_eq!(match_list(&[".dotfile"], "*", None), Vec::<&str>::new());
        assert_eq!(match_list(&[".dotfile"], "**", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/b/c/.dotfile.md"], "*.md", None), Vec::<&str>::new());
        assert_eq!(match_list(&["a/b", "a/.b", ".a/b", ".a/.b"], "**", None), &["a/b"]);
        assert_eq!(match_list(&["a/b/c/.dotfile"], "*.*", None), Vec::<&str>::new());
        // SKIP: }
    }

}

mod leading_dot {
    use super::*;

    #[test]
    fn should_match_dotfiles_when_a_leading_dot_is_defined_in_the_path() {
        // SKIP: {
        assert_eq!(match_list(&["a/b/c/.dotfile.md"], "**/.*", None), &["a/b/c/.dotfile.md"]);
        assert_eq!(match_list(&["a/b/c/.dotfile.md"], "**/.*.md", None), &["a/b/c/.dotfile.md"]);
        // SKIP: }
    }

    #[test]
    fn should_use_negation_patterns_on_dotfiles() {
        // SKIP: {
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!.*", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!.b", None), &[".a", "c", "c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_there_is_a_leading_dot() {
        // SKIP: {
        // SKIP: const opts = { dot: true };
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with options object
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_there_is_not_a_leading_dot() {
        // SKIP: {
        // SKIP: const opts = { dot: true };
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: }
    }

    #[test]
    fn should_use_negation_patterns_on_dotfiles_1() {
        // SKIP: {
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!.*", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!(.*)", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!(.*)*", None), &["c", "c.md"]);
        assert_eq!(match_list(&[".a", ".b", "c", "c.md"], "!*.*", None), &[".a", ".b", "c"]);
        // SKIP: }
    }

}

mod options_dot {
    use super::*;

    #[test]
    fn should_match_dotfiles_when_options_dot_is_true() {
        // SKIP: {
        // SKIP: const fixtures = ['a/./b', 'a/../b', 'a/c/b', 'a/.d/b'];
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_options_dot_is_true_1() {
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
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_options_dot_is_false() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_dot_is_not_defined_and_a_dot_is_not_in_the_glob_pattern() {
        // SKIP: {
        assert!(!is_match("a/b/.dot", "**/*dot", None));
        assert!(!is_match("a/b/.dot", "**/?dot", None));
        // SKIP: }
    }

}

mod valid_dotfiles {
    use super::*;

    #[test]
    fn micromatch_issue_63_dots() {
        // SKIP: {
        assert!(!is_match("/aaa/.git/foo", "/aaa/**/*", None));
        assert!(!is_match("/aaa/bbb/.git", "/aaa/bbb/*", None));
        assert!(!is_match("/aaa/bbb/.git", "/aaa/bbb/**", None));
        assert!(!is_match("/aaa/bbb/ccc/.git", "/aaa/bbb/**", None));
        assert!(!is_match("aaa/bbb/.git", "aaa/bbb/**", None));
        assert!(is_match("/aaa/bbb/", "/aaa/bbb/**", None));
        assert!(is_match("/aaa/bbb/foo", "/aaa/bbb/**", None));
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_with_single_stars_by_default() {
        // SKIP: {
        assert!(is_match("foo", "*", None));
        assert!(is_match("foo/bar", "*/*", None));
        assert!(!is_match(".foo", "*", None));
        assert!(!is_match(".foo/bar", "*/*", None));
        assert!(!is_match(".foo/.bar", "*/*", None));
        assert!(!is_match("foo/.bar", "*/*", None));
        assert!(!is_match("foo/.bar/baz", "*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn should_work_with_dots_in_the_path() {
        // SKIP: {
        assert!(is_match("../test.js", "../*.js", None));
        // SKIP: isMatch with options object
        assert!(!is_match("../.test.js", "../*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_with_globstar_by_default() {
        // SKIP: {
        assert!(!is_match(".foo", "**/**", None));
        assert!(!is_match(".foo", "**", None));
        assert!(!is_match(".foo", "**/*", None));
        assert!(!is_match("bar/.foo", "**/*", None));
        assert!(!is_match(".bar", "**/*", None));
        assert!(!is_match("foo/.bar", "**/*", None));
        assert!(!is_match("foo/.bar", "**/*a*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_a_leading_dot_is_in_the_pattern() {
        // SKIP: {
        assert!(!is_match("foo", "**/.*a*", None));
        assert!(is_match(".bar", "**/.*a*", None));
        assert!(is_match("foo/.bar", "**/.*a*", None));
        assert!(is_match(".foo", "**/.*", None));
        assert!(!is_match("foo", ".*a*", None));
        assert!(is_match(".bar", ".*a*", None));
        assert!(!is_match("bar", ".*a*", None));
        assert!(!is_match("foo", ".b*", None));
        assert!(is_match(".bar", ".b*", None));
        assert!(!is_match("bar", ".b*", None));
        assert!(!is_match("foo", ".*r", None));
        assert!(is_match(".bar", ".*r", None));
        assert!(!is_match("bar", ".*r", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_a_dot_when_the_dot_is_not_explicitly_defined() {
        // SKIP: {
        assert!(!is_match(".dot", "**/*dot", None));
        assert!(!is_match(".dot", "**/?dot", None));
        assert!(!is_match(".dot", "*/*dot", None));
        assert!(!is_match(".dot", "*/?dot", None));
        assert!(!is_match(".dot", "*dot", None));
        assert!(!is_match(".dot", "/*dot", None));
        assert!(!is_match(".dot", "/?dot", None));
        assert!(!is_match("/.dot", "**/*dot", None));
        assert!(!is_match("/.dot", "**/?dot", None));
        assert!(!is_match("/.dot", "*/*dot", None));
        assert!(!is_match("/.dot", "*/?dot", None));
        assert!(!is_match("/.dot", "/*dot", None));
        assert!(!is_match("/.dot", "/?dot", None));
        assert!(!is_match("abc/.dot", "*/*dot", None));
        assert!(!is_match("abc/.dot", "*/?dot", None));
        assert!(!is_match("abc/.dot", "abc/*dot", None));
        assert!(!is_match("abc/abc/.dot", "**/*dot", None));
        assert!(!is_match("abc/abc/.dot", "**/?dot", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_leading_dots_with_question_marks() {
        // SKIP: {
        assert!(!is_match(".dot", "?dot", None));
        assert!(!is_match("/.dot", "/?dot", None));
        assert!(!is_match("abc/.dot", "abc/?dot", None));
        // SKIP: }
    }

    #[test]
    fn should_match_double_dots_when_defined_in_pattern() {
        // SKIP: {
        assert!(!is_match("../../b", "**/../*", None));
        assert!(!is_match("../../b", "*/../*", None));
        assert!(!is_match("../../b", "../*", None));
        assert!(!is_match("../abc", "*/../*", None));
        assert!(!is_match("../abc", "*/../*", None));
        assert!(!is_match("../c/d", "**/../*", None));
        assert!(!is_match("../c/d", "*/../*", None));
        assert!(!is_match("../c/d", "../*", None));
        assert!(!is_match("abc", "**/../*", None));
        assert!(!is_match("abc", "*/../*", None));
        assert!(!is_match("abc", "../*", None));
        assert!(!is_match("abc/../abc", "../*", None));
        assert!(!is_match("abc/../abc", "../*", None));
        assert!(!is_match("abc/../", "**/../*", None));
        assert!(is_match("..", "..", None));
        assert!(is_match("../b", "../*", None));
        assert!(is_match("../../b", "../../*", None));
        assert!(is_match("../../..", "../../..", None));
        assert!(is_match("../abc", "**/../*", None));
        assert!(is_match("../abc", "../*", None));
        assert!(is_match("abc/../abc", "**/../*", None));
        assert!(is_match("abc/../abc", "*/../*", None));
        assert!(is_match("abc/../abc", "**/../*", None));
        assert!(is_match("abc/../abc", "*/../*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_leading_dots_in_root_path_when_glob_is_prefixed_with() {
        // SKIP: {
        assert!(!is_match(".abc/.abc", "**/.abc/**", None));
        assert!(is_match(".abc", "**/.abc/**", None));
        assert!(is_match(".abc/", "**/.abc/**", None));
        assert!(is_match(".abc/abc", "**/.abc/**", None));
        assert!(is_match(".abc/abc/b", "**/.abc/**", None));
        assert!(is_match("abc/.abc/b", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc", "**/.abc", None));
        assert!(is_match("abc/abc/.abc", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/abc", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/c/d", "**/.abc/**", None));
        assert!(is_match("abc/abc/.abc/c/d/e", "**/.abc/**", None));
        // SKIP: }
    }

    #[test]
    fn should_match_a_dot_when_the_dot_is_explicitly_defined() {
        // SKIP: {
        assert!(is_match("/.dot", "**/.dot*", None));
        assert!(is_match("aaa/bbb/.dot", "**/.dot*", None));
        assert!(is_match("aaa/.dot", "*/.dot*", None));
        assert!(is_match(".aaa.bbb", ".*.*", None));
        assert!(is_match(".aaa.bbb", ".*.*", None));
        // SKIP: isMatch with options object
        assert!(!is_match(".aaa.bbb", ".*.*/", None));
        assert!(is_match(".aaa.bbb/", ".*.*/", None));
        assert!(is_match(".aaa.bbb/", ".*.*{,/}", None));
        assert!(is_match(".aaa.bbb", ".*.bbb", None));
        assert!(is_match(".dotfile.js", ".*.js", None));
        assert!(is_match(".dot", ".*ot", None));
        assert!(is_match(".dot.bbb.ccc", ".*ot.*.*", None));
        assert!(is_match(".dot", ".d?t", None));
        assert!(is_match(".dot", ".dot*", None));
        assert!(is_match("/.dot", "/.dot*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dots_defined_in_brackets() {
        // SKIP: {
        assert!(is_match("/.dot", "**/.[d]ot", None));
        assert!(is_match("aaa/.dot", "**/.[d]ot", None));
        assert!(is_match("aaa/bbb/.dot", "**/.[d]ot", None));
        assert!(is_match("aaa/.dot", "*/.[d]ot", None));
        assert!(is_match(".dot", ".[d]ot", None));
        assert!(is_match(".dot", ".[d]ot", None));
        assert!(is_match("/.dot", "/.[d]ot", None));
        // SKIP: }
    }

}

