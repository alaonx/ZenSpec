//! 常用机械标准件速查数据库：
//! 1. 深沟球轴承（GB/T 276 / ISO 15：608、6000..6020、6200..6220、6300..6316 及微型常用号）
//! 2. 普通平键与键槽（GB/T 1096-2003 / GB/T 1095-2003）
//! 3. 孔用弹性挡圈（GB/T 893）与轴用弹性挡圈（GB/T 894）

use serde::{Deserialize, Serialize};

// ===========================================================================
// 1. 深沟球轴承（GB/T 276 / ISO 15）
// ===========================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DeepGrooveBearing {
    pub code: &'static str,
    /// 内径 d (mm)
    pub d: f64,
    /// 外径 D (mm)
    pub outer_d: f64,
    /// 宽度 B (mm)
    pub width_b: f64,
    /// 最小安装倒角 r_min (mm)
    pub r_min: f64,
    /// 基本额定动载荷 Cr (kN)
    pub cr_kn: f64,
    /// 基本额定静载荷 C0r (kN)
    pub c0r_kn: f64,
}

impl DeepGrooveBearing {
    /// 推荐轴肩定位直径 da（min）
    pub fn shaft_shoulder_min(&self) -> f64 {
        let step = ((self.outer_d - self.d) * 0.14).clamp(1.2, 7.5);
        ((self.d + step) * 2.0).round() / 2.0
    }

    /// 推荐轴承座孔肩定位直径 Da（max）
    pub fn housing_shoulder_max(&self) -> f64 {
        let step = ((self.outer_d - self.d) * 0.14).clamp(1.2, 7.5);
        ((self.outer_d - step) * 2.0).round() / 2.0
    }
}

