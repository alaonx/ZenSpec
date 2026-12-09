use crate::*;

fn assert_close(actual: f64, expected: f64, eps: f64, ctx: &str) {
    assert!(
        (actual - expected).abs() <= eps,
        "{}: actual={} expected={} (eps={})",
        ctx,
        actual,
        expected,
        eps
    );
}

// ===========================================================================
// 1. GB/T 1800 / ISO 286 极限与配合权威算例测试（22 组精准核验）
// ===========================================================================

#[test]
fn test_gbt1800_40h7_and_40g6_and_fit() {
    let h7 = calculate_zone(40.0, "H7").unwrap();
    assert_close(h7.upper_um, 25.0, 1e-6, "40H7 ES");
    assert_close(h7.lower_um, 0.0, 1e-6, "40H7 EI");
    assert_close(h7.it_um, 25.0, 1e-6, "40H7 IT7");
    assert_close(h7.max_mm, 40.025, 1e-6, "40H7 max");
    assert_close(h7.min_mm, 40.000, 1e-6, "40H7 min");

    let g6 = calculate_zone(40.0, "g6").unwrap();
    assert_close(g6.upper_um, -9.0, 1e-6, "40g6 es");
    assert_close(g6.lower_um, -25.0, 1e-6, "40g6 ei");
    assert_close(g6.it_um, 16.0, 1e-6, "40g6 IT6");

    let fit = calculate_fit(40.0, "H7", "g6").unwrap();
    assert_eq!(fit.fit_type, FitType::Clearance);
    assert_close(fit.max_clearance_um, 50.0, 1e-6, "40H7/g6 Xmax");
    assert_close(fit.min_clearance_um, 9.0, 1e-6, "40H7/g6 Xmin");
    assert_close(fit.fit_tolerance_um, 41.0, 1e-6, "40H7/g6 Tf");
}

#[test]
fn test_gbt1800_25h7_and_25k6_transition_fit() {
    let h7 = calculate_zone(25.0, "H7").unwrap();
    assert_close(h7.upper_um, 21.0, 1e-6, "25H7 ES");
    assert_close(h7.lower_um, 0.0, 1e-6, "25H7 EI");

    let k6 = calculate_zone(25.0, "k6").unwrap();
    assert_close(k6.upper_um, 15.0, 1e-6, "25k6 es");
    assert_close(k6.lower_um, 2.0, 1e-6, "25k6 ei");

    let fit = calculate_fit(25.0, "H7", "k6").unwrap();
    assert_eq!(fit.fit_type, FitType::Transition);
    assert_close(fit.max_clearance_um, 19.0, 1e-6, "25H7/k6 Xmax");
    assert_close(fit.min_clearance_um, -15.0, 1e-6, "25H7/k6 Ymax");
}

#[test]
fn test_gbt1800_50h7_s6_interference_fit() {
    let fit = calculate_fit(50.0, "H7", "s6").unwrap();
    assert_eq!(fit.fit_type, FitType::Interference);
    assert_close(fit.hole.upper_um, 25.0, 1e-6, "50H7 ES");
    assert_close(fit.hole.lower_um, 0.0, 1e-6, "50H7 EI");
    assert_close(fit.shaft.upper_um, 59.0, 1e-6, "50s6 es");
    assert_close(fit.shaft.lower_um, 43.0, 1e-6, "50s6 ei");
    assert_close(fit.max_clearance_um, -18.0, 1e-6, "50H7/s6 Ymin");
    assert_close(fit.min_clearance_um, -59.0, 1e-6, "50H7/s6 Ymax");
}

#[test]
fn test_gbt1800_10h7_h6_clearance_zero_min() {
    let fit = calculate_fit(10.0, "H7", "h6").unwrap();
    assert_eq!(fit.fit_type, FitType::Clearance);
    assert_close(fit.hole.upper_um, 15.0, 1e-6, "10H7 ES");
    assert_close(fit.hole.lower_um, 0.0, 1e-6, "10H7 EI");
    assert_close(fit.shaft.upper_um, 0.0, 1e-6, "10h6 es");
    assert_close(fit.shaft.lower_um, -9.0, 1e-6, "10h6 ei");
    assert_close(fit.max_clearance_um, 24.0, 1e-6, "10H7/h6 Xmax");
    assert_close(fit.min_clearance_um, 0.0, 1e-6, "10H7/h6 Xmin");
}

