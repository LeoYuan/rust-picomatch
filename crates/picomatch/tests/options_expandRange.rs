use rust_picomatch::*;

mod options_expandRange {
    use super::*;

    #[test]
    fn should_support_a_custom_function_for_expanding_ranges_in_brace_patterns() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        assert!(is_match("a/99", "a/{1..100}", None));
        // SKIP: expandRange(a, b) {
        // SKIP: return `(${fill(a, b, { toRegex: true })})`;
        // SKIP: }
        // SKIP: }));
        // SKIP: }
    }

}

