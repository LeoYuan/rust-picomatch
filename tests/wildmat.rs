use rust_picomatch::*;

mod Wildmat_git_tests {
    use super::*;

    #[test]
    fn Basic_wildmat_features() {
        // SKIP: {
        assert!(!is_match("foo", "*f", None));
        assert!(!is_match("foo", "??", None));
        assert!(!is_match("foo", "bar", None));
        assert!(!is_match("foobar", "foo\\\\*bar", None));
        assert!(is_match("?a?b", "\\\\??\\\\?b", None));
        assert!(is_match("aaaaaaabababab", "*ab", None));
        assert!(is_match("foo", "*", None));
        assert!(is_match("foo", "*foo*", None));
        assert!(is_match("foo", "???", None));
        assert!(is_match("foo", "f*", None));
        assert!(is_match("foo", "foo", None));
        assert!(is_match("foobar", "*ob*a*r*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_recursion() {
        // SKIP: {
        assert!(!is_match("-adobe-courier-bold-o-normal--12-120-75-75-/-70-iso8859-1", "-*-*-*-*-*-*-12-*-*-*-m-*-*-*", None));
        assert!(!is_match("-adobe-courier-bold-o-normal--12-120-75-75-X-70-iso8859-1", "-*-*-*-*-*-*-12-*-*-*-m-*-*-*", None));
        assert!(!is_match("ab/cXd/efXg/hi", "*X*i", None));
        assert!(!is_match("ab/cXd/efXg/hi", "*Xg*i", None));
        assert!(!is_match("abcd/abcdefg/abcdefghijk/abcdefghijklmnop.txtz", "**/*a*b*g*n*t", None));
        assert!(!is_match("foo", "*/*/*", None));
        assert!(!is_match("foo", "fo", None));
        assert!(!is_match("foo/bar", "*/*/*", None));
        assert!(!is_match("foo/bar", "foo?bar", None));
        assert!(!is_match("foo/bb/aa/rr", "*/*/*", None));
        assert!(!is_match("foo/bba/arr", "foo*", None));
        assert!(!is_match("foo/bba/arr", "foo**", None));
        assert!(!is_match("foo/bba/arr", "foo/*", None));
        assert!(!is_match("foo/bba/arr", "foo/**arr", None));
        assert!(!is_match("foo/bba/arr", "foo/**z", None));
        assert!(!is_match("foo/bba/arr", "foo/*arr", None));
        assert!(!is_match("foo/bba/arr", "foo/*z", None));
        assert!(!is_match("XXX/adobe/courier/bold/o/normal//12/120/75/75/X/70/iso8859/1", "XXX/*/*/*/*/*/*/12/*/*/*/m/*/*/*", None));
        assert!(is_match("-adobe-courier-bold-o-normal--12-120-75-75-m-70-iso8859-1", "-*-*-*-*-*-*-12-*-*-*-m-*-*-*", None));
        assert!(is_match("ab/cXd/efXg/hi", "**/*X*/**/*i", None));
        assert!(is_match("ab/cXd/efXg/hi", "*/*X*/*/*i", None));
        assert!(is_match("abcd/abcdefg/abcdefghijk/abcdefghijklmnop.txt", "**/*a*b*g*n*t", None));
        assert!(is_match("abcXdefXghi", "*X*i", None));
        assert!(is_match("foo", "foo", None));
        assert!(is_match("foo/bar", "foo/*", None));
        assert!(is_match("foo/bar", "foo/bar", None));
        assert!(is_match("foo/bar", "foo[/]bar", None));
        assert!(is_match("foo/bb/aa/rr", "**/**/**", None));
        assert!(is_match("foo/bba/arr", "*/*/*", None));
        assert!(is_match("foo/bba/arr", "foo/**", None));
        // SKIP: }
    }

}

