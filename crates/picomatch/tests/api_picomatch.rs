use rust_picomatch::*;

mod picomatch {
    use super::*;

    #[test]
    fn should_throw_an_error_when_invalid_arguments_are_given() {
        // SKIP: {
        // SKIP: assert.throws(() => isMatch('foo', ''), /Expected pattern to be a non-empty string/);
        // SKIP: assert.throws(() => isMatch('foo', null), /Expected pattern to be a non-empty string/);
        // SKIP: }
    }

    #[test]
    fn should_return_true_when_any_of_the_patterns_match() {
        // SKIP: {
        assert!(is_match(".", &[".", "foo"], None));
        assert!(is_match("a", &["a", "foo"], None));
        assert!(is_match("ab", &["*", "foo", "bar"], None));
        assert!(is_match("ab", &["*b", "foo", "bar"], None));
        assert!(is_match("ab", &["./*", "foo", "bar"], None));
        assert!(is_match("ab", &["a*", "foo", "bar"], None));
        assert!(is_match("ab", &["ab", "foo"], None));
        // SKIP: }
    }

    #[test]
    fn should_return_false_when_none_of_the_patterns_match() {
        // SKIP: {
        assert!(!is_match("/ab", &["/a", "foo"], None));
        assert!(!is_match("/ab", &["?/?", "foo", "bar"], None));
        assert!(!is_match("/ab", &["a/*", "foo", "bar"], None));
        assert!(!is_match("a/b/c", &["a/b", "foo"], None));
        assert!(!is_match("ab", &["*/*", "foo", "bar"], None));
        assert!(!is_match("ab", &["/a", "foo", "bar"], None));
        assert!(!is_match("ab", &["a", "foo"], None));
        assert!(!is_match("ab", &["b", "foo"], None));
        assert!(!is_match("ab", &["c", "foo", "bar"], None));
        assert!(!is_match("abcd", &["ab", "foo"], None));
        assert!(!is_match("abcd", &["bc", "foo"], None));
        assert!(!is_match("abcd", &["c", "foo"], None));
        assert!(!is_match("abcd", &["cd", "foo"], None));
        assert!(!is_match("abcd", &["d", "foo"], None));
        assert!(!is_match("abcd", &["f", "foo", "bar"], None));
        assert!(!is_match("ef", &["/*", "foo", "bar"], None));
        // SKIP: }
    }