#[test]
fn test_gbt1800_100js7_symmetric_half_micron() {
    let js7 = calculate_zone(100.0, "JS7").unwrap();
    assert_close(js7.upper_um, 17.5, 1e-6, "100JS7 ES");
    assert_close(js7.lower_um, -17.5, 1e-6, "100JS7 EI");
    assert_close(js7.it_um, 35.0, 1e-6, "100JS7 IT7");

    let js6_shaft = calculate_zone(100.0, "js6").unwrap();
    assert_close(js6_shaft.upper_um, 11.0, 1e-6, "100js6 es");
    assert_close(js6_shaft.lower_um, -11.0, 1e-6, "100js6 ei");
}

#[test]
fn test_gbt1800_hole_delta_corrections_k_m_n_p_s() {
    // Φ40 K7 = +7 / -18 μm
    let k7 = calculate_zone(40.0, "K7").unwrap();
    assert_close(k7.upper_um, 7.0, 1e-6, "40K7 ES");
    assert_close(k7.lower_um, -18.0, 1e-6, "40K7 EI");

    // Φ40 K6 = +3 / -13 μm
    let k6 = calculate_zone(40.0, "K6").unwrap();
    assert_close(k6.upper_um, 3.0, 1e-6, "40K6 ES");
    assert_close(k6.lower_um, -13.0, 1e-6, "40K6 EI");

    // Φ40 M7 = 0 / -25 μm
    let m7 = calculate_zone(40.0, "M7").unwrap();
    assert_close(m7.upper_um, 0.0, 1e-6, "40M7 ES");
    assert_close(m7.lower_um, -25.0, 1e-6, "40M7 EI");

    // Φ40 N7 = -8 / -33 μm
    let n7 = calculate_zone(40.0, "N7").unwrap();
    assert_close(n7.upper_um, -8.0, 1e-6, "40N7 ES");
    assert_close(n7.lower_um, -33.0, 1e-6, "40N7 EI");

    // Φ40 N9 (>IT8 无 Δ 且为 0): 0 / -62 μm
    let n9 = calculate_zone(40.0, "N9").unwrap();
    assert_close(n9.upper_um, 0.0, 1e-6, "40N9 ES");
    assert_close(n9.lower_um, -62.0, 1e-6, "40N9 EI");

    // Φ40 P7 (IT7 有 Δ=9): ES = -26+9 = -17, EI = -42 μm
    let p7 = calculate_zone(40.0, "P7").unwrap();
    assert_close(p7.upper_um, -17.0, 1e-6, "40P7 ES");
    assert_close(p7.lower_um, -42.0, 1e-6, "40P7 EI");

    // Φ40 P8 (IT8 对 P..ZC 不加 Δ): ES = -26, EI = -26-39 = -65 μm
    let p8 = calculate_zone(40.0, "P8").unwrap();
    assert_close(p8.upper_um, -26.0, 1e-6, "40P8 ES");
    assert_close(p8.lower_um, -65.0, 1e-6, "40P8 EI");

    // Φ50 S7: s(40..50)=+43, Δ7=9 -> ES=-34, EI=-59 μm
    let s7 = calculate_zone(50.0, "S7").unwrap();
    assert_close(s7.upper_um, -34.0, 1e-6, "50S7 ES");
    assert_close(s7.lower_um, -59.0, 1e-6, "50S7 EI");

    // ISO 286-1 表 3 特例：Φ280 M6 -> ES = -9, EI = -41 μm
    let m6_280 = calculate_zone(280.0, "M6").unwrap();
    assert_close(m6_280.upper_um, -9.0, 1e-6, "280M6 ES special");
    assert_close(m6_280.lower_um, -41.0, 1e-6, "280M6 EI special");
}

