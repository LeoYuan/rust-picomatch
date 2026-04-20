use rust_picomatch::*;

mod options_format {
    use super::*;

    #[test]
    fn should_match_the_string_returned_by_options_format() {
        // SKIP: {
        // SKIP: const opts = { format: str => str.replace(/\\/g, '/').replace(/^\.\//, ''), strictSlashes: true };
        // SKIP: const fixtures = ['a', './a', 'b', 'a/a', './a/b', 'a/c', './a/x', './a/a/a', 'a/a/b', './a/a/a/a', './a/a/a/a/a', 'x/y', './z/z'];
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: opts
        // SKIP: isMatch with raw arg: { ...opts, windows: false }
        // SKIP: isMatch with raw arg: opts
        // SKIP: equal(match(fixtures, '*', opts), ['a', 'b']);
        // SKIP: equal(match(fixtures, '**/a/**', opts), ['a/a', 'a/c', 'a/b', 'a/x', 'a/a/a', 'a/a/b', 'a/a/a/a', 'a/a/a/a/a']);
        // SKIP: equal(match(fixtures, '*/*', opts), ['a/a', 'a/b', 'a/c', 'a/x', 'x/y', 'z/z']);
        // SKIP: equal(match(fixtures, '*/*/*', opts), ['a/a/a', 'a/a/b']);
        // SKIP: equal(match(fixtures, '*/*/*/*', opts), ['a/a/a/a']);
        // SKIP: equal(match(fixtures, '*/*/*/*/*', opts), ['a/a/a/a/a']);
        // SKIP: equal(match(fixtures, '*', opts), ['a', 'b']);
        // SKIP: equal(match(fixtures, '**/a/**', opts), ['a/a', 'a/c', 'a/b', 'a/x', 'a/a/a', 'a/a/b', 'a/a/a/a', 'a/a/a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*/a', opts), ['a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*', opts), ['a/a', 'a/b', 'a/c', 'a/x']);
        // SKIP: equal(match(fixtures, 'a/*/*', opts), ['a/a/a', 'a/a/b']);
        // SKIP: equal(match(fixtures, 'a/*/*/*', opts), ['a/a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*/*/*/*', opts), ['a/a/a/a/a']);
        // SKIP: equal(match(fixtures, 'a/*/a', opts), ['a/a/a']);
        // SKIP: }
    }

}