    #[test]
    fn should_match_files_that_contain_the_given_extension() {
        // SKIP: {
        assert!(!is_match(".c.md", "*.md", None));
        assert!(!is_match(".c.md", ".c.", None));
        assert!(!is_match(".c.md", ".md", None));
        assert!(!is_match(".md", "*.md", None));
        assert!(!is_match(".md", ".m", None));
        assert!(!is_match("a/b/c.md", "*.md", None));
        assert!(!is_match("a/b/c.md", ".md", None));
        assert!(!is_match("a/b/c.md", "a/*.md", None));
        assert!(!is_match("a/b/c/c.md", "*.md", None));
        assert!(!is_match("a/b/c/c.md", "c.js", None));
        assert!(is_match(".c.md", ".*.md", None));
        assert!(is_match(".md", ".md", None));
        assert!(is_match("a/b/c.js", "a/**/*.*", None));
        assert!(is_match("a/b/c.md", "**/*.md", None));
        assert!(is_match("a/b/c.md", "a/*/*.md", None));
        assert!(is_match("c.md", "*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_a_leading_dot_is_not_defined_in_a_path_segment() {
        // SKIP: {
        assert!(!is_match(".a", "(a)*", None));
        assert!(!is_match(".a", "*(a|b)", None));
        assert!(!is_match(".a", "*.md", None));
        assert!(!is_match(".a", "*[a]", None));
        assert!(!is_match(".a", "*[a]*", None));
        assert!(!is_match(".a", "*a", None));
        assert!(!is_match(".a", "*a*", None));
        assert!(!is_match(".a.md", "a/b/c/*.md", None));
        assert!(!is_match(".ab", "*.*", None));
        assert!(!is_match(".abc", ".a", None));
        assert!(!is_match(".ba", ".a", None));
        assert!(!is_match(".c.md", "*.md", None));
        assert!(!is_match(".md", "a/b/c/*.md", None));
        assert!(!is_match(".txt", ".md", None));
        assert!(!is_match(".verb.txt", "*.md", None));
        assert!(!is_match("a/.c.md", "*.md", None));
        assert!(!is_match("a/b/d/.md", "a/b/c/*.md", None));
        assert!(is_match(".a", ".a", None));
        assert!(is_match(".ab", ".*", None));
        assert!(is_match(".ab", ".a*", None));
        assert!(is_match(".b", ".b*", None));
        assert!(is_match(".md", ".md", None));
        assert!(is_match("a/.c.md", "a/.c.md", None));
        assert!(is_match("a/b/c/.xyz.md", "a/b/c/.*.md", None));
        assert!(is_match("a/b/c/d.a.md", "a/b/c/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_options_dot_is_true() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_escape_plus_signs_to_match_string_literals() {
        // SKIP: {
        assert!(is_match("a+b/src/glimini.js", "a+b/src/*.js", None));
        assert!(is_match("+b/src/glimini.js", "+b/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_with_non_glob_patterns() {
        // SKIP: {
        assert!(is_match(".", ".", None));
        assert!(is_match("/a", "/a", None));
        assert!(!is_match("/ab", "/a", None));
        assert!(is_match("a", "a", None));
        assert!(!is_match("ab", "/a", None));
        assert!(!is_match("ab", "a", None));
        assert!(is_match("ab", "ab", None));
        assert!(!is_match("abcd", "cd", None));
        assert!(!is_match("abcd", "bc", None));
        assert!(!is_match("abcd", "ab", None));
        // SKIP: }
    }

    #[test]
    fn should_match_file_names() {
        // SKIP: {
        assert!(is_match("a.b", "a.b", None));
        assert!(is_match("a.b", "*.b", None));
        assert!(is_match("a.b", "a.*", None));
        assert!(is_match("a.b", "*.*", None));
        assert!(is_match("a-b.c-d", "a*.c*", None));
        assert!(is_match("a-b.c-d", "*b.*d", None));
        assert!(is_match("a-b.c-d", "*.*", None));
        assert!(is_match("a-b.c-d", "*.*-*", None));
        assert!(is_match("a-b.c-d", "*-*.*-*", None));
        assert!(is_match("a-b.c-d", "*.c-*", None));
        assert!(is_match("a-b.c-d", "*.*-d", None));
        assert!(is_match("a-b.c-d", "a-*.*-d", None));
        assert!(is_match("a-b.c-d", "*-b.c-*", None));
        assert!(is_match("a-b.c-d", "*-b*c-*", None));
        assert!(!is_match("a-b.c-d", "*-bc-*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_with_common_glob_patterns() {
        // SKIP: {
        assert!(!is_match("/ab", "./*/", None));
        assert!(!is_match("/ef", "*", None));
        assert!(!is_match("ab", "./*/", None));
        assert!(!is_match("ef", "/*", None));
        assert!(is_match("/ab", "/*", None));
        assert!(is_match("/cd", "/*", None));
        assert!(is_match("ab", "*", None));
        assert!(is_match("ab", "./*", None));
        assert!(is_match("ab", "ab", None));
        assert!(is_match("ab/", "./*/", None));
        // SKIP: }
    }

    #[test]
    fn should_match_files_with_the_given_extension() {
        // SKIP: {
        assert!(!is_match(".md", "*.md", None));
        assert!(is_match(".md", ".md", None));
        assert!(!is_match(".c.md", "*.md", None));
        assert!(is_match(".c.md", ".*.md", None));
        assert!(is_match("c.md", "*.md", None));
        assert!(is_match("c.md", "*.md", None));
        assert!(!is_match("a/b/c/c.md", "*.md", None));
        assert!(!is_match("a/b/c.md", "a/*.md", None));
        assert!(is_match("a/b/c.md", "a/*/*.md", None));
        assert!(is_match("a/b/c.md", "**/*.md", None));
        assert!(is_match("a/b/c.js", "a/**/*.*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_wildcards() {
        // SKIP: {
        assert!(!is_match("a/b/c/z.js", "*.js", None));
        assert!(!is_match("a/b/z.js", "*.js", None));
        assert!(!is_match("a/z.js", "*.js", None));
        assert!(is_match("z.js", "*.js", None));
        assert!(is_match("z.js", "z*.js", None));
        assert!(is_match("a/z.js", "a/z*.js", None));
        assert!(is_match("a/z.js", "*/z*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_match_globstars() {
        // SKIP: {
        assert!(is_match("a/b/c/z.js", "**/*.js", None));
        assert!(is_match("a/b/z.js", "**/*.js", None));
        assert!(is_match("a/z.js", "**/*.js", None));
        assert!(is_match("a/b/c/d/e/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/d/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/z.js", "a/b/c/**/*.js", None));
        assert!(is_match("a/b/c/z.js", "a/b/c**/*.js", None));
        assert!(is_match("a/b/c/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/z.js", "a/b/**/*.js", None));
        assert!(!is_match("a/z.js", "a/b/**/*.js", None));
        assert!(!is_match("z.js", "a/b/**/*.js", None));
        assert!(is_match("z.js", "z*", None));
        assert!(is_match("z.js", "**/z*", None));
        assert!(is_match("z.js", "**/z*.js", None));
        assert!(is_match("z.js", "**/*.js", None));
        assert!(is_match("foo", "**/foo", None));
        // SKIP: }
    }

    #[test]
    fn issue_23() {
        // SKIP: {
        assert!(!is_match("zzjs", "z*.js", None));
        assert!(!is_match("zzjs", "*z.js", None));
        // SKIP: }
    }

    #[test]
    fn issue_24_should_match_zero_or_more_directories() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/", "a/b/**/f", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/b-c/d/e/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("a/b-c/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d/", "**", None));
        assert!(is_match("a/b/c/d/", "**/**", None));
        assert!(is_match("a/b/c/d/", "**/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/d/", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/c/**/d/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/g/e.f", "a/b/**/d/**/*.*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_slashes() {
        // SKIP: {
        assert!(!is_match("bar/baz/foo", "*/foo", None));
        assert!(!is_match("deep/foo/bar", "**/bar/*", None));
        assert!(!is_match("deep/foo/bar/baz/x", "*/bar/**", None));
        assert!(!is_match("foo/bar", "foo?bar", None));
        assert!(!is_match("foo/bar/baz", "**/bar*", None));
        assert!(!is_match("foo/bar/baz", "**/bar**", None));
        assert!(!is_match("foo/baz/bar", "foo**bar", None));
        assert!(!is_match("foo/baz/bar", "foo*bar", None));
        assert!(!is_match("deep/foo/bar/baz", "**/bar/*/", None));
        // SKIP: isMatch with options object
        assert!(is_match("deep/foo/bar/baz/", "**/bar/*", None));
        assert!(is_match("deep/foo/bar/baz", "**/bar/*", None));
        assert!(is_match("foo", "foo/**", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/*{,/}", None));
        assert!(is_match("a/b/j/c/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/j/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("bar/baz/foo", "**/foo", None));
        assert!(is_match("deep/foo/bar/", "**/bar/**", None));
        assert!(is_match("deep/foo/bar/baz", "**/bar/*", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/*/", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/**", None));
        assert!(is_match("deep/foo/bar/baz/x", "**/bar/*/*", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar", "foo[/]bar", None));
        assert!(is_match("foo/bar/baz/x", "*/bar/**", None));
        assert!(is_match("foo/baz/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/baz/bar", "foo/**/bar", None));
        assert!(is_match("foobazbar", "foo**bar", None));
        assert!(is_match("XXX/foo", "**/foo", None));
        assert!(is_match("foo//baz.md", "foo//baz.md", None));
        assert!(is_match("foo//baz.md", "foo//*baz.md", None));
        assert!(is_match("foo//baz.md", "foo{/,//}baz.md", None));
        assert!(is_match("foo/baz.md", "foo{/,//}baz.md", None));
        assert!(!is_match("foo//baz.md", "foo/+baz.md", None));
        assert!(!is_match("foo//baz.md", "foo//+baz.md", None));
        assert!(!is_match("foo//baz.md", "foo/baz.md", None));
        assert!(!is_match("foo/baz.md", "foo//baz.md", None));
        // SKIP: }
    }

    #[test]
    fn question_marks_should_not_match_slashes() {
        // SKIP: {
        assert!(!is_match("aaa/bbb", "aaa?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_dot_or_dotfiles_are_not_set() {
        // SKIP: {
        assert!(!is_match(".c.md", "*.md", None));
        assert!(!is_match("a/.c.md", "*.md", None));
        assert!(is_match("a/.c.md", "a/.c.md", None));
        assert!(!is_match(".a", "*.md", None));
        assert!(!is_match(".verb.txt", "*.md", None));
        assert!(is_match("a/b/c/.xyz.md", "a/b/c/.*.md", None));
        assert!(is_match(".md", ".md", None));
        assert!(!is_match(".txt", ".md", None));
        assert!(is_match(".md", ".md", None));
        assert!(is_match(".a", ".a", None));
        assert!(is_match(".b", ".b*", None));
        assert!(is_match(".ab", ".a*", None));
        assert!(is_match(".ab", ".*", None));
        assert!(!is_match(".ab", "*.*", None));
        assert!(!is_match(".md", "a/b/c/*.md", None));
        assert!(!is_match(".a.md", "a/b/c/*.md", None));
        assert!(is_match("a/b/c/d.a.md", "a/b/c/*.md", None));
        assert!(!is_match("a/b/d/.md", "a/b/c/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_dot_or_dotfiles_is_set() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_return_result_for_pattern_that_matched_by_fastpath() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('a*.txt');
        // SKIP: const expected = [
        // SKIP: ['bos', ''],
        // SKIP: ['text', 'a'],
        // SKIP: ['star', '*'],
        // SKIP: ['text', '.txt']
        // SKIP: ];
        // SKIP: assertTokens(tokens, expected);
        // SKIP: }
    }

    #[test]
    fn should_return_result_for_pattern() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('{a,b}*');
        // SKIP: const expected = [
        // SKIP: ['bos', ''],
        // SKIP: ['brace', '{'],
        // SKIP: ['text', 'a'],
        // SKIP: ['comma', ','],
        // SKIP: ['text', 'b'],
        // SKIP: ['brace', '}'],
        // SKIP: ['star', '*'],
        // SKIP: ['maybe_slash', '']
        // SKIP: ];
        // SKIP: assertTokens(tokens, expected);
        // SKIP: }
    }

    #[test]
    fn pictomatch_issue_125_issue_100() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('foo.(m|c|)js');
        // SKIP: const expected = [
        // SKIP: ['bos', { output: '', value: '' }],
        // SKIP: ['text', { output: 'foo.', value: 'foo.' }],
        // SKIP: ['paren', { output: undefined, value: '(' }],
        // SKIP: ['text', { output: 'm|c|', value: 'm|c|' }],
        // SKIP: ['paren', { output: ')', value: ')' }],
        // SKIP: ['text', { output: undefined, value: 'js' }]
        // SKIP: ];
        // SKIP: const keyValuePairs = tokens.map(token => [token.type, { output: token.output, value: token.value }]);
        // SKIP: assert.deepStrictEqual(keyValuePairs, expected);
        // SKIP: }
    }

    #[test]
    fn should_return_true() {
        // SKIP: {
        // SKIP: assert(picomatch('!(abc)', {}, true).state.negatedExtglob);
        // SKIP: assert(picomatch('!(abc)**', {}, true).state.negatedExtglob);
        // SKIP: assert(picomatch('!(abc)/**', {}, true).state.negatedExtglob);
        // SKIP: }
    }

    #[test]
    fn should_return_false() {
        // SKIP: {
        // SKIP: assert(!picomatch('(!(abc))', {}, true).state.negatedExtglob);
        // SKIP: assert(!picomatch('**!(abc)', {}, true).state.negatedExtglob);
        // SKIP: }
    }

}

mod validation {
    use super::*;

    #[test]
    fn should_throw_an_error_when_invalid_arguments_are_given() {
        // SKIP: {
        // SKIP: assert.throws(() => isMatch('foo', ''), /Expected pattern to be a non-empty string/);
        // SKIP: assert.throws(() => isMatch('foo', null), /Expected pattern to be a non-empty string/);
        // SKIP: }
    }

}

mod multiple_patterns {
    use super::*;

    #[test]
    fn should_return_true_when_any_of_the_patterns_match() {
        // SKIP: {
        assert!(is_match(".", &[".", "foo"], None));
        assert!(is_match("a", &["a", "foo"], None));
        assert!(is_match("ab", &["*", "foo", "bar"], None));
        assert!(is_match("ab", &["*b", "foo", "bar"], None));
        assert!(is_match("ab", &["./*", "foo", "bar"], None));
        assert!(is_match("ab", &["a*", "foo", "bar"], None));
        assert!(is_match("ab", &["ab", "foo"], None));
        // SKIP: }
    }

    #[test]
    fn should_return_false_when_none_of_the_patterns_match() {
        // SKIP: {
        assert!(!is_match("/ab", &["/a", "foo"], None));
        assert!(!is_match("/ab", &["?/?", "foo", "bar"], None));
        assert!(!is_match("/ab", &["a/*", "foo", "bar"], None));
        assert!(!is_match("a/b/c", &["a/b", "foo"], None));
        assert!(!is_match("ab", &["*/*", "foo", "bar"], None));
        assert!(!is_match("ab", &["/a", "foo", "bar"], None));
        assert!(!is_match("ab", &["a", "foo"], None));
        assert!(!is_match("ab", &["b", "foo"], None));
        assert!(!is_match("ab", &["c", "foo", "bar"], None));
        assert!(!is_match("abcd", &["ab", "foo"], None));
        assert!(!is_match("abcd", &["bc", "foo"], None));
        assert!(!is_match("abcd", &["c", "foo"], None));
        assert!(!is_match("abcd", &["cd", "foo"], None));
        assert!(!is_match("abcd", &["d", "foo"], None));
        assert!(!is_match("abcd", &["f", "foo", "bar"], None));
        assert!(!is_match("ef", &["/*", "foo", "bar"], None));
        // SKIP: }
    }

}

mod file_extensions {
    use super::*;

    #[test]
    fn should_match_files_that_contain_the_given_extension() {
        // SKIP: {
        assert!(!is_match(".c.md", "*.md", None));
        assert!(!is_match(".c.md", ".c.", None));
        assert!(!is_match(".c.md", ".md", None));
        assert!(!is_match(".md", "*.md", None));
        assert!(!is_match(".md", ".m", None));
        assert!(!is_match("a/b/c.md", "*.md", None));
        assert!(!is_match("a/b/c.md", ".md", None));
        assert!(!is_match("a/b/c.md", "a/*.md", None));
        assert!(!is_match("a/b/c/c.md", "*.md", None));
        assert!(!is_match("a/b/c/c.md", "c.js", None));
        assert!(is_match(".c.md", ".*.md", None));
        assert!(is_match(".md", ".md", None));
        assert!(is_match("a/b/c.js", "a/**/*.*", None));
        assert!(is_match("a/b/c.md", "**/*.md", None));
        assert!(is_match("a/b/c.md", "a/*/*.md", None));
        assert!(is_match("c.md", "*.md", None));
        // SKIP: }
    }

}

mod dot_files {
    use super::*;

    #[test]
    fn should_not_match_dotfiles_when_a_leading_dot_is_not_defined_in_a_path_segment() {
        // SKIP: {
        assert!(!is_match(".a", "(a)*", None));
        assert!(!is_match(".a", "*(a|b)", None));
        assert!(!is_match(".a", "*.md", None));
        assert!(!is_match(".a", "*[a]", None));
        assert!(!is_match(".a", "*[a]*", None));
        assert!(!is_match(".a", "*a", None));
        assert!(!is_match(".a", "*a*", None));
        assert!(!is_match(".a.md", "a/b/c/*.md", None));
        assert!(!is_match(".ab", "*.*", None));
        assert!(!is_match(".abc", ".a", None));
        assert!(!is_match(".ba", ".a", None));
        assert!(!is_match(".c.md", "*.md", None));
        assert!(!is_match(".md", "a/b/c/*.md", None));
        assert!(!is_match(".txt", ".md", None));
        assert!(!is_match(".verb.txt", "*.md", None));
        assert!(!is_match("a/.c.md", "*.md", None));
        assert!(!is_match("a/b/d/.md", "a/b/c/*.md", None));
        assert!(is_match(".a", ".a", None));
        assert!(is_match(".ab", ".*", None));
        assert!(is_match(".ab", ".a*", None));
        assert!(is_match(".b", ".b*", None));
        assert!(is_match(".md", ".md", None));
        assert!(is_match("a/.c.md", "a/.c.md", None));
        assert!(is_match("a/b/c/.xyz.md", "a/b/c/.*.md", None));
        assert!(is_match("a/b/c/d.a.md", "a/b/c/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_options_dot_is_true() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod matching {
    use super::*;

    #[test]
    fn should_escape_plus_signs_to_match_string_literals() {
        // SKIP: {
        assert!(is_match("a+b/src/glimini.js", "a+b/src/*.js", None));
        assert!(is_match("+b/src/glimini.js", "+b/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*.js", None));
        assert!(is_match("coffee+/src/glimini.js", "coffee+/src/*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_with_non_glob_patterns() {
        // SKIP: {
        assert!(is_match(".", ".", None));
        assert!(is_match("/a", "/a", None));
        assert!(!is_match("/ab", "/a", None));
        assert!(is_match("a", "a", None));
        assert!(!is_match("ab", "/a", None));
        assert!(!is_match("ab", "a", None));
        assert!(is_match("ab", "ab", None));
        assert!(!is_match("abcd", "cd", None));
        assert!(!is_match("abcd", "bc", None));
        assert!(!is_match("abcd", "ab", None));
        // SKIP: }
    }

    #[test]
    fn should_match_file_names() {
        // SKIP: {
        assert!(is_match("a.b", "a.b", None));
        assert!(is_match("a.b", "*.b", None));
        assert!(is_match("a.b", "a.*", None));
        assert!(is_match("a.b", "*.*", None));
        assert!(is_match("a-b.c-d", "a*.c*", None));
        assert!(is_match("a-b.c-d", "*b.*d", None));
        assert!(is_match("a-b.c-d", "*.*", None));
        assert!(is_match("a-b.c-d", "*.*-*", None));
        assert!(is_match("a-b.c-d", "*-*.*-*", None));
        assert!(is_match("a-b.c-d", "*.c-*", None));
        assert!(is_match("a-b.c-d", "*.*-d", None));
        assert!(is_match("a-b.c-d", "a-*.*-d", None));
        assert!(is_match("a-b.c-d", "*-b.c-*", None));
        assert!(is_match("a-b.c-d", "*-b*c-*", None));
        assert!(!is_match("a-b.c-d", "*-bc-*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_with_common_glob_patterns() {
        // SKIP: {
        assert!(!is_match("/ab", "./*/", None));
        assert!(!is_match("/ef", "*", None));
        assert!(!is_match("ab", "./*/", None));
        assert!(!is_match("ef", "/*", None));
        assert!(is_match("/ab", "/*", None));
        assert!(is_match("/cd", "/*", None));
        assert!(is_match("ab", "*", None));
        assert!(is_match("ab", "./*", None));
        assert!(is_match("ab", "ab", None));
        assert!(is_match("ab/", "./*/", None));
        // SKIP: }
    }

    #[test]
    fn should_match_files_with_the_given_extension() {
        // SKIP: {
        assert!(!is_match(".md", "*.md", None));
        assert!(is_match(".md", ".md", None));
        assert!(!is_match(".c.md", "*.md", None));
        assert!(is_match(".c.md", ".*.md", None));
        assert!(is_match("c.md", "*.md", None));
        assert!(is_match("c.md", "*.md", None));
        assert!(!is_match("a/b/c/c.md", "*.md", None));
        assert!(!is_match("a/b/c.md", "a/*.md", None));
        assert!(is_match("a/b/c.md", "a/*/*.md", None));
        assert!(is_match("a/b/c.md", "**/*.md", None));
        assert!(is_match("a/b/c.js", "a/**/*.*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_wildcards() {
        // SKIP: {
        assert!(!is_match("a/b/c/z.js", "*.js", None));
        assert!(!is_match("a/b/z.js", "*.js", None));
        assert!(!is_match("a/z.js", "*.js", None));
        assert!(is_match("z.js", "*.js", None));
        assert!(is_match("z.js", "z*.js", None));
        assert!(is_match("a/z.js", "a/z*.js", None));
        assert!(is_match("a/z.js", "*/z*.js", None));
        // SKIP: }
    }

    #[test]
    fn should_match_globstars() {
        // SKIP: {
        assert!(is_match("a/b/c/z.js", "**/*.js", None));
        assert!(is_match("a/b/z.js", "**/*.js", None));
        assert!(is_match("a/z.js", "**/*.js", None));
        assert!(is_match("a/b/c/d/e/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/d/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/c/z.js", "a/b/c/**/*.js", None));
        assert!(is_match("a/b/c/z.js", "a/b/c**/*.js", None));
        assert!(is_match("a/b/c/z.js", "a/b/**/*.js", None));
        assert!(is_match("a/b/z.js", "a/b/**/*.js", None));
        assert!(!is_match("a/z.js", "a/b/**/*.js", None));
        assert!(!is_match("z.js", "a/b/**/*.js", None));
        assert!(is_match("z.js", "z*", None));
        assert!(is_match("z.js", "**/z*", None));
        assert!(is_match("z.js", "**/z*.js", None));
        assert!(is_match("z.js", "**/*.js", None));
        assert!(is_match("foo", "**/foo", None));
        // SKIP: }
    }

    #[test]
    fn issue_23() {
        // SKIP: {
        assert!(!is_match("zzjs", "z*.js", None));
        assert!(!is_match("zzjs", "*z.js", None));
        // SKIP: }
    }

    #[test]
    fn issue_24_should_match_zero_or_more_directories() {
        // SKIP: {
        assert!(!is_match("a/b/c/d/", "a/b/**/f", None));
        assert!(is_match("a", "a/**", None));
        assert!(is_match("a", "**", None));
        assert!(is_match("a/", "**", None));
        assert!(is_match("a/b-c/d/e/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("a/b-c/z.js", "a/b-*/**/z.js", None));
        assert!(is_match("a/b/c/d", "**", None));
        assert!(is_match("a/b/c/d/", "**", None));
        assert!(is_match("a/b/c/d/", "**/**", None));
        assert!(is_match("a/b/c/d/", "**/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**", None));
        assert!(is_match("a/b/c/d/", "a/b/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/", None));
        assert!(is_match("a/b/c/d/", "a/b/**/c/**/d/", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/c/**/d/*.*", None));
        assert!(is_match("a/b/c/d/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/e.f", "a/b/**/d/**/*.*", None));
        assert!(is_match("a/b/c/d/g/g/e.f", "a/b/**/d/**/*.*", None));
        // SKIP: }
    }

    #[test]
    fn should_match_slashes() {
        // SKIP: {
        assert!(!is_match("bar/baz/foo", "*/foo", None));
        assert!(!is_match("deep/foo/bar", "**/bar/*", None));
        assert!(!is_match("deep/foo/bar/baz/x", "*/bar/**", None));
        assert!(!is_match("foo/bar", "foo?bar", None));
        assert!(!is_match("foo/bar/baz", "**/bar*", None));
        assert!(!is_match("foo/bar/baz", "**/bar**", None));
        assert!(!is_match("foo/baz/bar", "foo**bar", None));
        assert!(!is_match("foo/baz/bar", "foo*bar", None));
        assert!(!is_match("deep/foo/bar/baz", "**/bar/*/", None));
        // SKIP: isMatch with options object
        assert!(is_match("deep/foo/bar/baz/", "**/bar/*", None));
        assert!(is_match("deep/foo/bar/baz", "**/bar/*", None));
        assert!(is_match("foo", "foo/**", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/*{,/}", None));
        assert!(is_match("a/b/j/c/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("a/j/z/x.md", "a/**/j/**/z/*.md", None));
        assert!(is_match("bar/baz/foo", "**/foo", None));
        assert!(is_match("deep/foo/bar/", "**/bar/**", None));
        assert!(is_match("deep/foo/bar/baz", "**/bar/*", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/*/", None));
        assert!(is_match("deep/foo/bar/baz/", "**/bar/**", None));
        assert!(is_match("deep/foo/bar/baz/x", "**/bar/*/*", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/b/a/z/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/bar", "foo/**/bar", None));
        assert!(is_match("foo/bar", "foo[/]bar", None));
        assert!(is_match("foo/bar/baz/x", "*/bar/**", None));
        assert!(is_match("foo/baz/bar", "foo/**/**/bar", None));
        assert!(is_match("foo/baz/bar", "foo/**/bar", None));
        assert!(is_match("foobazbar", "foo**bar", None));
        assert!(is_match("XXX/foo", "**/foo", None));
        assert!(is_match("foo//baz.md", "foo//baz.md", None));
        assert!(is_match("foo//baz.md", "foo//*baz.md", None));
        assert!(is_match("foo//baz.md", "foo{/,//}baz.md", None));
        assert!(is_match("foo/baz.md", "foo{/,//}baz.md", None));
        assert!(!is_match("foo//baz.md", "foo/+baz.md", None));
        assert!(!is_match("foo//baz.md", "foo//+baz.md", None));
        assert!(!is_match("foo//baz.md", "foo/baz.md", None));
        assert!(!is_match("foo/baz.md", "foo//baz.md", None));
        // SKIP: }
    }

    #[test]
    fn question_marks_should_not_match_slashes() {
        // SKIP: {
        assert!(!is_match("aaa/bbb", "aaa?bbb", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_dotfiles_when_dot_or_dotfiles_are_not_set() {
        // SKIP: {
        assert!(!is_match(".c.md", "*.md", None));
        assert!(!is_match("a/.c.md", "*.md", None));
        assert!(is_match("a/.c.md", "a/.c.md", None));
        assert!(!is_match(".a", "*.md", None));
        assert!(!is_match(".verb.txt", "*.md", None));
        assert!(is_match("a/b/c/.xyz.md", "a/b/c/.*.md", None));
        assert!(is_match(".md", ".md", None));
        assert!(!is_match(".txt", ".md", None));
        assert!(is_match(".md", ".md", None));
        assert!(is_match(".a", ".a", None));
        assert!(is_match(".b", ".b*", None));
        assert!(is_match(".ab", ".a*", None));
        assert!(is_match(".ab", ".*", None));
        assert!(!is_match(".ab", "*.*", None));
        assert!(!is_match(".md", "a/b/c/*.md", None));
        assert!(!is_match(".a.md", "a/b/c/*.md", None));
        assert!(is_match("a/b/c/d.a.md", "a/b/c/*.md", None));
        assert!(!is_match("a/b/d/.md", "a/b/c/*.md", None));
        // SKIP: }
    }

    #[test]
    fn should_match_dotfiles_when_dot_or_dotfiles_is_set() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod parse {
    use super::*;

    #[test]
    fn should_return_result_for_pattern_that_matched_by_fastpath() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('a*.txt');
        // SKIP: const expected = [
        // SKIP: ['bos', ''],
        // SKIP: ['text', 'a'],
        // SKIP: ['star', '*'],
        // SKIP: ['text', '.txt']
        // SKIP: ];
        // SKIP: assertTokens(tokens, expected);
        // SKIP: }
    }

    #[test]
    fn should_return_result_for_pattern() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('{a,b}*');
        // SKIP: const expected = [
        // SKIP: ['bos', ''],
        // SKIP: ['brace', '{'],
        // SKIP: ['text', 'a'],
        // SKIP: ['comma', ','],
        // SKIP: ['text', 'b'],
        // SKIP: ['brace', '}'],
        // SKIP: ['star', '*'],
        // SKIP: ['maybe_slash', '']
        // SKIP: ];
        // SKIP: assertTokens(tokens, expected);
        // SKIP: }
    }

    #[test]
    fn pictomatch_issue_125_issue_100() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('foo.(m|c|)js');
        // SKIP: const expected = [
        // SKIP: ['bos', { output: '', value: '' }],
        // SKIP: ['text', { output: 'foo.', value: 'foo.' }],
        // SKIP: ['paren', { output: undefined, value: '(' }],
        // SKIP: ['text', { output: 'm|c|', value: 'm|c|' }],
        // SKIP: ['paren', { output: ')', value: ')' }],
        // SKIP: ['text', { output: undefined, value: 'js' }]
        // SKIP: ];
        // SKIP: const keyValuePairs = tokens.map(token => [token.type, { output: token.output, value: token.value }]);
        // SKIP: assert.deepStrictEqual(keyValuePairs, expected);
        // SKIP: }
    }

}

mod tokens {
    use super::*;

    #[test]
    fn should_return_result_for_pattern_that_matched_by_fastpath() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('a*.txt');
        // SKIP: const expected = [
        // SKIP: ['bos', ''],
        // SKIP: ['text', 'a'],
        // SKIP: ['star', '*'],
        // SKIP: ['text', '.txt']
        // SKIP: ];
        // SKIP: assertTokens(tokens, expected);
        // SKIP: }
    }

    #[test]
    fn should_return_result_for_pattern() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('{a,b}*');
        // SKIP: const expected = [
        // SKIP: ['bos', ''],
        // SKIP: ['brace', '{'],
        // SKIP: ['text', 'a'],
        // SKIP: ['comma', ','],
        // SKIP: ['text', 'b'],
        // SKIP: ['brace', '}'],
        // SKIP: ['star', '*'],
        // SKIP: ['maybe_slash', '']
        // SKIP: ];
        // SKIP: assertTokens(tokens, expected);
        // SKIP: }
    }

    #[test]
    fn pictomatch_issue_125_issue_100() {
        // SKIP: {
        // SKIP: const { tokens } = picomatch.parse('foo.(m|c|)js');
        // SKIP: const expected = [
        // SKIP: ['bos', { output: '', value: '' }],
        // SKIP: ['text', { output: 'foo.', value: 'foo.' }],
        // SKIP: ['paren', { output: undefined, value: '(' }],
        // SKIP: ['text', { output: 'm|c|', value: 'm|c|' }],
        // SKIP: ['paren', { output: ')', value: ')' }],
        // SKIP: ['text', { output: undefined, value: 'js' }]
        // SKIP: ];
        // SKIP: const keyValuePairs = tokens.map(token => [token.type, { output: token.output, value: token.value }]);
        // SKIP: assert.deepStrictEqual(keyValuePairs, expected);
        // SKIP: }
    }

}

mod state {
    use super::*;

    #[test]
    fn should_return_true() {
        // SKIP: {
        // SKIP: assert(picomatch('!(abc)', {}, true).state.negatedExtglob);
        // SKIP: assert(picomatch('!(abc)**', {}, true).state.negatedExtglob);
        // SKIP: assert(picomatch('!(abc)/**', {}, true).state.negatedExtglob);
        // SKIP: }
    }

    #[test]
    fn should_return_false() {
        // SKIP: {
        // SKIP: assert(!picomatch('(!(abc))', {}, true).state.negatedExtglob);
        // SKIP: assert(!picomatch('**!(abc)', {}, true).state.negatedExtglob);
        // SKIP: }
    }

}

mod negatedExtglob {
    use super::*;

    #[test]
    fn should_return_true() {
        // SKIP: {
        // SKIP: assert(picomatch('!(abc)', {}, true).state.negatedExtglob);
        // SKIP: assert(picomatch('!(abc)**', {}, true).state.negatedExtglob);
        // SKIP: assert(picomatch('!(abc)/**', {}, true).state.negatedExtglob);
        // SKIP: }
    }

    #[test]
    fn should_return_false() {
        // SKIP: {
        // SKIP: assert(!picomatch('(!(abc))', {}, true).state.negatedExtglob);
        // SKIP: assert(!picomatch('**!(abc)', {}, true).state.negatedExtglob);
        // SKIP: }
    }

}