#[test]
fn test_gbt1800_j_zones_and_substeps_and_large_diameters() {
    // 孔 J7 / 轴 j6 精确查表
    let j7 = calculate_zone(40.0, "J7").unwrap();
    assert_close(j7.upper_um, 14.0, 1e-6, "40J7 ES");
    assert_close(j7.lower_um, -11.0, 1e-6, "40J7 EI");

    let j6 = calculate_zone(40.0, "j6").unwrap();
    assert_close(j6.lower_um, -5.0, 1e-6, "40j6 ei");
    assert_close(j6.upper_um, 11.0, 1e-6, "40j6 es");

    // 细分尺寸段差异校验：50..65 vs 65..80 的 s6
    let s6_60 = calculate_zone(60.0, "s6").unwrap();
    let s6_70 = calculate_zone(70.0, "s6").unwrap();
    assert_close(s6_60.lower_um, 53.0, 1e-6, "60s6 ei (50..65)");
    assert_close(s6_60.upper_um, 72.0, 1e-6, "60s6 es (50..65)");
    assert_close(s6_70.lower_um, 59.0, 1e-6, "70s6 ei (65..80)");
    assert_close(s6_70.upper_um, 78.0, 1e-6, "70s6 es (65..80)");

    // 极小尺寸段 <=3 mm
    let h7_2 = calculate_zone(2.0, "H7").unwrap();
    assert_close(h7_2.upper_um, 10.0, 1e-6, "2H7 ES");
    assert_close(h7_2.lower_um, 0.0, 1e-6, "2H7 EI");

    // 大尺寸段 (630, 800]：800H7/f6
    let fit_800 = calculate_fit(800.0, "H7", "f6").unwrap();
    assert_eq!(fit_800.fit_type, FitType::Clearance);
    assert_close(fit_800.hole.upper_um, 80.0, 1e-6, "800H7 ES");
    assert_close(fit_800.shaft.upper_um, -80.0, 1e-6, "800f6 es");
    assert_close(fit_800.shaft.lower_um, -130.0, 1e-6, "800f6 ei");

    // 最大尺寸段 (2500, 3150]：2800H8/u7
    let fit_2800 = calculate_fit(2800.0, "H8", "u7").unwrap();
    assert_eq!(fit_2800.fit_type, FitType::Interference);
    assert_close(fit_2800.hole.upper_um, 330.0, 1e-6, "2800H8 ES");
    assert_close(fit_2800.shaft.lower_um, 2800.0, 1e-6, "2800u7 ei");
    assert_close(fit_2800.shaft.upper_um, 3010.0, 1e-6, "2800u7 es");

    // 逆序轴/孔自动归一化
    let fit_rev = calculate_fit(40.0, "g6", "H7").unwrap();
    assert_eq!(fit_rev.hole.zone_code, "H7");
    assert_eq!(fit_rev.shaft.zone_code, "g6");
    assert_close(fit_rev.max_clearance_um, 50.0, 1e-6, "rev 40g6/H7 Xmax");

    // 越界错误检查
    assert!(calculate_zone(0.0, "H7").is_err());
    assert!(calculate_zone(3200.0, "H7").is_err());
    assert!(calculate_fit(40.0, "H7", "K7").is_err());
}

#[test]
fn test_gbt1804_general_tolerance() {
    let g80 = lookup_general_tolerance(80.0).unwrap();
    assert_eq!(g80.linear_f, Some(0.15));
    assert_eq!(g80.linear_m, Some(0.3));
    assert_eq!(g80.linear_c, Some(0.8));
    assert_eq!(g80.linear_v, Some(1.5));
    assert_eq!(g80.chamfer_fm, Some(1.0));
    assert_eq!(g80.angle_fm, "±20'");

    let g2 = lookup_general_tolerance(2.0).unwrap();
    assert_eq!(g2.linear_m, Some(0.1));
    assert_eq!(g2.linear_v, None);
    assert_eq!(g2.chamfer_fm, Some(0.2));

    let g2500 = lookup_general_tolerance(2500.0).unwrap();
    assert_eq!(g2500.linear_f, None);
    assert_eq!(g2500.linear_m, Some(2.0));
}