pub const BEARINGS: &[DeepGrooveBearing] = &[
    // 微型常用 60x / 62x
    DeepGrooveBearing { code: "604", d: 4.0, outer_d: 12.0, width_b: 4.0, r_min: 0.2, cr_kn: 0.96, c0r_kn: 0.35 },
    DeepGrooveBearing { code: "605", d: 5.0, outer_d: 14.0, width_b: 5.0, r_min: 0.2, cr_kn: 1.33, c0r_kn: 0.50 },
    DeepGrooveBearing { code: "606", d: 6.0, outer_d: 17.0, width_b: 6.0, r_min: 0.3, cr_kn: 2.26, c0r_kn: 0.84 },
    DeepGrooveBearing { code: "607", d: 7.0, outer_d: 19.0, width_b: 6.0, r_min: 0.3, cr_kn: 2.34, c0r_kn: 0.95 },
    DeepGrooveBearing { code: "608", d: 8.0, outer_d: 22.0, width_b: 7.0, r_min: 0.3, cr_kn: 3.45, c0r_kn: 1.37 },
    DeepGrooveBearing { code: "609", d: 9.0, outer_d: 24.0, width_b: 7.0, r_min: 0.3, cr_kn: 3.90, c0r_kn: 1.66 },
    DeepGrooveBearing { code: "623", d: 3.0, outer_d: 10.0, width_b: 4.0, r_min: 0.15, cr_kn: 0.54, c0r_kn: 0.18 },
    DeepGrooveBearing { code: "624", d: 4.0, outer_d: 13.0, width_b: 5.0, r_min: 0.2, cr_kn: 1.30, c0r_kn: 0.49 },
    DeepGrooveBearing { code: "625", d: 5.0, outer_d: 16.0, width_b: 5.0, r_min: 0.3, cr_kn: 1.73, c0r_kn: 0.67 },
    DeepGrooveBearing { code: "626", d: 6.0, outer_d: 19.0, width_b: 6.0, r_min: 0.3, cr_kn: 2.34, c0r_kn: 0.95 },
    DeepGrooveBearing { code: "627", d: 7.0, outer_d: 22.0, width_b: 7.0, r_min: 0.3, cr_kn: 3.45, c0r_kn: 1.37 },
    DeepGrooveBearing { code: "628", d: 8.0, outer_d: 24.0, width_b: 8.0, r_min: 0.3, cr_kn: 3.90, c0r_kn: 1.66 },
    DeepGrooveBearing { code: "629", d: 9.0, outer_d: 26.0, width_b: 8.0, r_min: 0.3, cr_kn: 4.75, c0r_kn: 1.96 },

    // 6000 系列（特轻系列 6000..6020）
    DeepGrooveBearing { code: "6000", d: 10.0, outer_d: 26.0, width_b: 8.0, r_min: 0.3, cr_kn: 4.75, c0r_kn: 1.96 },
    DeepGrooveBearing { code: "6001", d: 12.0, outer_d: 28.0, width_b: 8.0, r_min: 0.3, cr_kn: 5.40, c0r_kn: 2.36 },
    DeepGrooveBearing { code: "6002", d: 15.0, outer_d: 32.0, width_b: 9.0, r_min: 0.3, cr_kn: 5.85, c0r_kn: 2.85 },
    DeepGrooveBearing { code: "6003", d: 17.0, outer_d: 35.0, width_b: 10.0, r_min: 0.3, cr_kn: 6.37, c0r_kn: 3.25 },
    DeepGrooveBearing { code: "6004", d: 20.0, outer_d: 42.0, width_b: 12.0, r_min: 0.6, cr_kn: 9.95, c0r_kn: 5.00 },
    DeepGrooveBearing { code: "6005", d: 25.0, outer_d: 47.0, width_b: 12.0, r_min: 0.6, cr_kn: 11.9, c0r_kn: 6.55 },
    DeepGrooveBearing { code: "6006", d: 30.0, outer_d: 55.0, width_b: 13.0, r_min: 1.0, cr_kn: 13.8, c0r_kn: 8.30 },
    DeepGrooveBearing { code: "6007", d: 35.0, outer_d: 62.0, width_b: 14.0, r_min: 1.0, cr_kn: 16.8, c0r_kn: 10.2 },
    DeepGrooveBearing { code: "6008", d: 40.0, outer_d: 68.0, width_b: 15.0, r_min: 1.0, cr_kn: 17.8, c0r_kn: 11.0 },
    DeepGrooveBearing { code: "6009", d: 45.0, outer_d: 75.0, width_b: 16.0, r_min: 1.0, cr_kn: 22.1, c0r_kn: 14.6 },
    DeepGrooveBearing { code: "6010", d: 50.0, outer_d: 80.0, width_b: 16.0, r_min: 1.0, cr_kn: 22.9, c0r_kn: 16.0 },
    DeepGrooveBearing { code: "6011", d: 55.0, outer_d: 90.0, width_b: 18.0, r_min: 1.1, cr_kn: 29.6, c0r_kn: 21.2 },
    DeepGrooveBearing { code: "6012", d: 60.0, outer_d: 95.0, width_b: 18.0, r_min: 1.1, cr_kn: 30.7, c0r_kn: 23.2 },
    DeepGrooveBearing { code: "6013", d: 65.0, outer_d: 100.0, width_b: 18.0, r_min: 1.1, cr_kn: 31.9, c0r_kn: 25.0 },
    DeepGrooveBearing { code: "6014", d: 70.0, outer_d: 110.0, width_b: 20.0, r_min: 1.1, cr_kn: 39.7, c0r_kn: 31.0 },
    DeepGrooveBearing { code: "6015", d: 75.0, outer_d: 115.0, width_b: 20.0, r_min: 1.1, cr_kn: 41.6, c0r_kn: 33.5 },
    DeepGrooveBearing { code: "6016", d: 80.0, outer_d: 125.0, width_b: 22.0, r_min: 1.1, cr_kn: 49.4, c0r_kn: 40.0 },
    DeepGrooveBearing { code: "6017", d: 85.0, outer_d: 130.0, width_b: 22.0, r_min: 1.1, cr_kn: 52.0, c0r_kn: 43.0 },
    DeepGrooveBearing { code: "6018", d: 90.0, outer_d: 140.0, width_b: 24.0, r_min: 1.5, cr_kn: 60.5, c0r_kn: 50.0 },
    DeepGrooveBearing { code: "6019", d: 95.0, outer_d: 145.0, width_b: 24.0, r_min: 1.5, cr_kn: 63.7, c0r_kn: 54.0 },
    DeepGrooveBearing { code: "6020", d: 100.0, outer_d: 150.0, width_b: 24.0, r_min: 1.5, cr_kn: 63.7, c0r_kn: 54.0 },

    // 6200 系列（轻系列 6200..6220）
    DeepGrooveBearing { code: "6200", d: 10.0, outer_d: 30.0, width_b: 9.0, r_min: 0.6, cr_kn: 5.40, c0r_kn: 2.36 },
    DeepGrooveBearing { code: "6201", d: 12.0, outer_d: 32.0, width_b: 10.0, r_min: 0.6, cr_kn: 7.28, c0r_kn: 3.10 },
    DeepGrooveBearing { code: "6202", d: 15.0, outer_d: 35.0, width_b: 11.0, r_min: 0.6, cr_kn: 8.06, c0r_kn: 3.75 },
    DeepGrooveBearing { code: "6203", d: 17.0, outer_d: 40.0, width_b: 12.0, r_min: 0.6, cr_kn: 9.95, c0r_kn: 4.75 },
    DeepGrooveBearing { code: "6204", d: 20.0, outer_d: 47.0, width_b: 14.0, r_min: 1.0, cr_kn: 13.5, c0r_kn: 6.55 },
    DeepGrooveBearing { code: "6205", d: 25.0, outer_d: 52.0, width_b: 15.0, r_min: 1.0, cr_kn: 14.8, c0r_kn: 7.80 },
    DeepGrooveBearing { code: "6206", d: 30.0, outer_d: 62.0, width_b: 16.0, r_min: 1.0, cr_kn: 20.3, c0r_kn: 11.2 },
    DeepGrooveBearing { code: "6207", d: 35.0, outer_d: 72.0, width_b: 17.0, r_min: 1.1, cr_kn: 27.0, c0r_kn: 15.3 },
    DeepGrooveBearing { code: "6208", d: 40.0, outer_d: 80.0, width_b: 18.0, r_min: 1.1, cr_kn: 30.7, c0r_kn: 19.0 },
    DeepGrooveBearing { code: "6209", d: 45.0, outer_d: 85.0, width_b: 19.0, r_min: 1.1, cr_kn: 35.1, c0r_kn: 21.6 },
    DeepGrooveBearing { code: "6210", d: 50.0, outer_d: 90.0, width_b: 20.0, r_min: 1.1, cr_kn: 37.1, c0r_kn: 23.2 },
    DeepGrooveBearing { code: "6211", d: 55.0, outer_d: 100.0, width_b: 21.0, r_min: 1.5, cr_kn: 46.2, c0r_kn: 29.0 },
    DeepGrooveBearing { code: "6212", d: 60.0, outer_d: 110.0, width_b: 22.0, r_min: 1.5, cr_kn: 55.3, c0r_kn: 36.0 },
    DeepGrooveBearing { code: "6213", d: 65.0, outer_d: 120.0, width_b: 23.0, r_min: 1.5, cr_kn: 58.5, c0r_kn: 40.5 },
    DeepGrooveBearing { code: "6214", d: 70.0, outer_d: 125.0, width_b: 24.0, r_min: 1.5, cr_kn: 63.7, c0r_kn: 45.0 },
    DeepGrooveBearing { code: "6215", d: 75.0, outer_d: 130.0, width_b: 25.0, r_min: 1.5, cr_kn: 68.9, c0r_kn: 49.0 },
    DeepGrooveBearing { code: "6216", d: 80.0, outer_d: 140.0, width_b: 26.0, r_min: 2.0, cr_kn: 72.8, c0r_kn: 55.0 },
    DeepGrooveBearing { code: "6217", d: 85.0, outer_d: 150.0, width_b: 28.0, r_min: 2.0, cr_kn: 87.1, c0r_kn: 64.0 },
    DeepGrooveBearing { code: "6218", d: 90.0, outer_d: 160.0, width_b: 30.0, r_min: 2.0, cr_kn: 101.0, c0r_kn: 73.5 },
    DeepGrooveBearing { code: "6219", d: 95.0, outer_d: 170.0, width_b: 32.0, r_min: 2.1, cr_kn: 114.0, c0r_kn: 81.5 },
    DeepGrooveBearing { code: "6220", d: 100.0, outer_d: 180.0, width_b: 34.0, r_min: 2.1, cr_kn: 127.0, c0r_kn: 93.0 },

    // 6300 系列（中系列 6300..6316）
    DeepGrooveBearing { code: "6300", d: 10.0, outer_d: 35.0, width_b: 11.0, r_min: 0.6, cr_kn: 8.52, c0r_kn: 3.40 },
    DeepGrooveBearing { code: "6301", d: 12.0, outer_d: 37.0, width_b: 12.0, r_min: 1.0, cr_kn: 10.1, c0r_kn: 4.15 },
    DeepGrooveBearing { code: "6302", d: 15.0, outer_d: 42.0, width_b: 13.0, r_min: 1.0, cr_kn: 11.9, c0r_kn: 5.40 },
    DeepGrooveBearing { code: "6303", d: 17.0, outer_d: 47.0, width_b: 14.0, r_min: 1.0, cr_kn: 14.3, c0r_kn: 6.55 },
    DeepGrooveBearing { code: "6304", d: 20.0, outer_d: 52.0, width_b: 15.0, r_min: 1.1, cr_kn: 16.8, c0r_kn: 7.80 },
    DeepGrooveBearing { code: "6305", d: 25.0, outer_d: 62.0, width_b: 17.0, r_min: 1.1, cr_kn: 23.4, c0r_kn: 11.6 },
    DeepGrooveBearing { code: "6306", d: 30.0, outer_d: 72.0, width_b: 19.0, r_min: 1.1, cr_kn: 29.6, c0r_kn: 16.0 },
    DeepGrooveBearing { code: "6307", d: 35.0, outer_d: 80.0, width_b: 21.0, r_min: 1.5, cr_kn: 35.1, c0r_kn: 19.0 },
    DeepGrooveBearing { code: "6308", d: 40.0, outer_d: 90.0, width_b: 23.0, r_min: 1.5, cr_kn: 42.3, c0r_kn: 24.0 },
    DeepGrooveBearing { code: "6309", d: 45.0, outer_d: 100.0, width_b: 25.0, r_min: 1.5, cr_kn: 55.3, c0r_kn: 31.5 },
    DeepGrooveBearing { code: "6310", d: 50.0, outer_d: 110.0, width_b: 27.0, r_min: 2.0, cr_kn: 65.0, c0r_kn: 38.0 },
    DeepGrooveBearing { code: "6311", d: 55.0, outer_d: 120.0, width_b: 29.0, r_min: 2.0, cr_kn: 74.1, c0r_kn: 45.0 },
    DeepGrooveBearing { code: "6312", d: 60.0, outer_d: 130.0, width_b: 31.0, r_min: 2.1, cr_kn: 85.2, c0r_kn: 52.0 },
    DeepGrooveBearing { code: "6313", d: 65.0, outer_d: 140.0, width_b: 33.0, r_min: 2.1, cr_kn: 97.5, c0r_kn: 60.0 },
    DeepGrooveBearing { code: "6314", d: 70.0, outer_d: 150.0, width_b: 35.0, r_min: 2.1, cr_kn: 111.0, c0r_kn: 68.0 },
    DeepGrooveBearing { code: "6315", d: 75.0, outer_d: 160.0, width_b: 37.0, r_min: 2.1, cr_kn: 119.0, c0r_kn: 76.5 },
    DeepGrooveBearing { code: "6316", d: 80.0, outer_d: 170.0, width_b: 39.0, r_min: 2.1, cr_kn: 130.0, c0r_kn: 86.5 },
];

