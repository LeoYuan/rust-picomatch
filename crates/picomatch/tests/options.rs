use rust_picomatch::*;

mod options {
    use super::*;

    #[test]
    fn should_match_the_basename_of_file_paths_when_options_matchBase_is_true() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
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
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_not_be_case_sensitive_when_i_is_set_on_options_flags() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_not_be_case_sensitive_when_options_nocase_is_true() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_not_double_set_i_when_both_nocase_and_the_i_flag_are_set() {
        // SKIP: {
        // SKIP: const opts = { nocase: true, flags: 'i', windows: true };
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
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
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_remove_backslashes_in_glob_patterns() {
        // SKIP: {
        // SKIP: const fixtures = ['abc', '/a/b/c', '\\a\\b\\c'];
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

    #[test]
    fn should_support_the_nonegate_option() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_windows_file_paths_by_default() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_windows_absolute_paths() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_strip_leading() {
        // SKIP: {
        // SKIP: const fixtures = ['./a', './a/a/a', './a/a/a/a', './a/a/a/a/a', './a/b', './a/x', './z/z', 'a', 'a/a', 'a/a/b', 'a/c', 'b', 'x/y'].sort();
        // SKIP: const format = str => str.replace(/^\.\//, '');
        // SKIP: const opts = { format, windows: true };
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
    fn should_convert_file_paths_to_posix_slashes() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_convert_absolute_paths_to_posix_slashes() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

}

mod options_matchBase {
    use super::*;

    #[test]
    fn should_match_the_basename_of_file_paths_when_options_matchBase_is_true() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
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
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_not_be_case_sensitive_when_i_is_set_on_options_flags() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

}

mod options_nocase {
    use super::*;

    #[test]
    fn should_not_be_case_sensitive_when_options_nocase_is_true() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_not_double_set_i_when_both_nocase_and_the_i_flag_are_set() {
        // SKIP: {
        // SKIP: const opts = { nocase: true, flags: 'i', windows: true };
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
        // SKIP: match_list with raw arg: opts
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
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

}

mod options_unescape {
    use super::*;

    #[test]
    fn should_remove_backslashes_in_glob_patterns() {
        // SKIP: {
        // SKIP: const fixtures = ['abc', '/a/b/c', '\\a\\b\\c'];
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: match_list with raw arg: fixtures
        // SKIP: }
    }

}

mod options_nonegate {
    use super::*;

    #[test]
    fn should_support_the_nonegate_option() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

}

mod options_windows {
    use super::*;

    #[test]
    fn should_windows_file_paths_by_default() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_windows_absolute_paths() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_strip_leading() {
        // SKIP: {
        // SKIP: const fixtures = ['./a', './a/a/a', './a/a/a/a', './a/a/a/a/a', './a/b', './a/x', './z/z', 'a', 'a/a', 'a/a/b', 'a/c', 'b', 'x/y'].sort();
        // SKIP: const format = str => str.replace(/^\.\//, '');
        // SKIP: const opts = { format, windows: true };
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

}

mod windows {
    use super::*;

    #[test]
    fn should_convert_file_paths_to_posix_slashes() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

    #[test]
    fn should_convert_absolute_paths_to_posix_slashes() {
        // SKIP: {
        // SKIP: match_list with options object
        // SKIP: match_list with options object
        // SKIP: }
    }

}

