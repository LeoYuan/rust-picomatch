use rust_picomatch::*;

mod picomatch {
    use super::*;

    #[test]
    fn should_get_the_base_and_glob_from_a_pattern() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('foo/bar'), ['foo/bar', '']);
        // SKIP: assert.deepStrictEqual(both('foo/@bar'), ['foo/@bar', '']);
        // SKIP: assert.deepStrictEqual(both('foo/@bar\\+'), ['foo/@bar\\+', '']);
        // SKIP: assert.deepStrictEqual(both('foo/bar+'), ['foo/bar+', '']);
        // SKIP: assert.deepStrictEqual(both('foo/bar*'), ['foo', 'bar*']);
        // SKIP: }
    }

    #[test]
    fn should_handle_leading() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/bar/*.js'), {
        // SKIP: input: './foo/bar/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_braces() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('foo/{a,b,c}/*.js', { scanToEnd: true }), {
        // SKIP: input: 'foo/{a,b,c}/*.js',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: 'foo',
        // SKIP: glob: '{a,b,c}/*.js',
        // SKIP: isBrace: true,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_globstars() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/**/*.js', { scanToEnd: true }), {
        // SKIP: input: './foo/**/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo',
        // SKIP: glob: '**/*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: true,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_extglobs() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/@(foo)/*.js'), {
        // SKIP: input: './foo/@(foo)/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo',
        // SKIP: glob: '@(foo)/*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_extglobs_and_globstars() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/@(bar)/**/*.js', { parts: true }), {
        // SKIP: input: './foo/@(bar)/**/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo',
        // SKIP: glob: '@(bar)/**/*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: true,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false,
        // SKIP: slashes: [1, 5, 12, 15],
        // SKIP: parts: ['foo', '@(bar)', '**', '*.js']
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_handle_leading_1() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('!foo/bar/*.js'), {
        // SKIP: input: '!foo/bar/*.js',
        // SKIP: prefix: '!',
        // SKIP: start: 1,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: true,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_negated_extglobs_at_the_begining() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('!(foo)*'), {
        // SKIP: input: '!(foo)*',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: '',
        // SKIP: glob: '!(foo)*',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: true
        // SKIP: });
        // SKIP: assert.deepStrictEqual(scan('!(foo)'), {
        // SKIP: input: '!(foo)',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: '',
        // SKIP: glob: '!(foo)',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: true
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_not_detect_negated_extglobs_in_the_middle() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('test/!(foo)/*'), {
        // SKIP: input: 'test/!(foo)/*',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: 'test',
        // SKIP: glob: '!(foo)/*',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_handle_leading_when_negated() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./!foo/bar/*.js'), {
        // SKIP: input: './!foo/bar/*.js',
        // SKIP: prefix: './!',
        // SKIP: start: 3,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: true,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: assert.deepStrictEqual(scan('!./foo/bar/*.js'), {
        // SKIP: input: '!./foo/bar/*.js',
        // SKIP: prefix: '!./',
        // SKIP: start: 3,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: true,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_recognize_leading() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('./(a|b)'), '');
        // SKIP: }
    }

    #[test]
    fn should_strip_glob_magic_to_return_base_path() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('.'), '.');
        // SKIP: assert.strictEqual(base('.*'), '');
        // SKIP: assert.strictEqual(base('/.*'), '/');
        // SKIP: assert.strictEqual(base('/.*/'), '/');
        // SKIP: assert.strictEqual(base('a/.*/b'), 'a');
        // SKIP: assert.strictEqual(base('a*/.*/b'), '');
        // SKIP: assert.strictEqual(base('*/a/b/c'), '');
        // SKIP: assert.strictEqual(base('*'), '');
        // SKIP: assert.strictEqual(base('*/'), '');
        // SKIP: assert.strictEqual(base('*/*'), '');
        // SKIP: assert.strictEqual(base('*/*/'), '');
        // SKIP: assert.strictEqual(base('**'), '');
        // SKIP: assert.strictEqual(base('**/'), '');
        // SKIP: assert.strictEqual(base('**/*'), '');
        // SKIP: assert.strictEqual(base('**/*/'), '');
        // SKIP: assert.strictEqual(base('/*.js'), '/');
        // SKIP: assert.strictEqual(base('*.js'), '');
        // SKIP: assert.strictEqual(base('**/*.js'), '');
        // SKIP: assert.strictEqual(base('/root/path/to/*.js'), '/root/path/to');
        // SKIP: assert.strictEqual(base('[a-z]'), '');
        // SKIP: assert.strictEqual(base('chapter/foo [bar]/'), 'chapter');
        // SKIP: assert.strictEqual(base('path/!/foo'), 'path/!/foo');
        // SKIP: assert.strictEqual(base('path/!/foo/'), 'path/!/foo/');
        // SKIP: assert.strictEqual(base('path/!subdir/foo.js'), 'path/!subdir/foo.js');
        // SKIP: assert.strictEqual(base('path/**/*'), 'path');
        // SKIP: assert.strictEqual(base('path/**/subdir/foo.*'), 'path');
        // SKIP: assert.strictEqual(base('path/*/foo'), 'path');
        // SKIP: assert.strictEqual(base('path/*/foo/'), 'path');
        // SKIP: assert.strictEqual(base('path/+/foo'), 'path/+/foo', 'plus sign must be escaped');
        // SKIP: assert.strictEqual(base('path/+/foo/'), 'path/+/foo/', 'plus sign must be escaped');
        // SKIP: assert.strictEqual(base('path/?/foo'), 'path', 'qmarks must be escaped');
        // SKIP: assert.strictEqual(base('path/?/foo/'), 'path', 'qmarks must be escaped');
        // SKIP: assert.strictEqual(base('path/@/foo'), 'path/@/foo');
        // SKIP: assert.strictEqual(base('path/@/foo/'), 'path/@/foo/');
        // SKIP: assert.strictEqual(base('path/[a-z]'), 'path');
        // SKIP: assert.strictEqual(base('path/subdir/**/foo.js'), 'path/subdir');
        // SKIP: assert.strictEqual(base('path/to/*.js'), 'path/to');
        // SKIP: }
    }

    #[test]
    fn should_respect_escaped_characters() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('path/\\*\\*/subdir/foo.*'), 'path/\\*\\*/subdir');
        // SKIP: assert.strictEqual(base('path/\\[\\*\\]/subdir/foo.*'), 'path/\\[\\*\\]/subdir');
        // SKIP: assert.strictEqual(base('path/\\[foo bar\\]/subdir/foo.*'), 'path/\\[foo bar\\]/subdir');
        // SKIP: assert.strictEqual(base('path/\\[bar]/'), 'path/\\[bar]/');
        // SKIP: assert.strictEqual(base('path/\\[bar]'), 'path/\\[bar]');
        // SKIP: assert.strictEqual(base('[bar]'), '');
        // SKIP: assert.strictEqual(base('[bar]/'), '');
        // SKIP: assert.strictEqual(base('./\\[bar]'), '\\[bar]');
        // SKIP: assert.strictEqual(base('\\[bar]/'), '\\[bar]/');
        // SKIP: assert.strictEqual(base('\\[bar\\]/'), '\\[bar\\]/');
        // SKIP: assert.strictEqual(base('[bar\\]/'), '[bar\\]/');
        // SKIP: assert.strictEqual(base('path/foo \\[bar]/'), 'path/foo \\[bar]/');
        // SKIP: assert.strictEqual(base('\\[bar]'), '\\[bar]');
        // SKIP: assert.strictEqual(base('[bar\\]'), '[bar\\]');
        // SKIP: }
    }

    #[test]
    fn should_return_full_non_glob_paths() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('path'), 'path');
        // SKIP: assert.strictEqual(base('path/foo'), 'path/foo');
        // SKIP: assert.strictEqual(base('path/foo/'), 'path/foo/');
        // SKIP: assert.strictEqual(base('path/foo/bar.js'), 'path/foo/bar.js');
        // SKIP: }
    }

    #[test]
    fn should_not_return_glob_when_noext_is_true() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/bar/*.js', { noext: true }), {
        // SKIP: input: './foo/bar/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo/bar/*.js',
        // SKIP: glob: '',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: false,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_respect_nonegate_opts() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('!foo/bar/*.js', { nonegate: true }), {
        // SKIP: input: '!foo/bar/*.js',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: '!foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_return_parts_of_the_pattern() {
        // SKIP: {
        // SKIP: assertParts('./foo', ['foo']);
        // SKIP: assertParts('../foo', ['..', 'foo']);
        // SKIP: assertParts('foo/bar', ['foo', 'bar']);
        // SKIP: assertParts('foo/*', ['foo', '*']);
        // SKIP: assertParts('foo/**', ['foo', '**']);
        // SKIP: assertParts('foo/**/*', ['foo', '**', '*']);
        // SKIP: assertParts('フォルダ/**/*', ['フォルダ', '**', '*']);
        // SKIP: assertParts('foo/!(abc)', ['foo', '!(abc)']);
        // SKIP: assertParts('c/!(z)/v', ['c', '!(z)', 'v']);
        // SKIP: assertParts('c/@(z)/v', ['c', '@(z)', 'v']);
        // SKIP: assertParts('foo/(bar|baz)', ['foo', '(bar|baz)']);
        // SKIP: assertParts('foo/(bar|baz)*', ['foo', '(bar|baz)*']);
        // SKIP: assertParts('**/*(W*, *)*', ['**', '*(W*, *)*']);
        // SKIP: assertParts('a/**@(/x|/z)/*.md', ['a', '**@(/x|/z)', '*.md']);
        // SKIP: assertParts('foo/(bar|baz)/*.js', ['foo', '(bar|baz)', '*.js']);
        // SKIP: assertParts('XXX/*/*/12/*/*/m/*/*', ['XXX', '*', '*', '12', '*', '*', 'm', '*', '*']);
        // SKIP: assertParts('foo/\\"**\\"/bar', ['foo', '\\"**\\"', 'bar']);
        // SKIP: assertParts('[0-9]/[0-9]', ['[0-9]', '[0-9]']);
        // SKIP: assertParts('foo/[0-9]/[0-9]', ['foo', '[0-9]', '[0-9]']);
        // SKIP: assertParts('foo[0-9]/bar[0-9]', ['foo[0-9]', 'bar[0-9]']);
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_nested_glob() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/**/test/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_flat_file() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/test/wow.js'), 'js/test/wow.js'); // differs
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_character_class_pattern() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/t[a-z]st}/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_extglob() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/t+(wo|est)/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_path_with_non_exglob_parens() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('(a|b)'), '');
        // SKIP: assert.strictEqual(base('foo/(a|b)'), 'foo');
        // SKIP: assert.strictEqual(base('/(a|b)'), '/');
        // SKIP: assert.strictEqual(base('a/(b c)'), 'a');
        // SKIP: assert.strictEqual(base('foo/(b c)/baz'), 'foo');
        // SKIP: assert.strictEqual(base('a/(b c)/'), 'a');
        // SKIP: assert.strictEqual(base('a/(b c)/d'), 'a');
        // SKIP: assert.strictEqual(base('a/(b c)', { noparen: true }), 'a/(b c)');
        // SKIP: assert.strictEqual(base('a/(b c)/', { noparen: true }), 'a/(b c)/');
        // SKIP: assert.strictEqual(base('a/(b c)/d', { noparen: true }), 'a/(b c)/d');
        // SKIP: assert.strictEqual(base('foo/(b c)/baz', { noparen: true }), 'foo/(b c)/baz');
        // SKIP: assert.strictEqual(base('path/(foo bar)/subdir/foo.*', { noparen: true }), 'path/(foo bar)/subdir');
        // SKIP: assert.strictEqual(base('a/\\(b c)'), 'a/\\(b c)', 'parens must be escaped');
        // SKIP: assert.strictEqual(base('a/\\+\\(b c)/foo'), 'a/\\+\\(b c)/foo', 'parens must be escaped');
        // SKIP: assert.strictEqual(base('js/t(wo|est)/*.js'), 'js');
        // SKIP: assert.strictEqual(base('js/t/(wo|est)/*.js'), 'js/t');
        // SKIP: assert.strictEqual(base('path/(foo bar)/subdir/foo.*'), 'path', 'parens must be escaped');
        // SKIP: assert.strictEqual(base('path/(foo/bar|baz)'), 'path');
        // SKIP: assert.strictEqual(base('path/(foo/bar|baz)/'), 'path');
        // SKIP: assert.strictEqual(base('path/(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/\\(foo/bar|baz)/'), 'path/\\(foo/bar|baz)/');
        // SKIP: assert.strictEqual(base('path/\\*(a|b)'), 'path');
        // SKIP: assert.strictEqual(base('path/\\*(a|b)/subdir/foo.*'), 'path');
        // SKIP: assert.strictEqual(base('path/\\*/(a|b)/subdir/foo.*'), 'path/\\*');
        // SKIP: assert.strictEqual(base('path/\\*\\(a\\|b\\)/subdir/foo.*'), 'path/\\*\\(a\\|b\\)/subdir');
        // SKIP: }
    }

    #[test]
    fn should_support_simple_globs_with_backslash_path_separator() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('C:\\path\\*.js'), 'C:\\path\\*.js');
        // SKIP: assert.strictEqual(base('C:\\\\path\\\\*.js'), '');
        // SKIP: assert.strictEqual(base('C:\\\\path\\*.js'), 'C:\\\\path\\*.js');
        // SKIP: }
    }

    #[test]
    fn should_parse_globs() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('!foo'), ['foo', '']);
        // SKIP: assert.deepStrictEqual(both('*'), ['', '*']);
        // SKIP: assert.deepStrictEqual(both('**'), ['', '**']);
        // SKIP: assert.deepStrictEqual(both('**/*.md'), ['', '**/*.md']);
        // SKIP: assert.deepStrictEqual(both('**/*.min.js'), ['', '**/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('**/*foo.js'), ['', '**/*foo.js']);
        // SKIP: assert.deepStrictEqual(both('**/.*'), ['', '**/.*']);
        // SKIP: assert.deepStrictEqual(both('**/d'), ['', '**/d']);
        // SKIP: assert.deepStrictEqual(both('*.*'), ['', '*.*']);
        // SKIP: assert.deepStrictEqual(both('*.js'), ['', '*.js']);
        // SKIP: assert.deepStrictEqual(both('*.md'), ['', '*.md']);
        // SKIP: assert.deepStrictEqual(both('*.min.js'), ['', '*.min.js']);
        // SKIP: assert.deepStrictEqual(both('*/*'), ['', '*/*']);
        // SKIP: assert.deepStrictEqual(both('*/*/*/*'), ['', '*/*/*/*']);
        // SKIP: assert.deepStrictEqual(both('*/*/*/e'), ['', '*/*/*/e']);
        // SKIP: assert.deepStrictEqual(both('*/b/*/e'), ['', '*/b/*/e']);
        // SKIP: assert.deepStrictEqual(both('*b'), ['', '*b']);
        // SKIP: assert.deepStrictEqual(both('.*'), ['', '.*']);
        // SKIP: assert.deepStrictEqual(both('*'), ['', '*']);
        // SKIP: assert.deepStrictEqual(both('a/**/j/**/z/*.md'), ['a', '**/j/**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**/z/*.md'), ['a', '**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('node_modules/*-glob/**/*.js'), ['node_modules', '*-glob/**/*.js']);
        // SKIP: assert.deepStrictEqual(both('{a/b/{c,/foo.js}/e.f.g}'), ['', '{a/b/{c,/foo.js}/e.f.g}']);
        // SKIP: assert.deepStrictEqual(both('.a*'), ['', '.a*']);
        // SKIP: assert.deepStrictEqual(both('.b*'), ['', '.b*']);
        // SKIP: assert.deepStrictEqual(both('/*'), ['/', '*']);
        // SKIP: assert.deepStrictEqual(both('a/***'), ['a', '***']);
        // SKIP: assert.deepStrictEqual(both('a/**/b/*.{foo,bar}'), ['a', '**/b/*.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/**/c/*'), ['a', '**/c/*']);
        // SKIP: assert.deepStrictEqual(both('a/**/c/*.md'), ['a', '**/c/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**/e'), ['a', '**/e']);
        // SKIP: assert.deepStrictEqual(both('a/**/j/**/z/*.md'), ['a', '**/j/**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**/z/*.md'), ['a', '**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**c*'), ['a', '**c*']);
        // SKIP: assert.deepStrictEqual(both('a/**c/*'), ['a', '**c/*']);
        // SKIP: assert.deepStrictEqual(both('a/*/*/e'), ['a', '*/*/e']);
        // SKIP: assert.deepStrictEqual(both('a/*/c/*.md'), ['a', '*/c/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/**/c{d,e}/**/xyz.md'), ['a/b', '**/c{d,e}/**/xyz.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/**/e'), ['a/b', '**/e']);
        // SKIP: assert.deepStrictEqual(both('a/b/*.{foo,bar}'), ['a/b', '*.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/b/*/e'), ['a/b', '*/e']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git/'), ['a/b/.git/', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git/**'), ['a/b/.git', '**']);
        // SKIP: assert.deepStrictEqual(both('a/b/.{foo,bar}'), ['a/b', '.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/*'), ['a/b/c', '*']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/**/*.min.js'), ['a/b/c', '**/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/*.md'), ['a/b/c', '*.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/.*.md'), ['a/b/c', '.*.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,b}}/{a,b}/abc.foo.js'), ['a/b', '{c,.gitignore,{a,b}}/{a,b}/abc.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/.gitignore}'), ['a/b', '{c,/.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/'), ['a/b', '{c,d}/']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e/f.g'), ['a/b', '{c,d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('b/*/*/*'), ['b', '*/*/*']);
        // SKIP: }
    }

    #[test]
    fn should_support_file_extensions() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('.md'), ['.md', '']);
        // SKIP: }
    }

    #[test]
    fn should_support_negation_pattern() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('!*.min.js'), ['', '*.min.js']);
        // SKIP: assert.deepStrictEqual(both('!foo'), ['foo', '']);
        // SKIP: assert.deepStrictEqual(both('!foo/*.js'), ['foo', '*.js']);
        // SKIP: assert.deepStrictEqual(both('!foo/(a|b).min.js'), ['foo', '(a|b).min.js']);
        // SKIP: assert.deepStrictEqual(both('!foo/[a-b].min.js'), ['foo', '[a-b].min.js']);
        // SKIP: assert.deepStrictEqual(both('!foo/{a,b}.min.js'), ['foo', '{a,b}.min.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/!foo'), ['a/b/c/!foo', '']);
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('/a/b/!(a|b)/e.f.g/'), ['/a/b', '!(a|b)/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('/a/b/@(a|b)/e.f.g/'), ['/a/b', '@(a|b)/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('@(a|b)/e.f.g/'), ['', '@(a|b)/e.f.g/']);
        // SKIP: assert.strictEqual(base('path/!(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/*(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/+(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/?(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/@(to|from)'), 'path');
        // SKIP: }
    }

    #[test]
    fn should_support_regex_character_classes() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.deepStrictEqual(both('[a-c]b*'), ['', '[a-c]b*']);
        // SKIP: assert.deepStrictEqual(both('[a-j]*[^c]'), ['', '[a-j]*[^c]']);
        // SKIP: assert.deepStrictEqual(both('[a-j]*[^c]b/c'), ['', '[a-j]*[^c]b/c']);
        // SKIP: assert.deepStrictEqual(both('[a-j]*[^c]bc'), ['', '[a-j]*[^c]bc']);
        // SKIP: assert.deepStrictEqual(both('[ab][ab]'), ['', '[ab][ab]']);
        // SKIP: assert.deepStrictEqual(both('foo/[a-b].min.js'), ['foo', '[a-b].min.js']);
        // SKIP: assert.strictEqual(base('path/foo[a\\/]/', opts), 'path');
        // SKIP: assert.strictEqual(base('path/foo\\[a\\/]/', opts), 'path/foo[a\\/]/');
        // SKIP: assert.strictEqual(base('foo[a\\/]', opts), '');
        // SKIP: assert.strictEqual(base('foo\\[a\\/]', opts), 'foo[a\\/]');
        // SKIP: }
    }

    #[test]
    fn should_support_qmarks() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('?'), ['', '?']);
        // SKIP: assert.deepStrictEqual(both('?/?'), ['', '?/?']);
        // SKIP: assert.deepStrictEqual(both('??'), ['', '??']);
        // SKIP: assert.deepStrictEqual(both('???'), ['', '???']);
        // SKIP: assert.deepStrictEqual(both('?a'), ['', '?a']);
        // SKIP: assert.deepStrictEqual(both('?b'), ['', '?b']);
        // SKIP: assert.deepStrictEqual(both('a?b'), ['', 'a?b']);
        // SKIP: assert.deepStrictEqual(both('a/?/c.js'), ['a', '?/c.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c.md'), ['a', '?/c.md']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/*/f.js'), ['a', '?/c/?/*/f.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/*/f.md'), ['a', '?/c/?/*/f.md']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/e.js'), ['a', '?/c/?/e.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/e.md'), ['a', '?/c/?/e.md']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/???/e.js'), ['a', '?/c/???/e.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/???/e.md'), ['a', '?/c/???/e.md']);
        // SKIP: assert.deepStrictEqual(both('a/??/c.js'), ['a', '??/c.js']);
        // SKIP: assert.deepStrictEqual(both('a/??/c.md'), ['a', '??/c.md']);
        // SKIP: assert.deepStrictEqual(both('a/???/c.js'), ['a', '???/c.js']);
        // SKIP: assert.deepStrictEqual(both('a/???/c.md'), ['a', '???/c.md']);
        // SKIP: assert.deepStrictEqual(both('a/????/c.js'), ['a', '????/c.js']);
        // SKIP: }
    }

    #[test]
    fn should_support_non_glob_patterns() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both(''), ['', '']);
        // SKIP: assert.deepStrictEqual(both('.'), ['.', '']);
        // SKIP: assert.deepStrictEqual(both('a'), ['a', '']);
        // SKIP: assert.deepStrictEqual(both('.a'), ['.a', '']);
        // SKIP: assert.deepStrictEqual(both('/a'), ['/a', '']);
        // SKIP: assert.deepStrictEqual(both('a/'), ['a/', '']);
        // SKIP: assert.deepStrictEqual(both('/a/'), ['/a/', '']);
        // SKIP: assert.deepStrictEqual(both('/a/b/c'), ['/a/b/c', '']);
        // SKIP: assert.deepStrictEqual(both('/a/b/c/'), ['/a/b/c/', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/'), ['a/b/c/', '']);
        // SKIP: assert.deepStrictEqual(both('a.min.js'), ['a.min.js', '']);
        // SKIP: assert.deepStrictEqual(both('a/.x.md'), ['a/.x.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.gitignore'), ['a/b/.gitignore', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/d.md'), ['a/b/c/d.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/d.e.f/g.min.js'), ['a/b/c/d.e.f/g.min.js', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git'), ['a/b/.git', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git/'), ['a/b/.git/', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c'), ['a/b/c', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c.d/e.md'), ['a/b/c.d/e.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c.md'), ['a/b/c.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c.min.js'), ['a/b/c.min.js', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/git/'), ['a/b/git/', '']);
        // SKIP: assert.deepStrictEqual(both('aa'), ['aa', '']);
        // SKIP: assert.deepStrictEqual(both('ab'), ['ab', '']);
        // SKIP: assert.deepStrictEqual(both('bb'), ['bb', '']);
        // SKIP: assert.deepStrictEqual(both('c.md'), ['c.md', '']);
        // SKIP: assert.deepStrictEqual(both('foo'), ['foo', '']);
        // SKIP: }
    }

    #[test]
    fn should_recognize_brace_sets() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('path/{to,from}'), 'path');
        // SKIP: assert.strictEqual(base('path/{foo,bar}/'), 'path');
        // SKIP: assert.strictEqual(base('js/{src,test}/*.js'), 'js');
        // SKIP: assert.strictEqual(base('{a,b}'), '');
        // SKIP: assert.strictEqual(base('/{a,b}'), '/');
        // SKIP: assert.strictEqual(base('/{a,b}/'), '/');
        // SKIP: }
    }

    #[test]
    fn should_recognize_brace_ranges() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/test{0..9}/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_respect_brace_enclosures_with_embedded_separators() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.strictEqual(base('path/{,/,bar/baz,qux}/', opts), 'path');
        // SKIP: assert.strictEqual(base('path/\\{,/,bar/baz,qux}/', opts), 'path/{,/,bar/baz,qux}/');
        // SKIP: assert.strictEqual(base('path/\\{,/,bar/baz,qux\\}/', opts), 'path/{,/,bar/baz,qux}/');
        // SKIP: assert.strictEqual(base('/{,/,bar/baz,qux}/', opts), '/');
        // SKIP: assert.strictEqual(base('/\\{,/,bar/baz,qux}/', opts), '/{,/,bar/baz,qux}/');
        // SKIP: assert.strictEqual(base('{,/,bar/baz,qux}', opts), '');
        // SKIP: assert.strictEqual(base('\\{,/,bar/baz,qux\\}', opts), '{,/,bar/baz,qux}');
        // SKIP: assert.strictEqual(base('\\{,/,bar/baz,qux}/', opts), '{,/,bar/baz,qux}/');
        // SKIP: }
    }

    #[test]
    fn should_handle_escaped_nested_braces() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.strictEqual(base('\\{../,./,\\{bar,/baz},qux}', opts), '{../,./,{bar,/baz},qux}');
        // SKIP: assert.strictEqual(base('\\{../,./,\\{bar,/baz},qux}/', opts), '{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/\\{,/,bar/{baz,qux}}/', opts), 'path/{,/,bar/{baz,qux}}/');
        // SKIP: assert.strictEqual(base('path/\\{../,./,\\{bar,/baz},qux}/', opts), 'path/{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/\\{../,./,\\{bar,/baz},qux}/', opts), 'path/{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/\\{../,./,{bar,/baz},qux}/', opts), 'path/{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/{,/,bar/\\{baz,qux}}/', opts), 'path');
        // SKIP: }
    }

    #[test]
    fn should_recognize_escaped_braces() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.strictEqual(base('\\{foo,bar\\}', opts), '{foo,bar}');
        // SKIP: assert.strictEqual(base('\\{foo,bar\\}/', opts), '{foo,bar}/');
        // SKIP: assert.strictEqual(base('\\{foo,bar}/', opts), '{foo,bar}/');
        // SKIP: assert.strictEqual(base('path/\\{foo,bar}/', opts), 'path/{foo,bar}/');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_complex_brace_glob() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('one/{foo,bar}/**/{baz,qux}/*.txt'), 'one');
        // SKIP: assert.strictEqual(base('two/baz/**/{abc,xyz}/*.js'), 'two/baz');
        // SKIP: assert.strictEqual(base('foo/{bar,baz}/**/aaa/{bbb,ccc}'), 'foo');
        // SKIP: }
    }

    #[test]
    fn should_support_braces_no_path() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,/foo.js}/e.f.g/'), ['/a/b', '{c,/foo.js}/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('{a/b/c.js,/a/b/{c,/foo.js}/e.f.g/}'), ['', '{a/b/c.js,/a/b/{c,/foo.js}/e.f.g/}']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/'), ['/a/b', '{c,d}/']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/*.js'), ['/a/b', '{c,d}/*.js']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/*.min.js'), ['/a/b', '{c,d}/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/e.f.g/'), ['/a/b', '{c,d}/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('{.,*}'), ['', '{.,*}']);
        // SKIP: }
    }

    #[test]
    fn should_support_braces_in_filename() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('a/b/.{c,.gitignore}'), ['a/b', '.{c,.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/.{c,/.gitignore}'), ['a/b', '.{c,/.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/.{foo,bar}'), ['a/b', '.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore}'), ['a/b', '{c,.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/.gitignore}'), ['a/b', '{c,/.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/gitignore}'), ['a/b', '{c,/gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}'), ['a/b', '{c,d}']);
        // SKIP: }
    }

    #[test]
    fn should_support_braces_in_dirname() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('a/b/{c,./d}/e/f.g'), ['a/b', '{c,./d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,./d}/e/f.min.g'), ['a/b', '{c,./d}/e/f.min.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,./b}}/{a,b}/abc.foo.js'), ['a/b', '{c,.gitignore,{a,./b}}/{a,b}/abc.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,b}}/{a,b}/*.foo.js'), ['a/b', '{c,.gitignore,{a,b}}/{a,b}/*.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,b}}/{a,b}/abc.foo.js'), ['a/b', '{c,.gitignore,{a,b}}/{a,b}/abc.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/d}/e/f.g'), ['a/b', '{c,/d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/d}/e/f.min.g'), ['a/b', '{c,/d}/e/f.min.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/'), ['a/b', '{c,d}/']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/*.js'), ['a/b', '{c,d}/*.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/*.min.js'), ['a/b', '{c,d}/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e.f.g/'), ['a/b', '{c,d}/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e/f.g'), ['a/b', '{c,d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e/f.min.g'), ['a/b', '{c,d}/e/f.min.g']);
        // SKIP: assert.deepStrictEqual(both('foo/{a,b}.min.js'), ['foo', '{a,b}.min.js']);
        // SKIP: }
    }

}

mod scan {
    use super::*;

    #[test]
    fn should_get_the_base_and_glob_from_a_pattern() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('foo/bar'), ['foo/bar', '']);
        // SKIP: assert.deepStrictEqual(both('foo/@bar'), ['foo/@bar', '']);
        // SKIP: assert.deepStrictEqual(both('foo/@bar\\+'), ['foo/@bar\\+', '']);
        // SKIP: assert.deepStrictEqual(both('foo/bar+'), ['foo/bar+', '']);
        // SKIP: assert.deepStrictEqual(both('foo/bar*'), ['foo', 'bar*']);
        // SKIP: }
    }

    #[test]
    fn should_handle_leading() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/bar/*.js'), {
        // SKIP: input: './foo/bar/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_braces() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('foo/{a,b,c}/*.js', { scanToEnd: true }), {
        // SKIP: input: 'foo/{a,b,c}/*.js',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: 'foo',
        // SKIP: glob: '{a,b,c}/*.js',
        // SKIP: isBrace: true,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_globstars() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/**/*.js', { scanToEnd: true }), {
        // SKIP: input: './foo/**/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo',
        // SKIP: glob: '**/*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: true,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_extglobs() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/@(foo)/*.js'), {
        // SKIP: input: './foo/@(foo)/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo',
        // SKIP: glob: '@(foo)/*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_extglobs_and_globstars() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/@(bar)/**/*.js', { parts: true }), {
        // SKIP: input: './foo/@(bar)/**/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo',
        // SKIP: glob: '@(bar)/**/*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: true,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false,
        // SKIP: slashes: [1, 5, 12, 15],
        // SKIP: parts: ['foo', '@(bar)', '**', '*.js']
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_handle_leading_1() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('!foo/bar/*.js'), {
        // SKIP: input: '!foo/bar/*.js',
        // SKIP: prefix: '!',
        // SKIP: start: 1,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: true,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_detect_negated_extglobs_at_the_begining() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('!(foo)*'), {
        // SKIP: input: '!(foo)*',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: '',
        // SKIP: glob: '!(foo)*',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: true
        // SKIP: });
        // SKIP: assert.deepStrictEqual(scan('!(foo)'), {
        // SKIP: input: '!(foo)',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: '',
        // SKIP: glob: '!(foo)',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: true
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_not_detect_negated_extglobs_in_the_middle() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('test/!(foo)/*'), {
        // SKIP: input: 'test/!(foo)/*',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: 'test',
        // SKIP: glob: '!(foo)/*',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: true,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_handle_leading_when_negated() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./!foo/bar/*.js'), {
        // SKIP: input: './!foo/bar/*.js',
        // SKIP: prefix: './!',
        // SKIP: start: 3,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: true,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: assert.deepStrictEqual(scan('!./foo/bar/*.js'), {
        // SKIP: input: '!./foo/bar/*.js',
        // SKIP: prefix: '!./',
        // SKIP: start: 3,
        // SKIP: base: 'foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: true,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_recognize_leading() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('./(a|b)'), '');
        // SKIP: }
    }

    #[test]
    fn should_strip_glob_magic_to_return_base_path() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('.'), '.');
        // SKIP: assert.strictEqual(base('.*'), '');
        // SKIP: assert.strictEqual(base('/.*'), '/');
        // SKIP: assert.strictEqual(base('/.*/'), '/');
        // SKIP: assert.strictEqual(base('a/.*/b'), 'a');
        // SKIP: assert.strictEqual(base('a*/.*/b'), '');
        // SKIP: assert.strictEqual(base('*/a/b/c'), '');
        // SKIP: assert.strictEqual(base('*'), '');
        // SKIP: assert.strictEqual(base('*/'), '');
        // SKIP: assert.strictEqual(base('*/*'), '');
        // SKIP: assert.strictEqual(base('*/*/'), '');
        // SKIP: assert.strictEqual(base('**'), '');
        // SKIP: assert.strictEqual(base('**/'), '');
        // SKIP: assert.strictEqual(base('**/*'), '');
        // SKIP: assert.strictEqual(base('**/*/'), '');
        // SKIP: assert.strictEqual(base('/*.js'), '/');
        // SKIP: assert.strictEqual(base('*.js'), '');
        // SKIP: assert.strictEqual(base('**/*.js'), '');
        // SKIP: assert.strictEqual(base('/root/path/to/*.js'), '/root/path/to');
        // SKIP: assert.strictEqual(base('[a-z]'), '');
        // SKIP: assert.strictEqual(base('chapter/foo [bar]/'), 'chapter');
        // SKIP: assert.strictEqual(base('path/!/foo'), 'path/!/foo');
        // SKIP: assert.strictEqual(base('path/!/foo/'), 'path/!/foo/');
        // SKIP: assert.strictEqual(base('path/!subdir/foo.js'), 'path/!subdir/foo.js');
        // SKIP: assert.strictEqual(base('path/**/*'), 'path');
        // SKIP: assert.strictEqual(base('path/**/subdir/foo.*'), 'path');
        // SKIP: assert.strictEqual(base('path/*/foo'), 'path');
        // SKIP: assert.strictEqual(base('path/*/foo/'), 'path');
        // SKIP: assert.strictEqual(base('path/+/foo'), 'path/+/foo', 'plus sign must be escaped');
        // SKIP: assert.strictEqual(base('path/+/foo/'), 'path/+/foo/', 'plus sign must be escaped');
        // SKIP: assert.strictEqual(base('path/?/foo'), 'path', 'qmarks must be escaped');
        // SKIP: assert.strictEqual(base('path/?/foo/'), 'path', 'qmarks must be escaped');
        // SKIP: assert.strictEqual(base('path/@/foo'), 'path/@/foo');
        // SKIP: assert.strictEqual(base('path/@/foo/'), 'path/@/foo/');
        // SKIP: assert.strictEqual(base('path/[a-z]'), 'path');
        // SKIP: assert.strictEqual(base('path/subdir/**/foo.js'), 'path/subdir');
        // SKIP: assert.strictEqual(base('path/to/*.js'), 'path/to');
        // SKIP: }
    }

    #[test]
    fn should_respect_escaped_characters() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('path/\\*\\*/subdir/foo.*'), 'path/\\*\\*/subdir');
        // SKIP: assert.strictEqual(base('path/\\[\\*\\]/subdir/foo.*'), 'path/\\[\\*\\]/subdir');
        // SKIP: assert.strictEqual(base('path/\\[foo bar\\]/subdir/foo.*'), 'path/\\[foo bar\\]/subdir');
        // SKIP: assert.strictEqual(base('path/\\[bar]/'), 'path/\\[bar]/');
        // SKIP: assert.strictEqual(base('path/\\[bar]'), 'path/\\[bar]');
        // SKIP: assert.strictEqual(base('[bar]'), '');
        // SKIP: assert.strictEqual(base('[bar]/'), '');
        // SKIP: assert.strictEqual(base('./\\[bar]'), '\\[bar]');
        // SKIP: assert.strictEqual(base('\\[bar]/'), '\\[bar]/');
        // SKIP: assert.strictEqual(base('\\[bar\\]/'), '\\[bar\\]/');
        // SKIP: assert.strictEqual(base('[bar\\]/'), '[bar\\]/');
        // SKIP: assert.strictEqual(base('path/foo \\[bar]/'), 'path/foo \\[bar]/');
        // SKIP: assert.strictEqual(base('\\[bar]'), '\\[bar]');
        // SKIP: assert.strictEqual(base('[bar\\]'), '[bar\\]');
        // SKIP: }
    }

    #[test]
    fn should_return_full_non_glob_paths() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('path'), 'path');
        // SKIP: assert.strictEqual(base('path/foo'), 'path/foo');
        // SKIP: assert.strictEqual(base('path/foo/'), 'path/foo/');
        // SKIP: assert.strictEqual(base('path/foo/bar.js'), 'path/foo/bar.js');
        // SKIP: }
    }

    #[test]
    fn should_not_return_glob_when_noext_is_true() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('./foo/bar/*.js', { noext: true }), {
        // SKIP: input: './foo/bar/*.js',
        // SKIP: prefix: './',
        // SKIP: start: 2,
        // SKIP: base: 'foo/bar/*.js',
        // SKIP: glob: '',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: false,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_respect_nonegate_opts() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(scan('!foo/bar/*.js', { nonegate: true }), {
        // SKIP: input: '!foo/bar/*.js',
        // SKIP: prefix: '',
        // SKIP: start: 0,
        // SKIP: base: '!foo/bar',
        // SKIP: glob: '*.js',
        // SKIP: isBrace: false,
        // SKIP: isBracket: false,
        // SKIP: isGlob: true,
        // SKIP: isGlobstar: false,
        // SKIP: isExtglob: false,
        // SKIP: negated: false,
        // SKIP: negatedExtglob: false
        // SKIP: });
        // SKIP: }
    }

    #[test]
    fn should_return_parts_of_the_pattern() {
        // SKIP: {
        // SKIP: assertParts('./foo', ['foo']);
        // SKIP: assertParts('../foo', ['..', 'foo']);
        // SKIP: assertParts('foo/bar', ['foo', 'bar']);
        // SKIP: assertParts('foo/*', ['foo', '*']);
        // SKIP: assertParts('foo/**', ['foo', '**']);
        // SKIP: assertParts('foo/**/*', ['foo', '**', '*']);
        // SKIP: assertParts('フォルダ/**/*', ['フォルダ', '**', '*']);
        // SKIP: assertParts('foo/!(abc)', ['foo', '!(abc)']);
        // SKIP: assertParts('c/!(z)/v', ['c', '!(z)', 'v']);
        // SKIP: assertParts('c/@(z)/v', ['c', '@(z)', 'v']);
        // SKIP: assertParts('foo/(bar|baz)', ['foo', '(bar|baz)']);
        // SKIP: assertParts('foo/(bar|baz)*', ['foo', '(bar|baz)*']);
        // SKIP: assertParts('**/*(W*, *)*', ['**', '*(W*, *)*']);
        // SKIP: assertParts('a/**@(/x|/z)/*.md', ['a', '**@(/x|/z)', '*.md']);
        // SKIP: assertParts('foo/(bar|baz)/*.js', ['foo', '(bar|baz)', '*.js']);
        // SKIP: assertParts('XXX/*/*/12/*/*/m/*/*', ['XXX', '*', '*', '12', '*', '*', 'm', '*', '*']);
        // SKIP: assertParts('foo/\\"**\\"/bar', ['foo', '\\"**\\"', 'bar']);
        // SKIP: assertParts('[0-9]/[0-9]', ['[0-9]', '[0-9]']);
        // SKIP: assertParts('foo/[0-9]/[0-9]', ['foo', '[0-9]', '[0-9]']);
        // SKIP: assertParts('foo[0-9]/bar[0-9]', ['foo[0-9]', 'bar[0-9]']);
        // SKIP: }
    }

}