pub fn lookup_bearing(code: &str) -> Option<&'static DeepGrooveBearing> {
    let clean = code
        .trim()
        .to_ascii_uppercase()
        .trim_end_matches("-2RS")
        .trim_end_matches("-2Z")
        .trim_end_matches("-ZZ")
        .trim_end_matches("-RS")
        .trim_end_matches("2RS")
        .trim_end_matches("ZZ")
        .to_string();
    BEARINGS.iter().find(|b| b.code == clean)
}

pub fn lookup_bearings_by_bore(bore_d: f64) -> Vec<&'static DeepGrooveBearing> {
    BEARINGS
        .iter()
        .filter(|b| (b.d - bore_d).abs() < 1e-6)
        .collect()
}

// ===========================================================================
// 2. 普通平键与键槽（GB/T 1096-2003 / GB/T 1095-2003）
// ===========================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ParallelKeySpec {
    pub d_min: f64,
    pub d_max: f64,
    /// 键宽 b (mm)
    pub b: f64,
    /// 键高 h (mm)
    pub h: f64,
    /// 轴键槽深 t1 (mm)
    pub t1: f64,
    /// 轴槽深上偏差 (+mm)
    pub t1_tol: f64,
    /// 毂键槽深 t2 (mm)
    pub t2: f64,
    /// 毂槽深上偏差 (+mm)
    pub t2_tol: f64,
    /// 槽底圆角 r_max (mm)
    pub r_max: f64,
}

