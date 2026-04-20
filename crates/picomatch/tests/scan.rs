use rust_picomatch::scan::{base, both, scan, ScanOptions};

#[test]
fn test_both_foo_bar() {
    let (b, g) = both("foo/bar");
    assert_eq!(b, "foo/bar");
    assert_eq!(g, "");
}

#[test]
fn test_scan_leading_dot_slash() {
    let r = scan("./foo/bar/*.js", None);
    assert_eq!(r.input, "./foo/bar/*.js");
    assert_eq!(r.prefix, "./");
    assert_eq!(r.start, 2);
    assert_eq!(r.base, "foo/bar");
    assert_eq!(r.glob, "*.js");
    assert!(r.is_glob);
    assert!(!r.is_globstar);
    assert!(!r.is_extglob);
    assert!(!r.negated);
}

#[test]
fn test_scan_braces() {
    let r = scan("foo/{a,b,c}/*.js", Some(&ScanOptions { scan_to_end: true, ..Default::default() }));
    assert_eq!(r.base, "foo");
    assert_eq!(r.glob, "{a,b,c}/*.js");
    assert!(r.is_brace);
    assert!(r.is_glob);
}

#[test]
fn test_scan_globstar() {
    let r = scan("./foo/**/*.js", Some(&ScanOptions { scan_to_end: true, ..Default::default() }));
    assert_eq!(r.base, "foo");
    assert_eq!(r.glob, "**/*.js");
    assert!(r.is_globstar);
}

#[test]
fn test_scan_extglob() {
    let r = scan("./foo/@(foo)/*.js", None);
    assert_eq!(r.base, "foo");
    assert_eq!(r.glob, "@(foo)/*.js");
    assert!(r.is_extglob);
}

#[test]
fn test_scan_negated() {
    let r = scan("!foo/bar/*.js", None);
    assert_eq!(r.prefix, "!");
    assert_eq!(r.start, 1);
    assert!(r.negated);
    assert_eq!(r.base, "foo/bar");
    assert_eq!(r.glob, "*.js");
}

#[test]
fn test_scan_negated_extglob() {
    let r = scan("!(foo)*", None);
    assert!(r.negated_extglob);
    assert_eq!(r.base, "");
    assert_eq!(r.glob, "!(foo)*");
}

#[test]
fn test_base_dot() {
    assert_eq!(base("."), ".");
}

#[test]
fn test_base_star() {
    assert_eq!(base("*"), "");
}

#[test]
fn test_base_globstar_js() {
    assert_eq!(base("**/*.js"), "");
}

#[test]
fn test_base_path_star() {
    assert_eq!(base("path/to/*.js"), "path/to");
}

#[test]
fn test_base_bracket() {
    assert_eq!(base("[a-z]"), "");
}

#[test]
fn test_base_escaped_bracket() {
    assert_eq!(base("path/\\[bar]"), "path/\\[bar]");
}

#[test]
fn test_parts() {
    let r = scan("foo/bar", Some(&ScanOptions { parts: true, ..Default::default() }));
    assert_eq!(r.parts, vec!["foo", "bar"]);
}

#[test]
fn test_parts_globstar() {
    let r = scan("foo/**/*", Some(&ScanOptions { parts: true, ..Default::default() }));
    assert_eq!(r.parts, vec!["foo", "**", "*"]);
}

#[test]
fn test_noext() {
    let r = scan("./foo/bar/*.js", Some(&ScanOptions { noext: true, ..Default::default() }));
    assert!(!r.is_glob);
    assert_eq!(r.base, "foo/bar/*.js");
    assert_eq!(r.glob, "");
}

#[test]
fn test_nonegate() {
    let r = scan("!foo/bar/*.js", Some(&ScanOptions { nonegate: true, ..Default::default() }));
    assert!(!r.negated);
    assert_eq!(r.base, "!foo/bar");
}

#[test]
fn test_both_various() {
    assert_eq!(both("foo/bar"), ("foo/bar".to_string(), "".to_string()));
    assert_eq!(both("foo/@bar"), ("foo/@bar".to_string(), "".to_string()));
    assert_eq!(both("foo/bar*"), ("foo".to_string(), "bar*".to_string()));
}

#[test]
fn test_base_plus_qmark_at() {
    assert_eq!(base("path/+/foo"), "path/+/foo");
    assert_eq!(base("path/?/foo"), "path");
    assert_eq!(base("path/@/foo"), "path/@/foo");
}

#[test]
fn test_base_bracket_path() {
    assert_eq!(base("path/[a-z]"), "path");
    assert_eq!(base("path/subdir/**/foo.js"), "path/subdir");
}

#[test]
fn test_base_parens() {
    assert_eq!(base("a/(b c)"), "a");
    assert_eq!(base("foo/(b c)/baz"), "foo");
    assert_eq!(base("a/(b c)/"), "a");
    assert_eq!(base("a/(b c)/d"), "a");
}

