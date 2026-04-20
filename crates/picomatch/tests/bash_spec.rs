use rust_picomatch::*;

mod bash_spec {
    use super::*;

    #[test]
    fn a_b_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_b_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_e_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_x_c_should_not_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bashrc_should_not_match_bashrc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_match_trailing_slashes_with_stars() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_baz_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_baz_should_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_should_match_x_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_b_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_e_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_should_match_x_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_x_c_should_not_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_b_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_d_b_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bashrc_should_not_match_bashrc_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abbc_should_not_match_ab_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abc_should_not_match_ab_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_d_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_match_a_d_a_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abe_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bb_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bcd_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ca_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cb_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn dd_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn de_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bdir_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_b_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_z_js_should_match_a_b_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_z_js_should_match_a_b_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_md_should_match_md() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_md_should_match_md() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo_bar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo_bar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_a_d_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_b_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_d_a_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_txt_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_js_c_txt_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn za_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bazbar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_barbar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_baz_qux_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_baz_qux_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod dotglob {
    use super::*;

    #[test]
    fn a_b_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_b_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_e_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_x_c_should_not_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bashrc_should_not_match_bashrc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn should_match_trailing_slashes_with_stars() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_baz_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_baz_should_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod glob {
    use super::*;

    #[test]
    fn a_b_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_a_b_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_c_d_e_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_x_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_x_b_x_c_should_not_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_b_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_d_b_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bashrc_should_not_match_bashrc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abbc_should_not_match_ab_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abc_should_not_match_ab_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_d_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_match_a_d_a_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abe_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bb_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bcd_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ca_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cb_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn dd_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn de_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bdir_should_match_a_y_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

mod globstar {
    use super::*;

    #[test]
    fn a_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_b_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_z_js_should_match_a_b_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_z_js_should_match_a_b_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_md_should_match_md() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_md_should_match_md() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo_bar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo_bar_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_a_d_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_b_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_d_a_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_txt_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_js_c_txt_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn za_js_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bazbar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_barbar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_baz_qux_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_baz_qux_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