const PARALLEL_KEYS: &[ParallelKeySpec] = &[
    ParallelKeySpec { d_min: 6.0, d_max: 8.0, b: 2.0, h: 2.0, t1: 1.2, t1_tol: 0.1, t2: 1.0, t2_tol: 0.1, r_max: 0.16 },
    ParallelKeySpec { d_min: 8.0, d_max: 10.0, b: 3.0, h: 3.0, t1: 1.8, t1_tol: 0.1, t2: 1.4, t2_tol: 0.1, r_max: 0.16 },
    ParallelKeySpec { d_min: 10.0, d_max: 12.0, b: 4.0, h: 4.0, t1: 2.5, t1_tol: 0.1, t2: 1.8, t2_tol: 0.1, r_max: 0.16 },
    ParallelKeySpec { d_min: 12.0, d_max: 17.0, b: 5.0, h: 5.0, t1: 3.0, t1_tol: 0.1, t2: 2.3, t2_tol: 0.1, r_max: 0.25 },
    ParallelKeySpec { d_min: 17.0, d_max: 22.0, b: 6.0, h: 6.0, t1: 3.5, t1_tol: 0.1, t2: 2.8, t2_tol: 0.1, r_max: 0.25 },
    ParallelKeySpec { d_min: 22.0, d_max: 30.0, b: 8.0, h: 7.0, t1: 4.0, t1_tol: 0.2, t2: 3.3, t2_tol: 0.2, r_max: 0.25 },
    ParallelKeySpec { d_min: 30.0, d_max: 38.0, b: 10.0, h: 8.0, t1: 5.0, t1_tol: 0.2, t2: 3.3, t2_tol: 0.2, r_max: 0.40 },
    ParallelKeySpec { d_min: 38.0, d_max: 44.0, b: 12.0, h: 8.0, t1: 5.0, t1_tol: 0.2, t2: 3.3, t2_tol: 0.2, r_max: 0.40 },
    ParallelKeySpec { d_min: 44.0, d_max: 50.0, b: 14.0, h: 9.0, t1: 5.5, t1_tol: 0.2, t2: 3.8, t2_tol: 0.2, r_max: 0.40 },
    ParallelKeySpec { d_min: 50.0, d_max: 58.0, b: 16.0, h: 10.0, t1: 6.0, t1_tol: 0.2, t2: 4.3, t2_tol: 0.2, r_max: 0.40 },
    ParallelKeySpec { d_min: 58.0, d_max: 65.0, b: 18.0, h: 11.0, t1: 7.0, t1_tol: 0.2, t2: 4.4, t2_tol: 0.2, r_max: 0.40 },
    ParallelKeySpec { d_min: 65.0, d_max: 75.0, b: 20.0, h: 12.0, t1: 7.5, t1_tol: 0.2, t2: 4.9, t2_tol: 0.2, r_max: 0.60 },
    ParallelKeySpec { d_min: 75.0, d_max: 85.0, b: 22.0, h: 14.0, t1: 9.0, t1_tol: 0.2, t2: 5.4, t2_tol: 0.2, r_max: 0.60 },
    ParallelKeySpec { d_min: 85.0, d_max: 95.0, b: 25.0, h: 14.0, t1: 9.0, t1_tol: 0.2, t2: 5.4, t2_tol: 0.2, r_max: 0.60 },
    ParallelKeySpec { d_min: 95.0, d_max: 110.0, b: 28.0, h: 16.0, t1: 10.0, t1_tol: 0.2, t2: 6.4, t2_tol: 0.2, r_max: 0.60 },
    ParallelKeySpec { d_min: 110.0, d_max: 130.0, b: 32.0, h: 18.0, t1: 11.0, t1_tol: 0.2, t2: 7.4, t2_tol: 0.2, r_max: 0.60 },
    ParallelKeySpec { d_min: 130.0, d_max: 150.0, b: 36.0, h: 20.0, t1: 12.0, t1_tol: 0.3, t2: 8.4, t2_tol: 0.3, r_max: 1.00 },
    ParallelKeySpec { d_min: 150.0, d_max: 170.0, b: 40.0, h: 22.0, t1: 13.0, t1_tol: 0.3, t2: 9.4, t2_tol: 0.3, r_max: 1.00 },
    ParallelKeySpec { d_min: 170.0, d_max: 200.0, b: 45.0, h: 25.0, t1: 15.0, t1_tol: 0.3, t2: 10.4, t2_tol: 0.3, r_max: 1.00 },
    ParallelKeySpec { d_min: 200.0, d_max: 230.0, b: 50.0, h: 28.0, t1: 17.0, t1_tol: 0.3, t2: 11.4, t2_tol: 0.3, r_max: 1.00 },
    ParallelKeySpec { d_min: 230.0, d_max: 260.0, b: 56.0, h: 32.0, t1: 20.0, t1_tol: 0.3, t2: 12.4, t2_tol: 0.3, r_max: 1.60 },
    ParallelKeySpec { d_min: 260.0, d_max: 300.0, b: 63.0, h: 32.0, t1: 20.0, t1_tol: 0.3, t2: 12.4, t2_tol: 0.3, r_max: 1.60 },
    ParallelKeySpec { d_min: 300.0, d_max: 340.0, b: 70.0, h: 36.0, t1: 22.0, t1_tol: 0.3, t2: 14.4, t2_tol: 0.3, r_max: 1.60 },
    ParallelKeySpec { d_min: 340.0, d_max: 380.0, b: 80.0, h: 40.0, t1: 25.0, t1_tol: 0.3, t2: 15.4, t2_tol: 0.3, r_max: 2.50 },
    ParallelKeySpec { d_min: 380.0, d_max: 420.0, b: 90.0, h: 45.0, t1: 28.0, t1_tol: 0.3, t2: 17.4, t2_tol: 0.3, r_max: 2.50 },
    ParallelKeySpec { d_min: 420.0, d_max: 460.0, b: 100.0, h: 50.0, t1: 31.0, t1_tol: 0.3, t2: 19.5, t2_tol: 0.3, r_max: 2.50 },
    ParallelKeySpec { d_min: 460.0, d_max: 500.0, b: 100.0, h: 50.0, t1: 31.0, t1_tol: 0.3, t2: 19.5, t2_tol: 0.3, r_max: 2.50 },
];