#[test]
fn test_gbt1800_additional_handbook_benchmarks() {
    // 1) Φ60 H8/f7（常用滑动轴承/活塞间隙配合）
    let fit60 = calculate_fit(60.0, "H8", "f7").unwrap();
    assert_eq!(fit60.fit_type, FitType::Clearance);
    assert_close(fit60.hole.upper_um, 46.0, 1e-6, "60H8 ES");
    assert_close(fit60.shaft.upper_um, -30.0, 1e-6, "60f7 es");
    assert_close(fit60.shaft.lower_um, -60.0, 1e-6, "60f7 ei");
    assert_close(fit60.max_clearance_um, 106.0, 1e-6, "60H8/f7 Xmax");
    assert_close(fit60.min_clearance_um, 30.0, 1e-6, "60H8/f7 Xmin");

    // 2) Φ30 H7/m6（定位过渡配合）
    let fit30 = calculate_fit(30.0, "H7", "m6").unwrap();
    assert_eq!(fit30.fit_type, FitType::Transition);
    assert_close(fit30.hole.upper_um, 21.0, 1e-6, "30H7 ES");
    assert_close(fit30.shaft.upper_um, 21.0, 1e-6, "30m6 es");
    assert_close(fit30.shaft.lower_um, 8.0, 1e-6, "30m6 ei");
    assert_close(fit30.max_clearance_um, 13.0, 1e-6, "30H7/m6 Xmax");
    assert_close(fit30.min_clearance_um, -21.0, 1e-6, "30H7/m6 Ymax");

    // 3) Φ80 H7/p6（轻压入过盈配合）
    let fit80 = calculate_fit(80.0, "H7", "p6").unwrap();
    assert_eq!(fit80.fit_type, FitType::Interference);
    assert_close(fit80.hole.upper_um, 30.0, 1e-6, "80H7 ES");
    assert_close(fit80.shaft.upper_um, 51.0, 1e-6, "80p6 es");
    assert_close(fit80.shaft.lower_um, 32.0, 1e-6, "80p6 ei");
    assert_close(fit80.max_clearance_um, -2.0, 1e-6, "80H7/p6 Ymin");
    assert_close(fit80.min_clearance_um, -51.0, 1e-6, "80H7/p6 Ymax");

    // 4) Φ120 H7/n6（过渡偏紧）
    let fit120 = calculate_fit(120.0, "H7", "n6").unwrap();
    assert_eq!(fit120.fit_type, FitType::Transition);
    assert_close(fit120.hole.upper_um, 35.0, 1e-6, "120H7 ES");
    assert_close(fit120.shaft.upper_um, 45.0, 1e-6, "120n6 es");
    assert_close(fit120.shaft.lower_um, 23.0, 1e-6, "120n6 ei");

    // 5) Φ18 E9（孔对称基本偏差：e(10..18)=-32 -> E EI=+32, IT9=43 -> ES=+75）
    let e9 = calculate_zone(18.0, "E9").unwrap();
    assert_close(e9.lower_um, 32.0, 1e-6, "18E9 EI");
    assert_close(e9.upper_um, 75.0, 1e-6, "18E9 ES");

    // 6) Φ6 cd7 / ef7 / fg7 小尺寸精细偏差
    let cd7 = calculate_zone(6.0, "cd7").unwrap();
    assert_close(cd7.upper_um, -46.0, 1e-6, "6cd7 es");
    assert_close(cd7.lower_um, -58.0, 1e-6, "6cd7 ei");

    // 7) Φ160 H7/u6 强过盈（140..160 细分段 u=+190, IT6=25 -> es=+215）
    let fit160 = calculate_fit(160.0, "H7", "u6").unwrap();
    assert_eq!(fit160.fit_type, FitType::Interference);
    assert_close(fit160.shaft.lower_um, 190.0, 1e-6, "160u6 ei");
    assert_close(fit160.shaft.upper_um, 215.0, 1e-6, "160u6 es");

    // 8) Φ40 H7/a11 大间隙（30..40 细分段 a=-310, IT11=160 -> ei=-470）
    let a11 = calculate_zone(40.0, "a11").unwrap();
    assert_close(a11.upper_um, -310.0, 1e-6, "40a11 es");
    assert_close(a11.lower_um, -470.0, 1e-6, "40a11 ei");

    // 9) Φ45 a11（40..50 细分段 a=-320）
    let a11_45 = calculate_zone(45.0, "a11").unwrap();
    assert_close(a11_45.upper_um, -320.0, 1e-6, "45a11 es");

    // 10) CAD 复制格式精确验证
    let res40 = parse_and_evaluate("40H7");
    assert!(res40.copy_actions.iter().any(|a| a.text == "%%c40H7(+0.025/0)"));
    assert!(res40.copy_actions.iter().any(|a| a.text == "40 +0.025/0"));

    let res_fit = parse_and_evaluate("40H7/g6");
    assert!(res_fit.copy_actions.iter().any(|a| a.text == "Ø40H7/g6"));
}

