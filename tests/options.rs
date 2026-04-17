use rust_picomatch::*;

mod options {
    use super::*;

    #[test]
    fn should_match_the_basename_of_file_paths_when_options_matchBase_is_true() {
        // SKIP: {
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: match list assertion
        assert_eq!(match_list(&["a/b/c/d.md"], "*.md", None), &["a/b/c/d.md"]);
        assert_eq!(match_list(&["a/b/c/foo.md"], "*.md", None), &["a/b/c/foo.md"]);
        assert_eq!(match_list(&["x/y/acb", "acb/", "acb/d/e", "x/y/acb/d"], "a?b", None), &["x/y/acb", "acb/"]);
        // SKIP: }
    }

    #[test]
    fn should_work_with_negation_patterns() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_be_case_sensitive_by_default() {
        // SKIP: {
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: }
    }

    #[test]
    fn should_not_be_case_sensitive_when_i_is_set_on_options_flags() {
        // SKIP: {
        assert_eq!(match_list(&["a/b/d/e.md"], "a/b/D/*.md", None), &["a/b/d/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/*/E.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.MD", None), &["a/b/c/e.md"]);
        // SKIP: }
    }

    #[test]
    fn should_not_be_case_sensitive_when_options_nocase_is_true() {
        // SKIP: {
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/*/E.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.MD", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/d/e.md"], "a/b/D/*.md", None), &["a/b/d/e.md"]);
        // SKIP: }
    }

    #[test]
    fn should_not_double_set_i_when_both_nocase_and_the_i_flag_are_set() {
        // SKIP: {
        // SKIP: const opts = { nocase: true, flags: 'i', windows: true };
        assert_eq!(match_list(&["a/b/d/e.md"], "a/b/D/*.md", None), &["a/b/d/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/*/E.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.MD", None), &["a/b/c/e.md"]);
        // SKIP: }
    }

    #[test]
    fn should_match_literal_parens_when_noextglob_is_true_issue_116() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_extglobs_when_noextglob_is_true() {
        // SKIP: {
        // SKIP: isMatch with options object
        assert_eq!(match_list(&["a.j.js", "a.md.js"], "*.*(j).js", None), &["a.j.js"]);
        assert_eq!(match_list(&["a/z", "a/b", "a/!(z)"], "a/!(z)", None), &["a/!(z)"]);
        assert_eq!(match_list(&["a/z", "a/b"], "a/!(z)", None), &[]);
        assert_eq!(match_list(&["c/a/v"], "c/!(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/!(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/@(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/+(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/*(z)/v", None), &["c/z/v"]);
        assert_eq!(match_list(&["c/z/v", "z", "zf", "fz"], "?(z)", None), &["fz"]);
        assert_eq!(match_list(&["c/z/v", "z", "zf", "fz"], "+(z)", None), &[]);
        assert_eq!(match_list(&["c/z/v", "z", "zf", "fz"], "*(z)", None), &["z", "fz"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a@(z)", None), &[]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a*@(z)", None), &[]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a!(z)", None), &[]);
        assert_eq!(match_list(&["cz", "abz", "az", "azz"], "a?(z)", None), &["abz", "azz"]);
        assert_eq!(match_list(&["cz", "abz", "az", "azz", "a+z"], "a+(z)", None), &["a+z"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a*(z)", None), &["abz", "az"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a**(z)", None), &["abz", "az"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a*!(z)", None), &[]);
        // SKIP: }
    }

    #[test]
    fn should_remove_backslashes_in_glob_patterns() {
        // SKIP: {
        // SKIP: const fixtures = ['abc', '/a/b/c', '\\a\\b\\c'];
        assert_eq!(match_list([object Object], "\\\\a\\\\b\\\\c", None), &["/a/b/c"]);
        assert_eq!(match_list([object Object], "\\\\a\\\\b\\\\c", None), &["abc", "/a/b/c"]);
        assert_eq!(match_list([object Object], "\\\\a\\\\b\\\\c", None), &["/a/b/c"]);
        // SKIP: }
    }

    #[test]
    fn should_support_the_nonegate_option() {
        // SKIP: {
        assert_eq!(match_list(&["a/a/a", "a/b/a", "b/b/a", "c/c/a", "c/c/b"], "!**/a", None), &["c/c/b"]);
        assert_eq!(match_list(&["a.md", "!a.md", "a.txt"], "!*.md", None), &["!a.md"]);
        assert_eq!(match_list(&["!a/a/a", "!a/a", "a/b/a", "b/b/a", "!c/c/a", "!c/a"], "!**/a", None), &["!a/a", "!c/a"]);
        assert_eq!(match_list(&["!*.md", ".dotfile.txt", "a/b/.dotfile"], "!*.md", None), &["!*.md"]);
        // SKIP: }
    }

    #[test]
    fn should_windows_file_paths_by_default() {
        // SKIP: {
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a/b/c.md"]);
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a\\\\b\\\\c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_windows_absolute_paths() {
        // SKIP: {
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &["E:/a/b/c.md"]);
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &[]);
        // SKIP: }
    }

    #[test]
    fn should_strip_leading() {
        // SKIP: {
        // SKIP: const fixtures = ['./a', './a/a/a', './a/a/a/a', './a/a/a/a/a', './a/b', './a/x', './z/z', 'a', 'a/a', 'a/a/b', 'a/c', 'b', 'x/y'].sort();
        // SKIP: const format = str => str.replace(/^\.\//, '');
        // SKIP: const opts = { format, windows: true };
        assert_eq!(match_list([object Object], "*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "*/*", None), &["a/b", "a/x", "z/z", "a/a", "a/c", "x/y"]);
        assert_eq!(match_list([object Object], "*/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "*/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "*/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "./*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "./**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "./a/*/a", None), &["a/a/a"]);
        assert_eq!(match_list([object Object], "a/*", None), &["a/b", "a/x", "a/a", "a/c"]);
        assert_eq!(match_list([object Object], "a/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "a/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/a", None), &["a/a/a"]);
        assert_eq!(match_list([object Object], "*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "*/*", None), &["a/b", "a/x", "z/z", "a/a", "a/c", "x/y"]);
        assert_eq!(match_list([object Object], "*/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "*/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "*/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "./*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "./**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "./a/*/a", None), &["a/a/a"]);
        assert_eq!(match_list([object Object], "a/*", None), &["a/b", "a/x", "a/a", "a/c"]);
        assert_eq!(match_list([object Object], "a/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "a/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/a", None), &["a/a/a"]);
        // SKIP: }
    }

    #[test]
    fn should_convert_file_paths_to_posix_slashes() {
        // SKIP: {
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a/b/c.md"]);
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a\\\\b\\\\c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_convert_absolute_paths_to_posix_slashes() {
        // SKIP: {
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &["E:/a/b/c.md"]);
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &[]);
        // SKIP: }
    }

}

mod options_matchBase {
    use super::*;

    #[test]
    fn should_match_the_basename_of_file_paths_when_options_matchBase_is_true() {
        // SKIP: {
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: match list assertion
        assert_eq!(match_list(&["a/b/c/d.md"], "*.md", None), &["a/b/c/d.md"]);
        assert_eq!(match_list(&["a/b/c/foo.md"], "*.md", None), &["a/b/c/foo.md"]);
        assert_eq!(match_list(&["x/y/acb", "acb/", "acb/d/e", "x/y/acb/d"], "a?b", None), &["x/y/acb", "acb/"]);
        // SKIP: }
    }

    #[test]
    fn should_work_with_negation_patterns() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod options_flags {
    use super::*;

    #[test]
    fn should_be_case_sensitive_by_default() {
        // SKIP: {
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: }
    }

    #[test]
    fn should_not_be_case_sensitive_when_i_is_set_on_options_flags() {
        // SKIP: {
        assert_eq!(match_list(&["a/b/d/e.md"], "a/b/D/*.md", None), &["a/b/d/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/*/E.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.MD", None), &["a/b/c/e.md"]);
        // SKIP: }
    }

}

mod options_nocase {
    use super::*;

    #[test]
    fn should_not_be_case_sensitive_when_options_nocase_is_true() {
        // SKIP: {
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/*/E.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.MD", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/d/e.md"], "a/b/D/*.md", None), &["a/b/d/e.md"]);
        // SKIP: }
    }

    #[test]
    fn should_not_double_set_i_when_both_nocase_and_the_i_flag_are_set() {
        // SKIP: {
        // SKIP: const opts = { nocase: true, flags: 'i', windows: true };
        assert_eq!(match_list(&["a/b/d/e.md"], "a/b/D/*.md", None), &["a/b/d/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/*/E.md", None), &["a/b/c/e.md"]);
        assert_eq!(match_list(&["a/b/c/e.md"], "A/b/C/*.MD", None), &["a/b/c/e.md"]);
        // SKIP: }
    }

}

mod options_noextglob {
    use super::*;

    #[test]
    fn should_match_literal_parens_when_noextglob_is_true_issue_116() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_not_match_extglobs_when_noextglob_is_true() {
        // SKIP: {
        // SKIP: isMatch with options object
        assert_eq!(match_list(&["a.j.js", "a.md.js"], "*.*(j).js", None), &["a.j.js"]);
        assert_eq!(match_list(&["a/z", "a/b", "a/!(z)"], "a/!(z)", None), &["a/!(z)"]);
        assert_eq!(match_list(&["a/z", "a/b"], "a/!(z)", None), &[]);
        assert_eq!(match_list(&["c/a/v"], "c/!(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/!(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/@(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/+(z)/v", None), &[]);
        assert_eq!(match_list(&["c/z/v", "c/a/v"], "c/*(z)/v", None), &["c/z/v"]);
        assert_eq!(match_list(&["c/z/v", "z", "zf", "fz"], "?(z)", None), &["fz"]);
        assert_eq!(match_list(&["c/z/v", "z", "zf", "fz"], "+(z)", None), &[]);
        assert_eq!(match_list(&["c/z/v", "z", "zf", "fz"], "*(z)", None), &["z", "fz"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a@(z)", None), &[]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a*@(z)", None), &[]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a!(z)", None), &[]);
        assert_eq!(match_list(&["cz", "abz", "az", "azz"], "a?(z)", None), &["abz", "azz"]);
        assert_eq!(match_list(&["cz", "abz", "az", "azz", "a+z"], "a+(z)", None), &["a+z"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a*(z)", None), &["abz", "az"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a**(z)", None), &["abz", "az"]);
        assert_eq!(match_list(&["cz", "abz", "az"], "a*!(z)", None), &[]);
        // SKIP: }
    }

}

mod options_unescape {
    use super::*;

    #[test]
    fn should_remove_backslashes_in_glob_patterns() {
        // SKIP: {
        // SKIP: const fixtures = ['abc', '/a/b/c', '\\a\\b\\c'];
        assert_eq!(match_list([object Object], "\\\\a\\\\b\\\\c", None), &["/a/b/c"]);
        assert_eq!(match_list([object Object], "\\\\a\\\\b\\\\c", None), &["abc", "/a/b/c"]);
        assert_eq!(match_list([object Object], "\\\\a\\\\b\\\\c", None), &["/a/b/c"]);
        // SKIP: }
    }

}

mod options_nonegate {
    use super::*;

    #[test]
    fn should_support_the_nonegate_option() {
        // SKIP: {
        assert_eq!(match_list(&["a/a/a", "a/b/a", "b/b/a", "c/c/a", "c/c/b"], "!**/a", None), &["c/c/b"]);
        assert_eq!(match_list(&["a.md", "!a.md", "a.txt"], "!*.md", None), &["!a.md"]);
        assert_eq!(match_list(&["!a/a/a", "!a/a", "a/b/a", "b/b/a", "!c/c/a", "!c/a"], "!**/a", None), &["!a/a", "!c/a"]);
        assert_eq!(match_list(&["!*.md", ".dotfile.txt", "a/b/.dotfile"], "!*.md", None), &["!*.md"]);
        // SKIP: }
    }

}

mod options_windows {
    use super::*;

    #[test]
    fn should_windows_file_paths_by_default() {
        // SKIP: {
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a/b/c.md"]);
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a\\\\b\\\\c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_windows_absolute_paths() {
        // SKIP: {
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &["E:/a/b/c.md"]);
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &[]);
        // SKIP: }
    }

    #[test]
    fn should_strip_leading() {
        // SKIP: {
        // SKIP: const fixtures = ['./a', './a/a/a', './a/a/a/a', './a/a/a/a/a', './a/b', './a/x', './z/z', 'a', 'a/a', 'a/a/b', 'a/c', 'b', 'x/y'].sort();
        // SKIP: const format = str => str.replace(/^\.\//, '');
        // SKIP: const opts = { format, windows: true };
        assert_eq!(match_list([object Object], "*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "*/*", None), &["a/b", "a/x", "z/z", "a/a", "a/c", "x/y"]);
        assert_eq!(match_list([object Object], "*/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "*/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "*/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "./*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "./**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "./a/*/a", None), &["a/a/a"]);
        assert_eq!(match_list([object Object], "a/*", None), &["a/b", "a/x", "a/a", "a/c"]);
        assert_eq!(match_list([object Object], "a/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "a/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/a", None), &["a/a/a"]);
        assert_eq!(match_list([object Object], "*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "*/*", None), &["a/b", "a/x", "z/z", "a/a", "a/c", "x/y"]);
        assert_eq!(match_list([object Object], "*/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "*/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "*/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "./*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "./**/a/**", None), &["a", "a/a/a", "a/a/a/a", "a/a/a/a/a", "a/b", "a/x", "a/a", "a/a/b", "a/c"]);
        assert_eq!(match_list([object Object], "./a/*/a", None), &["a/a/a"]);
        assert_eq!(match_list([object Object], "a/*", None), &["a/b", "a/x", "a/a", "a/c"]);
        assert_eq!(match_list([object Object], "a/*/*", None), &["a/a/a", "a/a/b"]);
        assert_eq!(match_list([object Object], "a/*/*/*", None), &["a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/*/*/*", None), &["a/a/a/a/a"]);
        assert_eq!(match_list([object Object], "a/*/a", None), &["a/a/a"]);
        // SKIP: }
    }

}

mod windows {
    use super::*;

    #[test]
    fn should_convert_file_paths_to_posix_slashes() {
        // SKIP: {
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a/b/c.md"]);
        assert_eq!(match_list(&["a\\\\b\\\\c.md"], "**/*.md", None), &["a\\\\b\\\\c.md"]);
        // SKIP: }
    }

    #[test]
    fn should_convert_absolute_paths_to_posix_slashes() {
        // SKIP: {
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &["E:/a/b/c.md"]);
        assert_eq!(match_list(&["E:\\\\a\\\\b\\\\c.md"], "E:/**/*.md", None), &[]);
        // SKIP: }
    }

}