pub fn lookup_parallel_key(shaft_d: f64) -> Result<ParallelKeySpec, String> {
    if !shaft_d.is_finite() || shaft_d <= 6.0 || shaft_d > 500.0 {
        return Err(format!(
            "轴径 {} mm 超出 GB/T 1096 普通平键范围 (6 < d <= 500 mm)",
            shaft_d
        ));
    }
    PARALLEL_KEYS
        .iter()
        .copied()
        .find(|k| shaft_d > k.d_min && shaft_d <= k.d_max)
        .ok_or_else(|| format!("未找到轴径 {} mm 对应的平键规格", shaft_d))
}

// ===========================================================================
// 3. 轴用弹性挡圈（GB/T 894）与孔用弹性挡圈（GB/T 893）
// ===========================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CirclipSpec {
    pub nominal: f64,
    /// 挡圈厚度 s (mm)
    pub s: f64,
    /// 沟槽直径 d2（轴用）或 D2（孔用）(mm)
    pub groove_d: f64,
    /// 沟槽直径极限偏差（轴用负值如 -0.21，孔用正值如 +0.21）
    pub groove_d_tol: f64,
    /// 沟槽最小宽度 m_min (mm，公差 H13)
    pub groove_m_min: f64,
    /// 最小沟槽边缘宽 n_min (mm)
    pub edge_n_min: f64,
}

