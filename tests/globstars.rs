use rust_picomatch::*;

mod stars {
    use super::*;

    #[test]
    fn should_match_paths_with_no_slashes_micromatch_15() {
        // SKIP: {
        assert!(is_match("a.js", "**/*.js", None));
        assert!(is_match("a.js", "**/a*", None));
        assert!(is_match("a.js", "**/a*.js", None));
        assert!(is_match("abc", "**/abc", None));
        // SKIP: }
    }

    #[test]
    fn should_regard_non_exclusive_double_stars_as_single_stars() {
        // SKIP: {
        // SKIP: const fixtures = ['a', 'a/', 'a/a', 'a/a/', 'a/a/a', 'a/a/a/', 'a/a/a/a', 'a/a/a/a/', 'a/a/a/a/a', 'a/a/a/a/a/', 'a/a/b', 'a/a/b/', 'a/b', 'a/b/', 'a/b/c/.d/e/', 'a/c', 'a/c/', 'a/b', 'a/x/', 'b', 'b/', 'x/y', 'x/y/', 'z/z', 'z/z/'];
        assert_eq!(match_list([object Object], "**a/a/*/", None), &["a/a/a/", "a/a/b/"]);
        assert!(!is_match("aaa/bba/ccc", "aaa/**ccc", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/**z", None));
        assert!(is_match("aaa/bba/ccc", "aaa/**b**/ccc", None));
        assert!(!is_match("a/b/c", "**c", None));
        assert!(!is_match("a/b/c", "a/**c", None));
        assert!(!is_match("a/b/c", "a/**z", None));
        assert!(!is_match("a/b/c/b/c", "a/**b**/c", None));
        assert!(!is_match("a/b/c/d/e.js", "a/b/c**/*.js", None));
        assert!(is_match("a/b/c/b/c", "a/**/b/**/c", None));
        assert!(is_match("a/aba/c", "a/**b**/c", None));
        assert!(is_match("a/b/c", "a/**b**/c", None));
        assert!(is_match("a/b/c/d.js", "a/b/c**/*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_support_globstars_followed_by_braces() {
        // SKIP: {
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**/c/**{,(/z|/x)}/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**{,(/x|/z)}/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_globstars_followed_by_braces_with_nested_extglobs() {
        // SKIP: {
        assert!(is_match("/x/foo.md", "@(/x|/z)/*.md", None));
        assert!(is_match("/z/foo.md", "@(/x|/z)/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**/c/**@(/z|/x)/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**@(/x|/z)/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_globstars_in_one_pattern() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/e/z/foo.md", "a/**/j/**/z/*.md", None));
        assert!(!is_match("a/b/c/j/e/z/foo.txt", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/j/n/p/o/z/foo.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**/z/*.md", None));
        assert!(is_match("a/b/c/j/e/z/foo.md", "a/**/j/**/z/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_file_extensions() {
        // SKIP: {
        assert_eq!(match_list(&[".md", "a.md", "a/b/c.md", ".txt"], "**/*.md", None), &["a.md", "a/b/c.md"]);
        assert_eq!(match_list(&[".md/.md", ".md", "a/.md", "a/b/.md"], "**/.md", None), &[".md", "a/.md", "a/b/.md"]);
        assert_eq!(match_list(&[".md/.md", ".md/foo/.md", ".md", "a/.md", "a/b/.md"], ".md/**/.md", None), &[".md/.md", ".md/foo/.md"]);
        // SKIP: }
    }

    #[test]
    fn should_respect_trailing_slashes_on_patterns() {
        // SKIP: {
        // SKIP: const fixtures = ['a', 'a/', 'a/a', 'a/a/', 'a/a/a', 'a/a/a/', 'a/a/a/a', 'a/a/a/a/', 'a/a/a/a/a', 'a/a/a/a/a/', 'a/a/b', 'a/a/b/', 'a/b', 'a/b/', 'a/b/c/.d/e/', 'a/c', 'a/c/', 'a/b', 'a/x/', 'b', 'b/', 'x/y', 'x/y/', 'z/z', 'z/z/'];
        assert_eq!(match_list([object Object], "**/*/a/", None), &["a/a/", "a/a/a/", "a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/*/a/*/", None), &["a/a/a/", "a/a/a/a/", "a/a/a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**/*/x/", None), &["a/x/"]);
        assert_eq!(match_list([object Object], "**/*/*/*/*/", None), &["a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/*/*/*/*/*/", None), &["a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "*a/a/*/", None), &["a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**a/a/*/", None), &["a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**/a/*/*/", None), &["a/a/a/", "a/a/a/a/", "a/a/a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**/a/*/*/*/", None), &["a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/a/*/*/*/*/", None), &["a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/a/*/a/", None), &["a/a/a/", "a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/a/*/b/", None), &["a/a/b/"]);
        // SKIP: }
    }

    #[test]
    fn should_match_literal_globstars_when_stars_are_escaped() {
        // SKIP: {
        // SKIP: const fixtures = ['.md', '**a.md', '**.md', '.md', '**'];
        assert_eq!(match_list([object Object], "\\\\*\\\\**.md", None), &["**a.md", "**.md"]);
        assert_eq!(match_list([object Object], "\\\\*\\\\*.md", None), &["**.md"]);
        // SKIP: }
    }

    #[test]
    fn single_dots() {
        // SKIP: {
        assert!(!is_match(".a/a", "**", None));
        assert!(!is_match("a/.a", "**", None));
        assert!(!is_match(".a/a", "**/", None));
        assert!(!is_match("a/.a", "**/", None));
        assert!(!is_match(".a/a", "**/**", None));
        assert!(!is_match("a/.a", "**/**", None));
        assert!(!is_match(".a/a", "**/**/*", None));
        assert!(!is_match("a/.a", "**/**/*", None));
        assert!(!is_match(".a/a", "**/**/x", None));
        assert!(!is_match("a/.a", "**/**/x", None));
        assert!(!is_match(".a/a", "**/x", None));
        assert!(!is_match("a/.a", "**/x", None));
        assert!(!is_match(".a/a", "**/x/*", None));
        assert!(!is_match("a/.a", "**/x/*", None));
        assert!(!is_match(".a/a", "**/x/**", None));
        assert!(!is_match("a/.a", "**/x/**", None));
        assert!(!is_match(".a/a", "**/x/*/*", None));
        assert!(!is_match("a/.a", "**/x/*/*", None));
        assert!(!is_match(".a/a", "*/x/**", None));
        assert!(!is_match("a/.a", "*/x/**", None));
        assert!(!is_match(".a/a", "a/**", None));
        assert!(!is_match("a/.a", "a/**", None));
        assert!(!is_match(".a/a", "a/**/*", None));
        assert!(!is_match("a/.a", "a/**/*", None));
        assert!(!is_match(".a/a", "a/**/**/*", None));
        assert!(!is_match("a/.a", "a/**/**/*", None));
        assert!(!is_match(".a/a", "b/**", None));
        assert!(!is_match("a/.a", "b/**", None));
        // SKIP: }
    }

    #[test]
    fn double_dots() {
        // SKIP: {
        assert!(!is_match("a/../a", "**", None));
        assert!(!is_match("ab/../ac", "**", None));
        assert!(!is_match("../a", "**", None));
        assert!(!is_match("../../b", "**", None));
        assert!(!is_match("../c", "**", None));
        assert!(!is_match("../c/d", "**", None));
        assert!(!is_match("a/../a", "**/", None));
        assert!(!is_match("ab/../ac", "**/", None));
        assert!(!is_match("../a", "**/", None));
        assert!(!is_match("../../b", "**/", None));
        assert!(!is_match("../c", "**/", None));
        assert!(!is_match("../c/d", "**/", None));
        assert!(!is_match("a/../a", "**/**", None));
        assert!(!is_match("ab/../ac", "**/**", None));
        assert!(!is_match("../a", "**/**", None));
        assert!(!is_match("../../b", "**/**", None));
        assert!(!is_match("../c", "**/**", None));
        assert!(!is_match("../c/d", "**/**", None));
        assert!(!is_match("a/../a", "**/**/*", None));
        assert!(!is_match("ab/../ac", "**/**/*", None));
        assert!(!is_match("../a", "**/**/*", None));
        assert!(!is_match("../../b", "**/**/*", None));
        assert!(!is_match("../c", "**/**/*", None));
        assert!(!is_match("../c/d", "**/**/*", None));
        assert!(!is_match("a/../a", "**/**/x", None));
        assert!(!is_match("ab/../ac", "**/**/x", None));
        assert!(!is_match("../a", "**/**/x", None));
        assert!(!is_match("../../b", "**/**/x", None));
        assert!(!is_match("../c", "**/**/x", None));
        assert!(!is_match("../c/d", "**/**/x", None));
        assert!(!is_match("a/../a", "**/x", None));
        assert!(!is_match("ab/../ac", "**/x", None));
        assert!(!is_match("../a", "**/x", None));
        assert!(!is_match("../../b", "**/x", None));
        assert!(!is_match("../c", "**/x", None));
        assert!(!is_match("../c/d", "**/x", None));
        assert!(!is_match("a/../a", "**/x/*", None));
        assert!(!is_match("ab/../ac", "**/x/*", None));
        assert!(!is_match("../a", "**/x/*", None));
        assert!(!is_match("../../b", "**/x/*", None));
        assert!(!is_match("../c", "**/x/*", None));
        assert!(!is_match("../c/d", "**/x/*", None));
        assert!(!is_match("a/../a", "**/x/**", None));
        assert!(!is_match("ab/../ac", "**/x/**", None));
        assert!(!is_match("../a", "**/x/**", None));
        assert!(!is_match("../../b", "**/x/**", None));
        assert!(!is_match("../c", "**/x/**", None));
        assert!(!is_match("../c/d", "**/x/**", None));
        assert!(!is_match("a/../a", "**/x/*/*", None));
        assert!(!is_match("ab/../ac", "**/x/*/*", None));
        assert!(!is_match("../a", "**/x/*/*", None));
        assert!(!is_match("../../b", "**/x/*/*", None));
        assert!(!is_match("../c", "**/x/*/*", None));
        assert!(!is_match("../c/d", "**/x/*/*", None));
        assert!(!is_match("a/../a", "*/x/**", None));
        assert!(!is_match("ab/../ac", "*/x/**", None));
        assert!(!is_match("../a", "*/x/**", None));
        assert!(!is_match("../../b", "*/x/**", None));
        assert!(!is_match("../c", "*/x/**", None));
        assert!(!is_match("../c/d", "*/x/**", None));
        assert!(!is_match("a/../a", "a/**", None));
        assert!(!is_match("ab/../ac", "a/**", None));
        assert!(!is_match("../a", "a/**", None));
        assert!(!is_match("../../b", "a/**", None));
        assert!(!is_match("../c", "a/**", None));
        assert!(!is_match("../c/d", "a/**", None));
        assert!(!is_match("a/../a", "a/**/*", None));
        assert!(!is_match("ab/../ac", "a/**/*", None));
        assert!(!is_match("../a", "a/**/*", None));
        assert!(!is_match("../../b", "a/**/*", None));
        assert!(!is_match("../c", "a/**/*", None));
        assert!(!is_match("../c/d", "a/**/*", None));
        assert!(!is_match("a/../a", "a/**/**/*", None));
        assert!(!is_match("ab/../ac", "a/**/**/*", None));
        assert!(!is_match("../a", "a/**/**/*", None));
        assert!(!is_match("../../b", "a/**/**/*", None));
        assert!(!is_match("../c", "a/**/**/*", None));
        assert!(!is_match("../c/d", "a/**/**/*", None));
        assert!(!is_match("a/../a", "b/**", None));
        assert!(!is_match("ab/../ac", "b/**", None));
        assert!(!is_match("../a", "b/**", None));
        assert!(!is_match("../../b", "b/**", None));
        assert!(!is_match("../c", "b/**", None));
        assert!(!is_match("../c/d", "b/**", None));
        // SKIP: }
    }

    #[test]
    fn should_match() {
        // SKIP: {
        assert!(!is_match("a", "**/", None));
        assert!(!is_match("a", "**/a/*", None));
        assert!(!is_match("a", "**/a/*/*", None));
        assert!(!is_match("a", "*/a/**", None));
        assert!(!is_match("a", "a/**/*", None));
        assert!(!is_match("a", "a/**/**/*", None));
        assert!(!is_match("a/b", "**/", None));
        assert!(!is_match("a/b", "**/b/*", None));
        assert!(!is_match("a/b", "**/b/*/*", None));
        assert!(!is_match("a/b", "b/**", None));
        assert!(!is_match("a/b/c", "**/", None));
        assert!(!is_match("a/b/c", "**/**/b", None));
        assert!(!is_match("a/b/c", "**/b", None));
        assert!(!is_match("a/b/c", "**/b/*/*", None));
        assert!(!is_match("a/b/c", "b/**", None));
        assert!(!is_match("a/b/c/d", "**/", None));
        assert!(!is_match("a/b/c/d", "**/d/*", None));
        assert!(!is_match("a/b/c/d", "b/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a", "**/**", None));
        assert!(is_match("a", "**/**/*", None));
        assert!(is_match("a", "**/**/a", None));
        assert!(is_match("a", "**/a", None));
        assert!(is_match("a", "**/a/**", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a/b", "**", None));
        assert!(is_match("a/b", "**/**", None));
        assert!(is_match("a/b", "**/**/*", None));
        assert!(is_match("a/b", "**/**/b", None));
        assert!(is_match("a/b", "**/b", None));
        assert!(is_match("a/b", "**/b/**", None));
        assert!(is_match("a/b", "*/b/**", None));
        assert!(is_match("a/b", "a/**", None));
        assert!(is_match("a/b", "a/**/*", None));
        assert!(is_match("a/b", "a/**/**/*", None));
        assert!(is_match("a/b/c", "**", None));
        assert!(is_match("a/b/c", "**/**", None));
        assert!(is_match("a/b/c", "**/**/*", None));
        assert!(is_match("a/b/c", "**/b/*", None));
        assert!(is_match("a/b/c", "**/b/**", None));
        assert!(is_match("a/b/c", "*/b/**", None));
        assert!(is_match("a/b/c", "a/**", None));
        assert!(is_match("a/b/c", "a/**/*", None));
        assert!(is_match("a/b/c", "a/**/**/*", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d", "**/**", None));
        assert!(is_match("a/b/c/d", "**/**/*", None));
        assert!(is_match("a/b/c/d", "**/**/d", None));
        assert!(is_match("a/b/c/d", "**/b/**", None));
        assert!(is_match("a/b/c/d", "**/b/*/*", None));
        assert!(is_match("a/b/c/d", "**/d", None));
        assert!(is_match("a/b/c/d", "*/b/**", None));
        assert!(is_match("a/b/c/d", "a/**", None));
        assert!(is_match("a/b/c/d", "a/**/*", None));
        assert!(is_match("a/b/c/d", "a/**/**/*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_nested_directories() {
        // SKIP: {
        assert!(is_match("a/b", "*/*", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/c/*.md", None));
        assert!(is_match("a/bb.bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bbbb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/b/c", "**/*", None));
        assert!(is_match("a/b/c", "**/**", None));
        assert!(is_match("a/b/c", "*/**", None));
        assert!(is_match("a/b/c/d/e/j/n/p/o/z/c.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/z/c.md", "a/**/z/*.md", None));
        assert!(is_match("a/bb.bb/aa/b.b/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(is_match("a/bb.bb/aa/bb/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(!is_match("a/b/c/j/e/z/c.txt", "a/**/j/**/z/*.md", None));
        assert!(!is_match("a/b/c/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(!is_match("a/b/d/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(!is_match("a/b", "a/**/", None));
        assert!(!is_match("a/b/.js/c.txt", "**/*", None));
        assert!(!is_match("a/b/c/d", "a/**/", None));
        assert!(!is_match("a/bb", "a/**/", None));
        assert!(!is_match("a/cb", "a/**/", None));
        assert!(is_match("/a/b", "/**", None));
        assert!(is_match("a.b", "**/*", None));
        assert!(is_match("a.js", "**/*", None));
        assert!(is_match("a.js", "**/*.js", None));
        assert!(is_match("a/", "a/**/", None));
        assert!(is_match("a/a.js", "**/*.js", None));
        assert!(is_match("a/a/b.js", "**/*.js", None));
        assert!(is_match("a/b", "a/**/b", None));
        assert!(is_match("a/b", "a/**b", None));
        assert!(is_match("a/b.md", "**/*.md", None));
        assert!(is_match("a/b/c.js", "**/*", None));
        assert!(is_match("a/b/c.txt", "**/*", None));
        assert!(is_match("a/b/c/d/", "a/**/", None));
        assert!(is_match("a/b/c/d/a.js", "**/*", None));
        assert!(is_match("a/b/c/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/z.js", "a/b/**/*.js", None));
        assert!(is_match("ab", "**/*", None));
        assert!(is_match("ab/c", "**/*", None));
        assert!(is_match("ab/c/d", "**/*", None));
        assert!(is_match("abc.js", "**/*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_by_default() {
        // SKIP: {
        assert!(!is_match("a/.b", "a/**/z/*.md", None));
        assert!(!is_match("a/b/z/.a", "a/**/z/*.a", None));
        assert!(!is_match("a/b/z/.a", "a/*/z/*.a", None));
        assert!(!is_match("a/b/z/.a", "b/a", None));
        assert!(!is_match("a/foo/z/.b", "a/**/z/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_leading_dots_when_defined_in_pattern() {
        // SKIP: {
        // SKIP: const fixtures = ['.gitignore', 'a/b/z/.dotfile', 'a/b/z/.dotfile.md', 'a/b/z/.dotfile.md', 'a/b/z/.dotfile.md'];
        assert!(!is_match(".gitignore", "a/**/z/*.md", None));
        assert!(!is_match("a/b/z/.dotfile", "a/**/z/*.md", None));
        assert!(!is_match("a/b/z/.dotfile.md", "**/c/.*.md", None));
        assert!(is_match("a/.b", "a/.*", None));
        assert!(is_match("a/b/z/.a", "a/*/z/.a", None));
        assert!(is_match("a/b/z/.dotfile.md", "**/.*.md", None));
        assert!(is_match("a/b/z/.dotfile.md", "a/**/z/.*.md", None));
        assert_eq!(match_list(&[".md", "a.md", "a/b/c.md", ".txt"], "**/*.md", None), &["a.md", "a/b/c.md"]);
        assert_eq!(match_list(&[".md/.md", ".md", "a/.md", "a/b/.md"], "**/.md", None), &[".md", "a/.md", "a/b/.md"]);
        assert_eq!(match_list(&[".md/.md", ".md/foo/.md", ".md", "a/.md", "a/b/.md"], ".md/**/.md", None), &[".md/.md", ".md/foo/.md"]);
        assert_eq!(match_list([object Object], "a/**/z/.*.md", None), &["a/b/z/.dotfile.md"]);
        // SKIP: }
    }

    #[test]
    fn todo_micromatch_24() {
        // SKIP: {
        assert!(is_match("foo/bar/baz/one/image.png", "foo/bar/**/one/**/*.*", None));
        assert!(is_match("foo/bar/baz/one/two/image.png", "foo/bar/**/one/**/*.*", None));
        assert!(is_match("foo/bar/baz/one/two/three/image.png", "foo/bar/**/one/**/*.*", None));
        assert!(!is_match("a/b/c/d/", "a/b/**/f", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a", "a{,/**}", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/", "a/**", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d/", "**", None));
        assert!(is_match("a/b/c/d/", "**/**", None));
        assert!(is_match("a/b/c/d/", "**/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/d/", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/c/**/d/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b-c/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("a/b-c/d/e/z.js", "a/b-*/**/z.js", None));
        // SKIP: }
    }

    #[test]
    fn should_match_globstars() {
        // SKIP: {
        assert!(is_match("a/b/c/d.js", "**/*.js", None));
        assert!(is_match("a/b/c.js", "**/*.js", None));
        assert!(is_match("a/b.js", "**/*.js", None));
        assert!(is_match("a/b/c/d/e/f.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/d/e.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/d.js", "a/b/c/**/*.js", None));
        assert!(is_match("a/b/c/d.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/d.js", "a/b/**/*.js", None));
        assert!(!is_match("a/d.js", "a/b/**/*.js", None));
        assert!(!is_match("d.js", "a/b/**/*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_regard_non_exclusive_double_stars_as_single_stars_1() {
        // SKIP: {
        assert!(!is_match("a/b/c", "**c", None));
        assert!(!is_match("a/b/c", "a/**c", None));
        assert!(!is_match("a/b/c", "a/**z", None));
        assert!(!is_match("a/b/c/b/c", "a/**b**/c", None));
        assert!(!is_match("a/b/c/d/e.js", "a/b/c**/*.js", None));
        assert!(is_match("a/b/c/b/c", "a/**/b/**/c", None));
        assert!(is_match("a/aba/c", "a/**b**/c", None));
        assert!(is_match("a/b/c", "a/**b**/c", None));
        assert!(is_match("a/b/c/d.js", "a/b/c**/*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_support_globstars() {
        // SKIP: {
        assert!(!is_match("a", "a/**/*", None));
        assert!(!is_match("a", "a/**/**/*", None));
        assert!(!is_match("a", "a/**/**/**/*", None));
        assert!(!is_match("a/", "**/a", None));
        assert!(!is_match("a/", "a/**/*", None));
        assert!(!is_match("a/", "a/**/**/*", None));
        assert!(!is_match("a/", "a/**/**/**/*", None));
        assert!(!is_match("a/b", "**/a", None));
        assert!(!is_match("a/b/c/j/e/z/c.txt", "a/**/j/**/z/*.md", None));
        assert!(!is_match("a/bb", "a/**/b", None));
        assert!(!is_match("a/c", "**/a", None));
        assert!(!is_match("a/b", "**/a", None));
        assert!(!is_match("a/x/y", "**/a", None));
        assert!(!is_match("a/b/c/d", "**/a", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a", "**/a", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/", "**/a/**", None));
        assert!(is_match("a/", "a/**", None));
        assert!(is_match("a/", "a/**/**", None));
        assert!(is_match("a/a", "**/a", None));
        assert!(is_match("a/b", "**", None));
        assert!(is_match("a/b", "*/*", None));
        assert!(is_match("a/b", "a/**", None));
        assert!(is_match("a/b", "a/**/*", None));
        assert!(is_match("a/b", "a/**/**/*", None));
        assert!(is_match("a/b", "a/**/**/**/*", None));
        assert!(is_match("a/b", "a/**/b", None));
        assert!(is_match("a/b/c", "**", None));
        assert!(is_match("a/b/c", "**/*", None));
        assert!(is_match("a/b/c", "**/**", None));
        assert!(is_match("a/b/c", "*/**", None));
        assert!(is_match("a/b/c", "a/**", None));
        assert!(is_match("a/b/c", "a/**/*", None));
        assert!(is_match("a/b/c", "a/**/**/*", None));
        assert!(is_match("a/b/c", "a/**/**/**/*", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d", "a/**", None));
        assert!(is_match("a/b/c/d", "a/**/*", None));
        assert!(is_match("a/b/c/d", "a/**/**/*", None));
        assert!(is_match("a/b/c/d", "a/**/**/**/*", None));
        assert!(is_match("a/b/c/d.e", "a/b/**/c/**/*.*", None));
        assert!(is_match("a/b/c/d/e/f/g.md", "a/**/f/*.md", None));
        assert!(is_match("a/b/c/d/e/f/g/h/i/j/k/l.md", "a/**/f/**/k/*.md", None));
        assert!(is_match("a/b/c/def.md", "a/b/c/*.md", None));
        assert!(is_match("a/bb.bb/c/ddd.md", "a/*/c/*.md", None));
        assert!(is_match("a/bb.bb/cc/d.d/ee/f/ggg.md", "a/**/f/*.md", None));
        assert!(is_match("a/bb.bb/cc/dd/ee/f/ggg.md", "a/**/f/*.md", None));
        assert!(is_match("a/bb/c/ddd.md", "a/*/c/*.md", None));
        assert!(is_match("a/bbbb/c/ddd.md", "a/*/c/*.md", None));
        // SKIP: }
    }

}

mod issue_related {
    use super::*;

    #[test]
    fn should_match_paths_with_no_slashes_micromatch_15() {
        // SKIP: {
        assert!(is_match("a.js", "**/*.js", None));
        assert!(is_match("a.js", "**/a*", None));
        assert!(is_match("a.js", "**/a*.js", None));
        assert!(is_match("abc", "**/abc", None));
        // SKIP: }
    }

    #[test]
    fn should_regard_non_exclusive_double_stars_as_single_stars() {
        // SKIP: {
        // SKIP: const fixtures = ['a', 'a/', 'a/a', 'a/a/', 'a/a/a', 'a/a/a/', 'a/a/a/a', 'a/a/a/a/', 'a/a/a/a/a', 'a/a/a/a/a/', 'a/a/b', 'a/a/b/', 'a/b', 'a/b/', 'a/b/c/.d/e/', 'a/c', 'a/c/', 'a/b', 'a/x/', 'b', 'b/', 'x/y', 'x/y/', 'z/z', 'z/z/'];
        assert_eq!(match_list([object Object], "**a/a/*/", None), &["a/a/a/", "a/a/b/"]);
        assert!(!is_match("aaa/bba/ccc", "aaa/**ccc", None));
        assert!(!is_match("aaa/bba/ccc", "aaa/**z", None));
        assert!(is_match("aaa/bba/ccc", "aaa/**b**/ccc", None));
        assert!(!is_match("a/b/c", "**c", None));
        assert!(!is_match("a/b/c", "a/**c", None));
        assert!(!is_match("a/b/c", "a/**z", None));
        assert!(!is_match("a/b/c/b/c", "a/**b**/c", None));
        assert!(!is_match("a/b/c/d/e.js", "a/b/c**/*.js", None));
        assert!(is_match("a/b/c/b/c", "a/**/b/**/c", None));
        assert!(is_match("a/aba/c", "a/**b**/c", None));
        assert!(is_match("a/b/c", "a/**b**/c", None));
        assert!(is_match("a/b/c/d.js", "a/b/c**/*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_support_globstars_followed_by_braces() {
        // SKIP: {
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**/c/**{,(/z|/x)}/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**{,(/x|/z)}/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_globstars_followed_by_braces_with_nested_extglobs() {
        // SKIP: {
        assert!(is_match("/x/foo.md", "@(/x|/z)/*.md", None));
        assert!(is_match("/z/foo.md", "@(/x|/z)/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**/c/**@(/z|/x)/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**@(/x|/z)/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_globstars_in_one_pattern() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/e/z/foo.md", "a/**/j/**/z/*.md", None));
        assert!(!is_match("a/b/c/j/e/z/foo.txt", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/j/n/p/o/z/foo.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/z/foo.md", "a/**/z/*.md", None));
        assert!(is_match("a/b/c/j/e/z/foo.md", "a/**/j/**/z/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_file_extensions() {
        // SKIP: {
        assert_eq!(match_list(&[".md", "a.md", "a/b/c.md", ".txt"], "**/*.md", None), &["a.md", "a/b/c.md"]);
        assert_eq!(match_list(&[".md/.md", ".md", "a/.md", "a/b/.md"], "**/.md", None), &[".md", "a/.md", "a/b/.md"]);
        assert_eq!(match_list(&[".md/.md", ".md/foo/.md", ".md", "a/.md", "a/b/.md"], ".md/**/.md", None), &[".md/.md", ".md/foo/.md"]);
        // SKIP: }
    }

    #[test]
    fn should_respect_trailing_slashes_on_patterns() {
        // SKIP: {
        // SKIP: const fixtures = ['a', 'a/', 'a/a', 'a/a/', 'a/a/a', 'a/a/a/', 'a/a/a/a', 'a/a/a/a/', 'a/a/a/a/a', 'a/a/a/a/a/', 'a/a/b', 'a/a/b/', 'a/b', 'a/b/', 'a/b/c/.d/e/', 'a/c', 'a/c/', 'a/b', 'a/x/', 'b', 'b/', 'x/y', 'x/y/', 'z/z', 'z/z/'];
        assert_eq!(match_list([object Object], "**/*/a/", None), &["a/a/", "a/a/a/", "a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/*/a/*/", None), &["a/a/a/", "a/a/a/a/", "a/a/a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**/*/x/", None), &["a/x/"]);
        assert_eq!(match_list([object Object], "**/*/*/*/*/", None), &["a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/*/*/*/*/*/", None), &["a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "*a/a/*/", None), &["a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**a/a/*/", None), &["a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**/a/*/*/", None), &["a/a/a/", "a/a/a/a/", "a/a/a/a/a/", "a/a/b/"]);
        assert_eq!(match_list([object Object], "**/a/*/*/*/", None), &["a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/a/*/*/*/*/", None), &["a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/a/*/a/", None), &["a/a/a/", "a/a/a/a/", "a/a/a/a/a/"]);
        assert_eq!(match_list([object Object], "**/a/*/b/", None), &["a/a/b/"]);
        // SKIP: }
    }

    #[test]
    fn should_match_literal_globstars_when_stars_are_escaped() {
        // SKIP: {
        // SKIP: const fixtures = ['.md', '**a.md', '**.md', '.md', '**'];
        assert_eq!(match_list([object Object], "\\\\*\\\\**.md", None), &["**a.md", "**.md"]);
        assert_eq!(match_list([object Object], "\\\\*\\\\*.md", None), &["**.md"]);
        // SKIP: }
    }

    #[test]
    fn single_dots() {
        // SKIP: {
        assert!(!is_match(".a/a", "**", None));
        assert!(!is_match("a/.a", "**", None));
        assert!(!is_match(".a/a", "**/", None));
        assert!(!is_match("a/.a", "**/", None));
        assert!(!is_match(".a/a", "**/**", None));
        assert!(!is_match("a/.a", "**/**", None));
        assert!(!is_match(".a/a", "**/**/*", None));
        assert!(!is_match("a/.a", "**/**/*", None));
        assert!(!is_match(".a/a", "**/**/x", None));
        assert!(!is_match("a/.a", "**/**/x", None));
        assert!(!is_match(".a/a", "**/x", None));
        assert!(!is_match("a/.a", "**/x", None));
        assert!(!is_match(".a/a", "**/x/*", None));
        assert!(!is_match("a/.a", "**/x/*", None));
        assert!(!is_match(".a/a", "**/x/**", None));
        assert!(!is_match("a/.a", "**/x/**", None));
        assert!(!is_match(".a/a", "**/x/*/*", None));
        assert!(!is_match("a/.a", "**/x/*/*", None));
        assert!(!is_match(".a/a", "*/x/**", None));
        assert!(!is_match("a/.a", "*/x/**", None));
        assert!(!is_match(".a/a", "a/**", None));
        assert!(!is_match("a/.a", "a/**", None));
        assert!(!is_match(".a/a", "a/**/*", None));
        assert!(!is_match("a/.a", "a/**/*", None));
        assert!(!is_match(".a/a", "a/**/**/*", None));
        assert!(!is_match("a/.a", "a/**/**/*", None));
        assert!(!is_match(".a/a", "b/**", None));
        assert!(!is_match("a/.a", "b/**", None));
        // SKIP: }
    }

    #[test]
    fn double_dots() {
        // SKIP: {
        assert!(!is_match("a/../a", "**", None));
        assert!(!is_match("ab/../ac", "**", None));
        assert!(!is_match("../a", "**", None));
        assert!(!is_match("../../b", "**", None));
        assert!(!is_match("../c", "**", None));
        assert!(!is_match("../c/d", "**", None));
        assert!(!is_match("a/../a", "**/", None));
        assert!(!is_match("ab/../ac", "**/", None));
        assert!(!is_match("../a", "**/", None));
        assert!(!is_match("../../b", "**/", None));
        assert!(!is_match("../c", "**/", None));
        assert!(!is_match("../c/d", "**/", None));
        assert!(!is_match("a/../a", "**/**", None));
        assert!(!is_match("ab/../ac", "**/**", None));
        assert!(!is_match("../a", "**/**", None));
        assert!(!is_match("../../b", "**/**", None));
        assert!(!is_match("../c", "**/**", None));
        assert!(!is_match("../c/d", "**/**", None));
        assert!(!is_match("a/../a", "**/**/*", None));
        assert!(!is_match("ab/../ac", "**/**/*", None));
        assert!(!is_match("../a", "**/**/*", None));
        assert!(!is_match("../../b", "**/**/*", None));
        assert!(!is_match("../c", "**/**/*", None));
        assert!(!is_match("../c/d", "**/**/*", None));
        assert!(!is_match("a/../a", "**/**/x", None));
        assert!(!is_match("ab/../ac", "**/**/x", None));
        assert!(!is_match("../a", "**/**/x", None));
        assert!(!is_match("../../b", "**/**/x", None));
        assert!(!is_match("../c", "**/**/x", None));
        assert!(!is_match("../c/d", "**/**/x", None));
        assert!(!is_match("a/../a", "**/x", None));
        assert!(!is_match("ab/../ac", "**/x", None));
        assert!(!is_match("../a", "**/x", None));
        assert!(!is_match("../../b", "**/x", None));
        assert!(!is_match("../c", "**/x", None));
        assert!(!is_match("../c/d", "**/x", None));
        assert!(!is_match("a/../a", "**/x/*", None));
        assert!(!is_match("ab/../ac", "**/x/*", None));
        assert!(!is_match("../a", "**/x/*", None));
        assert!(!is_match("../../b", "**/x/*", None));
        assert!(!is_match("../c", "**/x/*", None));
        assert!(!is_match("../c/d", "**/x/*", None));
        assert!(!is_match("a/../a", "**/x/**", None));
        assert!(!is_match("ab/../ac", "**/x/**", None));
        assert!(!is_match("../a", "**/x/**", None));
        assert!(!is_match("../../b", "**/x/**", None));
        assert!(!is_match("../c", "**/x/**", None));
        assert!(!is_match("../c/d", "**/x/**", None));
        assert!(!is_match("a/../a", "**/x/*/*", None));
        assert!(!is_match("ab/../ac", "**/x/*/*", None));
        assert!(!is_match("../a", "**/x/*/*", None));
        assert!(!is_match("../../b", "**/x/*/*", None));
        assert!(!is_match("../c", "**/x/*/*", None));
        assert!(!is_match("../c/d", "**/x/*/*", None));
        assert!(!is_match("a/../a", "*/x/**", None));
        assert!(!is_match("ab/../ac", "*/x/**", None));
        assert!(!is_match("../a", "*/x/**", None));
        assert!(!is_match("../../b", "*/x/**", None));
        assert!(!is_match("../c", "*/x/**", None));
        assert!(!is_match("../c/d", "*/x/**", None));
        assert!(!is_match("a/../a", "a/**", None));
        assert!(!is_match("ab/../ac", "a/**", None));
        assert!(!is_match("../a", "a/**", None));
        assert!(!is_match("../../b", "a/**", None));
        assert!(!is_match("../c", "a/**", None));
        assert!(!is_match("../c/d", "a/**", None));
        assert!(!is_match("a/../a", "a/**/*", None));
        assert!(!is_match("ab/../ac", "a/**/*", None));
        assert!(!is_match("../a", "a/**/*", None));
        assert!(!is_match("../../b", "a/**/*", None));
        assert!(!is_match("../c", "a/**/*", None));
        assert!(!is_match("../c/d", "a/**/*", None));
        assert!(!is_match("a/../a", "a/**/**/*", None));
        assert!(!is_match("ab/../ac", "a/**/**/*", None));
        assert!(!is_match("../a", "a/**/**/*", None));
        assert!(!is_match("../../b", "a/**/**/*", None));
        assert!(!is_match("../c", "a/**/**/*", None));
        assert!(!is_match("../c/d", "a/**/**/*", None));
        assert!(!is_match("a/../a", "b/**", None));
        assert!(!is_match("ab/../ac", "b/**", None));
        assert!(!is_match("../a", "b/**", None));
        assert!(!is_match("../../b", "b/**", None));
        assert!(!is_match("../c", "b/**", None));
        assert!(!is_match("../c/d", "b/**", None));
        // SKIP: }
    }

    #[test]
    fn should_match() {
        // SKIP: {
        assert!(!is_match("a", "**/", None));
        assert!(!is_match("a", "**/a/*", None));
        assert!(!is_match("a", "**/a/*/*", None));
        assert!(!is_match("a", "*/a/**", None));
        assert!(!is_match("a", "a/**/*", None));
        assert!(!is_match("a", "a/**/**/*", None));
        assert!(!is_match("a/b", "**/", None));
        assert!(!is_match("a/b", "**/b/*", None));
        assert!(!is_match("a/b", "**/b/*/*", None));
        assert!(!is_match("a/b", "b/**", None));
        assert!(!is_match("a/b/c", "**/", None));
        assert!(!is_match("a/b/c", "**/**/b", None));
        assert!(!is_match("a/b/c", "**/b", None));
        assert!(!is_match("a/b/c", "**/b/*/*", None));
        assert!(!is_match("a/b/c", "b/**", None));
        assert!(!is_match("a/b/c/d", "**/", None));
        assert!(!is_match("a/b/c/d", "**/d/*", None));
        assert!(!is_match("a/b/c/d", "b/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a", "**/**", None));
        assert!(is_match("a", "**/**/*", None));
        assert!(is_match("a", "**/**/a", None));
        assert!(is_match("a", "**/a", None));
        assert!(is_match("a", "**/a/**", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a/b", "**", None));
        assert!(is_match("a/b", "**/**", None));
        assert!(is_match("a/b", "**/**/*", None));
        assert!(is_match("a/b", "**/**/b", None));
        assert!(is_match("a/b", "**/b", None));
        assert!(is_match("a/b", "**/b/**", None));
        assert!(is_match("a/b", "*/b/**", None));
        assert!(is_match("a/b", "a/**", None));
        assert!(is_match("a/b", "a/**/*", None));
        assert!(is_match("a/b", "a/**/**/*", None));
        assert!(is_match("a/b/c", "**", None));
        assert!(is_match("a/b/c", "**/**", None));
        assert!(is_match("a/b/c", "**/**/*", None));
        assert!(is_match("a/b/c", "**/b/*", None));
        assert!(is_match("a/b/c", "**/b/**", None));
        assert!(is_match("a/b/c", "*/b/**", None));
        assert!(is_match("a/b/c", "a/**", None));
        assert!(is_match("a/b/c", "a/**/*", None));
        assert!(is_match("a/b/c", "a/**/**/*", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d", "**/**", None));
        assert!(is_match("a/b/c/d", "**/**/*", None));
        assert!(is_match("a/b/c/d", "**/**/d", None));
        assert!(is_match("a/b/c/d", "**/b/**", None));
        assert!(is_match("a/b/c/d", "**/b/*/*", None));
        assert!(is_match("a/b/c/d", "**/d", None));
        assert!(is_match("a/b/c/d", "*/b/**", None));
        assert!(is_match("a/b/c/d", "a/**", None));
        assert!(is_match("a/b/c/d", "a/**/*", None));
        assert!(is_match("a/b/c/d", "a/**/**/*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_nested_directories() {
        // SKIP: {
        assert!(is_match("a/b", "*/*", None));
        assert!(is_match("a/b/c/xyz.md", "a/b/c/*.md", None));
        assert!(is_match("a/bb.bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/bbbb/c/xyz.md", "a/*/c/*.md", None));
        assert!(is_match("a/b/c", "**/*", None));
        assert!(is_match("a/b/c", "**/**", None));
        assert!(is_match("a/b/c", "*/**", None));
        assert!(is_match("a/b/c/d/e/j/n/p/o/z/c.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/b/c/d/e/z/c.md", "a/**/z/*.md", None));
        assert!(is_match("a/bb.bb/aa/b.b/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(is_match("a/bb.bb/aa/bb/aa/c/xyz.md", "a/**/c/*.md", None));
        assert!(!is_match("a/b/c/j/e/z/c.txt", "a/**/j/**/z/*.md", None));
        assert!(!is_match("a/b/c/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(!is_match("a/b/d/xyz.md", "a/b/**/c{d,e}/**/xyz.md", None));
        assert!(!is_match("a/b", "a/**/", None));
        assert!(!is_match("a/b/.js/c.txt", "**/*", None));
        assert!(!is_match("a/b/c/d", "a/**/", None));
        assert!(!is_match("a/bb", "a/**/", None));
        assert!(!is_match("a/cb", "a/**/", None));
        assert!(is_match("/a/b", "/**", None));
        assert!(is_match("a.b", "**/*", None));
        assert!(is_match("a.js", "**/*", None));
        assert!(is_match("a.js", "**/*.js", None));
        assert!(is_match("a/", "a/**/", None));
        assert!(is_match("a/a.js", "**/*.js", None));
        assert!(is_match("a/a/b.js", "**/*.js", None));
        assert!(is_match("a/b", "a/**/b", None));
        assert!(is_match("a/b", "a/**b", None));
        assert!(is_match("a/b.md", "**/*.md", None));
        assert!(is_match("a/b/c.js", "**/*", None));
        assert!(is_match("a/b/c.txt", "**/*", None));
        assert!(is_match("a/b/c/d/", "a/**/", None));
        assert!(is_match("a/b/c/d/a.js", "**/*", None));
        assert!(is_match("a/b/c/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/z.js", "a/b/**/*.js", None));
        assert!(is_match("ab", "**/*", None));
        assert!(is_match("ab/c", "**/*", None));
        assert!(is_match("ab/c/d", "**/*", None));
        assert!(is_match("abc.js", "**/*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_by_default() {
        // SKIP: {
        assert!(!is_match("a/.b", "a/**/z/*.md", None));
        assert!(!is_match("a/b/z/.a", "a/**/z/*.a", None));
        assert!(!is_match("a/b/z/.a", "a/*/z/*.a", None));
        assert!(!is_match("a/b/z/.a", "b/a", None));
        assert!(!is_match("a/foo/z/.b", "a/**/z/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_leading_dots_when_defined_in_pattern() {
        // SKIP: {
        // SKIP: const fixtures = ['.gitignore', 'a/b/z/.dotfile', 'a/b/z/.dotfile.md', 'a/b/z/.dotfile.md', 'a/b/z/.dotfile.md'];
        assert!(!is_match(".gitignore", "a/**/z/*.md", None));
        assert!(!is_match("a/b/z/.dotfile", "a/**/z/*.md", None));
        assert!(!is_match("a/b/z/.dotfile.md", "**/c/.*.md", None));
        assert!(is_match("a/.b", "a/.*", None));
        assert!(is_match("a/b/z/.a", "a/*/z/.a", None));
        assert!(is_match("a/b/z/.dotfile.md", "**/.*.md", None));
        assert!(is_match("a/b/z/.dotfile.md", "a/**/z/.*.md", None));
        assert_eq!(match_list(&[".md", "a.md", "a/b/c.md", ".txt"], "**/*.md", None), &["a.md", "a/b/c.md"]);
        assert_eq!(match_list(&[".md/.md", ".md", "a/.md", "a/b/.md"], "**/.md", None), &[".md", "a/.md", "a/b/.md"]);
        assert_eq!(match_list(&[".md/.md", ".md/foo/.md", ".md", "a/.md", "a/b/.md"], ".md/**/.md", None), &[".md/.md", ".md/foo/.md"]);
        assert_eq!(match_list([object Object], "a/**/z/.*.md", None), &["a/b/z/.dotfile.md"]);
        // SKIP: }
    }

    #[test]
    fn todo_micromatch_24() {
        // SKIP: {
        assert!(is_match("foo/bar/baz/one/image.png", "foo/bar/**/one/**/*.*", None));
        assert!(is_match("foo/bar/baz/one/two/image.png", "foo/bar/**/one/**/*.*", None));
        assert!(is_match("foo/bar/baz/one/two/three/image.png", "foo/bar/**/one/**/*.*", None));
        assert!(!is_match("a/b/c/d/", "a/b/**/f", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a", "a{,/**}", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/", "a/**", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d/", "**", None));
        assert!(is_match("a/b/c/d/", "**/**", None));
        assert!(is_match("a/b/c/d/", "**/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/d/", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/c/**/d/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b-c/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("a/b-c/d/e/z.js", "a/b-*/**/z.js", None));
        // SKIP: }
    }

}

mod globstars {
    use super::*;

    #[test]
    fn should_match_globstars() {
        // SKIP: {
        assert!(is_match("a/b/c/d.js", "**/*.js", None));
        assert!(is_match("a/b/c.js", "**/*.js", None));
        assert!(is_match("a/b.js", "**/*.js", None));
        assert!(is_match("a/b/c/d/e/f.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/d/e.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/d.js", "a/b/c/**/*.js", None));
        assert!(is_match("a/b/c/d.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/d.js", "a/b/**/*.js", None));
        assert!(!is_match("a/d.js", "a/b/**/*.js", None));
        assert!(!is_match("d.js", "a/b/**/*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_regard_non_exclusive_double_stars_as_single_stars() {
        // SKIP: {
        assert!(!is_match("a/b/c", "**c", None));
        assert!(!is_match("a/b/c", "a/**c", None));
        assert!(!is_match("a/b/c", "a/**z", None));
        assert!(!is_match("a/b/c/b/c", "a/**b**/c", None));
        assert!(!is_match("a/b/c/d/e.js", "a/b/c**/*.js", None));
        assert!(is_match("a/b/c/b/c", "a/**/b/**/c", None));
        assert!(is_match("a/aba/c", "a/**b**/c", None));
        assert!(is_match("a/b/c", "a/**b**/c", None));
        assert!(is_match("a/b/c/d.js", "a/b/c**/*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_support_globstars() {
        // SKIP: {
        assert!(!is_match("a", "a/**/*", None));
        assert!(!is_match("a", "a/**/**/*", None));
        assert!(!is_match("a", "a/**/**/**/*", None));
        assert!(!is_match("a/", "**/a", None));
        assert!(!is_match("a/", "a/**/*", None));
        assert!(!is_match("a/", "a/**/**/*", None));
        assert!(!is_match("a/", "a/**/**/**/*", None));
        assert!(!is_match("a/b", "**/a", None));
        assert!(!is_match("a/b/c/j/e/z/c.txt", "a/**/j/**/z/*.md", None));
        assert!(!is_match("a/bb", "a/**/b", None));
        assert!(!is_match("a/c", "**/a", None));
        assert!(!is_match("a/b", "**/a", None));
        assert!(!is_match("a/x/y", "**/a", None));
        assert!(!is_match("a/b/c/d", "**/a", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a", "**/a", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/", "**/a/**", None));
        assert!(is_match("a/", "a/**", None));
        assert!(is_match("a/", "a/**/**", None));
        assert!(is_match("a/a", "**/a", None));
        assert!(is_match("a/b", "**", None));
        assert!(is_match("a/b", "*/*", None));
        assert!(is_match("a/b", "a/**", None));
        assert!(is_match("a/b", "a/**/*", None));
        assert!(is_match("a/b", "a/**/**/*", None));
        assert!(is_match("a/b", "a/**/**/**/*", None));
        assert!(is_match("a/b", "a/**/b", None));
        assert!(is_match("a/b/c", "**", None));
        assert!(is_match("a/b/c", "**/*", None));
        assert!(is_match("a/b/c", "**/**", None));
        assert!(is_match("a/b/c", "*/**", None));
        assert!(is_match("a/b/c", "a/**", None));
        assert!(is_match("a/b/c", "a/**/*", None));
        assert!(is_match("a/b/c", "a/**/**/*", None));
        assert!(is_match("a/b/c", "a/**/**/**/*", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d", "a/**", None));
        assert!(is_match("a/b/c/d", "a/**/*", None));
        assert!(is_match("a/b/c/d", "a/**/**/*", None));
        assert!(is_match("a/b/c/d", "a/**/**/**/*", None));
        assert!(is_match("a/b/c/d.e", "a/b/**/c/**/*.*", None));
        assert!(is_match("a/b/c/d/e/f/g.md", "a/**/f/*.md", None));
        assert!(is_match("a/b/c/d/e/f/g/h/i/j/k/l.md", "a/**/f/**/k/*.md", None));
        assert!(is_match("a/b/c/def.md", "a/b/c/*.md", None));
        assert!(is_match("a/bb.bb/c/ddd.md", "a/*/c/*.md", None));
        assert!(is_match("a/bb.bb/cc/d.d/ee/f/ggg.md", "a/**/f/*.md", None));
        assert!(is_match("a/bb.bb/cc/dd/ee/f/ggg.md", "a/**/f/*.md", None));
        assert!(is_match("a/bb/c/ddd.md", "a/*/c/*.md", None));
        assert!(is_match("a/bbbb/c/ddd.md", "a/*/c/*.md", None));
        // SKIP: }
    }

}