// ===========================================================================
// 2. 公制螺纹 / 底孔 / 沉孔 / 三针测量测试
// ===========================================================================

#[test]
fn test_metric_thread_coarse_and_fine_and_three_wire() {
    let m8 = calculate_metric_thread(8.0, None).unwrap();
    assert!(!m8.is_fine);
    assert_close(m8.pitch_p, 1.25, 1e-6, "M8 pitch");
    assert_close(m8.pitch_d2, 8.0 - 0.64951905 * 1.25, 1e-4, "M8 d2");
    assert_close(m8.minor_d1, 8.0 - 1.08253175 * 1.25, 1e-4, "M8 d1");
    assert_close(m8.tap_drill_cut, 6.8, 1e-6, "M8 cut tap drill");
    assert_close(m8.tap_drill_form, 7.40, 1e-4, "M8 form tap drill");
    assert_eq!(m8.clearance_holes, Some((8.4, 9.0, 10.0)));
    assert_eq!(m8.socket_head_cbore, Some((14.0, 8.6, 6.0)));
    assert_close(m8.wire_best_d0, 0.721688, 1e-4, "M8 best wire");
    assert_close(m8.wire_std_d0, 0.725, 1e-6, "M8 std wire");
    let expected_m = m8.pitch_d2 + 3.0 * 0.725 - 0.8660254 * 1.25;
    assert_close(m8.wire_m_std, expected_m, 1e-4, "M8 M-value");

    let m10_fine = calculate_metric_thread(10.0, Some(1.25)).unwrap();
    assert!(m10_fine.is_fine);
    assert_close(m10_fine.tap_drill_cut, 8.75, 1e-6, "M10x1.25 tap drill");
    assert_close(m10_fine.pitch_d2, 9.1881, 1e-4, "M10x1.25 d2");
}

// ===========================================================================
// 3. 标准件：深沟球轴承、普通平键、弹性挡圈测试
// ===========================================================================

#[test]
fn test_standard_parts_bearing_key_circlip() {
    let b6205 = lookup_bearing("6205-2RS").unwrap();
    assert_eq!(b6205.code, "6205");
    assert_close(b6205.d, 25.0, 1e-6, "6205 d");
    assert_close(b6205.outer_d, 52.0, 1e-6, "6205 D");
    assert_close(b6205.width_b, 15.0, 1e-6, "6205 B");

    let b608 = lookup_bearing("608").unwrap();
    assert_close(b608.d, 8.0, 1e-6, "608 d");
    assert_close(b608.outer_d, 22.0, 1e-6, "608 D");
    assert_close(b608.width_b, 7.0, 1e-6, "608 B");

    let bore25 = lookup_bearings_by_bore(25.0);
    assert!(bore25.iter().any(|b| b.code == "6005"));
    assert!(bore25.iter().any(|b| b.code == "6205"));
    assert!(bore25.iter().any(|b| b.code == "6305"));

    let key40 = lookup_parallel_key(40.0).unwrap();
    assert_close(key40.b, 12.0, 1e-6, "key40 b");
    assert_close(key40.h, 8.0, 1e-6, "key40 h");
    assert_close(key40.t1, 5.0, 1e-6, "key40 t1");
    assert_close(key40.t2, 3.3, 1e-6, "key40 t2");

    let sc25 = lookup_shaft_circlip(25.0).unwrap();
    assert_close(sc25.s, 1.2, 1e-6, "shaft circlip 25 s");
    assert_close(sc25.groove_d, 23.9, 1e-6, "shaft circlip 25 d2");

    let bc25 = lookup_bore_circlip(25.0).unwrap();
    assert_close(bc25.s, 1.2, 1e-6, "bore circlip 25 s");
    assert_close(bc25.groove_d, 26.2, 1e-6, "bore circlip 25 D2");
}

