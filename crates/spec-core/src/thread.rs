//! GB/T 196 / ISO 68-1 公制普通螺纹、攻丝底孔、光孔过孔、沉头孔与三针测量引擎。

use serde::{Deserialize, Serialize};

/// 粗牙标准规格表条目
#[derive(Debug, Clone, Copy)]
pub struct CoarseThreadSpec {
    pub nominal_d: f64,
    pub coarse_pitch: f64,
    /// 推荐常用细牙螺距
    pub fine_pitches: &'static [f64],
    /// 切削攻丝推荐底孔（mm，钢件/通用）
    pub tap_drill_cut: f64,
    /// GB/T 5277 光孔过孔（精级, 中级, 粗级）mm
    pub clearance_holes: Option<(f64, f64, f64)>,
    /// GB/T 70.1 / GB/T 152.2 内六角圆柱头沉孔（沉孔径 D_cb, 沉孔深 H_cb, 内六角对边 S）mm
    pub socket_head_cbore: Option<(f64, f64, f64)>,
}

pub const COARSE_THREADS: &[CoarseThreadSpec] = &[
    CoarseThreadSpec {
        nominal_d: 1.6,
        coarse_pitch: 0.35,
        fine_pitches: &[0.2],
        tap_drill_cut: 1.25,
        clearance_holes: Some((1.7, 1.8, 2.0)),
        socket_head_cbore: Some((3.5, 1.8, 1.5)),
    },
    CoarseThreadSpec {
        nominal_d: 2.0,
        coarse_pitch: 0.4,
        fine_pitches: &[0.25],
        tap_drill_cut: 1.6,
        clearance_holes: Some((2.2, 2.4, 2.6)),
        socket_head_cbore: Some((4.4, 2.3, 1.5)),
    },
    CoarseThreadSpec {
        nominal_d: 2.5,
        coarse_pitch: 0.45,
        fine_pitches: &[0.35],
        tap_drill_cut: 2.05,
        clearance_holes: Some((2.7, 2.9, 3.1)),
        socket_head_cbore: Some((5.4, 2.8, 2.0)),
    },
    CoarseThreadSpec {
        nominal_d: 3.0,
        coarse_pitch: 0.5,
        fine_pitches: &[0.35],
        tap_drill_cut: 2.5,
        clearance_holes: Some((3.2, 3.4, 3.6)),
        socket_head_cbore: Some((6.0, 3.4, 2.5)),
    },
    CoarseThreadSpec {
        nominal_d: 3.5,
        coarse_pitch: 0.6,
        fine_pitches: &[0.35],
        tap_drill_cut: 2.9,
        clearance_holes: Some((3.7, 3.9, 4.2)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 4.0,
        coarse_pitch: 0.7,
        fine_pitches: &[0.5],
        tap_drill_cut: 3.3,
        clearance_holes: Some((4.3, 4.5, 4.8)),
        socket_head_cbore: Some((8.0, 4.4, 3.0)),
    },
    CoarseThreadSpec {
        nominal_d: 5.0,
        coarse_pitch: 0.8,
        fine_pitches: &[0.5],
        tap_drill_cut: 4.2,
        clearance_holes: Some((5.3, 5.5, 5.8)),
        socket_head_cbore: Some((9.5, 5.4, 4.0)),
    },
    CoarseThreadSpec {
        nominal_d: 6.0,
        coarse_pitch: 1.0,
        fine_pitches: &[0.75, 0.5],
        tap_drill_cut: 5.0,
        clearance_holes: Some((6.4, 6.6, 7.0)),
        socket_head_cbore: Some((11.0, 6.4, 5.0)),
    },
    CoarseThreadSpec {
        nominal_d: 8.0,
        coarse_pitch: 1.25,
        fine_pitches: &[1.0, 0.75],
        tap_drill_cut: 6.8,
        clearance_holes: Some((8.4, 9.0, 10.0)),
        socket_head_cbore: Some((14.0, 8.6, 6.0)),
    },
    CoarseThreadSpec {
        nominal_d: 10.0,
        coarse_pitch: 1.5,
        fine_pitches: &[1.25, 1.0, 0.75],
        tap_drill_cut: 8.5,
        clearance_holes: Some((10.5, 11.0, 12.0)),
        socket_head_cbore: Some((17.5, 10.6, 8.0)),
    },
    CoarseThreadSpec {
        nominal_d: 12.0,
        coarse_pitch: 1.75,
        fine_pitches: &[1.5, 1.25, 1.0],
        tap_drill_cut: 10.2,
        clearance_holes: Some((13.0, 13.5, 14.5)),
        socket_head_cbore: Some((20.0, 12.6, 10.0)),
    },
    CoarseThreadSpec {
        nominal_d: 14.0,
        coarse_pitch: 2.0,
        fine_pitches: &[1.5, 1.25, 1.0],
        tap_drill_cut: 12.0,
        clearance_holes: Some((15.0, 15.5, 16.5)),
        socket_head_cbore: Some((23.0, 14.6, 12.0)),
    },
    CoarseThreadSpec {
        nominal_d: 16.0,
        coarse_pitch: 2.0,
        fine_pitches: &[1.5, 1.0],
        tap_drill_cut: 14.0,
        clearance_holes: Some((17.0, 17.5, 18.5)),
        socket_head_cbore: Some((26.0, 16.6, 14.0)),
    },
    CoarseThreadSpec {
        nominal_d: 18.0,
        coarse_pitch: 2.5,
        fine_pitches: &[2.0, 1.5, 1.0],
        tap_drill_cut: 15.5,
        clearance_holes: Some((19.0, 20.0, 21.0)),
        socket_head_cbore: Some((29.0, 18.6, 14.0)),
    },
    CoarseThreadSpec {
        nominal_d: 20.0,
        coarse_pitch: 2.5,
        fine_pitches: &[2.0, 1.5, 1.0],
        tap_drill_cut: 17.5,
        clearance_holes: Some((21.0, 22.0, 24.0)),
        socket_head_cbore: Some((33.0, 20.6, 17.0)),
    },
    CoarseThreadSpec {
        nominal_d: 22.0,
        coarse_pitch: 2.5,
        fine_pitches: &[2.0, 1.5, 1.0],
        tap_drill_cut: 19.5,
        clearance_holes: Some((23.0, 24.0, 26.0)),
        socket_head_cbore: Some((36.0, 22.6, 17.0)),
    },
    CoarseThreadSpec {
        nominal_d: 24.0,
        coarse_pitch: 3.0,
        fine_pitches: &[2.0, 1.5],
        tap_drill_cut: 21.0,
        clearance_holes: Some((25.0, 26.0, 28.0)),
        socket_head_cbore: Some((39.0, 24.6, 19.0)),
    },
    CoarseThreadSpec {
        nominal_d: 27.0,
        coarse_pitch: 3.0,
        fine_pitches: &[2.0, 1.5],
        tap_drill_cut: 24.0,
        clearance_holes: Some((28.0, 30.0, 32.0)),
        socket_head_cbore: Some((43.0, 27.6, 19.0)),
    },
    CoarseThreadSpec {
        nominal_d: 30.0,
        coarse_pitch: 3.5,
        fine_pitches: &[2.0, 1.5],
        tap_drill_cut: 26.5,
        clearance_holes: Some((31.0, 33.0, 35.0)),
        socket_head_cbore: Some((48.0, 30.6, 22.0)),
    },
    CoarseThreadSpec {
        nominal_d: 33.0,
        coarse_pitch: 3.5,
        fine_pitches: &[2.0, 1.5],
        tap_drill_cut: 29.5,
        clearance_holes: Some((34.0, 36.0, 38.0)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 36.0,
        coarse_pitch: 4.0,
        fine_pitches: &[3.0, 2.0, 1.5],
        tap_drill_cut: 32.0,
        clearance_holes: Some((37.0, 39.0, 42.0)),
        socket_head_cbore: Some((57.0, 36.6, 27.0)),
    },
    CoarseThreadSpec {
        nominal_d: 39.0,
        coarse_pitch: 4.0,
        fine_pitches: &[3.0, 2.0, 1.5],
        tap_drill_cut: 35.0,
        clearance_holes: Some((40.0, 42.0, 45.0)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 42.0,
        coarse_pitch: 4.5,
        fine_pitches: &[3.0, 2.0, 1.5],
        tap_drill_cut: 37.5,
        clearance_holes: Some((43.0, 45.0, 48.0)),
        socket_head_cbore: Some((66.0, 42.6, 32.0)),
    },
    CoarseThreadSpec {
        nominal_d: 45.0,
        coarse_pitch: 4.5,
        fine_pitches: &[3.0, 2.0, 1.5],
        tap_drill_cut: 40.5,
        clearance_holes: Some((46.0, 48.0, 52.0)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 48.0,
        coarse_pitch: 5.0,
        fine_pitches: &[3.0, 2.0, 1.5],
        tap_drill_cut: 43.0,
        clearance_holes: Some((50.0, 52.0, 56.0)),
        socket_head_cbore: Some((75.0, 48.6, 36.0)),
    },
    CoarseThreadSpec {
        nominal_d: 52.0,
        coarse_pitch: 5.0,
        fine_pitches: &[3.0, 2.0, 1.5],
        tap_drill_cut: 47.0,
        clearance_holes: Some((54.0, 56.0, 62.0)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 56.0,
        coarse_pitch: 5.5,
        fine_pitches: &[4.0, 3.0, 2.0],
        tap_drill_cut: 50.5,
        clearance_holes: Some((58.0, 62.0, 66.0)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 60.0,
        coarse_pitch: 5.5,
        fine_pitches: &[4.0, 3.0, 2.0],
        tap_drill_cut: 54.5,
        clearance_holes: Some((62.0, 66.0, 70.0)),
        socket_head_cbore: None,
    },
    CoarseThreadSpec {
        nominal_d: 64.0,
        coarse_pitch: 6.0,
        fine_pitches: &[4.0, 3.0, 2.0],
        tap_drill_cut: 58.0,
        clearance_holes: Some((66.0, 70.0, 74.0)),
        socket_head_cbore: None,
    },
];

/// 标准三针量针公称直径系列（mm）
const STANDARD_WIRES_MM: &[f64] = &[
    0.17, 0.20, 0.22, 0.25, 0.29, 0.335, 0.39, 0.455, 0.53, 0.62, 0.725, 0.895, 1.01, 1.155,
    1.35, 1.55, 1.65, 2.05, 2.35, 2.55, 2.95, 3.20, 3.65, 4.10, 4.65, 5.25,
];

/// 公制螺纹完整计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricThreadResult {
    pub designation: String,
    pub is_fine: bool,
    pub major_d: f64,
    pub pitch_p: f64,
    /// 原始三角形高度 H = 0.8660254 * P
    pub triangle_h: f64,
    /// 中径 d2 = D - 0.649519 * P
    pub pitch_d2: f64,
    /// 小径 d1 = D - 1.082532 * P
    pub minor_d1: f64,
    /// 牙型削平高度 h3 = 0.613435 * P（外螺纹牙高）
    pub thread_depth_ext: f64,
    /// 切削攻丝底孔推荐（mm）
    pub tap_drill_cut: f64,
    /// 挤压攻丝底孔推荐（mm，中值 D - 0.48*P）
    pub tap_drill_form: f64,
    pub tap_drill_form_min: f64,
    pub tap_drill_form_max: f64,
    /// 光孔过孔（精/中/粗级）
    pub clearance_holes: Option<(f64, f64, f64)>,
    /// 内六角沉头孔（沉孔径, 沉孔深, 扳手对边）
    pub socket_head_cbore: Option<(f64, f64, f64)>,
    /// 三针理论最佳针径 d0 = 0.577350 * P
    pub wire_best_d0: f64,
    /// 推荐标准三针直径（mm）
    pub wire_std_d0: f64,
    /// 最佳针径对应理论中径 M 值
    pub wire_m_best: f64,
    /// 推荐标准针径对应理论中径 M 值
    pub wire_m_std: f64,
    /// 该规格常用细牙螺距列表
    pub related_fine_pitches: Vec<f64>,
}

/// 根据标准三针系列选出距离最佳针径最近且位于安全接触区 `[0.505*P, 1.010*P]` 内的标准针径
fn pick_standard_wire(pitch_p: f64, best_d0: f64) -> f64 {
    let min_ok = 0.505 * pitch_p;
    let max_ok = 1.010 * pitch_p;
    let mut best_cand = None;
    let mut best_diff = f64::INFINITY;
    for &w in STANDARD_WIRES_MM {
        if w >= min_ok && w <= max_ok {
            let diff = (w - best_d0).abs();
            if diff < best_diff {
                best_diff = diff;
                best_cand = Some(w);
            }
        }
    }
    best_cand.unwrap_or_else(|| (best_d0 * 200.0).round() / 200.0)
}

/// 计算公制螺纹全部几何、底孔、过孔与三针测量参数
/// - `pitch_opt`: 为 `None` 时查粗牙标准表；为 `Some(p)` 时按指定螺距计算（粗/细牙均可）
pub fn calculate_metric_thread(
    nominal_d: f64,
    pitch_opt: Option<f64>,
) -> Result<MetricThreadResult, String> {
    if !nominal_d.is_finite() || nominal_d < 1.0 || nominal_d > 300.0 {
        return Err(format!("公制螺纹公称直径 {} mm 超出有效范围 (1 ~ 300 mm)", nominal_d));
    }

    let coarse_spec = COARSE_THREADS
        .iter()
        .find(|s| (s.nominal_d - nominal_d).abs() < 1e-6);

    let (pitch_p, is_fine) = match pitch_opt {
        Some(p) => {
            if !p.is_finite() || p <= 0.1 || p >= nominal_d * 0.6 {
                return Err(format!("螺距 {} mm 对 M{} 不合理", p, format_dim(nominal_d)));
            }
            let fine = coarse_spec
                .map(|c| (c.coarse_pitch - p).abs() > 1e-6)
                .unwrap_or(true);
            (p, fine)
        }
        None => {
            let c = coarse_spec.ok_or_else(|| {
                format!(
                    "未找到 M{} 的粗牙标准螺距，请使用细牙格式指定螺距，例如 M{}x1.5",
                    format_dim(nominal_d),
                    format_dim(nominal_d)
                )
            })?;
            (c.coarse_pitch, false)
        }
    };

    // ISO 68-1 精确三角关系：H = sqrt(3)/2 * P
    const SQRT3_OVER_2: f64 = 0.866_025_403_784_438_6;
    let triangle_h = SQRT3_OVER_2 * pitch_p;
    let pitch_d2 = nominal_d - 0.75 * triangle_h; // D - 0.64951905 * P
    let minor_d1 = nominal_d - 1.25 * triangle_h; // D - 1.08253175 * P
    let thread_depth_ext = 0.613_434_66 * pitch_p;

    let tap_drill_cut = if !is_fine {
        coarse_spec
            .map(|c| c.tap_drill_cut)
            .unwrap_or_else(|| ((nominal_d - pitch_p) * 10.0).round() / 10.0)
    } else {
        // 细牙切削底孔通用推荐 D - P（圆整至 0.05 mm，兼顾 75% 牙高）
        ((nominal_d - pitch_p) * 20.0).round() / 20.0
    };

    // 挤压攻丝底孔：D - 0.48*P（范围 D - 0.50*P ~ D - 0.45*P）
    let tap_drill_form = nominal_d - 0.48 * pitch_p;
    let tap_drill_form_min = nominal_d - 0.50 * pitch_p;
    let tap_drill_form_max = nominal_d - 0.45 * pitch_p;

    // 三针测量（60° 公制螺纹）：最佳针径 d0 = P / (2*cos30°) = 0.57735027 * P
    // M = d2 + 3*d0 - 0.8660254*P
    let wire_best_d0 = 0.577_350_269_189_625_7 * pitch_p;
    let wire_std_d0 = pick_standard_wire(pitch_p, wire_best_d0);
    let wire_m_best = pitch_d2 + 3.0 * wire_best_d0 - triangle_h;
    let wire_m_std = pitch_d2 + 3.0 * wire_std_d0 - triangle_h;

    let designation = if is_fine {
        format!("M{}×{}", format_dim(nominal_d), format_dim(pitch_p))
    } else {
        format!("M{} (粗牙 P={})", format_dim(nominal_d), format_dim(pitch_p))
    };

    Ok(MetricThreadResult {
        designation,
        is_fine,
        major_d: nominal_d,
        pitch_p,
        triangle_h,
        pitch_d2,
        minor_d1,
        thread_depth_ext,
        tap_drill_cut,
        tap_drill_form,
        tap_drill_form_min,
        tap_drill_form_max,
        clearance_holes: coarse_spec.and_then(|c| c.clearance_holes),
        socket_head_cbore: coarse_spec.and_then(|c| c.socket_head_cbore),
        wire_best_d0,
        wire_std_d0,
        wire_m_best,
        wire_m_std,
        related_fine_pitches: coarse_spec
            .map(|c| c.fine_pitches.to_vec())
            .unwrap_or_default(),
    })
}

fn format_dim(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v)
    } else {
        let s = format!("{:.3}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
