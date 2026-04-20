use rust_picomatch::*;

mod invalid_exclusive_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", "*/*", None));
        assert!(!is_match("../abc", "*/abc", None));
        assert!(!is_match("../abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", ".*/*", None));
        assert!(!is_match("../abc", ".*/abc", None));
        assert!(!is_match("../abc", "*./*", None));
        assert!(!is_match("../abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "**", None));
        assert!(!is_match("../abc", "**/**", None));
        assert!(!is_match("../abc", "**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "abc/**", None));
        assert!(!is_match("../abc", "abc/**/**", None));
        assert!(!is_match("../abc", "abc/**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "**/abc/**/**", None));
        assert!(!is_match("../abc", "**/**/abc/**", None));
        assert!(!is_match("../abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", ".**", None));
        assert!(!is_match("../abc", ".**/**", None));
        assert!(!is_match("../abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "*.*/**", None));
        assert!(!is_match("../abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("../abc", "**./**", None));
        assert!(!is_match("../abc", "**./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/*", None));
        assert!(!is_match("/../abc", "/*/*", None));
        assert!(!is_match("/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/.*/*", None));
        assert!(!is_match("/../abc", "/.*/*", None));
        assert!(!is_match("/../abc", "*/*.*/*", None));
        assert!(!is_match("/../abc", "/*.*/*", None));
        assert!(!is_match("/../abc", "*/*./*", None));
        assert!(!is_match("/../abc", "/*./*", None));
        assert!(!is_match("abc/../abc", "*/.*/*", None));
        assert!(!is_match("abc/../abc", "*/*.*/*", None));
        assert!(!is_match("abc/../abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**", None));
        assert!(!is_match("/../abc", "**/**", None));
        assert!(!is_match("/../abc", "/**/**", None));
        assert!(!is_match("/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/.**/**", None));
        assert!(!is_match("/../abc", "/.**/**", None));
        assert!(!is_match("abc/../abc", "**/.**/**", None));
        assert!(!is_match("abc/../abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**./**", None));
        assert!(!is_match("/../abc", "/**./**", None));
        assert!(!is_match("abc/../abc", "**/**./**", None));
        assert!(!is_match("abc/../abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**.**/**", None));
        assert!(!is_match("/../abc", "**/*.*/**", None));
        assert!(!is_match("/../abc", "/**.**/**", None));
        assert!(!is_match("/../abc", "/*.*/**", None));
        assert!(!is_match("abc/../abc", "**/**.**/**", None));
        assert!(!is_match("abc/../abc", "**/*.*/**", None));
        assert!(!is_match("abc/../abc", "/**.**/**", None));
        assert!(!is_match("abc/../abc", "/*.*/**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_1() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*", None));
        assert!(!is_match("abc/..", "*/*/", None));
        assert!(!is_match("abc/..", "*/*/*", None));
        assert!(!is_match("abc/../", "*/*", None));
        assert!(!is_match("abc/../", "*/*/", None));
        assert!(!is_match("abc/../", "*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_1() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/.*", None));
        assert!(!is_match("abc/..", "*/.*/", None));
        assert!(!is_match("abc/..", "*/.*/*", None));
        assert!(!is_match("abc/../", "*/.*", None));
        assert!(!is_match("abc/../", "*/.*/", None));
        assert!(!is_match("abc/../", "*/.*/*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*.", None));
        assert!(!is_match("abc/..", "*/*./", None));
        assert!(!is_match("abc/..", "*/*./*", None));
        assert!(!is_match("abc/../", "*/*.", None));
        assert!(!is_match("abc/../", "*/*./", None));
        assert!(!is_match("abc/../", "*/*./*", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*.", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*./", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**", None));
        assert!(!is_match("abc/..", "**/**/", None));
        assert!(!is_match("abc/..", "**/**/**", None));
        assert!(!is_match("abc/../", "**/**", None));
        assert!(!is_match("abc/../", "**/**/", None));
        assert!(!is_match("abc/../", "**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/.**", None));
        assert!(!is_match("abc/..", "**/.**/", None));
        assert!(!is_match("abc/..", "**/.**/**", None));
        assert!(!is_match("abc/../", "**/.**", None));
        assert!(!is_match("abc/../", "**/.**/", None));
        assert!(!is_match("abc/../", "**/.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.**", None));
        assert!(!is_match("abc/..", "**/**.**/", None));
        assert!(!is_match("abc/..", "**/**.**/**", None));
        assert!(!is_match("abc/../", "**/**.**", None));
        assert!(!is_match("abc/../", "**/**.**/", None));
        assert!(!is_match("abc/../", "**/**.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.", None));
        assert!(!is_match("abc/..", "**/**./", None));
        assert!(!is_match("abc/..", "**/**./**", None));
        assert!(!is_match("abc/../", "**/**.", None));
        assert!(!is_match("abc/../", "**/**./", None));
        assert!(!is_match("abc/../", "**/**./**", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**.", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**./", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**./**/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_8() {
        // SKIP: {
        assert!(!is_match("./abc", "*", None));
        assert!(!is_match("./abc", "*/*", None));
        assert!(!is_match("./abc", "*/abc", None));
        assert!(!is_match("./abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_4() {
        // SKIP: {
        assert!(!is_match("./abc", ".*/*", None));
        assert!(!is_match("./abc", ".*/abc", None));
        assert!(!is_match("./abc", "*./*", None));
        assert!(!is_match("./abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_12() {
        // SKIP: {
        assert!(!is_match("./abc", "**", None));
        assert!(!is_match("./abc", "**/**", None));
        assert!(!is_match("./abc", "**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "abc/**", None));
        assert!(!is_match("./abc", "abc/**/**", None));
        assert!(!is_match("./abc", "abc/**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "**/abc/**/**", None));
        assert!(!is_match("./abc", "**/**/abc/**", None));
        assert!(!is_match("./abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_12() {
        // SKIP: {
        assert!(!is_match("./abc", ".**", None));
        assert!(!is_match("./abc", ".**/**", None));
        assert!(!is_match("./abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_12() {
        // SKIP: {
        assert!(!is_match("./abc", "*.*/**", None));
        assert!(!is_match("./abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_12() {
        // SKIP: {
        assert!(!is_match("./abc", "**./**", None));
        assert!(!is_match("./abc", "**./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_star_4() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/*", None));
        assert!(!is_match("/./abc", "/*/*", None));
        assert!(!is_match("/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_8() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/.*/*", None));
        assert!(!is_match("/./abc", "/.*/*", None));
        assert!(!is_match("/./abc", "*/*.*/*", None));
        assert!(!is_match("/./abc", "/*.*/*", None));
        assert!(!is_match("/./abc", "*/*./*", None));
        assert!(!is_match("/./abc", "/*./*", None));
        assert!(!is_match("abc/./abc", "*/.*/*", None));
        assert!(!is_match("abc/./abc", "*/*.*/*", None));
        assert!(!is_match("abc/./abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_13() {
        // SKIP: {
        assert!(!is_match("/./abc", "**", None));
        assert!(!is_match("/./abc", "**/**", None));
        assert!(!is_match("/./abc", "/**/**", None));
        assert!(!is_match("/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_13() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/.**/**", None));
        assert!(!is_match("/./abc", "/.**/**", None));
        assert!(!is_match("abc/./abc", "**/.**/**", None));
        assert!(!is_match("abc/./abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_13() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**./**", None));
        assert!(!is_match("/./abc", "/**./**", None));
        assert!(!is_match("abc/./abc", "**/**./**", None));
        assert!(!is_match("abc/./abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_13() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**.**/**", None));
        assert!(!is_match("/./abc", "**/*.*/**", None));
        assert!(!is_match("/./abc", "/**.**/**", None));
        assert!(!is_match("/./abc", "/*.*/**", None));
        assert!(!is_match("abc/./abc", "**/**.**/**", None));
        assert!(!is_match("abc/./abc", "**/*.*/**", None));
        assert!(!is_match("abc/./abc", "/**.**/**", None));
        assert!(!is_match("abc/./abc", "/*.*/**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_9() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*", None));
        assert!(!is_match("abc/.", "*/*/", None));
        assert!(!is_match("abc/.", "*/*/*", None));
        assert!(!is_match("abc/./", "*/*", None));
        assert!(!is_match("abc/./", "*/*/", None));
        assert!(!is_match("abc/./", "*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_9() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/.*", None));
        assert!(!is_match("abc/.", "*/.*/", None));
        assert!(!is_match("abc/.", "*/.*/*", None));
        assert!(!is_match("abc/./", "*/.*", None));
        assert!(!is_match("abc/./", "*/.*/", None));
        assert!(!is_match("abc/./", "*/.*/*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot_4() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*.", None));
        assert!(!is_match("abc/.", "*/*./", None));
        assert!(!is_match("abc/.", "*/*./*", None));
        assert!(!is_match("abc/./", "*/*.", None));
        assert!(!is_match("abc/./", "*/*./", None));
        assert!(!is_match("abc/./", "*/*./*", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*.", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*./", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_14() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**", None));
        assert!(!is_match("abc/.", "**/**/", None));
        assert!(!is_match("abc/.", "**/**/**", None));
        assert!(!is_match("abc/./", "**/**", None));
        assert!(!is_match("abc/./", "**/**/", None));
        assert!(!is_match("abc/./", "**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_14() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/.**", None));
        assert!(!is_match("abc/.", "**/.**/", None));
        assert!(!is_match("abc/.", "**/.**/**", None));
        assert!(!is_match("abc/./", "**/.**", None));
        assert!(!is_match("abc/./", "**/.**/", None));
        assert!(!is_match("abc/./", "**/.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_14() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.**", None));
        assert!(!is_match("abc/.", "**/**.**/", None));
        assert!(!is_match("abc/.", "**/**.**/**", None));
        assert!(!is_match("abc/./", "**/**.**", None));
        assert!(!is_match("abc/./", "**/**.**/", None));
        assert!(!is_match("abc/./", "**/**.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_14() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.", None));
        assert!(!is_match("abc/.", "**/**./", None));
        assert!(!is_match("abc/.", "**/**./**", None));
        assert!(!is_match("abc/./", "**/**.", None));
        assert!(!is_match("abc/./", "**/**./", None));
        assert!(!is_match("abc/./", "**/**./**", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**.", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**./", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**./**/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_15() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_15() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_15() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_15() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_16() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_16() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_16() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_16() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_17() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_17() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_17() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_17() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_12() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_18() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_18() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_18() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_18() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_12() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_19() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_19() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_19() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_19() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_13() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_13() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_20() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_20() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_20() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_20() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_14() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_21() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_21() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_21() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_21() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_14() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_22() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_22() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_22() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_22() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_15() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_15() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_23() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_23() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_23() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_23() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod double_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", "*/*", None));
        assert!(!is_match("../abc", "*/abc", None));
        assert!(!is_match("../abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", ".*/*", None));
        assert!(!is_match("../abc", ".*/abc", None));
        assert!(!is_match("../abc", "*./*", None));
        assert!(!is_match("../abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "**", None));
        assert!(!is_match("../abc", "**/**", None));
        assert!(!is_match("../abc", "**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "abc/**", None));
        assert!(!is_match("../abc", "abc/**/**", None));
        assert!(!is_match("../abc", "abc/**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "**/abc/**/**", None));
        assert!(!is_match("../abc", "**/**/abc/**", None));
        assert!(!is_match("../abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", ".**", None));
        assert!(!is_match("../abc", ".**/**", None));
        assert!(!is_match("../abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "*.*/**", None));
        assert!(!is_match("../abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("../abc", "**./**", None));
        assert!(!is_match("../abc", "**./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/*", None));
        assert!(!is_match("/../abc", "/*/*", None));
        assert!(!is_match("/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/.*/*", None));
        assert!(!is_match("/../abc", "/.*/*", None));
        assert!(!is_match("/../abc", "*/*.*/*", None));
        assert!(!is_match("/../abc", "/*.*/*", None));
        assert!(!is_match("/../abc", "*/*./*", None));
        assert!(!is_match("/../abc", "/*./*", None));
        assert!(!is_match("abc/../abc", "*/.*/*", None));
        assert!(!is_match("abc/../abc", "*/*.*/*", None));
        assert!(!is_match("abc/../abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**", None));
        assert!(!is_match("/../abc", "**/**", None));
        assert!(!is_match("/../abc", "/**/**", None));
        assert!(!is_match("/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/.**/**", None));
        assert!(!is_match("/../abc", "/.**/**", None));
        assert!(!is_match("abc/../abc", "**/.**/**", None));
        assert!(!is_match("abc/../abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**./**", None));
        assert!(!is_match("/../abc", "/**./**", None));
        assert!(!is_match("abc/../abc", "**/**./**", None));
        assert!(!is_match("abc/../abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**.**/**", None));
        assert!(!is_match("/../abc", "**/*.*/**", None));
        assert!(!is_match("/../abc", "/**.**/**", None));
        assert!(!is_match("/../abc", "/*.*/**", None));
        assert!(!is_match("abc/../abc", "**/**.**/**", None));
        assert!(!is_match("abc/../abc", "**/*.*/**", None));
        assert!(!is_match("abc/../abc", "/**.**/**", None));
        assert!(!is_match("abc/../abc", "/*.*/**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_1() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*", None));
        assert!(!is_match("abc/..", "*/*/", None));
        assert!(!is_match("abc/..", "*/*/*", None));
        assert!(!is_match("abc/../", "*/*", None));
        assert!(!is_match("abc/../", "*/*/", None));
        assert!(!is_match("abc/../", "*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_1() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/.*", None));
        assert!(!is_match("abc/..", "*/.*/", None));
        assert!(!is_match("abc/..", "*/.*/*", None));
        assert!(!is_match("abc/../", "*/.*", None));
        assert!(!is_match("abc/../", "*/.*/", None));
        assert!(!is_match("abc/../", "*/.*/*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*.", None));
        assert!(!is_match("abc/..", "*/*./", None));
        assert!(!is_match("abc/..", "*/*./*", None));
        assert!(!is_match("abc/../", "*/*.", None));
        assert!(!is_match("abc/../", "*/*./", None));
        assert!(!is_match("abc/../", "*/*./*", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*.", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*./", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**", None));
        assert!(!is_match("abc/..", "**/**/", None));
        assert!(!is_match("abc/..", "**/**/**", None));
        assert!(!is_match("abc/../", "**/**", None));
        assert!(!is_match("abc/../", "**/**/", None));
        assert!(!is_match("abc/../", "**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/.**", None));
        assert!(!is_match("abc/..", "**/.**/", None));
        assert!(!is_match("abc/..", "**/.**/**", None));
        assert!(!is_match("abc/../", "**/.**", None));
        assert!(!is_match("abc/../", "**/.**/", None));
        assert!(!is_match("abc/../", "**/.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.**", None));
        assert!(!is_match("abc/..", "**/**.**/", None));
        assert!(!is_match("abc/..", "**/**.**/**", None));
        assert!(!is_match("abc/../", "**/**.**", None));
        assert!(!is_match("abc/../", "**/**.**/", None));
        assert!(!is_match("abc/../", "**/**.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.", None));
        assert!(!is_match("abc/..", "**/**./", None));
        assert!(!is_match("abc/..", "**/**./**", None));
        assert!(!is_match("abc/../", "**/**.", None));
        assert!(!is_match("abc/../", "**/**./", None));
        assert!(!is_match("abc/../", "**/**./**", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**.", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**./", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**./**/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod no_options {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", "*/*", None));
        assert!(!is_match("../abc", "*/abc", None));
        assert!(!is_match("../abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", ".*/*", None));
        assert!(!is_match("../abc", ".*/abc", None));
        assert!(!is_match("../abc", "*./*", None));
        assert!(!is_match("../abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "**", None));
        assert!(!is_match("../abc", "**/**", None));
        assert!(!is_match("../abc", "**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "abc/**", None));
        assert!(!is_match("../abc", "abc/**/**", None));
        assert!(!is_match("../abc", "abc/**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "**/abc/**/**", None));
        assert!(!is_match("../abc", "**/**/abc/**", None));
        assert!(!is_match("../abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", ".**", None));
        assert!(!is_match("../abc", ".**/**", None));
        assert!(!is_match("../abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "*.*/**", None));
        assert!(!is_match("../abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("../abc", "**./**", None));
        assert!(!is_match("../abc", "**./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/*", None));
        assert!(!is_match("/../abc", "/*/*", None));
        assert!(!is_match("/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/.*/*", None));
        assert!(!is_match("/../abc", "/.*/*", None));
        assert!(!is_match("/../abc", "*/*.*/*", None));
        assert!(!is_match("/../abc", "/*.*/*", None));
        assert!(!is_match("/../abc", "*/*./*", None));
        assert!(!is_match("/../abc", "/*./*", None));
        assert!(!is_match("abc/../abc", "*/.*/*", None));
        assert!(!is_match("abc/../abc", "*/*.*/*", None));
        assert!(!is_match("abc/../abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**", None));
        assert!(!is_match("/../abc", "**/**", None));
        assert!(!is_match("/../abc", "/**/**", None));
        assert!(!is_match("/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/.**/**", None));
        assert!(!is_match("/../abc", "/.**/**", None));
        assert!(!is_match("abc/../abc", "**/.**/**", None));
        assert!(!is_match("abc/../abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**./**", None));
        assert!(!is_match("/../abc", "/**./**", None));
        assert!(!is_match("abc/../abc", "**/**./**", None));
        assert!(!is_match("abc/../abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**.**/**", None));
        assert!(!is_match("/../abc", "**/*.*/**", None));
        assert!(!is_match("/../abc", "/**.**/**", None));
        assert!(!is_match("/../abc", "/*.*/**", None));
        assert!(!is_match("abc/../abc", "**/**.**/**", None));
        assert!(!is_match("abc/../abc", "**/*.*/**", None));
        assert!(!is_match("abc/../abc", "/**.**/**", None));
        assert!(!is_match("abc/../abc", "/*.*/**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_1() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*", None));
        assert!(!is_match("abc/..", "*/*/", None));
        assert!(!is_match("abc/..", "*/*/*", None));
        assert!(!is_match("abc/../", "*/*", None));
        assert!(!is_match("abc/../", "*/*/", None));
        assert!(!is_match("abc/../", "*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_1() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/.*", None));
        assert!(!is_match("abc/..", "*/.*/", None));
        assert!(!is_match("abc/..", "*/.*/*", None));
        assert!(!is_match("abc/../", "*/.*", None));
        assert!(!is_match("abc/../", "*/.*/", None));
        assert!(!is_match("abc/../", "*/.*/*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*.", None));
        assert!(!is_match("abc/..", "*/*./", None));
        assert!(!is_match("abc/..", "*/*./*", None));
        assert!(!is_match("abc/../", "*/*.", None));
        assert!(!is_match("abc/../", "*/*./", None));
        assert!(!is_match("abc/../", "*/*./*", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*.", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*./", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**", None));
        assert!(!is_match("abc/..", "**/**/", None));
        assert!(!is_match("abc/..", "**/**/**", None));
        assert!(!is_match("abc/../", "**/**", None));
        assert!(!is_match("abc/../", "**/**/", None));
        assert!(!is_match("abc/../", "**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/.**", None));
        assert!(!is_match("abc/..", "**/.**/", None));
        assert!(!is_match("abc/..", "**/.**/**", None));
        assert!(!is_match("abc/../", "**/.**", None));
        assert!(!is_match("abc/../", "**/.**/", None));
        assert!(!is_match("abc/../", "**/.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.**", None));
        assert!(!is_match("abc/..", "**/**.**/", None));
        assert!(!is_match("abc/..", "**/**.**/**", None));
        assert!(!is_match("abc/../", "**/**.**", None));
        assert!(!is_match("abc/../", "**/**.**/", None));
        assert!(!is_match("abc/../", "**/**.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_2() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.", None));
        assert!(!is_match("abc/..", "**/**./", None));
        assert!(!is_match("abc/..", "**/**./**", None));
        assert!(!is_match("abc/../", "**/**.", None));
        assert!(!is_match("abc/../", "**/**./", None));
        assert!(!is_match("abc/../", "**/**./**", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**.", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**./", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**./**/**./**", None));
        // SKIP: }
    }

}

mod should_not_match_leading_double_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", "*/*", None));
        assert!(!is_match("../abc", "*/abc", None));
        assert!(!is_match("../abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("../abc", ".*/*", None));
        assert!(!is_match("../abc", ".*/abc", None));
        assert!(!is_match("../abc", "*./*", None));
        assert!(!is_match("../abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "**", None));
        assert!(!is_match("../abc", "**/**", None));
        assert!(!is_match("../abc", "**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "abc/**", None));
        assert!(!is_match("../abc", "abc/**/**", None));
        assert!(!is_match("../abc", "abc/**/**/**", None));
        assert!(!is_match("../abc", "**/abc", None));
        assert!(!is_match("../abc", "**/abc/**", None));
        assert!(!is_match("../abc", "**/abc/**/**", None));
        assert!(!is_match("../abc", "**/**/abc/**", None));
        assert!(!is_match("../abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", ".**", None));
        assert!(!is_match("../abc", ".**/**", None));
        assert!(!is_match("../abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("../abc", "*.*/**", None));
        assert!(!is_match("../abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("../abc", "**./**", None));
        assert!(!is_match("../abc", "**./abc", None));
        // SKIP: }
    }

}

mod should_not_match_nested_double_dots {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/*", None));
        assert!(!is_match("/../abc", "/*/*", None));
        assert!(!is_match("/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc", "*/*/*", None));
        assert!(!is_match("abc/../abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/../abc", "*/.*/*", None));
        assert!(!is_match("/../abc", "/.*/*", None));
        assert!(!is_match("/../abc", "*/*.*/*", None));
        assert!(!is_match("/../abc", "/*.*/*", None));
        assert!(!is_match("/../abc", "*/*./*", None));
        assert!(!is_match("/../abc", "/*./*", None));
        assert!(!is_match("abc/../abc", "*/.*/*", None));
        assert!(!is_match("abc/../abc", "*/*.*/*", None));
        assert!(!is_match("abc/../abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("/../abc", "**", None));
        assert!(!is_match("/../abc", "**/**", None));
        assert!(!is_match("/../abc", "/**/**", None));
        assert!(!is_match("/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc", "**/**/**", None));
        assert!(!is_match("abc/../abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/.**/**", None));
        assert!(!is_match("/../abc", "/.**/**", None));
        assert!(!is_match("abc/../abc", "**/.**/**", None));
        assert!(!is_match("abc/../abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**./**", None));
        assert!(!is_match("/../abc", "/**./**", None));
        assert!(!is_match("abc/../abc", "**/**./**", None));
        assert!(!is_match("abc/../abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("/../abc", "**/**.**/**", None));
        assert!(!is_match("/../abc", "**/*.*/**", None));
        assert!(!is_match("/../abc", "/**.**/**", None));
        assert!(!is_match("/../abc", "/*.*/**", None));
        assert!(!is_match("abc/../abc", "**/**.**/**", None));
        assert!(!is_match("abc/../abc", "**/*.*/**", None));
        assert!(!is_match("abc/../abc", "/**.**/**", None));
        assert!(!is_match("abc/../abc", "/*.*/**", None));
        // SKIP: }
    }

}

mod should_not_match_trailing_double_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*", None));
        assert!(!is_match("abc/..", "*/*/", None));
        assert!(!is_match("abc/..", "*/*/*", None));
        assert!(!is_match("abc/../", "*/*", None));
        assert!(!is_match("abc/../", "*/*/", None));
        assert!(!is_match("abc/../", "*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*", None));
        assert!(!is_match("abc/../abc/../", "*/*/*/*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/.*", None));
        assert!(!is_match("abc/..", "*/.*/", None));
        assert!(!is_match("abc/..", "*/.*/*", None));
        assert!(!is_match("abc/../", "*/.*", None));
        assert!(!is_match("abc/../", "*/.*/", None));
        assert!(!is_match("abc/../", "*/.*/*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*", None));
        assert!(!is_match("abc/../abc/../", "*/.*/*/.*/", None));
        assert!(!is_match("abc/../abc/abc/../", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/..", "*/*.", None));
        assert!(!is_match("abc/..", "*/*./", None));
        assert!(!is_match("abc/..", "*/*./*", None));
        assert!(!is_match("abc/../", "*/*.", None));
        assert!(!is_match("abc/../", "*/*./", None));
        assert!(!is_match("abc/../", "*/*./*", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*.", None));
        assert!(!is_match("abc/../abc/../", "*/*./*/*./", None));
        assert!(!is_match("abc/../abc/abc/../", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**", None));
        assert!(!is_match("abc/..", "**/**/", None));
        assert!(!is_match("abc/..", "**/**/**", None));
        assert!(!is_match("abc/../", "**/**", None));
        assert!(!is_match("abc/../", "**/**/", None));
        assert!(!is_match("abc/../", "**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**/**/**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/.**", None));
        assert!(!is_match("abc/..", "**/.**/", None));
        assert!(!is_match("abc/..", "**/.**/**", None));
        assert!(!is_match("abc/../", "**/.**", None));
        assert!(!is_match("abc/../", "**/.**/", None));
        assert!(!is_match("abc/../", "**/.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**", None));
        assert!(!is_match("abc/../abc/../", "**/.**/**/.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.**", None));
        assert!(!is_match("abc/..", "**/**.**/", None));
        assert!(!is_match("abc/..", "**/**.**/**", None));
        assert!(!is_match("abc/../", "**/**.**", None));
        assert!(!is_match("abc/../", "**/**.**/", None));
        assert!(!is_match("abc/../", "**/**.**/**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/../abc/../", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("abc/..", "**/**.", None));
        assert!(!is_match("abc/..", "**/**./", None));
        assert!(!is_match("abc/..", "**/**./**", None));
        assert!(!is_match("abc/../", "**/**.", None));
        assert!(!is_match("abc/../", "**/**./", None));
        assert!(!is_match("abc/../", "**/**./**", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**.", None));
        assert!(!is_match("abc/../abc/../", "**/**./**/**./", None));
        assert!(!is_match("abc/../abc/abc/../", "**/**./**/**./**", None));
        // SKIP: }
    }

}

mod options_dot_true {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod should_not_match_leading_double_dots_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod should_not_match_nested_double_dots_1 {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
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

mod should_not_match_trailing_double_dots_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod options_strictSlashes_true {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod should_not_match_leading_double_dots_2 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod should_not_match_nested_double_dots_2 {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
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

mod should_not_match_trailing_double_dots_2 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod options_dot_true_strictSlashes_true {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod should_not_match_leading_double_dots_3 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod should_not_match_nested_double_dots_3 {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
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

mod should_not_match_trailing_double_dots_3 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod single_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("./abc", "*", None));
        assert!(!is_match("./abc", "*/*", None));
        assert!(!is_match("./abc", "*/abc", None));
        assert!(!is_match("./abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("./abc", ".*/*", None));
        assert!(!is_match("./abc", ".*/abc", None));
        assert!(!is_match("./abc", "*./*", None));
        assert!(!is_match("./abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", "**", None));
        assert!(!is_match("./abc", "**/**", None));
        assert!(!is_match("./abc", "**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "abc/**", None));
        assert!(!is_match("./abc", "abc/**/**", None));
        assert!(!is_match("./abc", "abc/**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "**/abc/**/**", None));
        assert!(!is_match("./abc", "**/**/abc/**", None));
        assert!(!is_match("./abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", ".**", None));
        assert!(!is_match("./abc", ".**/**", None));
        assert!(!is_match("./abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", "*.*/**", None));
        assert!(!is_match("./abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("./abc", "**./**", None));
        assert!(!is_match("./abc", "**./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/*", None));
        assert!(!is_match("/./abc", "/*/*", None));
        assert!(!is_match("/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/.*/*", None));
        assert!(!is_match("/./abc", "/.*/*", None));
        assert!(!is_match("/./abc", "*/*.*/*", None));
        assert!(!is_match("/./abc", "/*.*/*", None));
        assert!(!is_match("/./abc", "*/*./*", None));
        assert!(!is_match("/./abc", "/*./*", None));
        assert!(!is_match("abc/./abc", "*/.*/*", None));
        assert!(!is_match("abc/./abc", "*/*.*/*", None));
        assert!(!is_match("abc/./abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**", None));
        assert!(!is_match("/./abc", "**/**", None));
        assert!(!is_match("/./abc", "/**/**", None));
        assert!(!is_match("/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/.**/**", None));
        assert!(!is_match("/./abc", "/.**/**", None));
        assert!(!is_match("abc/./abc", "**/.**/**", None));
        assert!(!is_match("abc/./abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**./**", None));
        assert!(!is_match("/./abc", "/**./**", None));
        assert!(!is_match("abc/./abc", "**/**./**", None));
        assert!(!is_match("abc/./abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**.**/**", None));
        assert!(!is_match("/./abc", "**/*.*/**", None));
        assert!(!is_match("/./abc", "/**.**/**", None));
        assert!(!is_match("/./abc", "/*.*/**", None));
        assert!(!is_match("abc/./abc", "**/**.**/**", None));
        assert!(!is_match("abc/./abc", "**/*.*/**", None));
        assert!(!is_match("abc/./abc", "/**.**/**", None));
        assert!(!is_match("abc/./abc", "/*.*/**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_1() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*", None));
        assert!(!is_match("abc/.", "*/*/", None));
        assert!(!is_match("abc/.", "*/*/*", None));
        assert!(!is_match("abc/./", "*/*", None));
        assert!(!is_match("abc/./", "*/*/", None));
        assert!(!is_match("abc/./", "*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_1() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/.*", None));
        assert!(!is_match("abc/.", "*/.*/", None));
        assert!(!is_match("abc/.", "*/.*/*", None));
        assert!(!is_match("abc/./", "*/.*", None));
        assert!(!is_match("abc/./", "*/.*/", None));
        assert!(!is_match("abc/./", "*/.*/*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*.", None));
        assert!(!is_match("abc/.", "*/*./", None));
        assert!(!is_match("abc/.", "*/*./*", None));
        assert!(!is_match("abc/./", "*/*.", None));
        assert!(!is_match("abc/./", "*/*./", None));
        assert!(!is_match("abc/./", "*/*./*", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*.", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*./", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**", None));
        assert!(!is_match("abc/.", "**/**/", None));
        assert!(!is_match("abc/.", "**/**/**", None));
        assert!(!is_match("abc/./", "**/**", None));
        assert!(!is_match("abc/./", "**/**/", None));
        assert!(!is_match("abc/./", "**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/.**", None));
        assert!(!is_match("abc/.", "**/.**/", None));
        assert!(!is_match("abc/.", "**/.**/**", None));
        assert!(!is_match("abc/./", "**/.**", None));
        assert!(!is_match("abc/./", "**/.**/", None));
        assert!(!is_match("abc/./", "**/.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.**", None));
        assert!(!is_match("abc/.", "**/**.**/", None));
        assert!(!is_match("abc/.", "**/**.**/**", None));
        assert!(!is_match("abc/./", "**/**.**", None));
        assert!(!is_match("abc/./", "**/**.**/", None));
        assert!(!is_match("abc/./", "**/**.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.", None));
        assert!(!is_match("abc/.", "**/**./", None));
        assert!(!is_match("abc/.", "**/**./**", None));
        assert!(!is_match("abc/./", "**/**.", None));
        assert!(!is_match("abc/./", "**/**./", None));
        assert!(!is_match("abc/./", "**/**./**", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**.", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**./", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**./**/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_4() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_7() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_8() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_single_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_10() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_11() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod no_options_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("./abc", "*", None));
        assert!(!is_match("./abc", "*/*", None));
        assert!(!is_match("./abc", "*/abc", None));
        assert!(!is_match("./abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("./abc", ".*/*", None));
        assert!(!is_match("./abc", ".*/abc", None));
        assert!(!is_match("./abc", "*./*", None));
        assert!(!is_match("./abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", "**", None));
        assert!(!is_match("./abc", "**/**", None));
        assert!(!is_match("./abc", "**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "abc/**", None));
        assert!(!is_match("./abc", "abc/**/**", None));
        assert!(!is_match("./abc", "abc/**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "**/abc/**/**", None));
        assert!(!is_match("./abc", "**/**/abc/**", None));
        assert!(!is_match("./abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", ".**", None));
        assert!(!is_match("./abc", ".**/**", None));
        assert!(!is_match("./abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", "*.*/**", None));
        assert!(!is_match("./abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("./abc", "**./**", None));
        assert!(!is_match("./abc", "**./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/*", None));
        assert!(!is_match("/./abc", "/*/*", None));
        assert!(!is_match("/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/.*/*", None));
        assert!(!is_match("/./abc", "/.*/*", None));
        assert!(!is_match("/./abc", "*/*.*/*", None));
        assert!(!is_match("/./abc", "/*.*/*", None));
        assert!(!is_match("/./abc", "*/*./*", None));
        assert!(!is_match("/./abc", "/*./*", None));
        assert!(!is_match("abc/./abc", "*/.*/*", None));
        assert!(!is_match("abc/./abc", "*/*.*/*", None));
        assert!(!is_match("abc/./abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**", None));
        assert!(!is_match("/./abc", "**/**", None));
        assert!(!is_match("/./abc", "/**/**", None));
        assert!(!is_match("/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/.**/**", None));
        assert!(!is_match("/./abc", "/.**/**", None));
        assert!(!is_match("abc/./abc", "**/.**/**", None));
        assert!(!is_match("abc/./abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**./**", None));
        assert!(!is_match("/./abc", "/**./**", None));
        assert!(!is_match("abc/./abc", "**/**./**", None));
        assert!(!is_match("abc/./abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**.**/**", None));
        assert!(!is_match("/./abc", "**/*.*/**", None));
        assert!(!is_match("/./abc", "/**.**/**", None));
        assert!(!is_match("/./abc", "/*.*/**", None));
        assert!(!is_match("abc/./abc", "**/**.**/**", None));
        assert!(!is_match("abc/./abc", "**/*.*/**", None));
        assert!(!is_match("abc/./abc", "/**.**/**", None));
        assert!(!is_match("abc/./abc", "/*.*/**", None));
        // SKIP: }
    }

    #[test]
    fn with_single_star_1() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*", None));
        assert!(!is_match("abc/.", "*/*/", None));
        assert!(!is_match("abc/.", "*/*/*", None));
        assert!(!is_match("abc/./", "*/*", None));
        assert!(!is_match("abc/./", "*/*/", None));
        assert!(!is_match("abc/./", "*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star_1() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/.*", None));
        assert!(!is_match("abc/.", "*/.*/", None));
        assert!(!is_match("abc/.", "*/.*/*", None));
        assert!(!is_match("abc/./", "*/.*", None));
        assert!(!is_match("abc/./", "*/.*/", None));
        assert!(!is_match("abc/./", "*/.*/*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*.", None));
        assert!(!is_match("abc/.", "*/*./", None));
        assert!(!is_match("abc/.", "*/*./*", None));
        assert!(!is_match("abc/./", "*/*.", None));
        assert!(!is_match("abc/./", "*/*./", None));
        assert!(!is_match("abc/./", "*/*./*", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*.", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*./", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**", None));
        assert!(!is_match("abc/.", "**/**/", None));
        assert!(!is_match("abc/.", "**/**/**", None));
        assert!(!is_match("abc/./", "**/**", None));
        assert!(!is_match("abc/./", "**/**/", None));
        assert!(!is_match("abc/./", "**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/.**", None));
        assert!(!is_match("abc/.", "**/.**/", None));
        assert!(!is_match("abc/.", "**/.**/**", None));
        assert!(!is_match("abc/./", "**/.**", None));
        assert!(!is_match("abc/./", "**/.**/", None));
        assert!(!is_match("abc/./", "**/.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.**", None));
        assert!(!is_match("abc/.", "**/**.**/", None));
        assert!(!is_match("abc/.", "**/**.**/**", None));
        assert!(!is_match("abc/./", "**/**.**", None));
        assert!(!is_match("abc/./", "**/**.**/", None));
        assert!(!is_match("abc/./", "**/**.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_2() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.", None));
        assert!(!is_match("abc/.", "**/**./", None));
        assert!(!is_match("abc/.", "**/**./**", None));
        assert!(!is_match("abc/./", "**/**.", None));
        assert!(!is_match("abc/./", "**/**./", None));
        assert!(!is_match("abc/./", "**/**./**", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**.", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**./", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**./**/**./**", None));
        // SKIP: }
    }

}

mod should_not_match_leading_single_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("./abc", "*", None));
        assert!(!is_match("./abc", "*/*", None));
        assert!(!is_match("./abc", "*/abc", None));
        assert!(!is_match("./abc", "*/abc/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        assert!(!is_match("./abc", ".*/*", None));
        assert!(!is_match("./abc", ".*/abc", None));
        assert!(!is_match("./abc", "*./*", None));
        assert!(!is_match("./abc", "*./abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", "**", None));
        assert!(!is_match("./abc", "**/**", None));
        assert!(!is_match("./abc", "**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "abc/**", None));
        assert!(!is_match("./abc", "abc/**/**", None));
        assert!(!is_match("./abc", "abc/**/**/**", None));
        assert!(!is_match("./abc", "**/abc", None));
        assert!(!is_match("./abc", "**/abc/**", None));
        assert!(!is_match("./abc", "**/abc/**/**", None));
        assert!(!is_match("./abc", "**/**/abc/**", None));
        assert!(!is_match("./abc", "**/**/abc/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", ".**", None));
        assert!(!is_match("./abc", ".**/**", None));
        assert!(!is_match("./abc", ".**/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("./abc", "*.*/**", None));
        assert!(!is_match("./abc", "*.*/abc", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("./abc", "**./**", None));
        assert!(!is_match("./abc", "**./abc", None));
        // SKIP: }
    }

}

mod should_not_match_nested_single_dots {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/*", None));
        assert!(!is_match("/./abc", "/*/*", None));
        assert!(!is_match("/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc", "*/*/*", None));
        assert!(!is_match("abc/./abc/abc", "*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("/./abc", "*/.*/*", None));
        assert!(!is_match("/./abc", "/.*/*", None));
        assert!(!is_match("/./abc", "*/*.*/*", None));
        assert!(!is_match("/./abc", "/*.*/*", None));
        assert!(!is_match("/./abc", "*/*./*", None));
        assert!(!is_match("/./abc", "/*./*", None));
        assert!(!is_match("abc/./abc", "*/.*/*", None));
        assert!(!is_match("abc/./abc", "*/*.*/*", None));
        assert!(!is_match("abc/./abc", "*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("/./abc", "**", None));
        assert!(!is_match("/./abc", "**/**", None));
        assert!(!is_match("/./abc", "/**/**", None));
        assert!(!is_match("/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc", "**/**/**", None));
        assert!(!is_match("abc/./abc/abc", "**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/.**/**", None));
        assert!(!is_match("/./abc", "/.**/**", None));
        assert!(!is_match("abc/./abc", "**/.**/**", None));
        assert!(!is_match("abc/./abc", "/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**./**", None));
        assert!(!is_match("/./abc", "/**./**", None));
        assert!(!is_match("abc/./abc", "**/**./**", None));
        assert!(!is_match("abc/./abc", "/**./**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("/./abc", "**/**.**/**", None));
        assert!(!is_match("/./abc", "**/*.*/**", None));
        assert!(!is_match("/./abc", "/**.**/**", None));
        assert!(!is_match("/./abc", "/*.*/**", None));
        assert!(!is_match("abc/./abc", "**/**.**/**", None));
        assert!(!is_match("abc/./abc", "**/*.*/**", None));
        assert!(!is_match("abc/./abc", "/**.**/**", None));
        assert!(!is_match("abc/./abc", "/*.*/**", None));
        // SKIP: }
    }

}

mod should_not_match_trailing_single_dots {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*", None));
        assert!(!is_match("abc/.", "*/*/", None));
        assert!(!is_match("abc/.", "*/*/*", None));
        assert!(!is_match("abc/./", "*/*", None));
        assert!(!is_match("abc/./", "*/*/", None));
        assert!(!is_match("abc/./", "*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*", None));
        assert!(!is_match("abc/./abc/./", "*/*/*/*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*/*/*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/.*", None));
        assert!(!is_match("abc/.", "*/.*/", None));
        assert!(!is_match("abc/.", "*/.*/*", None));
        assert!(!is_match("abc/./", "*/.*", None));
        assert!(!is_match("abc/./", "*/.*/", None));
        assert!(!is_match("abc/./", "*/.*/*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*", None));
        assert!(!is_match("abc/./abc/./", "*/.*/*/.*/", None));
        assert!(!is_match("abc/./abc/abc/./", "*/.*/*/.*/*", None));
        // SKIP: }
    }

    #[test]
    fn with_star_dot() {
        // SKIP: {
        assert!(!is_match("abc/.", "*/*.", None));
        assert!(!is_match("abc/.", "*/*./", None));
        assert!(!is_match("abc/.", "*/*./*", None));
        assert!(!is_match("abc/./", "*/*.", None));
        assert!(!is_match("abc/./", "*/*./", None));
        assert!(!is_match("abc/./", "*/*./*", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*.", None));
        assert!(!is_match("abc/./abc/./", "*/*./*/*./", None));
        assert!(!is_match("abc/./abc/abc/./", "*/*./*/*./*", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**", None));
        assert!(!is_match("abc/.", "**/**/", None));
        assert!(!is_match("abc/.", "**/**/**", None));
        assert!(!is_match("abc/./", "**/**", None));
        assert!(!is_match("abc/./", "**/**/", None));
        assert!(!is_match("abc/./", "**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**/**/**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**/**/**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/.**", None));
        assert!(!is_match("abc/.", "**/.**/", None));
        assert!(!is_match("abc/.", "**/.**/**", None));
        assert!(!is_match("abc/./", "**/.**", None));
        assert!(!is_match("abc/./", "**/.**/", None));
        assert!(!is_match("abc/./", "**/.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**", None));
        assert!(!is_match("abc/./abc/./", "**/.**/**/.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.**", None));
        assert!(!is_match("abc/.", "**/**.**/", None));
        assert!(!is_match("abc/.", "**/**.**/**", None));
        assert!(!is_match("abc/./", "**/**.**", None));
        assert!(!is_match("abc/./", "**/**.**/", None));
        assert!(!is_match("abc/./", "**/**.**/**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**", None));
        assert!(!is_match("abc/./abc/./", "**/**.**/**/**.**/", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**.**/**/.**/**", None));
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        assert!(!is_match("abc/.", "**/**.", None));
        assert!(!is_match("abc/.", "**/**./", None));
        assert!(!is_match("abc/.", "**/**./**", None));
        assert!(!is_match("abc/./", "**/**.", None));
        assert!(!is_match("abc/./", "**/**./", None));
        assert!(!is_match("abc/./", "**/**./**", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**.", None));
        assert!(!is_match("abc/./abc/./", "**/**./**/**./", None));
        assert!(!is_match("abc/./abc/abc/./", "**/**./**/**./**", None));
        // SKIP: }
    }

}

mod options_dot_true_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod should_not_match_leading_single_dots_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod should_not_match_nested_single_dots_1 {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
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

mod should_not_match_trailing_single_dots_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod options_strictSlashes_true_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod should_not_match_leading_single_dots_2 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod should_not_match_nested_single_dots_2 {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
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

mod should_not_match_trailing_single_dots_2 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod options_dot_true_strictSlashes_true_1 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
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
    fn with_single_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

mod should_not_match_leading_single_dots_3 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod should_not_match_nested_single_dots_3 {
    use super::*;

    #[test]
    fn with_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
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

mod should_not_match_trailing_single_dots_3 {
    use super::*;

    #[test]
    fn with_single_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_star() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_star_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot_globstar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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
    fn with_globstar_dot() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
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

