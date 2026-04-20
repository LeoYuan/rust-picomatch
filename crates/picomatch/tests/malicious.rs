use rust_picomatch::*;

mod handling_of_potential_regex_exploits {
    use super::*;

    #[test]
    fn should_support_long_escape_sequences() {
        // SKIP: {
        // SKIP: if (process.platform !== 'win32') {
        // SKIP: assert(isMatch('\\A', `${repeat(65500)}A`));
        // SKIP: }
        // SKIP: assert(isMatch('A', `!${repeat(65500)}A`));
        // SKIP: assert(isMatch('A', `!(${repeat(65500)}A)`));
        // SKIP: assert(!isMatch('A', `[!(${repeat(65500)}A`));
        // SKIP: }
    }

    #[test]
    fn should_throw_an_error_when_the_pattern_is_too_long() {
        // SKIP: {
        // SKIP: assert.throws(() => isMatch('foo', '*'.repeat(65537)), /exceeds maximum allowed/);
        // SKIP: assert.throws(() => isMatch('A', `!(${repeat(65536)}A)`), /exceeds maximum allowed/);
        // SKIP: }
    }

    #[test]
    fn should_allow_max_bytes_to_be_customized() {
        // SKIP: {
        // SKIP: assert.throws(() => {
        // SKIP: isMatch with options object
        // SKIP: }, /Input length: 504, exceeds maximum allowed length: 499/);
        // SKIP: }
    }

    #[test]
    fn should_be_able_to_accept_Object_instance_properties() {
        // SKIP: {
        assert!(is_match("constructor", "constructor", None));
        assert!(is_match("__proto__", "__proto__", None));
        assert!(is_match("toString", "toString", None));
        // SKIP: }
    }

    #[test]
    fn should_not_expose_internal_prototype_properties() {
        // SKIP: {
        // SKIP: assert.equal(makeRe('[[:constructor:]]').toString(), '/^(?:[[:constructor:]\\])$/');
        assert!(!is_match("f }]", "[[:constructor:]]", None));
        assert!(!is_match("a }]", "[[:constructor:]]", None));
        // SKIP: }
    }

}

