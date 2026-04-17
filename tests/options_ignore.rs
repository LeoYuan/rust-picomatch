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
        assert_eq!(match_list([object Object], "*", None), &["a", "b"]);
        assert_eq!(match_list([object Object], "*", None), &["b"]);
        assert_eq!(match_list([object Object], "*", None), &["b"]);
        assert_eq!(match_list([object Object], "*/*", None), &["x/y", "z/z"]);
        assert_eq!(match_list([object Object], "*/*/*", None), &["b/b/b", "b/b/c", "c/c/c", "e/f/g", "h/i/a", "x/x/x", "z/z/z"]);
        assert_eq!(match_list([object Object], "*/*/*/*", None), &[]);
        assert_eq!(match_list([object Object], "*/*/*/*/*", None), &[]);
        assert_eq!(match_list([object Object], "a/*", None), &[]);
        assert_eq!(match_list([object Object], "**/*/x", None), &["x/x/x"]);
        assert_eq!(match_list([object Object], "**/*/[b-z]", None), &["b/b/b", "b/b/c", "c/c/c", "e/f/g", "x/x/x", "x/y", "z/z", "z/z/z"]);
        assert_eq!(match_list([object Object], "*", None), &[".a", "b"]);
        assert_eq!(match_list([object Object], "*", None), &[".a", "a", "b"]);
        // SKIP: match list assertion
        // SKIP: match list assertion
        assert_eq!(match_list([object Object], "*/*/*/*", None), &[".a/a/a/a"]);
        assert_eq!(match_list([object Object], "*/*/*/*/*", None), &[]);
        assert_eq!(match_list([object Object], "a/*", None), &[]);
        assert_eq!(match_list([object Object], "**/*/x", None), &["x/x/x"]);
        assert_eq!(match_list(&["foo.js", "a/foo.js"], "**/foo.js", None), &["foo.js", "a/foo.js"]);
        assert_eq!(match_list(&["foo.js", "a/foo.js"], "**/foo.js", None), &["foo.js", "a/foo.js"]);
        assert_eq!(match_list([object Object], "!b/a", None), &["b/b", "b/c"]);
        assert_eq!(match_list([object Object], "!b/(a)", None), &["b/b", "b/c"]);
        assert_eq!(match_list([object Object], "!(b/(a))", None), &["b/b", "b/c"]);
        assert_eq!(match_list([object Object], "!(b/a)", None), &["b/b", "b/c"]);
        // SKIP: match list assertion
        assert_eq!(match_list([object Object], "**", None), &["a/c", "a/d", "a/e", "b/c"]);
        assert_eq!(match_list([object Object], "**", None), &[]);
        // SKIP: }
    }

}