/// 轴用弹性挡圈 GB/T 894（DIN 471）常用规格
const SHAFT_CIRCLIPS: &[CirclipSpec] = &[
    CirclipSpec { nominal: 8.0, s: 0.8, groove_d: 7.6, groove_d_tol: -0.06, groove_m_min: 0.90, edge_n_min: 0.6 },
    CirclipSpec { nominal: 9.0, s: 1.0, groove_d: 8.6, groove_d_tol: -0.06, groove_m_min: 1.10, edge_n_min: 0.6 },
    CirclipSpec { nominal: 10.0, s: 1.0, groove_d: 9.6, groove_d_tol: -0.09, groove_m_min: 1.10, edge_n_min: 0.6 },
    CirclipSpec { nominal: 11.0, s: 1.0, groove_d: 10.5, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 0.8 },
    CirclipSpec { nominal: 12.0, s: 1.0, groove_d: 11.5, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 0.8 },
    CirclipSpec { nominal: 13.0, s: 1.0, groove_d: 12.4, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 0.9 },
    CirclipSpec { nominal: 14.0, s: 1.0, groove_d: 13.4, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 0.9 },
    CirclipSpec { nominal: 15.0, s: 1.0, groove_d: 14.3, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 1.1 },
    CirclipSpec { nominal: 16.0, s: 1.0, groove_d: 15.2, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 1.2 },
    CirclipSpec { nominal: 17.0, s: 1.0, groove_d: 16.2, groove_d_tol: -0.11, groove_m_min: 1.10, edge_n_min: 1.2 },
    CirclipSpec { nominal: 18.0, s: 1.2, groove_d: 17.0, groove_d_tol: -0.11, groove_m_min: 1.30, edge_n_min: 1.5 },
    CirclipSpec { nominal: 19.0, s: 1.2, groove_d: 18.0, groove_d_tol: -0.11, groove_m_min: 1.30, edge_n_min: 1.5 },
    CirclipSpec { nominal: 20.0, s: 1.2, groove_d: 19.0, groove_d_tol: -0.13, groove_m_min: 1.30, edge_n_min: 1.5 },
    CirclipSpec { nominal: 22.0, s: 1.2, groove_d: 21.0, groove_d_tol: -0.13, groove_m_min: 1.30, edge_n_min: 1.5 },
    CirclipSpec { nominal: 24.0, s: 1.2, groove_d: 22.9, groove_d_tol: -0.21, groove_m_min: 1.30, edge_n_min: 1.7 },
    CirclipSpec { nominal: 25.0, s: 1.2, groove_d: 23.9, groove_d_tol: -0.21, groove_m_min: 1.30, edge_n_min: 1.7 },
    CirclipSpec { nominal: 26.0, s: 1.2, groove_d: 24.9, groove_d_tol: -0.21, groove_m_min: 1.30, edge_n_min: 1.7 },
    CirclipSpec { nominal: 28.0, s: 1.5, groove_d: 26.6, groove_d_tol: -0.21, groove_m_min: 1.60, edge_n_min: 2.1 },
    CirclipSpec { nominal: 30.0, s: 1.5, groove_d: 28.6, groove_d_tol: -0.21, groove_m_min: 1.60, edge_n_min: 2.1 },
    CirclipSpec { nominal: 32.0, s: 1.5, groove_d: 30.3, groove_d_tol: -0.25, groove_m_min: 1.60, edge_n_min: 2.6 },
    CirclipSpec { nominal: 34.0, s: 1.5, groove_d: 32.3, groove_d_tol: -0.25, groove_m_min: 1.60, edge_n_min: 2.6 },
    CirclipSpec { nominal: 35.0, s: 1.5, groove_d: 33.0, groove_d_tol: -0.25, groove_m_min: 1.60, edge_n_min: 3.0 },
    CirclipSpec { nominal: 36.0, s: 1.75, groove_d: 34.0, groove_d_tol: -0.25, groove_m_min: 1.85, edge_n_min: 3.0 },
    CirclipSpec { nominal: 38.0, s: 1.75, groove_d: 36.0, groove_d_tol: -0.25, groove_m_min: 1.85, edge_n_min: 3.0 },
    CirclipSpec { nominal: 40.0, s: 1.75, groove_d: 37.5, groove_d_tol: -0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 42.0, s: 1.75, groove_d: 39.5, groove_d_tol: -0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 45.0, s: 1.75, groove_d: 42.5, groove_d_tol: -0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 48.0, s: 1.75, groove_d: 45.5, groove_d_tol: -0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 50.0, s: 2.0, groove_d: 47.0, groove_d_tol: -0.25, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 52.0, s: 2.0, groove_d: 49.0, groove_d_tol: -0.25, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 55.0, s: 2.0, groove_d: 52.0, groove_d_tol: -0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 58.0, s: 2.0, groove_d: 55.0, groove_d_tol: -0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 60.0, s: 2.0, groove_d: 57.0, groove_d_tol: -0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 62.0, s: 2.0, groove_d: 59.0, groove_d_tol: -0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 65.0, s: 2.5, groove_d: 62.0, groove_d_tol: -0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 70.0, s: 2.5, groove_d: 67.0, groove_d_tol: -0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 75.0, s: 2.5, groove_d: 72.0, groove_d_tol: -0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 80.0, s: 2.5, groove_d: 76.5, groove_d_tol: -0.30, groove_m_min: 2.65, edge_n_min: 5.3 },
    CirclipSpec { nominal: 85.0, s: 3.0, groove_d: 81.5, groove_d_tol: -0.35, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 90.0, s: 3.0, groove_d: 86.5, groove_d_tol: -0.35, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 95.0, s: 3.0, groove_d: 91.5, groove_d_tol: -0.35, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 100.0, s: 3.0, groove_d: 96.5, groove_d_tol: -0.35, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 110.0, s: 4.0, groove_d: 106.0, groove_d_tol: -0.54, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 120.0, s: 4.0, groove_d: 116.0, groove_d_tol: -0.54, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 130.0, s: 4.0, groove_d: 126.0, groove_d_tol: -0.63, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 140.0, s: 4.0, groove_d: 136.0, groove_d_tol: -0.63, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 150.0, s: 4.0, groove_d: 145.0, groove_d_tol: -0.63, groove_m_min: 4.15, edge_n_min: 7.5 },
];

