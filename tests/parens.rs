use rust_picomatch::*;

mod parens_non_extglobs {
    use super::*;

    #[test]
    fn should_support_stars_following_parens() {
        // SKIP: {
        assert!(is_match("a", "(a)*", None));
        assert!(is_match("az", "(a)*", None));
        assert!(!is_match("zz", "(a)*", None));
        assert!(is_match("ab", "(a|b)*", None));
        assert!(is_match("abc", "(a|b)*", None));
        assert!(is_match("aa", "(a)*", None));
        assert!(is_match("aaab", "(a|b)*", None));
        assert!(is_match("aaabbb", "(a|b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_single_stars() {
        // SKIP: {
        assert!(!is_match("a/b", "(a)*", None));
        assert!(!is_match("a/b", "(a|b)*", None));
        // SKIP: }
    }

}

