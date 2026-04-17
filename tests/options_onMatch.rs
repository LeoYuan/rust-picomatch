use rust_picomatch::*;

mod options_onMatch {
    use super::*;

    #[test]
    fn should_call_options_onMatch_on_each_matching_string() {
        // SKIP: {
        // SKIP: const fixtures = ['a', './a', 'b', 'a/a', './a/b', 'a/c', './a/x', './a/a/a', 'a/a/b', './a/a/a/a', './a/a/a/a/a', 'x/y', './z/z'];
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: equal(match(fixtures, '*', options()), ['a', 'b']);
        // SKIP: equal(match(fixtures, '**/a/**', options()), ['a', 'a/a', 'a/c', 'a/b', 'a/x', 'a/a/a', 'a/a/b', 'a/a/a/a', 'a/a/a/a/a']);
        // SKIP: equal(match(fixtures, '*/*', options()), ['a/a', 'a/b', 'a/c', 'a/x', 'x/y', 'z/z']);
        // SKIP: equal(match(fixtures, '*/*/*', options()), ['a/a/a', 'a/a/b']);
        // SKIP: equal(match(fixtures, '*/*/*/*', options()), ['a/a/a/a']);
        // SKIP: equal(match(fixtures, '*/*/*/*/*', options()), ['a/a/a/a/a']);
        // SKIP: equal(match(fixtures, './*', options()), ['a', 'b']);
        // SKIP: equal(match(fixtures, './**/a/**', options()), ['a', 'a/a', 'a/b', 'a/c', 'a/x', 'a/a/a', 'a/a/b', 'a/a/a/a', 'a/a/a/a/a']);
        // SKIP: equal(match(fixtures, './a/*/a', options()), ['a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*', options()), ['a/a', 'a/b', 'a/c', 'a/x']);
        // SKIP: equal(match(fixtures, 'a/*/*', options()), ['a/a/a', 'a/a/b']);
        // SKIP: equal(match(fixtures, 'a/*/*/*', options()), ['a/a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*/*/*/*', options()), ['a/a/a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*/a', options()), ['a/a/a']);
        // SKIP: }
    }

}

