use rust_picomatch::*;

mod extglobs {
    use super::*;

    #[test]
    fn should_throw_on_imbalanced_sets_when_optionsBrackets_is_true() {
        // SKIP: {
        // SKIP: const opts = { strictBrackets: true };
        // SKIP: assert.throws(() => makeRe('a(b', opts), /Missing closing: "\)"/i);
        // SKIP: assert.throws(() => makeRe('a)b', opts), /Missing opening: "\("/i);
        // SKIP: }
    }

    #[test]
    fn should_escape_special_characters_immediately_following_opening_parens() {
        // SKIP: {
        assert!(is_match("cbz", "c!(.)z", None));
        assert!(!is_match("cbz", "c!(*)z", None));
        assert!(is_match("cccz", "c!(b*)z", None));
        assert!(is_match("cbz", "c!(+)z", None));
        assert!(is_match("cbz", "c!(?)z", None));
        assert!(is_match("cbz", "c!(@)z", None));
        // SKIP: }
    }

    #[test]
    fn should_not_convert_capture_groups_to_extglobs() {
        // SKIP: {
        assert_eq!(make_re("c!(?:foo)?z", None).unwrap().as_str(), "^(?:c!(?:foo)?z)$");
        assert!(!is_match("c/z", "c!(?:foo)?z", None));
        assert!(is_match("c!fooz", "c!(?:foo)?z", None));
        assert!(is_match("c!z", "c!(?:foo)?z", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_as_the_entire_pattern() {
        // SKIP: {
        assert!(!is_match("abc", "!(abc)", None));
        assert!(!is_match("a", "!(a)", None));
        assert!(is_match("aa", "!(a)", None));
        assert!(is_match("b", "!(a)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_as_part_of_a_pattern() {
        // SKIP: {
        assert!(is_match("aac", "a!(b)c", None));
        assert!(!is_match("abc", "a!(b)c", None));
        assert!(is_match("acc", "a!(b)c", None));
        assert!(is_match("abz", "a!(z)", None));
        assert!(!is_match("az", "a!(z)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_excluding_dots_with_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("a.", "a!(.)", None));
        assert!(!is_match(".a", "!(.)a", None));
        assert!(!is_match("a.c", "a!(.)c", None));
        assert!(is_match("abc", "a!(.)c", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_in_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("/file.d.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.something.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.d.something.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.dhello.ts", "/!(*.d).ts", None));
        assert!(!is_match("/file.d.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.something.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.d.something.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.dhello.ts", "**/!(*.d).ts", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_in_negation_extglobs_with_expression_after_closing_parenthesis() {
        // SKIP: {
        assert!(!is_match("/file.d.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.something.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.d.something.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.dhello.ts", "/!(*.d).{ts,tsx}", None));
        assert!(!is_match("/file.d.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.something.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.d.something.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.dhello.ts", "/!(*.d).@(ts)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_in_patterns_with_slashes() {
        // SKIP: {
        assert!(!is_match("foo/abc", "foo/!(abc)", None));
        assert!(is_match("foo/bar", "foo/!(abc)", None));
        assert!(!is_match("a/z", "a/!(z)", None));
        assert!(is_match("a/b", "a/!(z)", None));
        assert!(!is_match("c/z/v", "c/!(z)/v", None));
        assert!(is_match("c/a/v", "c/!(z)/v", None));
        assert!(is_match("a/a", "!(b/a)", None));
        assert!(!is_match("b/a", "!(b/a)", None));
        assert!(!is_match("foo/bar", "!(!(foo))*", None));
        assert!(is_match("a/a", "!(b/a)", None));
        assert!(!is_match("b/a", "!(b/a)", None));
        assert!(is_match("a/a", "(!(b/a))", None));
        assert!(is_match("a/a", "!((b/a))", None));
        assert!(!is_match("b/a", "!((b/a))", None));
        assert!(!is_match("a/a", "(!(?:b/a))", None));
        assert!(!is_match("b/a", "!((?:b/a))", None));
        assert!(is_match("a/a", "!(b/(a))", None));
        assert!(!is_match("b/a", "!(b/(a))", None));
        assert!(is_match("a/a", "!(b/a)", None));
        assert!(!is_match("b/a", "!(b/a)", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_extglobs_that_do_not_have_slashes() {
        // SKIP: {
        assert!(!is_match("c/z", "c!(z)", None));
        assert!(!is_match("c/z", "c!(z)z", None));
        assert!(!is_match("c/z", "c!(.)z", None));
        assert!(!is_match("c/z", "c!(*)z", None));
        assert!(!is_match("c/z", "c!(+)z", None));
        assert!(!is_match("c/z", "c!(?)z", None));
        assert!(!is_match("c/z", "c!(@)z", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_slashes_with_extglobs_that_have_slashes() {
        // SKIP: {
        assert!(!is_match("c/z", "a!(z)", None));
        assert!(!is_match("c/z", "c!(.)z", None));
        assert!(!is_match("c/z", "c!(/)z", None));
        assert!(!is_match("c/z", "c!(/z)z", None));
        assert!(!is_match("c/b", "c!(/z)z", None));
        assert!(is_match("c/b/z", "c!(/z)z", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_following() {
        // SKIP: {
        assert!(is_match("abc", "!!(abc)", None));
        assert!(!is_match("abc", "!!!(abc)", None));
        assert!(is_match("abc", "!!!!(abc)", None));
        assert!(!is_match("abc", "!!!!!(abc)", None));
        assert!(is_match("abc", "!!!!!!(abc)", None));
        assert!(!is_match("abc", "!!!!!!!(abc)", None));
        assert!(is_match("abc", "!!!!!!!!(abc)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_nested_negation_extglobs() {
        // SKIP: {
        assert!(is_match("abc", "!(!(abc))", None));
        assert!(!is_match("abc", "!(!(!(abc)))", None));
        assert!(is_match("abc", "!(!(!(!(abc))))", None));
        assert!(!is_match("abc", "!(!(!(!(!(abc)))))", None));
        assert!(is_match("abc", "!(!(!(!(!(!(abc))))))", None));
        assert!(!is_match("abc", "!(!(!(!(!(!(!(abc)))))))", None));
        assert!(is_match("abc", "!(!(!(!(!(!(!(!(abc))))))))", None));
        assert!(is_match("foo/abc", "foo/!(!(abc))", None));
        assert!(!is_match("foo/abc", "foo/!(!(!(abc)))", None));
        assert!(is_match("foo/abc", "foo/!(!(!(!(abc))))", None));
        assert!(!is_match("foo/abc", "foo/!(!(!(!(!(abc)))))", None));
        assert!(is_match("foo/abc", "foo/!(!(!(!(!(!(abc))))))", None));
        assert!(!is_match("foo/abc", "foo/!(!(!(!(!(!(!(abc)))))))", None));
        assert!(is_match("foo/abc", "foo/!(!(!(!(!(!(!(!(abc))))))))", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_extglobs_in_a_pattern() {
        // SKIP: {
        assert!(!is_match("moo.cow", "!(moo).!(cow)", None));
        assert!(!is_match("foo.cow", "!(moo).!(cow)", None));
        assert!(!is_match("moo.bar", "!(moo).!(cow)", None));
        assert!(is_match("foo.bar", "!(moo).!(cow)", None));
        assert!(!is_match("a   ", "@(!(a) )*", None));
        assert!(!is_match("a   b", "@(!(a) )*", None));
        assert!(!is_match("a  b", "@(!(a) )*", None));
        assert!(!is_match("a  ", "@(!(a) )*", None));
        assert!(!is_match("a ", "@(!(a) )*", None));
        assert!(!is_match("a", "@(!(a) )*", None));
        assert!(!is_match("aa", "@(!(a) )*", None));
        assert!(!is_match("b", "@(!(a) )*", None));
        assert!(!is_match("bb", "@(!(a) )*", None));
        assert!(is_match(" a ", "@(!(a) )*", None));
        assert!(is_match("b  ", "@(!(a) )*", None));
        assert!(is_match("b ", "@(!(a) )*", None));
        assert!(!is_match("c/z", "a*!(z)", None));
        assert!(is_match("abz", "a*!(z)", None));
        assert!(is_match("az", "a*!(z)", None));
        assert!(!is_match("a", "!(a*)", None));
        assert!(!is_match("aa", "!(a*)", None));
        assert!(!is_match("ab", "!(a*)", None));
        assert!(is_match("b", "!(a*)", None));
        assert!(!is_match("a", "!(*a*)", None));
        assert!(!is_match("aa", "!(*a*)", None));
        assert!(!is_match("ab", "!(*a*)", None));
        assert!(!is_match("ac", "!(*a*)", None));
        assert!(is_match("b", "!(*a*)", None));
        assert!(!is_match("a", "!(*a)", None));
        assert!(!is_match("aa", "!(*a)", None));
        assert!(!is_match("bba", "!(*a)", None));
        assert!(is_match("ab", "!(*a)", None));
        assert!(is_match("ac", "!(*a)", None));
        assert!(is_match("b", "!(*a)", None));
        assert!(!is_match("a", "!(*a)*", None));
        assert!(!is_match("aa", "!(*a)*", None));
        assert!(!is_match("bba", "!(*a)*", None));
        assert!(!is_match("ab", "!(*a)*", None));
        assert!(!is_match("ac", "!(*a)*", None));
        assert!(is_match("b", "!(*a)*", None));
        assert!(!is_match("a", "!(a)*", None));
        assert!(!is_match("abb", "!(a)*", None));
        assert!(is_match("ba", "!(a)*", None));
        assert!(is_match("aa", "a!(b)*", None));
        assert!(!is_match("ab", "a!(b)*", None));
        assert!(!is_match("aba", "a!(b)*", None));
        assert!(is_match("ac", "a!(b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_multiple_nested_negation_extglobs() {
        // SKIP: {
        assert!(is_match("moo.cow", "!(!(moo)).!(!(cow))", None));
        // SKIP: }
    }

    #[test]
    fn should_support_logical_or_inside_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("ac", "!(a|b)c", None));
        assert!(!is_match("bc", "!(a|b)c", None));
        assert!(is_match("cc", "!(a|b)c", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_logical_ors_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("ac.d", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("bc.d", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("cc.d", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("ac.e", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("bc.e", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("cc.e", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("ac.f", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("bc.f", "!(a|b)c.!(d|e)", None));
        assert!(is_match("cc.f", "!(a|b)c.!(d|e)", None));
        assert!(is_match("dc.g", "!(a|b)c.!(d|e)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_nested_logical_ors_inside_negation_extglobs() {
        // SKIP: {
        assert!(is_match("ac.d", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("bc.d", "!(!(a|b)c.!(d|e))", None));
        assert!(!is_match("cc.d", "!(a|b)c.!(d|e)", None));
        assert!(is_match("cc.d", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("cc.d", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("ac.e", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("bc.e", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("cc.e", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("ac.f", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("bc.f", "!(!(a|b)c.!(d|e))", None));
        assert!(!is_match("cc.f", "!(!(a|b)c.!(d|e))", None));
        assert!(!is_match("dc.g", "!(!(a|b)c.!(d|e))", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with() {
        // SKIP: {
        assert!(!is_match(".md", "@(a|b).md", None));
        assert!(!is_match("a.js", "@(a|b).md", None));
        assert!(!is_match("c.md", "@(a|b).md", None));
        assert!(is_match("a.md", "@(a|b).md", None));
        assert!(is_match("b.md", "@(a|b).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with_1() {
        // SKIP: {
        assert!(!is_match(".md", "+(a|b).md", None));
        assert!(!is_match("a.js", "+(a|b).md", None));
        assert!(!is_match("c.md", "+(a|b).md", None));
        assert!(is_match("a.md", "+(a|b).md", None));
        assert!(is_match("aa.md", "+(a|b).md", None));
        assert!(is_match("ab.md", "+(a|b).md", None));
        assert!(is_match("b.md", "+(a|b).md", None));
        assert!(is_match("bb.md", "+(a|b).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with_2() {
        // SKIP: {
        assert!(!is_match("a.js", "*(a|b).md", None));
        assert!(!is_match("c.md", "*(a|b).md", None));
        assert!(is_match(".md", "*(a|b).md", None));
        assert!(is_match("a.md", "*(a|b).md", None));
        assert!(is_match("aa.md", "*(a|b).md", None));
        assert!(is_match("ab.md", "*(a|b).md", None));
        assert!(is_match("b.md", "*(a|b).md", None));
        assert!(is_match("bb.md", "*(a|b).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with_3() {
        // SKIP: {
        assert!(!is_match("a.js", "?(a|b).md", None));
        assert!(!is_match("bb.md", "?(a|b).md", None));
        assert!(!is_match("c.md", "?(a|b).md", None));
        assert!(is_match(".md", "?(a|b).md", None));
        assert!(is_match("a.md", "?(a|ab|b).md", None));
        assert!(is_match("a.md", "?(a|b).md", None));
        assert!(is_match("aa.md", "?(a|aa|b).md", None));
        assert!(is_match("ab.md", "?(a|ab|b).md", None));
        assert!(is_match("b.md", "?(a|ab|b).md", None));
        assert!(is_match("ab", "+(a)?(b)", None));
        assert!(is_match("aab", "+(a)?(b)", None));
        assert!(is_match("aa", "+(a)?(b)", None));
        assert!(is_match("a", "+(a)?(b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar() {
        // SKIP: {
        assert!(!is_match("ax", "a?(b*)", None));
        assert!(is_match("ax", "?(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_1() {
        // SKIP: {
        assert!(!is_match("ax", "a*(b*)", None));
        assert!(is_match("ax", "*(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_2() {
        // SKIP: {
        assert!(!is_match("ax", "a@(b*)", None));
        assert!(is_match("ax", "@(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_3() {
        // SKIP: {
        assert!(!is_match("ax", "a?(b*)", None));
        assert!(is_match("ax", "?(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_4() {
        // SKIP: {
        assert!(is_match("ax", "a!(b*)", None));
        assert!(!is_match("ax", "!(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_match_nested_directories_with_negation_extglobs() {
        // SKIP: {
        assert!(is_match("a", "!(a/**)", None));
        assert!(!is_match("a/", "!(a/**)", None));
        assert!(!is_match("a/b", "!(a/**)", None));
        assert!(!is_match("a/b/c", "!(a/**)", None));
        assert!(is_match("b", "!(a/**)", None));
        assert!(is_match("b/c", "!(a/**)", None));
        assert!(is_match("a/a", "a/!(b*)", None));
        assert!(!is_match("a/b", "a/!(b*)", None));
        assert!(!is_match("a/b/c", "a/!(b/*)", None));
        assert!(!is_match("a/b/c", "a/!(b*)", None));
        assert!(is_match("a/c", "a/!(b*)", None));
        assert!(is_match("a/a/", "a/!(b*)/**", None));
        assert!(is_match("a/a", "a/!(b*)", None));
        assert!(is_match("a/a", "a/!(b*)/**", None));
        assert!(!is_match("a/b", "a/!(b*)/**", None));
        assert!(!is_match("a/b/c", "a/!(b*)/**", None));
        assert!(is_match("a/c", "a/!(b*)/**", None));
        assert!(is_match("a/c", "a/!(b*)", None));
        assert!(is_match("a/c/", "a/!(b*)/**", None));
        // SKIP: }
    }

    #[test]
    fn should_support() {
        // SKIP: {
        assert!(is_match("a", "a*(z)", None));
        assert!(is_match("az", "a*(z)", None));
        assert!(is_match("azz", "a*(z)", None));
        assert!(is_match("azzz", "a*(z)", None));
        assert!(!is_match("abz", "a*(z)", None));
        assert!(!is_match("cz", "a*(z)", None));
        assert!(!is_match("a/a", "*(b/a)", None));
        assert!(!is_match("a/b", "*(b/a)", None));
        assert!(!is_match("a/c", "*(b/a)", None));
        assert!(is_match("b/a", "*(b/a)", None));
        assert!(!is_match("b/b", "*(b/a)", None));
        assert!(!is_match("b/c", "*(b/a)", None));
        assert!(!is_match("cz", "a**(z)", None));
        assert!(is_match("abz", "a**(z)", None));
        assert!(is_match("az", "a**(z)", None));
        assert!(!is_match("c/z/v", "*(z)", None));
        assert!(is_match("z", "*(z)", None));
        assert!(!is_match("zf", "*(z)", None));
        assert!(!is_match("fz", "*(z)", None));
        assert!(!is_match("c/a/v", "c/*(z)/v", None));
        assert!(is_match("c/z/v", "c/*(z)/v", None));
        assert!(!is_match("a.md.js", "*.*(js).js", None));
        assert!(is_match("a.js.js", "*.*(js).js", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs() {
        // SKIP: {
        assert!(!is_match("a", "a+(z)", None));
        assert!(is_match("az", "a+(z)", None));
        assert!(!is_match("cz", "a+(z)", None));
        assert!(!is_match("abz", "a+(z)", None));
        assert!(!is_match("a+z", "a+(z)", None));
        assert!(is_match("a+z", "a++(z)", None));
        assert!(!is_match("c+z", "a+(z)", None));
        assert!(!is_match("a+bz", "a+(z)", None));
        assert!(!is_match("az", "+(z)", None));
        assert!(!is_match("cz", "+(z)", None));
        assert!(!is_match("abz", "+(z)", None));
        assert!(!is_match("fz", "+(z)", None));
        assert!(is_match("z", "+(z)", None));
        assert!(is_match("zz", "+(z)", None));
        assert!(is_match("c/z/v", "c/+(z)/v", None));
        assert!(is_match("c/zz/v", "c/+(z)/v", None));
        assert!(!is_match("c/a/v", "c/+(z)/v", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_1() {
        // SKIP: {
        assert!(is_match("a?z", "a??(z)", None));
        assert!(is_match("a.z", "a??(z)", None));
        assert!(!is_match("a/z", "a??(z)", None));
        assert!(is_match("a?", "a??(z)", None));
        assert!(is_match("ab", "a??(z)", None));
        assert!(!is_match("a/", "a??(z)", None));
        assert!(!is_match("a?z", "a?(z)", None));
        assert!(!is_match("abz", "a?(z)", None));
        assert!(!is_match("z", "a?(z)", None));
        assert!(is_match("a", "a?(z)", None));
        assert!(is_match("az", "a?(z)", None));
        assert!(!is_match("abz", "?(z)", None));
        assert!(!is_match("az", "?(z)", None));
        assert!(!is_match("cz", "?(z)", None));
        assert!(!is_match("fz", "?(z)", None));
        assert!(!is_match("zz", "?(z)", None));
        assert!(is_match("z", "?(z)", None));
        assert!(!is_match("c/a/v", "c/?(z)/v", None));
        assert!(!is_match("c/zz/v", "c/?(z)/v", None));
        assert!(is_match("c/z/v", "c/?(z)/v", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_2() {
        // SKIP: {
        assert!(is_match("c/z/v", "c/@(z)/v", None));
        assert!(!is_match("c/a/v", "c/@(z)/v", None));
        assert!(is_match("moo.cow", "@(*.*)", None));
        assert!(!is_match("cz", "a*@(z)", None));
        assert!(is_match("abz", "a*@(z)", None));
        assert!(is_match("az", "a*@(z)", None));
        assert!(!is_match("cz", "a@(z)", None));
        assert!(!is_match("abz", "a@(z)", None));
        assert!(is_match("az", "a@(z)", None));
        // SKIP: }
    }

    #[test]
    fn should_match_exactly_one_of_the_given_pattern() {
        // SKIP: {
        assert!(!is_match("aa.aa", "(b|a).(a)", None));
        assert!(!is_match("a.bb", "(b|a).(a)", None));
        assert!(!is_match("a.aa.a", "(b|a).(a)", None));
        assert!(!is_match("cc.a", "(b|a).(a)", None));
        assert!(is_match("a.a", "(b|a).(a)", None));
        assert!(!is_match("c.a", "(b|a).(a)", None));
        assert!(!is_match("dd.aa.d", "(b|a).(a)", None));
        assert!(is_match("b.a", "(b|a).(a)", None));
        assert!(!is_match("aa.aa", "@(b|a).@(a)", None));
        assert!(!is_match("a.bb", "@(b|a).@(a)", None));
        assert!(!is_match("a.aa.a", "@(b|a).@(a)", None));
        assert!(!is_match("cc.a", "@(b|a).@(a)", None));
        assert!(is_match("a.a", "@(b|a).@(a)", None));
        assert!(!is_match("c.a", "@(b|a).@(a)", None));
        assert!(!is_match("dd.aa.d", "@(b|a).@(a)", None));
        assert!(is_match("b.a", "@(b|a).@(a)", None));
        // SKIP: }
    }

    #[test]
    fn should_pass_tests_from_rosenblatt_s_korn_shell_book() {
        // SKIP: {
        assert!(!is_match("", "*(0|1|3|5|7|9)", None));
        assert!(is_match("137577991", "*(0|1|3|5|7|9)", None));
        assert!(!is_match("2468", "*(0|1|3|5|7|9)", None));
        assert!(is_match("file.c", "*.c?(c)", None));
        assert!(!is_match("file.C", "*.c?(c)", None));
        assert!(is_match("file.cc", "*.c?(c)", None));
        assert!(!is_match("file.ccc", "*.c?(c)", None));
        assert!(is_match("parse.y", "!(*.c|*.h|Makefile.in|config*|README)", None));
        assert!(!is_match("shell.c", "!(*.c|*.h|Makefile.in|config*|README)", None));
        assert!(is_match("Makefile", "!(*.c|*.h|Makefile.in|config*|README)", None));
        assert!(!is_match("Makefile.in", "!(*.c|*.h|Makefile.in|config*|README)", None));
        assert!(!is_match("VMS.FILE;", "*\\\\;[1-9]*([0-9])", None));
        assert!(!is_match("VMS.FILE;0", "*\\\\;[1-9]*([0-9])", None));
        assert!(is_match("VMS.FILE;1", "*\\\\;[1-9]*([0-9])", None));
        assert!(is_match("VMS.FILE;139", "*\\\\;[1-9]*([0-9])", None));
        assert!(!is_match("VMS.FILE;1N", "*\\\\;[1-9]*([0-9])", None));
        // SKIP: }
    }

    #[test]
    fn tests_derived_from_the_pd_ksh_test_suite() {
        // SKIP: {
        assert!(is_match("abcx", "!([*)*", None));
        assert!(is_match("abcz", "!([*)*", None));
        assert!(is_match("bbc", "!([*)*", None));
        assert!(is_match("abcx", "!([[*])*", None));
        assert!(is_match("abcz", "!([[*])*", None));
        assert!(is_match("bbc", "!([[*])*", None));
        assert!(is_match("abcx", "+(a|b\\\\[)*", None));
        assert!(is_match("abcz", "+(a|b\\\\[)*", None));
        assert!(!is_match("bbc", "+(a|b\\\\[)*", None));
        assert!(is_match("abcx", "+(a|b[)*", None));
        assert!(is_match("abcz", "+(a|b[)*", None));
        assert!(!is_match("bbc", "+(a|b[)*", None));
        assert!(!is_match("abcx", "[a*(]*z", None));
        assert!(is_match("abcz", "[a*(]*z", None));
        assert!(!is_match("bbc", "[a*(]*z", None));
        assert!(is_match("aaz", "[a*(]*z", None));
        assert!(is_match("aaaz", "[a*(]*z", None));
        assert!(!is_match("abcx", "[a*(]*)z", None));
        assert!(!is_match("abcz", "[a*(]*)z", None));
        assert!(!is_match("bbc", "[a*(]*)z", None));
        assert!(!is_match("abc", "+()c", None));
        assert!(!is_match("abc", "+()x", None));
        assert!(is_match("abc", "+(*)c", None));
        assert!(!is_match("abc", "+(*)x", None));
        assert!(!is_match("abc", "no-file+(a|b)stuff", None));
        assert!(!is_match("abc", "no-file+(a*(c)|b)stuff", None));
        assert!(is_match("abd", "a+(b|c)d", None));
        assert!(is_match("acd", "a+(b|c)d", None));
        assert!(!is_match("abc", "a+(b|c)d", None));
        assert!(is_match("abd", "a!(b|B)", None));
        assert!(is_match("acd", "a!(@(b|B))", None));
        assert!(is_match("ac", "a!(@(b|B))", None));
        assert!(!is_match("ab", "a!(@(b|B))", None));
        assert!(!is_match("abc", "a!(@(b|B))d", None));
        assert!(!is_match("abd", "a!(@(b|B))d", None));
        assert!(is_match("acd", "a!(@(b|B))d", None));
        assert!(is_match("abd", "a[b*(foo|bar)]d", None));
        assert!(!is_match("abc", "a[b*(foo|bar)]d", None));
        assert!(!is_match("acd", "a[b*(foo|bar)]d", None));
        // SKIP: }
    }

    #[test]
    fn stuff_from_korn_s_book() {
        // SKIP: {
        assert!(!is_match("para", "para+([0-9])", None));
        assert!(!is_match("para381", "para?([345]|99)1", None));
        assert!(!is_match("paragraph", "para*([0-9])", None));
        assert!(!is_match("paramour", "para@(chute|graph)", None));
        assert!(is_match("para", "para*([0-9])", None));
        assert!(is_match("para.38", "para!(*.[0-9])", None));
        assert!(is_match("para.38", "para!(*.[00-09])", None));
        assert!(is_match("para.graph", "para!(*.[0-9])", None));
        assert!(is_match("para13829383746592", "para*([0-9])", None));
        assert!(is_match("para39", "para!(*.[0-9])", None));
        assert!(is_match("para987346523", "para+([0-9])", None));
        assert!(is_match("para991", "para?([345]|99)1", None));
        assert!(is_match("paragraph", "para!(*.[0-9])", None));
        assert!(is_match("paragraph", "para@(chute|graph)", None));
        // SKIP: }
    }

    #[test]
    fn simple_kleene_star_tests() {
        // SKIP: {
        assert!(!is_match("foo", "*(a|b[)", None));
        assert!(!is_match("(", "*(a|b[)", None));
        assert!(!is_match(")", "*(a|b[)", None));
        assert!(!is_match("|", "*(a|b[)", None));
        assert!(is_match("a", "*(a|b)", None));
        assert!(is_match("b", "*(a|b)", None));
        assert!(is_match("b[", "*(a|b\\\\[)", None));
        assert!(is_match("ab[", "+(a|b\\\\[)", None));
        assert!(!is_match("ab[cde", "+(a|b\\\\[)", None));
        assert!(is_match("ab[cde", "+(a|b\\\\[)*", None));
        assert!(is_match("foo", "*(a|b|f)*", None));
        assert!(is_match("foo", "*(a|b|o)*", None));
        assert!(is_match("foo", "*(a|b|f|o)", None));
        assert!(is_match("*(a|b[)", "\\\\*\\\\(a\\\\|b\\\\[\\\\)", None));
        assert!(!is_match("foo", "*(a|b)", None));
        assert!(!is_match("foo", "*(a|b\\\\[)", None));
        assert!(is_match("foo", "*(a|b\\\\[)|f*", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_extglobs() {
        // SKIP: {
        assert!(is_match("moo.cow", "@(*).@(*)", None));
        assert!(is_match("a.a", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(is_match("a.b", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("a.c", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("a.c.d", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("c.c", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("a.", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("d.d", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("e.e", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("f.f", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(is_match("a.abcd", "*.@(a|b|@(ab|a*@(b))*@(c)d)", None));
        assert!(!is_match("a.a", "!(*.a|*.b|*.c)", None));
        assert!(!is_match("a.b", "!(*.a|*.b|*.c)", None));
        assert!(!is_match("a.c", "!(*.a|*.b|*.c)", None));
        assert!(is_match("a.c.d", "!(*.a|*.b|*.c)", None));
        assert!(!is_match("c.c", "!(*.a|*.b|*.c)", None));
        assert!(is_match("a.", "!(*.a|*.b|*.c)", None));
        assert!(is_match("d.d", "!(*.a|*.b|*.c)", None));
        assert!(is_match("e.e", "!(*.a|*.b|*.c)", None));
        assert!(is_match("f.f", "!(*.a|*.b|*.c)", None));
        assert!(is_match("a.abcd", "!(*.a|*.b|*.c)", None));
        assert!(is_match("a.a", "!(*.[^a-c])", None));
        assert!(is_match("a.b", "!(*.[^a-c])", None));
        assert!(is_match("a.c", "!(*.[^a-c])", None));
        assert!(!is_match("a.c.d", "!(*.[^a-c])", None));
        assert!(is_match("c.c", "!(*.[^a-c])", None));
        assert!(is_match("a.", "!(*.[^a-c])", None));
        assert!(!is_match("d.d", "!(*.[^a-c])", None));
        assert!(!is_match("e.e", "!(*.[^a-c])", None));
        assert!(!is_match("f.f", "!(*.[^a-c])", None));
        assert!(is_match("a.abcd", "!(*.[^a-c])", None));
        assert!(!is_match("a.a", "!(*.[a-c])", None));
        assert!(!is_match("a.b", "!(*.[a-c])", None));
        assert!(!is_match("a.c", "!(*.[a-c])", None));
        assert!(is_match("a.c.d", "!(*.[a-c])", None));
        assert!(!is_match("c.c", "!(*.[a-c])", None));
        assert!(is_match("a.", "!(*.[a-c])", None));
        assert!(is_match("d.d", "!(*.[a-c])", None));
        assert!(is_match("e.e", "!(*.[a-c])", None));
        assert!(is_match("f.f", "!(*.[a-c])", None));
        assert!(is_match("a.abcd", "!(*.[a-c])", None));
        assert!(!is_match("a.a", "!(*.[a-c]*)", None));
        assert!(!is_match("a.b", "!(*.[a-c]*)", None));
        assert!(!is_match("a.c", "!(*.[a-c]*)", None));
        assert!(!is_match("a.c.d", "!(*.[a-c]*)", None));
        assert!(!is_match("c.c", "!(*.[a-c]*)", None));
        assert!(is_match("a.", "!(*.[a-c]*)", None));
        assert!(is_match("d.d", "!(*.[a-c]*)", None));
        assert!(is_match("e.e", "!(*.[a-c]*)", None));
        assert!(is_match("f.f", "!(*.[a-c]*)", None));
        assert!(!is_match("a.abcd", "!(*.[a-c]*)", None));
        assert!(!is_match("a.a", "*.!(a|b|c)", None));
        assert!(!is_match("a.b", "*.!(a|b|c)", None));
        assert!(!is_match("a.c", "*.!(a|b|c)", None));
        assert!(is_match("a.c.d", "*.!(a|b|c)", None));
        assert!(!is_match("c.c", "*.!(a|b|c)", None));
        assert!(is_match("a.", "*.!(a|b|c)", None));
        assert!(is_match("d.d", "*.!(a|b|c)", None));
        assert!(is_match("e.e", "*.!(a|b|c)", None));
        assert!(is_match("f.f", "*.!(a|b|c)", None));
        assert!(is_match("a.abcd", "*.!(a|b|c)", None));
        assert!(is_match("a.a", "*!(.a|.b|.c)", None));
        assert!(is_match("a.b", "*!(.a|.b|.c)", None));
        assert!(is_match("a.c", "*!(.a|.b|.c)", None));
        assert!(is_match("a.c.d", "*!(.a|.b|.c)", None));
        assert!(is_match("c.c", "*!(.a|.b|.c)", None));
        assert!(is_match("a.", "*!(.a|.b|.c)", None));
        assert!(is_match("d.d", "*!(.a|.b|.c)", None));
        assert!(is_match("e.e", "*!(.a|.b|.c)", None));
        assert!(is_match("f.f", "*!(.a|.b|.c)", None));
        assert!(is_match("a.abcd", "*!(.a|.b|.c)", None));
        assert!(!is_match("a.a", "!(*.[a-c])*", None));
        assert!(!is_match("a.b", "!(*.[a-c])*", None));
        assert!(!is_match("a.c", "!(*.[a-c])*", None));
        assert!(!is_match("a.c.d", "!(*.[a-c])*", None));
        assert!(!is_match("c.c", "!(*.[a-c])*", None));
        assert!(is_match("a.", "!(*.[a-c])*", None));
        assert!(is_match("d.d", "!(*.[a-c])*", None));
        assert!(is_match("e.e", "!(*.[a-c])*", None));
        assert!(is_match("f.f", "!(*.[a-c])*", None));
        assert!(!is_match("a.abcd", "!(*.[a-c])*", None));
        assert!(is_match("a.a", "*!(.a|.b|.c)*", None));
        assert!(is_match("a.b", "*!(.a|.b|.c)*", None));
        assert!(is_match("a.c", "*!(.a|.b|.c)*", None));
        assert!(is_match("a.c.d", "*!(.a|.b|.c)*", None));
        assert!(is_match("c.c", "*!(.a|.b|.c)*", None));
        assert!(is_match("a.", "*!(.a|.b|.c)*", None));
        assert!(is_match("d.d", "*!(.a|.b|.c)*", None));
        assert!(is_match("e.e", "*!(.a|.b|.c)*", None));
        assert!(is_match("f.f", "*!(.a|.b|.c)*", None));
        assert!(is_match("a.abcd", "*!(.a|.b|.c)*", None));
        assert!(!is_match("a.a", "*.!(a|b|c)*", None));
        assert!(!is_match("a.b", "*.!(a|b|c)*", None));
        assert!(!is_match("a.c", "*.!(a|b|c)*", None));
        assert!(is_match("a.c.d", "*.!(a|b|c)*", None));
        assert!(!is_match("c.c", "*.!(a|b|c)*", None));
        assert!(is_match("a.", "*.!(a|b|c)*", None));
        assert!(is_match("d.d", "*.!(a|b|c)*", None));
        assert!(is_match("e.e", "*.!(a|b|c)*", None));
        assert!(is_match("f.f", "*.!(a|b|c)*", None));
        assert!(!is_match("a.abcd", "*.!(a|b|c)*", None));
        // SKIP: }
    }

    #[test]
    fn should_correctly_match_empty_parens() {
        // SKIP: {
        assert!(!is_match("def", "@()ef", None));
        assert!(is_match("ef", "@()ef", None));
        assert!(!is_match("def", "()ef", None));
        assert!(is_match("ef", "()ef", None));
        // SKIP: }
    }

    #[test]
    fn should_match_escaped_parens() {
        // SKIP: {
        // SKIP: if (process.platform !== 'win32') {
        assert!(is_match("a\\\\(b", "a\\\\\\\\\\\\(b", None));
        // SKIP: }
        assert!(is_match("a(b", "a(b", None));
        assert!(is_match("a(b", "a\\\\(b", None));
        assert!(!is_match("a((b", "a(b", None));
        assert!(!is_match("a((((b", "a(b", None));
        assert!(!is_match("ab", "a(b", None));
        assert!(is_match("a(b", "a\\\\(b", None));
        assert!(!is_match("a((b", "a\\\\(b", None));
        assert!(!is_match("a((((b", "a\\\\(b", None));
        assert!(!is_match("ab", "a\\\\(b", None));
        assert!(is_match("a(b", "a(*b", None));
        assert!(is_match("a(ab", "a\\\\(*b", None));
        assert!(is_match("a((b", "a(*b", None));
        assert!(is_match("a((((b", "a(*b", None));
        assert!(!is_match("ab", "a(*b", None));
        // SKIP: }
    }

    #[test]
    fn should_match_escaped_backslashes() {
        // SKIP: {
        assert!(is_match("a(b", "a\\\\(b", None));
        assert!(is_match("a((b", "a\\\\(\\\\(b", None));
        assert!(is_match("a((((b", "a\\\\(\\\\(\\\\(\\\\(b", None));
        assert!(!is_match("a(b", "a\\\\\\\\(b", None));
        assert!(!is_match("a((b", "a\\\\\\\\(b", None));
        assert!(!is_match("a((((b", "a\\\\\\\\(b", None));
        assert!(!is_match("ab", "a\\\\\\\\(b", None));
        assert!(!is_match("a/b", "a\\\\\\\\b", None));
        assert!(!is_match("ab", "a\\\\\\\\b", None));
        // SKIP: }
    }

    #[test]
    fn should_support_regex_characters() {
        // SKIP: {
        // SKIP: const fixtures = ['a c', 'a.c', 'a.xy.zc', 'a.zc', 'a123c', 'a1c', 'abbbbc', 'abbbc', 'abbc', 'abc', 'abq', 'axy zc', 'axy', 'axy.zc', 'axyzc'];
        // SKIP: if (process.platform !== 'win32') {
        assert_eq!(match_list(&["a\\\\b", "a/b", "ab"], "a/b", None), &["a/b"]);
        // SKIP: }
        assert_eq!(match_list(&["a/b", "ab"], "a/b", None), &["a/b"]);
        assert_eq!(match_list([object Object], "ab?bc", None), &["abbbc"]);
        assert_eq!(match_list([object Object], "ab*c", None), &["abbbbc", "abbbc", "abbc", "abc"]);
        assert_eq!(match_list([object Object], "a+(b)bc", None), &["abbbbc", "abbbc", "abbc"]);
        assert_eq!(match_list([object Object], "^abc$", None), &[]);
        assert_eq!(match_list([object Object], "a.c", None), &["a.c"]);
        assert_eq!(match_list([object Object], "a.*c", None), &["a.c", "a.xy.zc", "a.zc"]);
        assert_eq!(match_list([object Object], "a*c", None), &["a c", "a.c", "a.xy.zc", "a.zc", "a123c", "a1c", "abbbbc", "abbbc", "abbc", "abc", "axy zc", "axy.zc", "axyzc"]);
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: match list assertion
        assert_eq!(match_list(&["foo@#$%123ASD #$$%^&", "foo!@#$asdfl;", "123"], "[\\\\d]+", None), &["123"]);
        // SKIP: match list assertion
        // SKIP: match list assertion
        // SKIP: }
    }

}

mod negation {
    use super::*;

    #[test]
    fn should_support_negation_extglobs_as_the_entire_pattern() {
        // SKIP: {
        assert!(!is_match("abc", "!(abc)", None));
        assert!(!is_match("a", "!(a)", None));
        assert!(is_match("aa", "!(a)", None));
        assert!(is_match("b", "!(a)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_as_part_of_a_pattern() {
        // SKIP: {
        assert!(is_match("aac", "a!(b)c", None));
        assert!(!is_match("abc", "a!(b)c", None));
        assert!(is_match("acc", "a!(b)c", None));
        assert!(is_match("abz", "a!(z)", None));
        assert!(!is_match("az", "a!(z)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_excluding_dots_with_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("a.", "a!(.)", None));
        assert!(!is_match(".a", "!(.)a", None));
        assert!(!is_match("a.c", "a!(.)c", None));
        assert!(is_match("abc", "a!(.)c", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_in_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("/file.d.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.something.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.d.something.ts", "/!(*.d).ts", None));
        assert!(is_match("/file.dhello.ts", "/!(*.d).ts", None));
        assert!(!is_match("/file.d.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.something.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.d.something.ts", "**/!(*.d).ts", None));
        assert!(is_match("/file.dhello.ts", "**/!(*.d).ts", None));
        // SKIP: }
    }

    #[test]
    fn should_support_stars_in_negation_extglobs_with_expression_after_closing_parenthesis() {
        // SKIP: {
        assert!(!is_match("/file.d.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.something.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.d.something.ts", "/!(*.d).{ts,tsx}", None));
        assert!(is_match("/file.dhello.ts", "/!(*.d).{ts,tsx}", None));
        assert!(!is_match("/file.d.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.something.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.d.something.ts", "/!(*.d).@(ts)", None));
        assert!(is_match("/file.dhello.ts", "/!(*.d).@(ts)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_in_patterns_with_slashes() {
        // SKIP: {
        assert!(!is_match("foo/abc", "foo/!(abc)", None));
        assert!(is_match("foo/bar", "foo/!(abc)", None));
        assert!(!is_match("a/z", "a/!(z)", None));
        assert!(is_match("a/b", "a/!(z)", None));
        assert!(!is_match("c/z/v", "c/!(z)/v", None));
        assert!(is_match("c/a/v", "c/!(z)/v", None));
        assert!(is_match("a/a", "!(b/a)", None));
        assert!(!is_match("b/a", "!(b/a)", None));
        assert!(!is_match("foo/bar", "!(!(foo))*", None));
        assert!(is_match("a/a", "!(b/a)", None));
        assert!(!is_match("b/a", "!(b/a)", None));
        assert!(is_match("a/a", "(!(b/a))", None));
        assert!(is_match("a/a", "!((b/a))", None));
        assert!(!is_match("b/a", "!((b/a))", None));
        assert!(!is_match("a/a", "(!(?:b/a))", None));
        assert!(!is_match("b/a", "!((?:b/a))", None));
        assert!(is_match("a/a", "!(b/(a))", None));
        assert!(!is_match("b/a", "!(b/(a))", None));
        assert!(is_match("a/a", "!(b/a)", None));
        assert!(!is_match("b/a", "!(b/a)", None));
        // SKIP: }
    }

    #[test]
    fn should_not_match_slashes_with_extglobs_that_do_not_have_slashes() {
        // SKIP: {
        assert!(!is_match("c/z", "c!(z)", None));
        assert!(!is_match("c/z", "c!(z)z", None));
        assert!(!is_match("c/z", "c!(.)z", None));
        assert!(!is_match("c/z", "c!(*)z", None));
        assert!(!is_match("c/z", "c!(+)z", None));
        assert!(!is_match("c/z", "c!(?)z", None));
        assert!(!is_match("c/z", "c!(@)z", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_slashes_with_extglobs_that_have_slashes() {
        // SKIP: {
        assert!(!is_match("c/z", "a!(z)", None));
        assert!(!is_match("c/z", "c!(.)z", None));
        assert!(!is_match("c/z", "c!(/)z", None));
        assert!(!is_match("c/z", "c!(/z)z", None));
        assert!(!is_match("c/b", "c!(/z)z", None));
        assert!(is_match("c/b/z", "c!(/z)z", None));
        // SKIP: }
    }

    #[test]
    fn should_support_negation_extglobs_following() {
        // SKIP: {
        assert!(is_match("abc", "!!(abc)", None));
        assert!(!is_match("abc", "!!!(abc)", None));
        assert!(is_match("abc", "!!!!(abc)", None));
        assert!(!is_match("abc", "!!!!!(abc)", None));
        assert!(is_match("abc", "!!!!!!(abc)", None));
        assert!(!is_match("abc", "!!!!!!!(abc)", None));
        assert!(is_match("abc", "!!!!!!!!(abc)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_nested_negation_extglobs() {
        // SKIP: {
        assert!(is_match("abc", "!(!(abc))", None));
        assert!(!is_match("abc", "!(!(!(abc)))", None));
        assert!(is_match("abc", "!(!(!(!(abc))))", None));
        assert!(!is_match("abc", "!(!(!(!(!(abc)))))", None));
        assert!(is_match("abc", "!(!(!(!(!(!(abc))))))", None));
        assert!(!is_match("abc", "!(!(!(!(!(!(!(abc)))))))", None));
        assert!(is_match("abc", "!(!(!(!(!(!(!(!(abc))))))))", None));
        assert!(is_match("foo/abc", "foo/!(!(abc))", None));
        assert!(!is_match("foo/abc", "foo/!(!(!(abc)))", None));
        assert!(is_match("foo/abc", "foo/!(!(!(!(abc))))", None));
        assert!(!is_match("foo/abc", "foo/!(!(!(!(!(abc)))))", None));
        assert!(is_match("foo/abc", "foo/!(!(!(!(!(!(abc))))))", None));
        assert!(!is_match("foo/abc", "foo/!(!(!(!(!(!(!(abc)))))))", None));
        assert!(is_match("foo/abc", "foo/!(!(!(!(!(!(!(!(abc))))))))", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_extglobs_in_a_pattern() {
        // SKIP: {
        assert!(!is_match("moo.cow", "!(moo).!(cow)", None));
        assert!(!is_match("foo.cow", "!(moo).!(cow)", None));
        assert!(!is_match("moo.bar", "!(moo).!(cow)", None));
        assert!(is_match("foo.bar", "!(moo).!(cow)", None));
        assert!(!is_match("a   ", "@(!(a) )*", None));
        assert!(!is_match("a   b", "@(!(a) )*", None));
        assert!(!is_match("a  b", "@(!(a) )*", None));
        assert!(!is_match("a  ", "@(!(a) )*", None));
        assert!(!is_match("a ", "@(!(a) )*", None));
        assert!(!is_match("a", "@(!(a) )*", None));
        assert!(!is_match("aa", "@(!(a) )*", None));
        assert!(!is_match("b", "@(!(a) )*", None));
        assert!(!is_match("bb", "@(!(a) )*", None));
        assert!(is_match(" a ", "@(!(a) )*", None));
        assert!(is_match("b  ", "@(!(a) )*", None));
        assert!(is_match("b ", "@(!(a) )*", None));
        assert!(!is_match("c/z", "a*!(z)", None));
        assert!(is_match("abz", "a*!(z)", None));
        assert!(is_match("az", "a*!(z)", None));
        assert!(!is_match("a", "!(a*)", None));
        assert!(!is_match("aa", "!(a*)", None));
        assert!(!is_match("ab", "!(a*)", None));
        assert!(is_match("b", "!(a*)", None));
        assert!(!is_match("a", "!(*a*)", None));
        assert!(!is_match("aa", "!(*a*)", None));
        assert!(!is_match("ab", "!(*a*)", None));
        assert!(!is_match("ac", "!(*a*)", None));
        assert!(is_match("b", "!(*a*)", None));
        assert!(!is_match("a", "!(*a)", None));
        assert!(!is_match("aa", "!(*a)", None));
        assert!(!is_match("bba", "!(*a)", None));
        assert!(is_match("ab", "!(*a)", None));
        assert!(is_match("ac", "!(*a)", None));
        assert!(is_match("b", "!(*a)", None));
        assert!(!is_match("a", "!(*a)*", None));
        assert!(!is_match("aa", "!(*a)*", None));
        assert!(!is_match("bba", "!(*a)*", None));
        assert!(!is_match("ab", "!(*a)*", None));
        assert!(!is_match("ac", "!(*a)*", None));
        assert!(is_match("b", "!(*a)*", None));
        assert!(!is_match("a", "!(a)*", None));
        assert!(!is_match("abb", "!(a)*", None));
        assert!(is_match("ba", "!(a)*", None));
        assert!(is_match("aa", "a!(b)*", None));
        assert!(!is_match("ab", "a!(b)*", None));
        assert!(!is_match("aba", "a!(b)*", None));
        assert!(is_match("ac", "a!(b)*", None));
        // SKIP: }
    }

    #[test]
    fn should_multiple_nested_negation_extglobs() {
        // SKIP: {
        assert!(is_match("moo.cow", "!(!(moo)).!(!(cow))", None));
        // SKIP: }
    }

    #[test]
    fn should_support_logical_or_inside_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("ac", "!(a|b)c", None));
        assert!(!is_match("bc", "!(a|b)c", None));
        assert!(is_match("cc", "!(a|b)c", None));
        // SKIP: }
    }

    #[test]
    fn should_support_multiple_logical_ors_negation_extglobs() {
        // SKIP: {
        assert!(!is_match("ac.d", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("bc.d", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("cc.d", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("ac.e", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("bc.e", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("cc.e", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("ac.f", "!(a|b)c.!(d|e)", None));
        assert!(!is_match("bc.f", "!(a|b)c.!(d|e)", None));
        assert!(is_match("cc.f", "!(a|b)c.!(d|e)", None));
        assert!(is_match("dc.g", "!(a|b)c.!(d|e)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_nested_logical_ors_inside_negation_extglobs() {
        // SKIP: {
        assert!(is_match("ac.d", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("bc.d", "!(!(a|b)c.!(d|e))", None));
        assert!(!is_match("cc.d", "!(a|b)c.!(d|e)", None));
        assert!(is_match("cc.d", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("cc.d", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("ac.e", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("bc.e", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("cc.e", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("ac.f", "!(!(a|b)c.!(d|e))", None));
        assert!(is_match("bc.f", "!(!(a|b)c.!(d|e))", None));
        assert!(!is_match("cc.f", "!(!(a|b)c.!(d|e))", None));
        assert!(!is_match("dc.g", "!(!(a|b)c.!(d|e))", None));
        // SKIP: }
    }

}

mod file_extensions {
    use super::*;

    #[test]
    fn should_support_matching_file_extensions_with() {
        // SKIP: {
        assert!(!is_match(".md", "@(a|b).md", None));
        assert!(!is_match("a.js", "@(a|b).md", None));
        assert!(!is_match("c.md", "@(a|b).md", None));
        assert!(is_match("a.md", "@(a|b).md", None));
        assert!(is_match("b.md", "@(a|b).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with_1() {
        // SKIP: {
        assert!(!is_match(".md", "+(a|b).md", None));
        assert!(!is_match("a.js", "+(a|b).md", None));
        assert!(!is_match("c.md", "+(a|b).md", None));
        assert!(is_match("a.md", "+(a|b).md", None));
        assert!(is_match("aa.md", "+(a|b).md", None));
        assert!(is_match("ab.md", "+(a|b).md", None));
        assert!(is_match("b.md", "+(a|b).md", None));
        assert!(is_match("bb.md", "+(a|b).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with_2() {
        // SKIP: {
        assert!(!is_match("a.js", "*(a|b).md", None));
        assert!(!is_match("c.md", "*(a|b).md", None));
        assert!(is_match(".md", "*(a|b).md", None));
        assert!(is_match("a.md", "*(a|b).md", None));
        assert!(is_match("aa.md", "*(a|b).md", None));
        assert!(is_match("ab.md", "*(a|b).md", None));
        assert!(is_match("b.md", "*(a|b).md", None));
        assert!(is_match("bb.md", "*(a|b).md", None));
        // SKIP: }
    }

    #[test]
    fn should_support_matching_file_extensions_with_3() {
        // SKIP: {
        assert!(!is_match("a.js", "?(a|b).md", None));
        assert!(!is_match("bb.md", "?(a|b).md", None));
        assert!(!is_match("c.md", "?(a|b).md", None));
        assert!(is_match(".md", "?(a|b).md", None));
        assert!(is_match("a.md", "?(a|ab|b).md", None));
        assert!(is_match("a.md", "?(a|b).md", None));
        assert!(is_match("aa.md", "?(a|aa|b).md", None));
        assert!(is_match("ab.md", "?(a|ab|b).md", None));
        assert!(is_match("b.md", "?(a|ab|b).md", None));
        assert!(is_match("ab", "+(a)?(b)", None));
        assert!(is_match("aab", "+(a)?(b)", None));
        assert!(is_match("aa", "+(a)?(b)", None));
        assert!(is_match("a", "+(a)?(b)", None));
        // SKIP: }
    }

}

mod statechar {
    use super::*;

    #[test]
    fn should_support_extglobs_ending_with_statechar() {
        // SKIP: {
        assert!(!is_match("ax", "a?(b*)", None));
        assert!(is_match("ax", "?(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_1() {
        // SKIP: {
        assert!(!is_match("ax", "a*(b*)", None));
        assert!(is_match("ax", "*(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_2() {
        // SKIP: {
        assert!(!is_match("ax", "a@(b*)", None));
        assert!(is_match("ax", "@(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_3() {
        // SKIP: {
        assert!(!is_match("ax", "a?(b*)", None));
        assert!(is_match("ax", "?(a*|b)", None));
        // SKIP: }
    }

    #[test]
    fn should_support_extglobs_ending_with_statechar_4() {
        // SKIP: {
        assert!(is_match("ax", "a!(b*)", None));
        assert!(!is_match("ax", "!(a*|b)", None));
        // SKIP: }
    }

}

