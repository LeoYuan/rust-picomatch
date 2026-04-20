use rust_picomatch::*;

mod extglobs_bash {
    use super::*;

    #[test]
    fn should_not_match_empty_string_with_0_1_3_5_7_9() {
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
    fn should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn adobe_courier_bold_o_normal_12_120_75_75_70_iso8859_1_should_not_match_12_m() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn adobe_courier_bold_o_normal_12_120_75_75_m_70_iso8859_1_should_match_12_m() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn adobe_courier_bold_o_normal_12_120_75_75_X_70_iso8859_1_should_not_match_12_m() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn dev_udp_129_22_8_102_45_should_match_dev_tcp_udp() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn x_y_z_should_match_x_y_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _0377_should_match_0_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _07_should_match_0_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _09_should_not_match_0_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _1_should_match_0_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _12_should_match_0_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_e_f_g() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _123abc_should_not_match_ab_e_f_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _12abc_should_not_match_0_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _137577991_should_match_0_1_3_5_7_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn _2468_should_not_match_0_1_3_5_7_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_should_not_match_abc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_b_a_b() {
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
    fn a_b_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_3() {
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
    fn a_b_should_not_match_a_b_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_b_c_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_match_a_b_c_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_should_not_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a_b_2() {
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
    fn a_a_should_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_not_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_should_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_a_a_should_not_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_aa_a_should_not_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_aa_a_should_not_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_match_a_b_c_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_match_a_b_c_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_not_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_abcd_should_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_7() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_8() {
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
    fn a_b_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_b_d() {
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
    fn a_bb_should_not_match_a_b_a_b() {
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
    fn a_bb_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_match_a_d_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_not_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_bb_should_not_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_should_not_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_d_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_d_should_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_d_should_match_a_b_c_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_c_d_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_ccc_should_not_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_should_not_match_js() {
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
    fn a_js_should_not_match_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_should_not_match_a_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_should_not_match_a_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_js_should_not_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_js_should_match_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_js_js_should_match_js_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_md_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_md_should_match_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_md_should_match_js_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_md_should_match_a_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_md_should_match_a_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_md_js_should_not_match_js_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_txt_should_match_a_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_txt_should_match_a_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_z_should_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_txt_should_not_match_b_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_txt_should_not_match_b_c_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_c_txt_should_match_b_cc_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_cc_txt_should_not_match_b_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_cc_txt_should_not_match_b_c_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_cc_txt_should_not_match_b_cc_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_dir_foo_txt_should_match_dir_bar_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_z_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_not_match_a_b_10() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_z_should_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_z_should_match_a_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_b_should_match_a_b_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_z_should_match_a_z_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn a_z_should_not_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_aa_should_not_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aa_aa_should_not_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aaa_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aaa_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aaaaaaabababab_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aaac_should_match_a_a_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aaaz_should_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aab_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aab_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aab_should_not_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aab_should_not_match_c_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aab_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aab_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aac_should_match_a_a_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aac_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aax_should_not_match_a_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aax_should_match_a_x_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aax_should_match_a_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aaz_should_match_a_z() {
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
    fn ab_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_B_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aB_should_not_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_a_b_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match_ab_e_f() {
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
    fn ab_should_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_ab_e_f_g() {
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
    fn ab_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_cXd_efXg_hi_should_match_X_i() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_cXd_efXg_hi_should_match_X_i_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_cXd_efXg_hi_should_match_X_i_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_cXd_efXg_hi_should_match_Xg_i() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ab_should_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_ab_e_f_g() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abab_should_not_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abb_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abb_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abb_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abbcd_should_match_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abc_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn aBc_should_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcd_should_match_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcd_should_match_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcd_abcdefg_abcdefghijk_abcdefghijklmnop_txt_should_match_a_b_g_n_t() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcd_abcdefg_abcdefghijk_abcdefghijklmnop_txtz_should_not_match_a_b_g_n_t() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_not_match_ab_e_f() {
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
    fn abcdef_should_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_not_match_ab_e_f_g() {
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
    fn abcdef_should_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcdef_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_not_match_ab_e_f() {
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
    fn abcfef_should_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_not_match_ab_e_f_g() {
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
    fn abcfef_should_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfef_should_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_match_ab_e_f_g() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcfefg_should_not_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcx_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcx_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcx_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcXdefXghi_should_match_X_i() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcz_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcz_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abcz_should_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_b_B_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_a_b_B_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_a_b_foo_bar_d_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_ab_e_f_g() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abd_should_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_ab_e_f() {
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
    fn abef_should_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_not_match_ab_e_f_g() {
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
    fn abef_should_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abef_should_match_ab_e_f_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_match_a_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_match_a_z_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_not_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_not_match_a_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn abz_should_not_match_a_z_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ac_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ac_should_match_a_a_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ac_should_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ac_should_match_a_b_B_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ac_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_e_f_g() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn accdef_should_not_match_ab_e_f_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_a_bc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_match_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_match_a_b_B() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_match_a_b_B_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_match_a_b_B_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_a_b_foo_bar_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_match_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_a_b_foo_bar_d_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_e_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_e_f_g() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_e_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_d_e_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn acd_should_not_match_ab_e_f_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ax_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ax_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn axz_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_match_a_z_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_not_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn az_should_not_match_a_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_a_should_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_a_should_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_a_should_not_match_b_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_b_should_match_b_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_c_should_match_b_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_c_should_not_match_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_c_should_match_b_cc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_c_txt_should_not_match_b_c_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_c_txt_should_match_b_cc_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_cc_should_match_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_cc_should_not_match_b_cc() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_cc_txt_should_not_match_b_c_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_cc_txt_should_not_match_b_cc_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn b_ccc_should_match_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ba_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ba_should_match_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn baaac_should_not_match_a_a_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_should_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_should_match_foo_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bar_should_match_foo_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn baz_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn baz_should_match_foo_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn baz_should_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bb_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bb_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bb_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bb_should_not_match_a_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bbc_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bbc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bbc_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn bz_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_should_not_match_a_a_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_a_b_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_should_not_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_c_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_c_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_c_should_not_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_c_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_ccc_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_js_should_not_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_js_should_not_match_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_v_should_match_c_z_v() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_v_should_not_match_c_z_v() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_v_should_not_match_c_z_v_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_a_v_should_not_match_c_z_v_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_not_match_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_not_match_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_not_match_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_not_match_c_z_v() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_match_c_z_v() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_match_c_z_v_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_match_c_z_v_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn c_z_v_should_match_c_z_v_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cc_a_should_not_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cc_a_should_not_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ccc_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ccc_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cow_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cow_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cow_should_not_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_5() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_6() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn cz_should_not_match_a_z_7() {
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
    fn d_a_d_should_match_a_b_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_not_match_a_b_1() {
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
    fn d_a_d_should_not_match_a_b_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_match_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_a_d_should_match_b_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_d_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_d_should_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_d_should_match_a_b_c_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_d_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_js_d_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_js_d_should_match_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn d_js_d_should_match_js_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn dd_aa_d_should_not_match_b_a_a() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn dd_aa_d_should_not_match_b_a_a_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn def_should_not_match_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn e_e_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn e_e_should_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn e_e_should_match_a_b_c_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn e_e_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ef_should_match_ef() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn effgz_should_match_b_c_d_e_f_g_h_i_j_k() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn efgz_should_match_b_c_d_e_f_g_h_i_j_k() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn egz_should_match_b_c_d_e_f_g_h_i_j_k() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn egz_should_not_match_b_c_d_e_f_g_h_i_j_k() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn egzefffgzbcdij_should_match_b_c_d_e_f_g_h_i_j_k() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_should_not_match_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_should_not_match_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_should_not_match_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_a_should_not_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_a_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_a_should_not_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_f_should_match_a_b_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_f_should_match_a_b_c_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_f_should_match_a_b_c_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn f_f_should_not_match_a_b_ab_a_b_c_d() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fa_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fa_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fb_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fb_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fff_should_match_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fff_should_match_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fff_should_match_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fffooofoooooffoofffooofff_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ffo_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn file_C_should_not_match_c_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn file_c_should_match_c_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn file_cc_should_match_c_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn file_ccc_should_not_match_c_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fo_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fo_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fofo_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fofoofoofofoo_should_match_fo_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fofoofoofofoo_should_match_fo_foo_1() {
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
    fn foo_should_match_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_foo_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_foo_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_foo_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_x_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_foo_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_a_a_c() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_a_b_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_a_b_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_foo_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_bar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_f_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_not_match_fo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_foo_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_a_b_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_should_match_foo_4() {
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
    fn foo_js_should_not_match_foo_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_js_js_should_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_js_js_should_not_match_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_js_js_should_not_match_js_js() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_js_js_should_not_match_js_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_txt_should_match_bar_txt() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo() {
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
    fn foo_bar_should_not_match_foo_bar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_should_match_foo_bar_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_baz_jsx_should_match_foo_bar_js_jsx() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bar_baz_jsx_should_match_foo_bar_js_jsx_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bb_aa_rr_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bb_aa_rr_should_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match_foo_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match_foo_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match_foo_arr() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_not_match_foo_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_match_foo_arr_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bba_arr_should_not_match_foo_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foob_should_not_match_foo_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foob_should_not_match_foo_bb() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_not_match_foo() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_not_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_not_match_foo_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_match_foo_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_match_ob_a_r() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobar_should_match_foo_bar() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobb_should_not_match_foo_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foobb_should_match_foo_bb() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foo_bb_should_match_foo_bb() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foofoofo_should_match_foo_f_fo_f_of_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foofoofo_should_match_foo_f_fo_f_of_o_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fooofoofofooo_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooofo_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooofof_should_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooofof_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooofofx_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooxfooxfoxfooox_should_match_f_o_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooxfooxfxfooox_should_match_f_o_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foooxfooxofoxfooox_should_not_match_f_o_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foot_should_match_z_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn foox_should_match_z_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fz_should_not_match_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fz_should_not_match_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn fz_should_not_match_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_cow_should_not_match_moo_cow() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_cow_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_cow_should_not_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn mad_moo_cow_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn mad_moo_cow_should_not_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn Makefile_should_match_c_h_Makefile_in_config_README() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn Makefile_in_should_not_match_c_h_Makefile_in_config_README() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_should_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_should_not_match() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_should_not_match_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_cow_should_not_match_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_cow_should_not_match_3() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn moo_cow_should_not_match_4() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn mucca_pazza_should_not_match_mu_c_pa_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoofo_should_match_of_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoofo_should_match_of_o_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofooofoofofooo_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoooxoofxo_should_match_of_o_x_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoooxoofxoofoooxoofxo_should_match_of_o_x_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoooxoofxoofoooxoofxofo_should_not_match_of_o_x_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoooxoofxoofoooxoofxoo_should_match_of_o_x_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofoooxoofxoofoooxoofxooofxofxo_should_match_of_o_x_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ofxoofxo_should_match_of_o_x_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn oofooofo_should_match_of_oof_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ooo_should_match_f() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ooo_should_match_f_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn ooo_should_match_f_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn oxfoxfox_should_not_match_oxf_ox() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn oxfoxoxfox_should_match_oxf_ox() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para_should_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para_should_not_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para_38_should_match_para_00_09() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para_graph_should_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para13829383746592_should_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para381_should_not_match_para_345_99_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para39_should_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para987346523_should_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn para991_should_match_para_345_99_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn paragraph_should_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn paragraph_should_not_match_para_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn paragraph_should_match_para_chute_graph() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn paramour_should_not_match_para_chute_graph() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn parse_y_should_match_c_h_Makefile_in_config_README() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn shell_c_should_not_match_c_h_Makefile_in_config_README() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_should_not_match_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_0_should_not_match_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_9_should_match_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_1_should_match_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_1_should_match_1_9_0_9_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_139_should_match_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn VMS_FILE_1N_should_not_match_1_9_0_9() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn xfoooofof_should_not_match_f_o() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn XXX_adobe_courier_bold_o_normal_12_120_75_75_m_70_iso8859_1_should_match_XXX_12_m() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn XXX_adobe_courier_bold_o_normal_12_120_75_75_X_70_iso8859_1_should_not_match_XXX_12_m() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn z_should_match_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn z_should_match_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn z_should_match_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn zf_should_not_match_z() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn zf_should_not_match_z_1() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn zf_should_not_match_z_2() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn zoot_should_not_match_z_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn zoox_should_match_z_x() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

    #[test]
    fn zz_should_not_match_a_b() {
        // SKIP: {
        // SKIP: isMatch with options object
        // SKIP: }
    }

}

