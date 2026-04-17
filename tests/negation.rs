use rust_picomatch::*;

mod negation_patterns {
    use super::*;

    #[test]
    fn should_patterns_with_a_leading_as_negated_inverted_globs() {
        // SKIP: {
        assert!(!is_match("abc", "!*", None));
        assert!(!is_match("abc", "!abc", None));
        assert!(!is_match("bar.md", "*!.md", None));
        assert!(!is_match("bar.md", "foo!.md", None));
        assert!(!is_match("foo!.md", "\\\\!*!*.md", None));
        assert!(!is_match("foo!bar.md", "\\\\!*!*.md", None));
        assert!(is_match("!foo!.md", "*!*.md", None));
        assert!(is_match("!foo!.md", "\\\\!*!*.md", None));
        assert!(is_match("abc", "!*foo", None));
        assert!(is_match("abc", "!foo*", None));
        assert!(is_match("abc", "!xyz", None));
        assert!(is_match("ba!r.js", "*!*.*", None));
        assert!(is_match("bar.md", "*.md", None));
        assert!(is_match("foo!.md", "*!*.*", None));
        assert!(is_match("foo!.md", "*!*.md", None));
        assert!(is_match("foo!.md", "*!.md", None));
        assert!(is_match("foo!.md", "*.md", None));
        assert!(is_match("foo!.md", "foo!.md", None));
        assert!(is_match("foo!bar.md", "*!*.md", None));
        assert!(is_match("foobar.md", "*b*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_treat_non_leading_as_literal_characters() {
        // SKIP: {
        assert!(!is_match("a", "a!!b", None));
        assert!(!is_match("aa", "a!!b", None));
        assert!(!is_match("a/b", "a!!b", None));
        assert!(!is_match("a!b", "a!!b", None));
        assert!(is_match("a!!b", "a!!b", None));
        assert!(!is_match("a/!!/b", "a!!b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_in_globs_that_have_no_other_special_characters() {
        // SKIP: {
        assert!(!is_match("a/b", "!a/b", None));
        assert!(is_match("a", "!a/b", None));
        assert!(is_match("a.b", "!a/b", None));
        assert!(is_match("a/a", "!a/b", None));
        assert!(is_match("a/c", "!a/b", None));
        assert!(is_match("b/a", "!a/b", None));
        assert!(is_match("b/b", "!a/b", None));
        assert!(is_match("b/c", "!a/b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_leading_to_toggle_negation() {
        // SKIP: {
        assert!(!is_match("abc", "!abc", None));
        assert!(is_match("abc", "!!abc", None));
        assert!(!is_match("abc", "!!!abc", None));
        assert!(is_match("abc", "!!!!abc", None));
        assert!(!is_match("abc", "!!!!!abc", None));
        assert!(is_match("abc", "!!!!!!abc", None));
        assert!(!is_match("abc", "!!!!!!!abc", None));
        assert!(is_match("abc", "!!!!!!!!abc", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_after_leading() {
        // SKIP: {
        assert!(!is_match("abc", "!(abc)", None));
        assert!(is_match("abc", "!!(abc)", None));
        assert!(!is_match("abc", "!!!(abc)", None));
        assert!(is_match("abc", "!!!!(abc)", None));
        assert!(!is_match("abc", "!!!!!(abc)", None));
        assert!(is_match("abc", "!!!!!!(abc)", None));
        assert!(!is_match("abc", "!!!!!!!(abc)", None));
        assert!(is_match("abc", "!!!!!!!!(abc)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_with_globs() {
        // SKIP: {
        assert!(!is_match("a/a", "!(*/*)", None));
        assert!(!is_match("a/b", "!(*/*)", None));
        assert!(!is_match("a/c", "!(*/*)", None));
        assert!(!is_match("b/a", "!(*/*)", None));
        assert!(!is_match("b/b", "!(*/*)", None));
        assert!(!is_match("b/c", "!(*/*)", None));
        assert!(!is_match("a/b", "!(*/b)", None));
        assert!(!is_match("b/b", "!(*/b)", None));
        assert!(!is_match("a/b", "!(a/b)", None));
        assert!(!is_match("a", "!*", None));
        assert!(!is_match("a.b", "!*", None));
        assert!(!is_match("a/a", "!*/*", None));
        assert!(!is_match("a/b", "!*/*", None));
        assert!(!is_match("a/c", "!*/*", None));
        assert!(!is_match("b/a", "!*/*", None));
        assert!(!is_match("b/b", "!*/*", None));
        assert!(!is_match("b/c", "!*/*", None));
        assert!(!is_match("a/b", "!*/b", None));
        assert!(!is_match("b/b", "!*/b", None));
        assert!(!is_match("a/c", "!*/c", None));
        assert!(!is_match("a/c", "!*/c", None));
        assert!(!is_match("b/c", "!*/c", None));
        assert!(!is_match("b/c", "!*/c", None));
        assert!(!is_match("bar", "!*a*", None));
        assert!(!is_match("fab", "!*a*", None));
        assert!(!is_match("a/a", "!a/(*)", None));
        assert!(!is_match("a/b", "!a/(*)", None));
        assert!(!is_match("a/c", "!a/(*)", None));
        assert!(!is_match("a/b", "!a/(b)", None));
        assert!(!is_match("a/a", "!a/*", None));
        assert!(!is_match("a/b", "!a/*", None));
        assert!(!is_match("a/c", "!a/*", None));
        assert!(!is_match("fab", "!f*b", None));
        assert!(is_match("a", "!(*/*)", None));
        assert!(is_match("a.b", "!(*/*)", None));
        assert!(is_match("a", "!(*/b)", None));
        assert!(is_match("a.b", "!(*/b)", None));
        assert!(is_match("a/a", "!(*/b)", None));
        assert!(is_match("a/c", "!(*/b)", None));
        assert!(is_match("b/a", "!(*/b)", None));
        assert!(is_match("b/c", "!(*/b)", None));
        assert!(is_match("a", "!(a/b)", None));
        assert!(is_match("a.b", "!(a/b)", None));
        assert!(is_match("a/a", "!(a/b)", None));
        assert!(is_match("a/c", "!(a/b)", None));
        assert!(is_match("b/a", "!(a/b)", None));
        assert!(is_match("b/b", "!(a/b)", None));
        assert!(is_match("b/c", "!(a/b)", None));
        assert!(is_match("a/a", "!*", None));
        assert!(is_match("a/b", "!*", None));
        assert!(is_match("a/c", "!*", None));
        assert!(is_match("b/a", "!*", None));
        assert!(is_match("b/b", "!*", None));
        assert!(is_match("b/c", "!*", None));
        assert!(is_match("a", "!*/*", None));
        assert!(is_match("a.b", "!*/*", None));
        assert!(is_match("a", "!*/b", None));
        assert!(is_match("a.b", "!*/b", None));
        assert!(is_match("a/a", "!*/b", None));
        assert!(is_match("a/c", "!*/b", None));
        assert!(is_match("b/a", "!*/b", None));
        assert!(is_match("b/c", "!*/b", None));
        assert!(is_match("a", "!*/c", None));
        assert!(is_match("a.b", "!*/c", None));
        assert!(is_match("a/a", "!*/c", None));
        assert!(is_match("a/b", "!*/c", None));
        assert!(is_match("b/a", "!*/c", None));
        assert!(is_match("b/b", "!*/c", None));
        assert!(is_match("foo", "!*a*", None));
        assert!(is_match("a", "!a/(*)", None));
        assert!(is_match("a.b", "!a/(*)", None));
        assert!(is_match("b/a", "!a/(*)", None));
        assert!(is_match("b/b", "!a/(*)", None));
        assert!(is_match("b/c", "!a/(*)", None));
        assert!(is_match("a", "!a/(b)", None));
        assert!(is_match("a.b", "!a/(b)", None));
        assert!(is_match("a/a", "!a/(b)", None));
        assert!(is_match("a/c", "!a/(b)", None));
        assert!(is_match("b/a", "!a/(b)", None));
        assert!(is_match("b/b", "!a/(b)", None));
        assert!(is_match("b/c", "!a/(b)", None));
        assert!(is_match("a", "!a/*", None));
        assert!(is_match("a.b", "!a/*", None));
        assert!(is_match("b/a", "!a/*", None));
        assert!(is_match("b/b", "!a/*", None));
        assert!(is_match("b/c", "!a/*", None));
        assert!(is_match("bar", "!f*b", None));
        assert!(is_match("foo", "!f*b", None));
        // SKIP: }
    }

    #[test]
    fn should_negate_files_with_extensions() {
        // SKIP: {
        assert!(!is_match(".md", "!.md", None));
        assert!(is_match("a.js", "!**/*.md", None));
        assert!(!is_match("b.md", "!**/*.md", None));
        assert!(is_match("c.txt", "!**/*.md", None));
        assert!(is_match("a.js", "!*.md", None));
        assert!(!is_match("b.md", "!*.md", None));
        assert!(is_match("c.txt", "!*.md", None));
        assert!(!is_match("abc.md", "!*.md", None));
        assert!(is_match("abc.txt", "!*.md", None));
        assert!(!is_match("foo.md", "!*.md", None));
        assert!(is_match("foo.md", "!.md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negated_single_stars() {
        // SKIP: {
        assert!(is_match("a.js", "!*.md", None));
        assert!(is_match("b.txt", "!*.md", None));
        assert!(!is_match("c.md", "!*.md", None));
        assert!(!is_match("a/a/a.js", "!a/*/a.js", None));
        assert!(!is_match("a/b/a.js", "!a/*/a.js", None));
        assert!(!is_match("a/c/a.js", "!a/*/a.js", None));
        assert!(!is_match("a/a/a/a.js", "!a/*/*/a.js", None));
        assert!(is_match("b/a/b/a.js", "!a/*/*/a.js", None));
        assert!(is_match("c/a/c/a.js", "!a/*/*/a.js", None));
        assert!(!is_match("a/a.txt", "!a/a*.txt", None));
        assert!(is_match("a/b.txt", "!a/a*.txt", None));
        assert!(is_match("a/c.txt", "!a/a*.txt", None));
        assert!(!is_match("a.a.txt", "!a.a*.txt", None));
        assert!(is_match("a.b.txt", "!a.a*.txt", None));
        assert!(is_match("a.c.txt", "!a.a*.txt", None));
        assert!(!is_match("a/a.txt", "!a/*.txt", None));
        assert!(!is_match("a/b.txt", "!a/*.txt", None));
        assert!(!is_match("a/c.txt", "!a/*.txt", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negated_globstars_multiple_stars() {
        // SKIP: {
        assert!(is_match("a.js", "!*.md", None));
        assert!(is_match("b.txt", "!*.md", None));
        assert!(!is_match("c.md", "!*.md", None));
        assert!(!is_match("a/a/a.js", "!**/a.js", None));
        assert!(!is_match("a/b/a.js", "!**/a.js", None));
        assert!(!is_match("a/c/a.js", "!**/a.js", None));
        assert!(is_match("a/a/b.js", "!**/a.js", None));
        assert!(!is_match("a/a/a/a.js", "!a/**/a.js", None));
        assert!(is_match("b/a/b/a.js", "!a/**/a.js", None));
        assert!(is_match("c/a/c/a.js", "!a/**/a.js", None));
        assert!(is_match("a/b.js", "!**/*.md", None));
        assert!(is_match("a.js", "!**/*.md", None));
        assert!(!is_match("a/b.md", "!**/*.md", None));
        assert!(!is_match("a.md", "!**/*.md", None));
        assert!(!is_match("a/b.js", "**/*.md", None));
        assert!(!is_match("a.js", "**/*.md", None));
        assert!(is_match("a/b.md", "**/*.md", None));
        assert!(is_match("a.md", "**/*.md", None));
        assert!(is_match("a/b.js", "!**/*.md", None));
        assert!(is_match("a.js", "!**/*.md", None));
        assert!(!is_match("a/b.md", "!**/*.md", None));
        assert!(!is_match("a.md", "!**/*.md", None));
        assert!(is_match("a/b.js", "!*.md", None));
        assert!(is_match("a.js", "!*.md", None));
        assert!(is_match("a/b.md", "!*.md", None));
        assert!(!is_match("a.md", "!*.md", None));
        assert!(is_match("a.js", "!**/*.md", None));
        assert!(!is_match("b.md", "!**/*.md", None));
        assert!(is_match("c.txt", "!**/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_not_negate_when_inside_quoted_strings() {
        // SKIP: {
        assert!(!is_match("foo.md", "\"!*\".md", None));
        assert!(is_match("\"!*\".md", "\"!*\".md", None));
        assert!(is_match("!*.md", "\"!*\".md", None));
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(!is_match("foo.md", "\"**\".md", None));
        assert!(is_match("\"**\".md", "\"**\".md", None));
        assert!(is_match("**.md", "\"**\".md", None));
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_negate_dotfiles() {
        // SKIP: {
        assert!(!is_match(".dotfile.md", "!.*.md", None));
        assert!(is_match(".dotfile.md", "!*.md", None));
        assert!(is_match(".dotfile.txt", "!*.md", None));
        assert!(is_match(".dotfile.txt", "!*.md", None));
        assert!(is_match("a/b/.dotfile", "!*.md", None));
        assert!(!is_match(".gitignore", "!.gitignore", None));
        assert!(is_match("a", "!.gitignore", None));
        assert!(is_match("b", "!.gitignore", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_a_single_star() {
        // SKIP: {
        assert!(is_match("foo/bar.md", "!*.md", None));
        assert!(!is_match("foo.md", "!*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_nested_directories_with_globstars() {
        // SKIP: {
        assert!(!is_match("a", "!a/**", None));
        assert!(!is_match("a/", "!a/**", None));
        assert!(!is_match("a/b", "!a/**", None));
        assert!(!is_match("a/b/c", "!a/**", None));
        assert!(is_match("b", "!a/**", None));
        assert!(is_match("b/c", "!a/**", None));
        assert!(is_match("foo", "!f*b", None));
        assert!(is_match("bar", "!f*b", None));
        assert!(!is_match("fab", "!f*b", None));
        // SKIP: }
    }

}