/// 孔用弹性挡圈 GB/T 893（DIN 472）常用规格
const BORE_CIRCLIPS: &[CirclipSpec] = &[
    CirclipSpec { nominal: 8.0, s: 0.8, groove_d: 8.4, groove_d_tol: 0.09, groove_m_min: 0.90, edge_n_min: 0.6 },
    CirclipSpec { nominal: 9.0, s: 1.0, groove_d: 9.4, groove_d_tol: 0.09, groove_m_min: 1.10, edge_n_min: 0.6 },
    CirclipSpec { nominal: 10.0, s: 1.0, groove_d: 10.4, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 0.6 },
    CirclipSpec { nominal: 11.0, s: 1.0, groove_d: 11.4, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 0.6 },
    CirclipSpec { nominal: 12.0, s: 1.0, groove_d: 12.5, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 0.8 },
    CirclipSpec { nominal: 14.0, s: 1.0, groove_d: 14.6, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 0.9 },
    CirclipSpec { nominal: 15.0, s: 1.0, groove_d: 15.7, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 1.1 },
    CirclipSpec { nominal: 16.0, s: 1.0, groove_d: 16.8, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 1.2 },
    CirclipSpec { nominal: 17.0, s: 1.0, groove_d: 17.8, groove_d_tol: 0.11, groove_m_min: 1.10, edge_n_min: 1.2 },
    CirclipSpec { nominal: 18.0, s: 1.0, groove_d: 19.0, groove_d_tol: 0.13, groove_m_min: 1.10, edge_n_min: 1.5 },
    CirclipSpec { nominal: 19.0, s: 1.0, groove_d: 20.0, groove_d_tol: 0.13, groove_m_min: 1.10, edge_n_min: 1.5 },
    CirclipSpec { nominal: 20.0, s: 1.0, groove_d: 21.0, groove_d_tol: 0.13, groove_m_min: 1.10, edge_n_min: 1.5 },
    CirclipSpec { nominal: 22.0, s: 1.0, groove_d: 23.0, groove_d_tol: 0.13, groove_m_min: 1.10, edge_n_min: 1.5 },
    CirclipSpec { nominal: 24.0, s: 1.2, groove_d: 25.2, groove_d_tol: 0.21, groove_m_min: 1.30, edge_n_min: 1.8 },
    CirclipSpec { nominal: 25.0, s: 1.2, groove_d: 26.2, groove_d_tol: 0.21, groove_m_min: 1.30, edge_n_min: 1.8 },
    CirclipSpec { nominal: 26.0, s: 1.2, groove_d: 27.2, groove_d_tol: 0.21, groove_m_min: 1.30, edge_n_min: 1.8 },
    CirclipSpec { nominal: 28.0, s: 1.2, groove_d: 29.4, groove_d_tol: 0.21, groove_m_min: 1.30, edge_n_min: 2.1 },
    CirclipSpec { nominal: 30.0, s: 1.2, groove_d: 31.4, groove_d_tol: 0.25, groove_m_min: 1.30, edge_n_min: 2.1 },
    CirclipSpec { nominal: 32.0, s: 1.2, groove_d: 33.7, groove_d_tol: 0.25, groove_m_min: 1.30, edge_n_min: 2.6 },
    CirclipSpec { nominal: 35.0, s: 1.5, groove_d: 37.0, groove_d_tol: 0.25, groove_m_min: 1.60, edge_n_min: 3.0 },
    CirclipSpec { nominal: 37.0, s: 1.5, groove_d: 39.0, groove_d_tol: 0.25, groove_m_min: 1.60, edge_n_min: 3.0 },
    CirclipSpec { nominal: 40.0, s: 1.75, groove_d: 42.5, groove_d_tol: 0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 42.0, s: 1.75, groove_d: 44.5, groove_d_tol: 0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 45.0, s: 1.75, groove_d: 47.5, groove_d_tol: 0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 47.0, s: 1.75, groove_d: 49.5, groove_d_tol: 0.25, groove_m_min: 1.85, edge_n_min: 3.8 },
    CirclipSpec { nominal: 50.0, s: 2.0, groove_d: 53.0, groove_d_tol: 0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 52.0, s: 2.0, groove_d: 55.0, groove_d_tol: 0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 55.0, s: 2.0, groove_d: 58.0, groove_d_tol: 0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 60.0, s: 2.0, groove_d: 63.0, groove_d_tol: 0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 62.0, s: 2.0, groove_d: 65.0, groove_d_tol: 0.30, groove_m_min: 2.15, edge_n_min: 4.5 },
    CirclipSpec { nominal: 65.0, s: 2.5, groove_d: 68.0, groove_d_tol: 0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 68.0, s: 2.5, groove_d: 71.0, groove_d_tol: 0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 72.0, s: 2.5, groove_d: 75.0, groove_d_tol: 0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 75.0, s: 2.5, groove_d: 78.0, groove_d_tol: 0.30, groove_m_min: 2.65, edge_n_min: 4.5 },
    CirclipSpec { nominal: 80.0, s: 2.5, groove_d: 83.5, groove_d_tol: 0.35, groove_m_min: 2.65, edge_n_min: 5.3 },
    CirclipSpec { nominal: 85.0, s: 3.0, groove_d: 88.5, groove_d_tol: 0.35, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 90.0, s: 3.0, groove_d: 93.5, groove_d_tol: 0.35, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 100.0, s: 3.0, groove_d: 103.5, groove_d_tol: 0.54, groove_m_min: 3.15, edge_n_min: 5.3 },
    CirclipSpec { nominal: 110.0, s: 4.0, groove_d: 114.0, groove_d_tol: 0.54, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 120.0, s: 4.0, groove_d: 124.0, groove_d_tol: 0.63, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 130.0, s: 4.0, groove_d: 134.0, groove_d_tol: 0.63, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 140.0, s: 4.0, groove_d: 144.0, groove_d_tol: 0.63, groove_m_min: 4.15, edge_n_min: 6.0 },
    CirclipSpec { nominal: 150.0, s: 4.0, groove_d: 155.0, groove_d_tol: 0.63, groove_m_min: 4.15, edge_n_min: 7.5 },
];

pub fn lookup_shaft_circlip(nominal: f64) -> Option<CirclipSpec> {
    SHAFT_CIRCLIPS
        .iter()
        .copied()
        .find(|c| (c.nominal - nominal).abs() < 1e-6)
}

pub fn lookup_bore_circlip(nominal: f64) -> Option<CirclipSpec> {
    BORE_CIRCLIPS
        .iter()
        .copied()
        .find(|c| (c.nominal - nominal).abs() < 1e-6)
}