// ===========================================================================
// 4. 材料与型材重量速算测试
// ===========================================================================

#[test]
fn test_material_profile_weights() {
    let ss304 = find_material("304").unwrap();
    // 120 * 50 * 3 mm = 18 cm³ * 7.93 g/cm³ = 142.74 g = 0.14274 kg
    let plate = calculate_profile_weight(ss304, ProfileShape::Plate, &[120.0, 50.0, 3.0]).unwrap();
    assert_close(plate.volume_cm3, 18.0, 1e-6, "304 plate vol");
    assert_close(plate.weight_g, 142.74, 1e-3, "304 plate g");
    assert_close(plate.weight_kg, 0.14274, 1e-5, "304 plate kg");

    // 45钢 圆棒 Ø30 * 200 mm
    let s45 = find_material("45").unwrap();
    let rod = calculate_profile_weight(s45, ProfileShape::RoundBar, &[30.0, 200.0]).unwrap();
    let exp_vol = std::f64::consts::PI * 15.0 * 15.0 * 200.0 / 1000.0;
    assert_close(rod.volume_cm3, exp_vol, 1e-4, "45 rod vol");
    assert_close(rod.weight_kg, exp_vol * 7.85 / 1000.0, 1e-5, "45 rod kg");

    // 304 圆管 OD50 * t3 * L1000
    let tube = calculate_profile_weight(ss304, ProfileShape::RoundTube, &[50.0, 3.0, 1000.0]).unwrap();
    let area = std::f64::consts::PI * (50.0_f64.powi(2) - 44.0_f64.powi(2)) / 4.0;
    assert_close(tube.weight_kg, area * 7.93 / 1000.0, 1e-4, "304 tube kg");
    assert_close(tube.weight_kg, tube.weight_per_meter_kg, 1e-6, "1m tube == kg/m");

    // Q235 方管 40*40*2*6000
    let q235 = find_material("Q235").unwrap();
    let rect = calculate_profile_weight(q235, ProfileShape::RectTube, &[40.0, 40.0, 2.0, 6000.0]).unwrap();
    let rect_area = 40.0 * 40.0 - 36.0 * 36.0; // 304 mm²
    assert_close(rect.cross_section_mm2, rect_area, 1e-6, "Q235 rect area");
    assert_close(rect.weight_per_meter_kg, 304.0 * 7.85 / 1000.0, 1e-5, "Q235 rect kg/m");
    assert_close(rect.weight_kg, rect.weight_per_meter_kg * 6.0, 1e-5, "Q235 rect 6m kg");
}

// ===========================================================================
// 5. 切削参数、单位换算、粗糙度与数学表达式测试
// ===========================================================================