mod base_glob2base_test_patterns {
    use super::*;

    #[test]
    fn should_get_a_base_name() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_nested_glob() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/**/test/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_flat_file() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/test/wow.js'), 'js/test/wow.js'); // differs
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_character_class_pattern() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/t[a-z]st}/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_extglob() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/t+(wo|est)/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_path_with_non_exglob_parens() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('(a|b)'), '');
        // SKIP: assert.strictEqual(base('foo/(a|b)'), 'foo');
        // SKIP: assert.strictEqual(base('/(a|b)'), '/');
        // SKIP: assert.strictEqual(base('a/(b c)'), 'a');
        // SKIP: assert.strictEqual(base('foo/(b c)/baz'), 'foo');
        // SKIP: assert.strictEqual(base('a/(b c)/'), 'a');
        // SKIP: assert.strictEqual(base('a/(b c)/d'), 'a');
        // SKIP: assert.strictEqual(base('a/(b c)', { noparen: true }), 'a/(b c)');
        // SKIP: assert.strictEqual(base('a/(b c)/', { noparen: true }), 'a/(b c)/');
        // SKIP: assert.strictEqual(base('a/(b c)/d', { noparen: true }), 'a/(b c)/d');
        // SKIP: assert.strictEqual(base('foo/(b c)/baz', { noparen: true }), 'foo/(b c)/baz');
        // SKIP: assert.strictEqual(base('path/(foo bar)/subdir/foo.*', { noparen: true }), 'path/(foo bar)/subdir');
        // SKIP: assert.strictEqual(base('a/\\(b c)'), 'a/\\(b c)', 'parens must be escaped');
        // SKIP: assert.strictEqual(base('a/\\+\\(b c)/foo'), 'a/\\+\\(b c)/foo', 'parens must be escaped');
        // SKIP: assert.strictEqual(base('js/t(wo|est)/*.js'), 'js');
        // SKIP: assert.strictEqual(base('js/t/(wo|est)/*.js'), 'js/t');
        // SKIP: assert.strictEqual(base('path/(foo bar)/subdir/foo.*'), 'path', 'parens must be escaped');
        // SKIP: assert.strictEqual(base('path/(foo/bar|baz)'), 'path');
        // SKIP: assert.strictEqual(base('path/(foo/bar|baz)/'), 'path');
        // SKIP: assert.strictEqual(base('path/(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/\\(foo/bar|baz)/'), 'path/\\(foo/bar|baz)/');
        // SKIP: assert.strictEqual(base('path/\\*(a|b)'), 'path');
        // SKIP: assert.strictEqual(base('path/\\*(a|b)/subdir/foo.*'), 'path');
        // SKIP: assert.strictEqual(base('path/\\*/(a|b)/subdir/foo.*'), 'path/\\*');
        // SKIP: assert.strictEqual(base('path/\\*\\(a\\|b\\)/subdir/foo.*'), 'path/\\*\\(a\\|b\\)/subdir');
        // SKIP: }
    }

}

