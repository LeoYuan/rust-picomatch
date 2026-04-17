use rust_picomatch::*;

mod minimatch_parity {
    use super::*;

    #[test]
    fn https_github_com_isaacs_minimatch_issues_29() {
        // SKIP: {
        assert!(is_match("foo/bar.txt", "foo/**/*.txt", None));
        // SKIP: assert(makeRe('foo/**/*.txt').test('foo/bar.txt'));
        assert!(!is_match("n/!(axios)/**", "n/axios/a.js", None));
        // SKIP: assert(!makeRe('n/!(axios)/**').test('n/axios/a.js'));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_30() {
        // SKIP: {
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: assert(makeRe('./foo/**/*.txt').test('foo/bar.txt'));
        // SKIP: isMatch with raw arg: { format }
        // SKIP: assert(!makeRe('./foo/!(bar)/**').test('foo/bar/a.js'));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_50() {
        // SKIP: {
        assert!(is_match("foo/bar-[ABC].txt", "foo/**/*-\\\\[ABC\\\\].txt", None));
        assert!(!is_match("foo/bar-[ABC].txt", "foo/**/*-\\\\[abc\\\\].txt", None));
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_67_should_work_consistently_with_makeRe_and_matcher_functions() {
        // SKIP: {
        // SKIP: const re = makeRe('node_modules/foobar/**/*.bar');
        // SKIP: assert(re.test('node_modules/foobar/foo.bar'));
        assert!(is_match("node_modules/foobar/foo.bar", "node_modules/foobar/**/*.bar", None));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_75() {
        // SKIP: {
        assert!(is_match("foo/baz.qux.js", "foo/@(baz.qux).js", None));
        assert!(is_match("foo/baz.qux.js", "foo/+(baz.qux).js", None));
        assert!(is_match("foo/baz.qux.js", "foo/*(baz.qux).js", None));
        assert!(!is_match("foo/baz.qux.js", "foo/!(baz.qux).js", None));
        assert!(!is_match("foo/bar/baz.qux.js", "foo/*/!(baz.qux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "**/!(bazqux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "**/bar/!(bazqux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "foo/**/!(bazqux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "foo/**/!(bazqux)*.js", None));
        assert!(!is_match("foo/bar/baz.qux.js", "foo/**/!(baz.qux)*.js", None));
        assert!(!is_match("foo/bar/baz.qux.js", "foo/**/!(baz.qux).js", None));
        assert!(!is_match("foobar.js", "!(foo)*.js", None));
        assert!(!is_match("foo.js", "!(foo).js", None));
        assert!(!is_match("foo.js", "!(foo)*.js", None));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_78() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_82() {
        // SKIP: {
        // SKIP: isMatch with raw arg: { format }
        assert!(is_match("src/test/a.js", "**/test/**", None));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_83() {
        // SKIP: {
        // SKIP: assert(!makeRe('foo/!(bar)/**').test('foo/bar/a.js'));
        assert!(!is_match("foo/!(bar)/**", "foo/bar/a.js", None));
        // SKIP: }
    }

}

mod minimatch_issues_as_of_12_7_2016 {
    use super::*;

    #[test]
    fn https_github_com_isaacs_minimatch_issues_29() {
        // SKIP: {
        assert!(is_match("foo/bar.txt", "foo/**/*.txt", None));
        // SKIP: assert(makeRe('foo/**/*.txt').test('foo/bar.txt'));
        assert!(!is_match("n/!(axios)/**", "n/axios/a.js", None));
        // SKIP: assert(!makeRe('n/!(axios)/**').test('n/axios/a.js'));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_30() {
        // SKIP: {
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: isMatch with raw arg: { format }
        // SKIP: assert(makeRe('./foo/**/*.txt').test('foo/bar.txt'));
        // SKIP: isMatch with raw arg: { format }
        // SKIP: assert(!makeRe('./foo/!(bar)/**').test('foo/bar/a.js'));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_50() {
        // SKIP: {
        assert!(is_match("foo/bar-[ABC].txt", "foo/**/*-\\\\[ABC\\\\].txt", None));
        assert!(!is_match("foo/bar-[ABC].txt", "foo/**/*-\\\\[abc\\\\].txt", None));
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_67_should_work_consistently_with_makeRe_and_matcher_functions() {
        // SKIP: {
        // SKIP: const re = makeRe('node_modules/foobar/**/*.bar');
        // SKIP: assert(re.test('node_modules/foobar/foo.bar'));
        assert!(is_match("node_modules/foobar/foo.bar", "node_modules/foobar/**/*.bar", None));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_75() {
        // SKIP: {
        assert!(is_match("foo/baz.qux.js", "foo/@(baz.qux).js", None));
        assert!(is_match("foo/baz.qux.js", "foo/+(baz.qux).js", None));
        assert!(is_match("foo/baz.qux.js", "foo/*(baz.qux).js", None));
        assert!(!is_match("foo/baz.qux.js", "foo/!(baz.qux).js", None));
        assert!(!is_match("foo/bar/baz.qux.js", "foo/*/!(baz.qux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "**/!(bazqux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "**/bar/!(bazqux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "foo/**/!(bazqux).js", None));
        assert!(!is_match("foo/bar/bazqux.js", "foo/**/!(bazqux)*.js", None));
        assert!(!is_match("foo/bar/baz.qux.js", "foo/**/!(baz.qux)*.js", None));
        assert!(!is_match("foo/bar/baz.qux.js", "foo/**/!(baz.qux).js", None));
        assert!(!is_match("foobar.js", "!(foo)*.js", None));
        assert!(!is_match("foo.js", "!(foo).js", None));
        assert!(!is_match("foo.js", "!(foo)*.js", None));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_78() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_82() {
        // SKIP: {
        // SKIP: isMatch with raw arg: { format }
        assert!(is_match("src/test/a.js", "**/test/**", None));
        // SKIP: }
    }

    #[test]
    fn https_github_com_isaacs_minimatch_issues_83() {
        // SKIP: {
        // SKIP: assert(!makeRe('foo/!(bar)/**').test('foo/bar/a.js'));
        assert!(!is_match("foo/!(bar)/**", "foo/bar/a.js", None));
        // SKIP: }
    }

}