#[test]
fn test_cutting_units_roughness_and_math() {
    let cut = calculate_cutting(CuttingInput {
        diameter_mm: 10.0,
        vc_m_min: 120.0,
        fz_mm: 0.05,
        flutes_z: 4,
        ap_mm: Some(2.0),
        ae_mm: Some(5.0),
    })
    .unwrap();
    assert_close(cut.rpm, 1000.0 * 120.0 / (std::f64::consts::PI * 10.0), 1e-3, "rpm");
    assert_close(cut.feed_rate_mm_min, cut.rpm * 0.2, 1e-3, "Vf");
    assert_close(cut.mrr_cm3_min.unwrap(), 2.0 * 5.0 * cut.feed_rate_mm_min / 1000.0, 1e-3, "MRR");

    let len = convert_units(12.5, "mm", "in").unwrap();
    assert_close(len.output_value, 12.5 / 25.4, 1e-6, "12.5mm to in");

    let trq = convert_units(250.0, "Nm", "kgfm").unwrap();
    assert_close(trq.output_value, 250.0 / 9.80665, 1e-4, "250Nm to kgfm");

    let pres = convert_units(10.0, "MPa", "psi").unwrap();
    assert_close(pres.output_value, 10.0 / 0.006894757293168, 1e-2, "10MPa to psi");

    let si = convert_units(5.0, "丝", "mm").unwrap();
    assert_close(si.output_value, 0.05, 1e-6, "5丝 to mm");

    let (ra, exact) = lookup_roughness_by_ra(1.6).unwrap();
    assert!(exact);
    assert_close(ra.rz_approx_um, 6.3, 1e-6, "Ra 1.6 -> Rz 6.3");

    let (v1, deg1) = evaluate_math_expr("sin(30)*50").unwrap();
    assert!(deg1);
    assert_close(v1, 25.0, 1e-6, "sin(30)*50");

    let (v2, _) = evaluate_math_expr("pi*40").unwrap();
    assert_close(v2, std::f64::consts::PI * 40.0, 1e-6, "pi*40");
}

// ===========================================================================
// 6. 统一 Spotlight 解析器全场景端到端测试
// ===========================================================================

#[test]
fn test_spotlight_parser_all_queries_and_examples() {
    let cases = [
        ("40H7/g6", SpecCategory::Tolerance, true),
        ("Φ25 g6", SpecCategory::Tolerance, true),
        ("40 H7/k6", SpecCategory::Tolerance, true),
        ("50H7/s6", SpecCategory::Tolerance, true),
        ("100JS7", SpecCategory::Tolerance, true),
        ("未注 80", SpecCategory::Tolerance, false),
        ("M8", SpecCategory::Thread, false),
        ("M10x1.25", SpecCategory::Thread, false),
        ("6205", SpecCategory::StandardPart, false),
        ("轴承 d25", SpecCategory::StandardPart, false),
        ("键 40", SpecCategory::StandardPart, false),
        ("挡圈 25", SpecCategory::StandardPart, false),
        ("304 120*50*3", SpecCategory::Material, false),
        ("45 圆棒 30*200", SpecCategory::Material, false),
        ("304 管 50*3*1000", SpecCategory::Material, false),
        ("Q235 方管 40*40*2*6000", SpecCategory::Material, false),
        ("切削 d10 vc120 fz0.05 z4", SpecCategory::Machining, false),
        ("12.5mm to in", SpecCategory::Machining, false),
        ("250Nm to kgfm", SpecCategory::Machining, false),
        ("10MPa to psi", SpecCategory::Machining, false),
        ("Ra 1.6", SpecCategory::Machining, false),
        ("sin(30)*50", SpecCategory::Machining, false),
    ];

    for (q, expected_cat, expect_diagram) in cases {
        let res = parse_and_evaluate(q);
        assert!(
            !res.is_fallback,
            "query '{}' should not fallback: {:?}",
            q, res.title
        );
        assert_eq!(res.category, expected_cat, "query '{}' category mismatch", q);
        assert!(
            !res.copy_actions.is_empty(),
            "query '{}' should provide copy actions",
            q
        );
        assert_eq!(
            res.diagram.is_some(),
            expect_diagram,
            "query '{}' diagram presence mismatch",
            q
        );
    }

    // 所有空输入快捷示例胶囊都应能成功解析
    for sug in quick_example_suggestions() {
        let res = parse_and_evaluate(&sug.query);
        assert!(!res.is_fallback, "quick example '{}' failed", sug.query);
    }
}