mod technically_invalid_windows_globs {
    use super::*;

    #[test]
    fn should_support_simple_globs_with_backslash_path_separator() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('C:\\path\\*.js'), 'C:\\path\\*.js');
        // SKIP: assert.strictEqual(base('C:\\\\path\\\\*.js'), '');
        // SKIP: assert.strictEqual(base('C:\\\\path\\*.js'), 'C:\\\\path\\*.js');
        // SKIP: }
    }

}

mod glob_base {
    use super::*;

    #[test]
    fn should_parse_globs() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('!foo'), ['foo', '']);
        // SKIP: assert.deepStrictEqual(both('*'), ['', '*']);
        // SKIP: assert.deepStrictEqual(both('**'), ['', '**']);
        // SKIP: assert.deepStrictEqual(both('**/*.md'), ['', '**/*.md']);
        // SKIP: assert.deepStrictEqual(both('**/*.min.js'), ['', '**/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('**/*foo.js'), ['', '**/*foo.js']);
        // SKIP: assert.deepStrictEqual(both('**/.*'), ['', '**/.*']);
        // SKIP: assert.deepStrictEqual(both('**/d'), ['', '**/d']);
        // SKIP: assert.deepStrictEqual(both('*.*'), ['', '*.*']);
        // SKIP: assert.deepStrictEqual(both('*.js'), ['', '*.js']);
        // SKIP: assert.deepStrictEqual(both('*.md'), ['', '*.md']);
        // SKIP: assert.deepStrictEqual(both('*.min.js'), ['', '*.min.js']);
        // SKIP: assert.deepStrictEqual(both('*/*'), ['', '*/*']);
        // SKIP: assert.deepStrictEqual(both('*/*/*/*'), ['', '*/*/*/*']);
        // SKIP: assert.deepStrictEqual(both('*/*/*/e'), ['', '*/*/*/e']);
        // SKIP: assert.deepStrictEqual(both('*/b/*/e'), ['', '*/b/*/e']);
        // SKIP: assert.deepStrictEqual(both('*b'), ['', '*b']);
        // SKIP: assert.deepStrictEqual(both('.*'), ['', '.*']);
        // SKIP: assert.deepStrictEqual(both('*'), ['', '*']);
        // SKIP: assert.deepStrictEqual(both('a/**/j/**/z/*.md'), ['a', '**/j/**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**/z/*.md'), ['a', '**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('node_modules/*-glob/**/*.js'), ['node_modules', '*-glob/**/*.js']);
        // SKIP: assert.deepStrictEqual(both('{a/b/{c,/foo.js}/e.f.g}'), ['', '{a/b/{c,/foo.js}/e.f.g}']);
        // SKIP: assert.deepStrictEqual(both('.a*'), ['', '.a*']);
        // SKIP: assert.deepStrictEqual(both('.b*'), ['', '.b*']);
        // SKIP: assert.deepStrictEqual(both('/*'), ['/', '*']);
        // SKIP: assert.deepStrictEqual(both('a/***'), ['a', '***']);
        // SKIP: assert.deepStrictEqual(both('a/**/b/*.{foo,bar}'), ['a', '**/b/*.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/**/c/*'), ['a', '**/c/*']);
        // SKIP: assert.deepStrictEqual(both('a/**/c/*.md'), ['a', '**/c/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**/e'), ['a', '**/e']);
        // SKIP: assert.deepStrictEqual(both('a/**/j/**/z/*.md'), ['a', '**/j/**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**/z/*.md'), ['a', '**/z/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/**c*'), ['a', '**c*']);
        // SKIP: assert.deepStrictEqual(both('a/**c/*'), ['a', '**c/*']);
        // SKIP: assert.deepStrictEqual(both('a/*/*/e'), ['a', '*/*/e']);
        // SKIP: assert.deepStrictEqual(both('a/*/c/*.md'), ['a', '*/c/*.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/**/c{d,e}/**/xyz.md'), ['a/b', '**/c{d,e}/**/xyz.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/**/e'), ['a/b', '**/e']);
        // SKIP: assert.deepStrictEqual(both('a/b/*.{foo,bar}'), ['a/b', '*.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/b/*/e'), ['a/b', '*/e']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git/'), ['a/b/.git/', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git/**'), ['a/b/.git', '**']);
        // SKIP: assert.deepStrictEqual(both('a/b/.{foo,bar}'), ['a/b', '.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/*'), ['a/b/c', '*']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/**/*.min.js'), ['a/b/c', '**/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/*.md'), ['a/b/c', '*.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/.*.md'), ['a/b/c', '.*.md']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,b}}/{a,b}/abc.foo.js'), ['a/b', '{c,.gitignore,{a,b}}/{a,b}/abc.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/.gitignore}'), ['a/b', '{c,/.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/'), ['a/b', '{c,d}/']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e/f.g'), ['a/b', '{c,d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('b/*/*/*'), ['b', '*/*/*']);
        // SKIP: }
    }

    #[test]
    fn should_support_file_extensions() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('.md'), ['.md', '']);
        // SKIP: }
    }

    #[test]
    fn should_support_negation_pattern() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('!*.min.js'), ['', '*.min.js']);
        // SKIP: assert.deepStrictEqual(both('!foo'), ['foo', '']);
        // SKIP: assert.deepStrictEqual(both('!foo/*.js'), ['foo', '*.js']);
        // SKIP: assert.deepStrictEqual(both('!foo/(a|b).min.js'), ['foo', '(a|b).min.js']);
        // SKIP: assert.deepStrictEqual(both('!foo/[a-b].min.js'), ['foo', '[a-b].min.js']);
        // SKIP: assert.deepStrictEqual(both('!foo/{a,b}.min.js'), ['foo', '{a,b}.min.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/!foo'), ['a/b/c/!foo', '']);
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('/a/b/!(a|b)/e.f.g/'), ['/a/b', '!(a|b)/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('/a/b/@(a|b)/e.f.g/'), ['/a/b', '@(a|b)/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('@(a|b)/e.f.g/'), ['', '@(a|b)/e.f.g/']);
        // SKIP: assert.strictEqual(base('path/!(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/*(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/+(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/?(to|from)'), 'path');
        // SKIP: assert.strictEqual(base('path/@(to|from)'), 'path');
        // SKIP: }
    }

    #[test]
    fn should_support_regex_character_classes() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.deepStrictEqual(both('[a-c]b*'), ['', '[a-c]b*']);
        // SKIP: assert.deepStrictEqual(both('[a-j]*[^c]'), ['', '[a-j]*[^c]']);
        // SKIP: assert.deepStrictEqual(both('[a-j]*[^c]b/c'), ['', '[a-j]*[^c]b/c']);
        // SKIP: assert.deepStrictEqual(both('[a-j]*[^c]bc'), ['', '[a-j]*[^c]bc']);
        // SKIP: assert.deepStrictEqual(both('[ab][ab]'), ['', '[ab][ab]']);
        // SKIP: assert.deepStrictEqual(both('foo/[a-b].min.js'), ['foo', '[a-b].min.js']);
        // SKIP: assert.strictEqual(base('path/foo[a\\/]/', opts), 'path');
        // SKIP: assert.strictEqual(base('path/foo\\[a\\/]/', opts), 'path/foo[a\\/]/');
        // SKIP: assert.strictEqual(base('foo[a\\/]', opts), '');
        // SKIP: assert.strictEqual(base('foo\\[a\\/]', opts), 'foo[a\\/]');
        // SKIP: }
    }

    #[test]
    fn should_support_qmarks() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('?'), ['', '?']);
        // SKIP: assert.deepStrictEqual(both('?/?'), ['', '?/?']);
        // SKIP: assert.deepStrictEqual(both('??'), ['', '??']);
        // SKIP: assert.deepStrictEqual(both('???'), ['', '???']);
        // SKIP: assert.deepStrictEqual(both('?a'), ['', '?a']);
        // SKIP: assert.deepStrictEqual(both('?b'), ['', '?b']);
        // SKIP: assert.deepStrictEqual(both('a?b'), ['', 'a?b']);
        // SKIP: assert.deepStrictEqual(both('a/?/c.js'), ['a', '?/c.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c.md'), ['a', '?/c.md']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/*/f.js'), ['a', '?/c/?/*/f.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/*/f.md'), ['a', '?/c/?/*/f.md']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/e.js'), ['a', '?/c/?/e.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/?/e.md'), ['a', '?/c/?/e.md']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/???/e.js'), ['a', '?/c/???/e.js']);
        // SKIP: assert.deepStrictEqual(both('a/?/c/???/e.md'), ['a', '?/c/???/e.md']);
        // SKIP: assert.deepStrictEqual(both('a/??/c.js'), ['a', '??/c.js']);
        // SKIP: assert.deepStrictEqual(both('a/??/c.md'), ['a', '??/c.md']);
        // SKIP: assert.deepStrictEqual(both('a/???/c.js'), ['a', '???/c.js']);
        // SKIP: assert.deepStrictEqual(both('a/???/c.md'), ['a', '???/c.md']);
        // SKIP: assert.deepStrictEqual(both('a/????/c.js'), ['a', '????/c.js']);
        // SKIP: }
    }

    #[test]
    fn should_support_non_glob_patterns() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both(''), ['', '']);
        // SKIP: assert.deepStrictEqual(both('.'), ['.', '']);
        // SKIP: assert.deepStrictEqual(both('a'), ['a', '']);
        // SKIP: assert.deepStrictEqual(both('.a'), ['.a', '']);
        // SKIP: assert.deepStrictEqual(both('/a'), ['/a', '']);
        // SKIP: assert.deepStrictEqual(both('a/'), ['a/', '']);
        // SKIP: assert.deepStrictEqual(both('/a/'), ['/a/', '']);
        // SKIP: assert.deepStrictEqual(both('/a/b/c'), ['/a/b/c', '']);
        // SKIP: assert.deepStrictEqual(both('/a/b/c/'), ['/a/b/c/', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/'), ['a/b/c/', '']);
        // SKIP: assert.deepStrictEqual(both('a.min.js'), ['a.min.js', '']);
        // SKIP: assert.deepStrictEqual(both('a/.x.md'), ['a/.x.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.gitignore'), ['a/b/.gitignore', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/d.md'), ['a/b/c/d.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c/d.e.f/g.min.js'), ['a/b/c/d.e.f/g.min.js', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git'), ['a/b/.git', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/.git/'), ['a/b/.git/', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c'), ['a/b/c', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c.d/e.md'), ['a/b/c.d/e.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c.md'), ['a/b/c.md', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/c.min.js'), ['a/b/c.min.js', '']);
        // SKIP: assert.deepStrictEqual(both('a/b/git/'), ['a/b/git/', '']);
        // SKIP: assert.deepStrictEqual(both('aa'), ['aa', '']);
        // SKIP: assert.deepStrictEqual(both('ab'), ['ab', '']);
        // SKIP: assert.deepStrictEqual(both('bb'), ['bb', '']);
        // SKIP: assert.deepStrictEqual(both('c.md'), ['c.md', '']);
        // SKIP: assert.deepStrictEqual(both('foo'), ['foo', '']);
        // SKIP: }
    }

}

