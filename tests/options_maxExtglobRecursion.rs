use rust_picomatch::*;

mod options_maxExtglobRecursion {
    use super::*;

    #[test]
    fn should_literalize_risky_repeated_extglobs_by_default() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(a|aa)').source,
        // SKIP: '^(?:\\+\\(a\\|aa\\))$'
        // SKIP: );
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(*|?)').source,
        // SKIP: '^(?:\\+\\(\\*\\|\\?\\))$'
        // SKIP: );
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(+(a))').source,
        // SKIP: '^(?:\\+\\(\\+\\(a\\)\\))$'
        // SKIP: );
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('*(+(a))').source,
        // SKIP: '^(?:\\*\\(\\+\\(a\\)\\))$'
        // SKIP: );
        assert!(!is_match("a'.repeat(20) + 'b", "+(a|aa)", None));
        assert!(!is_match("a'.repeat(12) + '!", "+(+(a))", None));
        // SKIP: }
    }

    #[test]
    fn should_preserve_non_risky_extglobs_by_default() {
        // SKIP: {
        assert!(is_match("abcabc", "+(abc)", None));
        assert!(is_match("foobar", "*(foo|bar)", None));
        assert!(is_match("a", "(a|@(b|c)|d)", None));
        assert!(is_match("fffooo", "*(*(f)*(o))", None));
        assert!(is_match("abc", "+(*)c", None));
        // SKIP: }
    }

    #[test]
    fn should_allow_limited_nested_repeated_extglobs_when_configured() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(+(a))', { maxExtglobRecursion: 1 }).source,
        // SKIP: '^(?:(?=.)(?:(?:a)+)+)$'
        // SKIP: );
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('*(+(a))', { maxExtglobRecursion: 1 }).source,
        // SKIP: '^(?:(?=.)(?:(?:a)+)*)$'
        // SKIP: );
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_still_block_ambiguous_repeated_alternation_when_recursion_is_allowed() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(a|aa)', { maxExtglobRecursion: 1 }).source,
        // SKIP: '^(?:\\+\\(a\\|aa\\))$'
        // SKIP: );
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(*|?)', { maxExtglobRecursion: 1 }).source,
        // SKIP: '^(?:\\+\\(\\*\\|\\?\\))$'
        // SKIP: );
        // SKIP: }
    }

    #[test]
    fn should_rewrite_risky_repeated_extglobs_embedded_in_larger_patterns() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('foo/+(a|aa)/bar').source,
        // SKIP: '^(?:foo\\/\\+\\(a\\|aa\\)\\/bar)$'
        // SKIP: );
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('x+(a|aa)y').source,
        // SKIP: '^(?:x\\+\\(a\\|aa\\)y)$'
        // SKIP: );
        assert!(is_match("foo/+(a|aa)/bar", "foo/+(a|aa)/bar", None));
        assert!(!is_match("foo/aa/bar", "foo/+(a|aa)/bar", None));
        assert!(is_match("x+(a|aa)y", "x+(a|aa)y", None));
        assert!(!is_match("xaay", "x+(a|aa)y", None));
        // SKIP: }
    }

    #[test]
    fn should_rewrite_star_only_repeated_extglobs_embedded_in_larger_patterns() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('pre*(*(f)*(o))post').source,
        // SKIP: '^(?:pre[fo]*post)$'
        // SKIP: );
        assert!(is_match("prefoopost", "pre*(*(f)*(o))post", None));
        // SKIP: }
    }

    #[test]
    fn should_rewrite_star_only_repeated_extglobs() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('*(*(f))').source,
        // SKIP: '^(?:(?=.)f*)$'
        // SKIP: );
        assert!(is_match("fff", "*(*(f))", None));
        // SKIP: }
    }

    #[test]
    fn should_preserve_capture_behavior_for_rewritten_repeated_extglobs() {
        // SKIP: {
        // SKIP: const embedded = makeRe('foo/+(a|aa)/bar', { capture: true });
        // SKIP: assert.strictEqual(embedded.source, '^(?:foo\\/\\+\\(a\\|aa\\)\\/bar)$');
        // SKIP: assert.deepStrictEqual(
        // SKIP: Array.from(embedded.exec('foo/+(a|aa)/bar')),
        // SKIP: ['foo/+(a|aa)/bar']
        // SKIP: );
        // SKIP: const simplified = makeRe('*(*(f)*(o))', { capture: true });
        // SKIP: assert.strictEqual(simplified.source, '^(?:(?=.)([fo]*))$');
        // SKIP: assert.deepStrictEqual(
        // SKIP: Array.from(simplified.exec('fffooo')),
        // SKIP: ['fffooo', 'fffooo']
        // SKIP: );
        // SKIP: }
    }

    #[test]
    fn should_only_rewrite_the_risky_repeated_extglob_when_adjacent_extglobs_are_present() {
        // SKIP: {
        // SKIP: assert.strictEqual(
        // SKIP: makeRe('+(a|aa)@(x)').source,
        // SKIP: '^(?:\\+\\(a\\|aa\\)(x))$'
        // SKIP: );
        assert!(is_match("+(a|aa)x", "+(a|aa)@(x)", None));
        assert!(!is_match("aaax", "+(a|aa)@(x)", None));
        // SKIP: }
    }

    #[test]
    fn should_disable_the_safeguard_when_maxExtglobRecursion_is_false() {
        // SKIP: {
        // SKIP: assert(
        // SKIP: /\(\?:a\|aa\)\+/.test(
        // SKIP: makeRe('+(a|aa)', { maxExtglobRecursion: false }).source
        // SKIP: )
        // SKIP: );
        // SKIP: assert(
        // SKIP: /\(\?:\(\?:a\)\+\)\+/.test(
        // SKIP: makeRe('+(+(a))', { maxExtglobRecursion: false }).source
        // SKIP: )
        // SKIP: );
        // SKIP: }
    }

}

