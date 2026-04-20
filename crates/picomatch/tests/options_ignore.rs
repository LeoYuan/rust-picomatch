use rust_picomatch::*;

mod options_ignore {
    use super::*;

    #[test]
    fn should_not_match_ignored_patterns() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_filter_out_ignored_patterns() {
        // SKIP: {
        // SKIP: const opts = { ignore: ['a/**'], strictSlashes: true };
        // SKIP: const dotOpts = { ...opts, dot: true };
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        // SKIP: match_list with raw arg: globs
        assert_eq!(match_list(&["foo.js", "a/foo.js"], "**/foo.js", None), &["foo.js", "a/foo.js"]);
        // SKIP: match_list with options object
        // SKIP: match_list with raw arg: negations
        // SKIP: match_list with raw arg: negations
        // SKIP: match_list with raw arg: negations
        // SKIP: match_list with raw arg: negations
        // SKIP: match_list with raw arg: negations
        // SKIP: match_list with raw arg: negations
        // SKIP: match_list with raw arg: negations
        // SKIP: }
    }

}