#[test]
fn test_base_noparen() {
    let opts = ScanOptions { noparen: true, ..Default::default() };
    assert_eq!(scan("a/(b c)", Some(&opts)).base, "a/(b c)");
    assert_eq!(scan("a/(b c)/", Some(&opts)).base, "a/(b c)/");
    assert_eq!(scan("a/(b c)/d", Some(&opts)).base, "a/(b c)/d");
}

#[test]
fn test_base_escaped_stars() {
    assert_eq!(base("path/\\*\\*/subdir/foo.*"), "path/\\*\\*/subdir");
}

#[test]
fn test_base_non_glob() {
    assert_eq!(base("path"), "path");
    assert_eq!(base("path/foo"), "path/foo");
    assert_eq!(base("path/foo/"), "path/foo/");
    assert_eq!(base("path/foo/bar.js"), "path/foo/bar.js");
}

#[test]
fn test_parts_extglob_globstar() {
    let r = scan("./foo/@(bar)/**/*.js", Some(&ScanOptions { parts: true, ..Default::default() }));
    assert_eq!(r.input, "./foo/@(bar)/**/*.js");
    assert_eq!(r.prefix, "./");
    assert_eq!(r.start, 2);
    assert_eq!(r.base, "foo");
    assert_eq!(r.glob, "@(bar)/**/*.js");
    assert!(r.is_glob);
    assert!(r.is_globstar);
    assert!(r.is_extglob);
    assert!(!r.negated);
    assert!(!r.negated_extglob);
    assert_eq!(r.slashes, vec![1, 5, 12, 15]);
    assert_eq!(r.parts, vec!["foo", "@(bar)", "**", "*.js"]);
}

#[test]
fn test_both_negation() {
    assert_eq!(both("!foo"), ("foo".to_string(), "".to_string()));
    assert_eq!(both("*"), ("".to_string(), "*".to_string()));
    assert_eq!(both("**"), ("".to_string(), "**".to_string()));
    assert_eq!(both("**/*.md"), ("".to_string(), "**/*.md".to_string()));
    assert_eq!(both("a/**/z/*.md"), ("a".to_string(), "**/z/*.md".to_string()));
}

#[test]
fn test_both_dot_git() {
    assert_eq!(both("a/b/.git/"), ("a/b/.git/".to_string(), "".to_string()));
    assert_eq!(both("a/b/.git/**"), ("a/b/.git".to_string(), "**".to_string()));
}

#[test]
fn test_both_negation_patterns() {
    assert_eq!(both("!foo/*.js"), ("foo".to_string(), "*.js".to_string()));
    assert_eq!(both("!foo/(a|b).min.js"), ("foo".to_string(), "(a|b).min.js".to_string()));
    assert_eq!(both("!foo/[a-b].min.js"), ("foo".to_string(), "[a-b].min.js".to_string()));
    assert_eq!(both("!foo/{a,b}.min.js"), ("foo".to_string(), "{a,b}.min.js".to_string()));
    assert_eq!(both("a/b/c/!foo"), ("a/b/c/!foo".to_string(), "".to_string()));
}

#[test]
fn test_both_extglobs() {
    assert_eq!(both("/a/b/@(a|b)/e.f.g/"), ("/a/b".to_string(), "@(a|b)/e.f.g/".to_string()));
    assert_eq!(both("@(a|b)/e.f.g/"), ("".to_string(), "@(a|b)/e.f.g/".to_string()));
}

#[test]
fn test_both_qmarks() {
    assert_eq!(both("?"), ("".to_string(), "?".to_string()));
    assert_eq!(both("a/?/c.js"), ("a".to_string(), "?/c.js".to_string()));
}

#[test]
fn test_both_non_glob() {
    assert_eq!(both(""), ("".to_string(), "".to_string()));
    assert_eq!(both("."), (".".to_string(), "".to_string()));
    assert_eq!(both("a"), ("a".to_string(), "".to_string()));
    assert_eq!(both("a.min.js"), ("a.min.js".to_string(), "".to_string()));
}

#[test]
fn test_base_braces() {
    assert_eq!(base("path/{to,from}"), "path");
    assert_eq!(base("{a,b}"), "");
    assert_eq!(base("/{a,b}"), "/");
    assert_eq!(base("js/test{0..9}/*.js"), "js");
}

#[test]
fn test_base_complex_brace() {
    assert_eq!(base("one/{foo,bar}/**/{baz,qux}/*.txt"), "one");
}

#[test]
fn test_both_braces_no_path() {
    assert_eq!(both("/a/b/{c,d}/"), ("/a/b".to_string(), "{c,d}/".to_string()));
    assert_eq!(both("{.,*}"), ("".to_string(), "{.,*}".to_string()));
}

#[test]
fn test_both_braces_in_filename() {
    assert_eq!(both("a/b/{c,d}"), ("a/b".to_string(), "{c,d}".to_string()));
}

#[test]
fn test_both_braces_in_dirname() {
    assert_eq!(both("a/b/{c,./d}/e/f.g"), ("a/b".to_string(), "{c,./d}/e/f.g".to_string()));
    assert_eq!(both("foo/{a,b}.min.js"), ("foo".to_string(), "{a,b}.min.js".to_string()));
}