mod braces {
    use super::*;

    #[test]
    fn should_recognize_brace_sets() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('path/{to,from}'), 'path');
        // SKIP: assert.strictEqual(base('path/{foo,bar}/'), 'path');
        // SKIP: assert.strictEqual(base('js/{src,test}/*.js'), 'js');
        // SKIP: assert.strictEqual(base('{a,b}'), '');
        // SKIP: assert.strictEqual(base('/{a,b}'), '/');
        // SKIP: assert.strictEqual(base('/{a,b}/'), '/');
        // SKIP: }
    }

    #[test]
    fn should_recognize_brace_ranges() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('js/test{0..9}/*.js'), 'js');
        // SKIP: }
    }

    #[test]
    fn should_respect_brace_enclosures_with_embedded_separators() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.strictEqual(base('path/{,/,bar/baz,qux}/', opts), 'path');
        // SKIP: assert.strictEqual(base('path/\\{,/,bar/baz,qux}/', opts), 'path/{,/,bar/baz,qux}/');
        // SKIP: assert.strictEqual(base('path/\\{,/,bar/baz,qux\\}/', opts), 'path/{,/,bar/baz,qux}/');
        // SKIP: assert.strictEqual(base('/{,/,bar/baz,qux}/', opts), '/');
        // SKIP: assert.strictEqual(base('/\\{,/,bar/baz,qux}/', opts), '/{,/,bar/baz,qux}/');
        // SKIP: assert.strictEqual(base('{,/,bar/baz,qux}', opts), '');
        // SKIP: assert.strictEqual(base('\\{,/,bar/baz,qux\\}', opts), '{,/,bar/baz,qux}');
        // SKIP: assert.strictEqual(base('\\{,/,bar/baz,qux}/', opts), '{,/,bar/baz,qux}/');
        // SKIP: }
    }

    #[test]
    fn should_handle_escaped_nested_braces() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.strictEqual(base('\\{../,./,\\{bar,/baz},qux}', opts), '{../,./,{bar,/baz},qux}');
        // SKIP: assert.strictEqual(base('\\{../,./,\\{bar,/baz},qux}/', opts), '{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/\\{,/,bar/{baz,qux}}/', opts), 'path/{,/,bar/{baz,qux}}/');
        // SKIP: assert.strictEqual(base('path/\\{../,./,\\{bar,/baz},qux}/', opts), 'path/{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/\\{../,./,\\{bar,/baz},qux}/', opts), 'path/{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/\\{../,./,{bar,/baz},qux}/', opts), 'path/{../,./,{bar,/baz},qux}/');
        // SKIP: assert.strictEqual(base('path/{,/,bar/\\{baz,qux}}/', opts), 'path');
        // SKIP: }
    }

    #[test]
    fn should_recognize_escaped_braces() {
        // SKIP: {
        // SKIP: const opts = { unescape: true };
        // SKIP: assert.strictEqual(base('\\{foo,bar\\}', opts), '{foo,bar}');
        // SKIP: assert.strictEqual(base('\\{foo,bar\\}/', opts), '{foo,bar}/');
        // SKIP: assert.strictEqual(base('\\{foo,bar}/', opts), '{foo,bar}/');
        // SKIP: assert.strictEqual(base('path/\\{foo,bar}/', opts), 'path/{foo,bar}/');
        // SKIP: }
    }

    #[test]
    fn should_get_a_base_name_from_a_complex_brace_glob() {
        // SKIP: {
        // SKIP: assert.strictEqual(base('one/{foo,bar}/**/{baz,qux}/*.txt'), 'one');
        // SKIP: assert.strictEqual(base('two/baz/**/{abc,xyz}/*.js'), 'two/baz');
        // SKIP: assert.strictEqual(base('foo/{bar,baz}/**/aaa/{bbb,ccc}'), 'foo');
        // SKIP: }
    }

    #[test]
    fn should_support_braces_no_path() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,/foo.js}/e.f.g/'), ['/a/b', '{c,/foo.js}/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('{a/b/c.js,/a/b/{c,/foo.js}/e.f.g/}'), ['', '{a/b/c.js,/a/b/{c,/foo.js}/e.f.g/}']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/'), ['/a/b', '{c,d}/']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/*.js'), ['/a/b', '{c,d}/*.js']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/*.min.js'), ['/a/b', '{c,d}/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('/a/b/{c,d}/e.f.g/'), ['/a/b', '{c,d}/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('{.,*}'), ['', '{.,*}']);
        // SKIP: }
    }

    #[test]
    fn should_support_braces_in_filename() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('a/b/.{c,.gitignore}'), ['a/b', '.{c,.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/.{c,/.gitignore}'), ['a/b', '.{c,/.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/.{foo,bar}'), ['a/b', '.{foo,bar}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore}'), ['a/b', '{c,.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/.gitignore}'), ['a/b', '{c,/.gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/gitignore}'), ['a/b', '{c,/gitignore}']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}'), ['a/b', '{c,d}']);
        // SKIP: }
    }

    #[test]
    fn should_support_braces_in_dirname() {
        // SKIP: {
        // SKIP: assert.deepStrictEqual(both('a/b/{c,./d}/e/f.g'), ['a/b', '{c,./d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,./d}/e/f.min.g'), ['a/b', '{c,./d}/e/f.min.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,./b}}/{a,b}/abc.foo.js'), ['a/b', '{c,.gitignore,{a,./b}}/{a,b}/abc.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,b}}/{a,b}/*.foo.js'), ['a/b', '{c,.gitignore,{a,b}}/{a,b}/*.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,.gitignore,{a,b}}/{a,b}/abc.foo.js'), ['a/b', '{c,.gitignore,{a,b}}/{a,b}/abc.foo.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/d}/e/f.g'), ['a/b', '{c,/d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,/d}/e/f.min.g'), ['a/b', '{c,/d}/e/f.min.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/'), ['a/b', '{c,d}/']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/*.js'), ['a/b', '{c,d}/*.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/*.min.js'), ['a/b', '{c,d}/*.min.js']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e.f.g/'), ['a/b', '{c,d}/e.f.g/']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e/f.g'), ['a/b', '{c,d}/e/f.g']);
        // SKIP: assert.deepStrictEqual(both('a/b/{c,d}/e/f.min.g'), ['a/b', '{c,d}/e/f.min.g']);
        // SKIP: assert.deepStrictEqual(both('foo/{a,b}.min.js'), ['foo', '{a,b}.min.js']);
        // SKIP: }
    }

}

