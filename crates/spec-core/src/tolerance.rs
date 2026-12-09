//! GB/T 1800.1 / 1800.2-2020 (ISO 286-1 / 286-2:2010) 极限与配合精确表值引擎
//! 以及 GB/T 1804-2000 (ISO 2768-1:1989) 一般未注公差查表引擎。
//!
//! 所有标准公差（IT01..IT18）、基本偏差（A..ZC / a..zc）与 Δ 修正项均严格取自标准原文数值表，
//! 覆盖完整基本尺寸范围 `0 < D <= 3150 mm`。

use serde::{Deserialize, Serialize};

/// 21 个标准公差基本尺寸分段上界（mm），对应 `0 < D <= 3150 mm`
pub const IT_DIAMETER_STEPS: [f64; 21] = [
    3.0, 6.0, 10.0, 18.0, 30.0, 50.0, 80.0, 120.0, 180.0, 250.0, 315.0, 400.0, 500.0, 630.0,
    800.0, 1000.0, 1250.0, 1600.0, 2000.0, 2500.0, 3150.0,
];

/// 33 个基本偏差细分尺寸段上界（mm）：`<=500 mm` 25 个细分段 + `>500..3150 mm` 8 个大尺寸段
const DEV_DIAMETER_STEPS: [f64; 33] = [
    3.0, 6.0, 10.0, 14.0, 18.0, 24.0, 30.0, 40.0, 50.0, 65.0, 80.0, 100.0, 120.0, 140.0, 160.0,
    180.0, 200.0, 225.0, 250.0, 280.0, 315.0, 355.0, 400.0, 450.0, 500.0, 630.0, 800.0, 1000.0,
    1250.0, 1600.0, 2000.0, 2500.0, 3150.0,
];

/// 细分尺寸段索引 -> 主尺寸段索引（0..=20）
const DEV_TO_MAIN_STEP: [usize; 33] = [
    0, 1, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 8, 9, 9, 9, 10, 10, 11, 11, 12, 12, 13, 14, 15,
    16, 17, 18, 19, 20,
];

/// 标准公差等级（IT01, IT0, IT1..IT18）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItGrade {
    It01,
    It0,
    It(u8),
}

impl ItGrade {
    pub fn parse(s: &str) -> Option<Self> {
        let t = s.trim();
        if t == "01" {
            return Some(Self::It01);
        }
        if t == "0" {
            return Some(Self::It0);
        }
        let v: u8 = t.parse().ok()?;
        if (1..=18).contains(&v) {
            Some(Self::It(v))
        } else {
            None
        }
    }

    pub fn code_str(self) -> String {
        match self {
            Self::It01 => "01".to_string(),
            Self::It0 => "0".to_string(),
            Self::It(n) => n.to_string(),
        }
    }

    pub fn display_name(self) -> String {
        format!("IT{}", self.code_str())
    }

    /// 在 IT_TABLE 中对应的列索引（0..=19）
    fn table_col(self) -> usize {
        match self {
            Self::It01 => 0,
            Self::It0 => 1,
            Self::It(n) => (n as usize) + 1,
        }
    }

    /// 数值等级（IT01 = -1, IT0 = 0, IT1..18 = 1..18）
    fn numeric_rank(self) -> i32 {
        match self {
            Self::It01 => -1,
            Self::It0 => 0,
            Self::It(n) => n as i32,
        }
    }
}

/// ISO 286-1:2010 Table 1 / GB/T 1800.1-2020 表 1 标准公差精确表（单位：μm）
/// 行：21 个基本尺寸段；列：IT01, IT0, IT1..IT18（共 20 列，>500 mm 的 IT01/IT0 用 NaN 表示标准未定义）
const IT_TABLE: [[f64; 20]; 21] = [
    // 0..=3
    [
        0.3, 0.5, 0.8, 1.2, 2.0, 3.0, 4.0, 6.0, 10.0, 14.0, 25.0, 40.0, 60.0, 100.0, 140.0, 250.0,
        400.0, 600.0, 1000.0, 1400.0,
    ],
    // 3..=6
    [
        0.4, 0.6, 1.0, 1.5, 2.5, 4.0, 5.0, 8.0, 12.0, 18.0, 30.0, 48.0, 75.0, 120.0, 180.0, 300.0,
        480.0, 750.0, 1200.0, 1800.0,
    ],
    // 6..=10
    [
        0.4, 0.6, 1.0, 1.5, 2.5, 4.0, 6.0, 9.0, 15.0, 22.0, 36.0, 58.0, 90.0, 150.0, 220.0, 360.0,
        580.0, 900.0, 1500.0, 2200.0,
    ],
    // 10..=18
    [
        0.5, 0.8, 1.2, 2.0, 3.0, 5.0, 8.0, 11.0, 18.0, 27.0, 43.0, 70.0, 110.0, 180.0, 270.0,
        430.0, 700.0, 1100.0, 1800.0, 2700.0,
    ],
    // 18..=30
    [
        0.6, 1.0, 1.5, 2.5, 4.0, 6.0, 9.0, 13.0, 21.0, 33.0, 52.0, 84.0, 130.0, 210.0, 330.0,
        520.0, 840.0, 1300.0, 2100.0, 3300.0,
    ],
    // 30..=50
    [
        0.6, 1.0, 1.5, 2.5, 4.0, 7.0, 11.0, 16.0, 25.0, 39.0, 62.0, 100.0, 160.0, 250.0, 390.0,
        620.0, 1000.0, 1600.0, 2500.0, 3900.0,
    ],
    // 50..=80
    [
        0.8, 1.2, 2.0, 3.0, 5.0, 8.0, 13.0, 19.0, 30.0, 46.0, 74.0, 120.0, 190.0, 300.0, 460.0,
        740.0, 1200.0, 1900.0, 3000.0, 4600.0,
    ],
    // 80..=120
    [
        1.0, 1.5, 2.5, 4.0, 6.0, 10.0, 15.0, 22.0, 35.0, 54.0, 87.0, 140.0, 220.0, 350.0, 540.0,
        870.0, 1400.0, 2200.0, 3500.0, 5400.0,
    ],
    // 120..=180
    [
        1.2, 2.0, 3.5, 5.0, 8.0, 12.0, 18.0, 25.0, 40.0, 63.0, 100.0, 160.0, 250.0, 400.0, 630.0,
        1000.0, 1600.0, 2500.0, 4000.0, 6300.0,
    ],
    // 180..=250
    [
        2.0, 3.0, 4.5, 7.0, 10.0, 14.0, 20.0, 29.0, 46.0, 72.0, 115.0, 185.0, 290.0, 460.0, 720.0,
        1150.0, 1850.0, 2900.0, 4600.0, 7200.0,
    ],
    // 250..=315
    [
        2.5, 4.0, 6.0, 8.0, 12.0, 16.0, 23.0, 32.0, 52.0, 81.0, 130.0, 210.0, 320.0, 520.0, 810.0,
        1300.0, 2100.0, 3200.0, 5200.0, 8100.0,
    ],
    // 315..=400
    [
        3.0, 5.0, 7.0, 9.0, 13.0, 18.0, 25.0, 36.0, 57.0, 89.0, 140.0, 230.0, 360.0, 570.0, 890.0,
        1400.0, 2300.0, 3600.0, 5700.0, 8900.0,
    ],
    // 400..=500
    [
        4.0, 6.0, 8.0, 10.0, 15.0, 20.0, 27.0, 40.0, 63.0, 97.0, 155.0, 250.0, 400.0, 630.0, 970.0,
        1550.0, 2500.0, 4000.0, 6300.0, 9700.0,
    ],
    // 500..=630
    [
        f64::NAN, f64::NAN, 9.0, 11.0, 16.0, 22.0, 32.0, 44.0, 70.0, 110.0, 175.0, 280.0, 440.0,
        700.0, 1100.0, 1750.0, 2800.0, 4400.0, 7000.0, 11000.0,
    ],
    // 630..=800
    [
        f64::NAN, f64::NAN, 10.0, 13.0, 18.0, 25.0, 36.0, 50.0, 80.0, 125.0, 200.0, 320.0, 500.0,
        800.0, 1250.0, 2000.0, 3200.0, 5000.0, 8000.0, 12500.0,
    ],
    // 800..=1000
    [
        f64::NAN, f64::NAN, 11.0, 15.0, 21.0, 28.0, 40.0, 56.0, 90.0, 140.0, 230.0, 360.0, 560.0,
        900.0, 1400.0, 2300.0, 3600.0, 5600.0, 9000.0, 14000.0,
    ],
    // 1000..=1250
    [
        f64::NAN, f64::NAN, 13.0, 18.0, 24.0, 33.0, 47.0, 66.0, 105.0, 165.0, 260.0, 420.0, 660.0,
        1050.0, 1650.0, 2600.0, 4200.0, 6600.0, 10500.0, 16500.0,
    ],
    // 1250..=1600
    [
        f64::NAN, f64::NAN, 15.0, 21.0, 29.0, 39.0, 55.0, 78.0, 125.0, 195.0, 310.0, 500.0, 780.0,
        1250.0, 1950.0, 3100.0, 5000.0, 7800.0, 12500.0, 19500.0,
    ],
    // 1600..=2000
    [
        f64::NAN, f64::NAN, 18.0, 25.0, 35.0, 46.0, 65.0, 92.0, 150.0, 230.0, 370.0, 600.0, 920.0,
        1500.0, 2300.0, 3700.0, 6000.0, 9200.0, 15000.0, 23000.0,
    ],
    // 2000..=2500
    [
        f64::NAN, f64::NAN, 22.0, 30.0, 41.0, 55.0, 78.0, 110.0, 175.0, 280.0, 440.0, 700.0,
        1100.0, 1750.0, 2800.0, 4400.0, 7000.0, 11000.0, 17500.0, 28000.0,
    ],
    // 2500..=3150
    [
        f64::NAN, f64::NAN, 26.0, 36.0, 50.0, 68.0, 96.0, 135.0, 210.0, 330.0, 540.0, 860.0,
        1350.0, 2100.0, 3300.0, 5400.0, 8600.0, 13500.0, 21000.0, 33000.0,
    ],
];

/// ISO 286-1 表 3 孔 Δ 修正值（单位：μm），行：13 个 `<=500 mm` 主尺寸段，列：IT3..IT8（6 列）
const DELTA_TABLE: [[f64; 6]; 13] = [
    // 0..=3
    [0.0, 1.0, 1.0, 2.0, 4.0, 4.0],
    // 3..=6
    [1.0, 1.5, 1.0, 3.0, 4.0, 6.0],
    // 6..=10
    [1.0, 1.5, 2.0, 3.0, 6.0, 7.0],
    // 10..=18
    [1.0, 2.0, 3.0, 3.0, 7.0, 9.0],
    // 18..=30
    [1.5, 2.0, 3.0, 4.0, 8.0, 12.0],
    // 30..=50
    [1.5, 3.0, 4.0, 5.0, 9.0, 14.0],
    // 50..=80
    [2.0, 3.0, 5.0, 6.0, 11.0, 16.0],
    // 80..=120
    [2.0, 4.0, 5.0, 7.0, 13.0, 19.0],
    // 120..=180
    [3.0, 4.0, 6.0, 7.0, 15.0, 23.0],
    // 180..=250
    [3.0, 4.0, 6.0, 9.0, 17.0, 26.0],
    // 250..=315
    [4.0, 4.0, 7.0, 9.0, 20.0, 29.0],
    // 315..=400
    [4.0, 5.0, 7.0, 11.0, 21.0, 32.0],
    // 400..=500
    [5.0, 5.0, 7.0, 13.0, 23.0, 34.0],
];

// ---------------------------------------------------------------------------
// 轴基本偏差表（ISO 286-1:2010 Table 2 / GB/T 1800.1-2020 表 2，单位：μm）
// ---------------------------------------------------------------------------

// a, b, c：上偏差 es（负值），定义于 <=500 mm（25 个细分段）
const SHAFT_A: [i32; 25] = [
    -270, -270, -280, -290, -290, -300, -300, -310, -320, -340, -360, -380, -410, -460, -520,
    -580, -660, -740, -820, -920, -1050, -1200, -1350, -1500, -1650,
];
const SHAFT_B: [i32; 25] = [
    -140, -140, -150, -150, -150, -160, -160, -170, -180, -190, -200, -220, -240, -260, -280,
    -310, -340, -380, -420, -480, -540, -600, -680, -760, -840,
];
const SHAFT_C: [i32; 25] = [
    -60, -70, -80, -95, -95, -110, -110, -120, -130, -140, -150, -170, -180, -200, -210, -230,
    -240, -260, -280, -300, -330, -360, -400, -440, -480,
];

// cd, ef, fg：上偏差 es（负值），仅定义于 <=10 mm（前 3 个主段）
const SHAFT_CD: [i32; 3] = [-34, -46, -56];
const SHAFT_EF: [i32; 3] = [-10, -14, -18];
const SHAFT_FG: [i32; 3] = [-4, -6, -8];

// d, e, f, g：上偏差 es（负值），全 21 个主尺寸段（0 < D <= 3150 mm）
const SHAFT_D: [i32; 21] = [
    -20, -30, -40, -50, -65, -80, -100, -120, -145, -170, -190, -210, -230, -260, -290, -320,
    -350, -390, -430, -480, -520,
];
const SHAFT_E: [i32; 21] = [
    -14, -20, -25, -32, -40, -50, -60, -72, -85, -100, -110, -125, -135, -145, -160, -170, -195,
    -220, -240, -260, -290,
];
const SHAFT_F: [i32; 21] = [
    -6, -10, -13, -16, -20, -25, -30, -36, -43, -50, -56, -62, -68, -76, -80, -86, -98, -110,
    -120, -130, -145,
];
const SHAFT_G: [i32; 21] = [
    -2, -4, -5, -6, -7, -9, -10, -12, -14, -15, -17, -18, -20, -22, -24, -26, -28, -30, -32, -34,
    -38,
];

// j5/j6, j7, j8：轴下偏差 ei（负值），定义于 <=500 mm（13 个主段）
const SHAFT_J5_J6: [i32; 13] = [-2, -2, -2, -3, -4, -5, -7, -9, -11, -13, -16, -18, -20];
const SHAFT_J7: [i32; 13] = [-4, -4, -5, -6, -8, -10, -12, -15, -18, -21, -26, -28, -32];
const SHAFT_J8: [i32; 13] = [-6, -7, -9, -11, -13, -16, -20, -25, -29, -34, -40, -44, -50];

// 孔 J6, J7, J8：上偏差 ES（正值），定义于 <=500 mm（13 个主段）
const HOLE_J6_ES: [i32; 13] = [2, 5, 5, 6, 8, 10, 13, 16, 18, 22, 25, 29, 33];
const HOLE_J7_ES: [i32; 13] = [4, 6, 8, 10, 12, 14, 18, 22, 26, 30, 36, 39, 43];
const HOLE_J8_ES: [i32; 13] = [6, 10, 12, 15, 20, 24, 28, 34, 41, 47, 55, 60, 66];

// k (IT4..IT7, <=500 mm)：轴下偏差 ei（正值或 0）
const SHAFT_K_4_7: [i32; 13] = [0, 1, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4, 5];

// m, n, p：轴下偏差 ei（正值），全 21 个主段
const SHAFT_M: [i32; 21] = [
    2, 4, 6, 7, 8, 9, 11, 13, 15, 17, 20, 21, 23, 26, 30, 34, 40, 48, 58, 68, 76,
];
const SHAFT_N: [i32; 21] = [
    4, 8, 10, 12, 15, 17, 20, 23, 27, 31, 34, 37, 40, 44, 50, 56, 66, 78, 92, 110, 135,
];
const SHAFT_P: [i32; 21] = [
    6, 12, 15, 18, 22, 26, 32, 37, 43, 50, 56, 62, 68, 78, 88, 100, 120, 140, 170, 195, 240,
];

// r, s, t, u：轴下偏差 ei（正值），全 33 个细分段（0 表示标准未定义，t 在 <=24 mm 未定义）
const SHAFT_R: [i32; 33] = [
    10, 15, 19, 23, 23, 28, 28, 34, 34, 41, 43, 51, 54, 63, 65, 68, 77, 80, 84, 94, 98, 108, 114,
    126, 132, 150, 175, 210, 250, 300, 370, 440, 550,
];
const SHAFT_S: [i32; 33] = [
    14, 19, 23, 28, 28, 35, 35, 43, 43, 53, 59, 71, 79, 92, 100, 108, 122, 130, 140, 158, 170,
    190, 208, 232, 252, 280, 340, 430, 520, 640, 780, 980, 1250,
];
const SHAFT_T: [Option<i32>; 33] = [
    None, None, None, None, None, None, Some(41), Some(48), Some(54), Some(66), Some(75),
    Some(91), Some(104), Some(122), Some(134), Some(146), Some(166), Some(180), Some(196),
    Some(218), Some(240), Some(268), Some(294), Some(330), Some(360), Some(400), Some(480),
    Some(600), Some(740), Some(920), Some(1150), Some(1450), Some(1800),
];
const SHAFT_U: [i32; 33] = [
    18, 23, 28, 33, 33, 41, 48, 60, 70, 87, 102, 124, 144, 170, 190, 210, 236, 258, 284, 315, 350,
    390, 435, 490, 540, 600, 740, 940, 1150, 1450, 1800, 2250, 2800,
];

// v, x, y, z, za, zb, zc：轴下偏差 ei（正值），定义于 <=500 mm（25 个细分段）
const SHAFT_V: [Option<i32>; 25] = [
    None, None, None, None, Some(39), Some(47), Some(55), Some(68), Some(81), Some(102),
    Some(120), Some(146), Some(172), Some(202), Some(228), Some(252), Some(284), Some(310),
    Some(340), Some(385), Some(425), Some(475), Some(530), Some(595), Some(660),
];
const SHAFT_X: [i32; 25] = [
    20, 28, 34, 40, 45, 54, 64, 80, 97, 122, 146, 178, 210, 248, 280, 310, 350, 385, 425, 475,
    525, 590, 660, 740, 820,
];
const SHAFT_Y: [Option<i32>; 25] = [
    None, None, None, None, None, Some(63), Some(75), Some(94), Some(114), Some(144), Some(174),
    Some(214), Some(254), Some(300), Some(340), Some(380), Some(425), Some(470), Some(520),
    Some(580), Some(650), Some(730), Some(820), Some(920), Some(1000),
];
const SHAFT_Z: [i32; 25] = [
    26, 35, 42, 50, 60, 73, 88, 112, 136, 172, 210, 258, 310, 365, 415, 465, 520, 575, 640, 710,
    790, 900, 1000, 1100, 1250,
];
const SHAFT_ZA: [i32; 25] = [
    32, 42, 52, 64, 77, 98, 118, 148, 180, 226, 274, 335, 400, 470, 535, 600, 670, 740, 820, 920,
    1000, 1150, 1300, 1450, 1600,
];
const SHAFT_ZB: [i32; 25] = [
    40, 50, 67, 90, 108, 136, 160, 200, 242, 300, 360, 445, 525, 620, 700, 780, 880, 960, 1050,
    1200, 1300, 1500, 1650, 1850, 2100,
];
const SHAFT_ZC: [i32; 25] = [
    60, 80, 97, 130, 150, 188, 218, 274, 325, 405, 480, 585, 690, 800, 900, 1000, 1150, 1250,
    1350, 1550, 1700, 1900, 2100, 2400, 2600,
];

/// 单一公差带（孔或轴）计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneDeviation {
    pub nominal_mm: f64,
    pub is_hole: bool,
    /// 基本偏差代号（孔大写如 "H"、"JS"；轴小写如 "g"、"js"）
    pub letter: String,
    pub grade: ItGrade,
    /// 完整公差带代号，如 "H7" / "g6"
    pub zone_code: String,
    /// 上偏差（μm），孔为 ES，轴为 es
    pub upper_um: f64,
    /// 下偏差（μm），孔为 EI，轴为 ei
    pub lower_um: f64,
    /// 标准公差 IT（μm）
    pub it_um: f64,
    /// 最大极限尺寸（mm）
    pub max_mm: f64,
    /// 最小极限尺寸（mm）
    pub min_mm: f64,
    /// 中间尺寸（mm）
    pub mean_mm: f64,
    /// 所属基本尺寸分段描述
    pub size_range_label: String,
}

/// 配合性质
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FitType {
    /// 间隙配合（EI >= es 或最小间隙 >= 0）
    Clearance,
    /// 过渡配合（存在最大间隙 > 0 且最大过盈 < 0）
    Transition,
    /// 过盈配合（ES <= ei，最大间隙 <= 0）
    Interference,
}

impl FitType {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Clearance => "间隙配合",
            Self::Transition => "过渡配合",
            Self::Interference => "过盈配合",
        }
    }

    pub fn label_en(self) -> &'static str {
        match self {
            Self::Clearance => "Clearance Fit",
            Self::Transition => "Transition Fit",
            Self::Interference => "Interference Fit",
        }
    }
}

/// 完整孔轴配合分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FitEvaluation {
    pub nominal_mm: f64,
    pub hole: ZoneDeviation,
    pub shaft: ZoneDeviation,
    /// 最大间隙（ES - ei，μm）；若 <= 0 表示最小过盈的负值
    pub max_clearance_um: f64,
    /// 最小间隙（EI - es，μm）；若 < 0 表示最大过盈的负值
    pub min_clearance_um: f64,
    /// 配合公差 Tf = IT_hole + IT_shaft（μm）
    pub fit_tolerance_um: f64,
    pub fit_type: FitType,
}

/// 查找主尺寸段索引（0..=20），范围 `0 < D <= 3150 mm`
pub fn main_size_step(nominal_mm: f64) -> Result<usize, String> {
    if !nominal_mm.is_finite() || nominal_mm <= 0.0 || nominal_mm > 3150.0 {
        return Err(format!(
            "基本尺寸 {} mm 超出 GB/T 1800 / ISO 286 标准范围 (0 < D <= 3150 mm)",
            nominal_mm
        ));
    }
    for (idx, &upper) in IT_DIAMETER_STEPS.iter().enumerate() {
        if nominal_mm <= upper {
            return Ok(idx);
        }
    }
    Ok(20)
}

/// 查找细分尺寸段索引（0..=32），范围 `0 < D <= 3150 mm`
fn dev_size_step(nominal_mm: f64) -> Result<usize, String> {
    if !nominal_mm.is_finite() || nominal_mm <= 0.0 || nominal_mm > 3150.0 {
        return Err(format!(
            "基本尺寸 {} mm 超出 GB/T 1800 / ISO 286 标准范围 (0 < D <= 3150 mm)",
            nominal_mm
        ));
    }
    for (idx, &upper) in DEV_DIAMETER_STEPS.iter().enumerate() {
        if nominal_mm <= upper {
            return Ok(idx);
        }
    }
    Ok(32)
}

fn main_range_label(step: usize) -> String {
    let lo = if step == 0 {
        0.0
    } else {
        IT_DIAMETER_STEPS[step - 1]
    };
    let hi = IT_DIAMETER_STEPS[step];
    format!("({:.0}, {:.0}] mm", lo, hi)
}

/// 查表获取标准公差 IT 数值（μm）
pub fn lookup_it_um(nominal_mm: f64, grade: ItGrade) -> Result<f64, String> {
    let step = main_size_step(nominal_mm)?;
    let val = IT_TABLE[step][grade.table_col()];
    if val.is_nan() {
        return Err(format!(
            "基本尺寸 {} mm (>500 mm) 在 ISO 286 标准中未定义 {}",
            nominal_mm,
            grade.display_name()
        ));
    }
    Ok(val)
}

/// 查询孔的 Δ 修正值（仅定义于 <=500 mm 的 IT3..IT8）
fn lookup_delta_um(main_step: usize, grade: ItGrade) -> Option<f64> {
    if main_step >= 13 {
        return None;
    }
    match grade {
        ItGrade::It(n) if (3..=8).contains(&n) => Some(DELTA_TABLE[main_step][(n - 3) as usize]),
        _ => None,
    }
}

/// 查找轴基本偏差（仅按小写字母代号）
/// 返回 `(is_upper_fundamental, fundamental_um)`：
/// - `is_upper_fundamental == true` 表示该值为上偏差 `es`（a..h）
/// - `is_upper_fundamental == false` 表示该值为下偏差 `ei`（j, k..zc）
fn lookup_shaft_fundamental(
    dev_step: usize,
    main_step: usize,
    letter_lower: &str,
    grade: ItGrade,
) -> Result<(bool, f64), String> {
    let is_gt500 = main_step >= 13;
    match letter_lower {
        "a" => {
            if is_gt500 {
                return Err("基本偏差 a/A 在 ISO 286 标准中仅定义至 500 mm".to_string());
            }
            Ok((true, SHAFT_A[dev_step] as f64))
        }
        "b" => {
            if is_gt500 {
                return Err("基本偏差 b/B 在 ISO 286 标准中仅定义至 500 mm".to_string());
            }
            Ok((true, SHAFT_B[dev_step] as f64))
        }
        "c" => {
            if is_gt500 {
                return Err("基本偏差 c/C 在 ISO 286 标准中仅定义至 500 mm".to_string());
            }
            Ok((true, SHAFT_C[dev_step] as f64))
        }
        "cd" => {
            if main_step >= 3 {
                return Err("基本偏差 cd/CD 仅定义于 D <= 10 mm".to_string());
            }
            Ok((true, SHAFT_CD[main_step] as f64))
        }
        "d" => Ok((true, SHAFT_D[main_step] as f64)),
        "e" => Ok((true, SHAFT_E[main_step] as f64)),
        "ef" => {
            if main_step >= 3 {
                return Err("基本偏差 ef/EF 仅定义于 D <= 10 mm".to_string());
            }
            Ok((true, SHAFT_EF[main_step] as f64))
        }
        "f" => Ok((true, SHAFT_F[main_step] as f64)),
        "fg" => {
            if main_step >= 3 {
                return Err("基本偏差 fg/FG 仅定义于 D <= 10 mm".to_string());
            }
            Ok((true, SHAFT_FG[main_step] as f64))
        }
        "g" => Ok((true, SHAFT_G[main_step] as f64)),
        "h" => Ok((true, 0.0)),
        "j" => {
            if is_gt500 {
                return Err("基本偏差 j 仅定义于 D <= 500 mm".to_string());
            }
            match grade {
                ItGrade::It(5) | ItGrade::It(6) => Ok((false, SHAFT_J5_J6[main_step] as f64)),
                ItGrade::It(7) => Ok((false, SHAFT_J7[main_step] as f64)),
                ItGrade::It(8) => Ok((false, SHAFT_J8[main_step] as f64)),
                _ => Err(format!(
                    "轴基本偏差 j 仅标准定义于 j5、j6、j7、j8（当前为 j{}），其他等级请使用 js",
                    grade.code_str()
                )),
            }
        }
        "k" => {
            if is_gt500 {
                Ok((false, 0.0))
            } else {
                match grade {
                    ItGrade::It(4) | ItGrade::It(5) | ItGrade::It(6) | ItGrade::It(7) => {
                        Ok((false, SHAFT_K_4_7[main_step] as f64))
                    }
                    _ => Ok((false, 0.0)),
                }
            }
        }
        "m" => Ok((false, SHAFT_M[main_step] as f64)),
        "n" => Ok((false, SHAFT_N[main_step] as f64)),
        "p" => Ok((false, SHAFT_P[main_step] as f64)),
        "r" => Ok((false, SHAFT_R[dev_step] as f64)),
        "s" => Ok((false, SHAFT_S[dev_step] as f64)),
        "t" => SHAFT_T[dev_step]
            .map(|v| (false, v as f64))
            .ok_or_else(|| "基本偏差 t/T 在 ISO 286 标准中仅定义于 D > 24 mm".to_string()),
        "u" => Ok((false, SHAFT_U[dev_step] as f64)),
        "v" => {
            if is_gt500 {
                return Err("基本偏差 v/V 仅定义于 D <= 500 mm".to_string());
            }
            SHAFT_V[dev_step]
                .map(|v| (false, v as f64))
                .ok_or_else(|| "基本偏差 v/V 仅定义于 D > 14 mm".to_string())
        }
        "x" => {
            if is_gt500 {
                return Err("基本偏差 x/X 仅定义于 D <= 500 mm".to_string());
            }
            Ok((false, SHAFT_X[dev_step] as f64))
        }
        "y" => {
            if is_gt500 {
                return Err("基本偏差 y/Y 仅定义于 D <= 500 mm".to_string());
            }
            SHAFT_Y[dev_step]
                .map(|v| (false, v as f64))
                .ok_or_else(|| "基本偏差 y/Y 仅定义于 D > 18 mm".to_string())
        }
        "z" => {
            if is_gt500 {
                return Err("基本偏差 z/Z 仅定义于 D <= 500 mm".to_string());
            }
            Ok((false, SHAFT_Z[dev_step] as f64))
        }
        "za" => {
            if is_gt500 {
                return Err("基本偏差 za/ZA 仅定义于 D <= 500 mm".to_string());
            }
            Ok((false, SHAFT_ZA[dev_step] as f64))
        }
        "zb" => {
            if is_gt500 {
                return Err("基本偏差 zb/ZB 仅定义于 D <= 500 mm".to_string());
            }
            Ok((false, SHAFT_ZB[dev_step] as f64))
        }
        "zc" => {
            if is_gt500 {
                return Err("基本偏差 zc/ZC 仅定义于 D <= 500 mm".to_string());
            }
            Ok((false, SHAFT_ZC[dev_step] as f64))
        }
        _ => Err(format!("未知基本偏差代号: {}", letter_lower)),
    }
}

/// 拆分并校验公差带代号，如 `"H7"` -> `(true, "H", It(7))`，`"g6"` -> `(false, "g", It(6))`，`"JS7"` -> `(true, "JS", It(7))`
pub fn parse_zone_code(code: &str) -> Result<(bool, String, ItGrade), String> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return Err("公差带代号为空".to_string());
    }
    let split_idx = trimmed
        .find(|c: char| c.is_ascii_digit())
        .ok_or_else(|| format!("公差带 '{}' 缺少公差等级数字（如 H7、g6）", trimmed))?;
    let letters = &trimmed[..split_idx];
    let digits = &trimmed[split_idx..];

    if letters.is_empty() || !letters.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(format!("无效的基本偏差代号: '{}'", letters));
    }
    let all_upper = letters.chars().all(|c| c.is_ascii_uppercase());
    let all_lower = letters.chars().all(|c| c.is_ascii_lowercase());
    if !all_upper && !all_lower {
        return Err(format!(
            "基本偏差代号 '{}' 不能混用大小写（孔用全大写如 JS/ZA，轴用全小写如 js/za）",
            letters
        ));
    }

    let lower = letters.to_ascii_lowercase();
    let valid_letters = [
        "a", "b", "c", "cd", "d", "e", "ef", "f", "fg", "g", "h", "js", "j", "k", "m", "n", "p",
        "r", "s", "t", "u", "v", "x", "y", "z", "za", "zb", "zc",
    ];
    if !valid_letters.contains(&lower.as_str()) {
        return Err(format!("不支持的 ISO 286 基本偏差代号: '{}'", letters));
    }

    let grade = ItGrade::parse(digits)
        .ok_or_else(|| format!("无效的公差等级 '{}'（支持 01, 0, 1..18）", digits))?;

    Ok((all_upper, letters.to_string(), grade))
}

/// 精确计算单个孔或轴公差带的上下偏差（μm）与极限尺寸（mm）
pub fn calculate_zone(nominal_mm: f64, zone_code: &str) -> Result<ZoneDeviation, String> {
    let (is_hole, letter, grade) = parse_zone_code(zone_code)?;
    let dev_step = dev_size_step(nominal_mm)?;
    let main_step = DEV_TO_MAIN_STEP[dev_step];
    let it_um = lookup_it_um(nominal_mm, grade)?;
    let lower_letter = letter.to_ascii_lowercase();

    let (upper_um, lower_um) = if lower_letter == "js" {
        let half = it_um / 2.0;
        (half, -half)
    } else if !is_hole {
        // 轴公差带
        let (is_upper, fund) = lookup_shaft_fundamental(dev_step, main_step, &lower_letter, grade)?;
        if is_upper {
            (fund, fund - it_um)
        } else {
            (fund + it_um, fund)
        }
    } else {
        // 孔公差带（严格遵循 ISO 286-1:2010 表 3 与 Δ 修正规则）
        let is_gt500 = main_step >= 13;
        match lower_letter.as_str() {
            "a" | "b" | "c" | "cd" | "d" | "e" | "ef" | "f" | "fg" | "g" | "h" => {
                let (_, shaft_es) =
                    lookup_shaft_fundamental(dev_step, main_step, &lower_letter, grade)?;
                let ei = -shaft_es;
                (ei + it_um, ei)
            }
            "j" => {
                if is_gt500 {
                    return Err("孔基本偏差 J 仅定义于 D <= 500 mm".to_string());
                }
                let es = match grade {
                    ItGrade::It(6) => HOLE_J6_ES[main_step] as f64,
                    ItGrade::It(7) => HOLE_J7_ES[main_step] as f64,
                    ItGrade::It(8) => HOLE_J8_ES[main_step] as f64,
                    _ => {
                        return Err(format!(
                            "孔基本偏差 J 仅标准定义于 J6、J7、J8（当前为 J{}），其他等级请使用 JS",
                            grade.code_str()
                        ));
                    }
                };
                (es, es - it_um)
            }
            "k" => {
                let es = if is_gt500 || main_step == 0 {
                    0.0
                } else {
                    match grade.numeric_rank() {
                        3..=8 => {
                            let delta = lookup_delta_um(main_step, grade).unwrap_or(0.0);
                            -(SHAFT_K_4_7[main_step] as f64) + delta
                        }
                        _ => 0.0,
                    }
                };
                (es, es - it_um)
            }
            "m" => {
                let shaft_ei = SHAFT_M[main_step] as f64;
                let es = if is_gt500 {
                    -shaft_ei
                } else if main_step == 10 && grade == ItGrade::It(6) {
                    // ISO 286-1 Table 3 特例：>250..315 mm 的 M6 上偏差 ES = -9 μm
                    -9.0
                } else {
                    match grade.numeric_rank() {
                        3..=8 => -shaft_ei + lookup_delta_um(main_step, grade).unwrap_or(0.0),
                        _ => -shaft_ei,
                    }
                };
                (es, es - it_um)
            }
            "n" => {
                let shaft_ei = SHAFT_N[main_step] as f64;
                let es = if is_gt500 {
                    -shaft_ei
                } else if main_step == 0 {
                    // ISO 286-1 Table 3：<=3 mm 的 N 孔 ES = -4 μm
                    -4.0
                } else {
                    match grade.numeric_rank() {
                        3..=8 => -shaft_ei + lookup_delta_um(main_step, grade).unwrap_or(0.0),
                        r if r >= 9 => 0.0,
                        _ => -shaft_ei,
                    }
                };
                (es, es - it_um)
            }
            // P..ZC：<=500 mm 时 IT3..IT7 加 Δ，IT8 及以上（与 >500 mm）均不加 Δ
            "p" | "r" | "s" | "t" | "u" | "v" | "x" | "y" | "z" | "za" | "zb" | "zc" => {
                let (_, shaft_ei) =
                    lookup_shaft_fundamental(dev_step, main_step, &lower_letter, grade)?;
                let es = if !is_gt500 && (3..=7).contains(&grade.numeric_rank()) {
                    -shaft_ei + lookup_delta_um(main_step, grade).unwrap_or(0.0)
                } else {
                    -shaft_ei
                };
                (es, es - it_um)
            }
            _ => return Err(format!("不支持的孔基本偏差代号: {}", letter)),
        }
    };

    let max_mm = nominal_mm + upper_um / 1000.0;
    let min_mm = nominal_mm + lower_um / 1000.0;
    let mean_mm = 0.5 * (max_mm + min_mm);

    Ok(ZoneDeviation {
        nominal_mm,
        is_hole,
        letter: letter.clone(),
        grade,
        zone_code: format!("{}{}", letter, grade.code_str()),
        upper_um,
        lower_um,
        it_um,
        max_mm,
        min_mm,
        mean_mm,
        size_range_label: main_range_label(main_step),
    })
}

/// 精确计算孔/轴配合对（自动兼容 `H7/g6` 与 `g6/H7` 顺序，统一归位为孔+轴）
pub fn calculate_fit(
    nominal_mm: f64,
    first_zone: &str,
    second_zone: &str,
) -> Result<FitEvaluation, String> {
    let z1 = calculate_zone(nominal_mm, first_zone)?;
    let z2 = calculate_zone(nominal_mm, second_zone)?;

    let (hole, shaft) = match (z1.is_hole, z2.is_hole) {
        (true, false) => (z1, z2),
        (false, true) => (z2, z1),
        (true, true) => {
            return Err(format!(
                "配合 '{}' / '{}' 均为孔公差带（大写），请使用一孔一轴（如 H7/g6）",
                z1.zone_code, z2.zone_code
            ));
        }
        (false, false) => {
            return Err(format!(
                "配合 '{}' / '{}' 均为轴公差带（小写），请使用一孔一轴（如 H7/g6）",
                z1.zone_code, z2.zone_code
            ));
        }
    };

    let max_clearance_um = hole.upper_um - shaft.lower_um;
    let min_clearance_um = hole.lower_um - shaft.upper_um;
    let fit_tolerance_um = hole.it_um + shaft.it_um;

    let fit_type = if min_clearance_um >= 0.0 {
        FitType::Clearance
    } else if max_clearance_um <= 0.0 {
        FitType::Interference
    } else {
        FitType::Transition
    };

    Ok(FitEvaluation {
        nominal_mm,
        hole,
        shaft,
        max_clearance_um,
        min_clearance_um,
        fit_tolerance_um,
        fit_type,
    })
}

/// 格式化单侧偏差（mm），零值输出 `"0"`，正负带显式符号
pub fn format_dev_mm(um: f64) -> String {
    if um.abs() < 1e-9 {
        return "0".to_string();
    }
    let mm = um / 1000.0;
    let raw = if (um.fract()).abs() > 1e-6 {
        format!("{:+.4}", mm)
    } else {
        format!("{:+.3}", mm)
    };
    trim_trailing_zeros_signed(&raw)
}

/// 格式化微米偏差（μm），零值输出 `"0"`，小数自动保留 1 位
pub fn format_dev_um(um: f64) -> String {
    if um.abs() < 1e-9 {
        return "0".to_string();
    }
    if (um - um.round()).abs() < 1e-6 {
        format!("{:+.0}", um)
    } else {
        format!("{:+.1}", um)
    }
}

fn trim_trailing_zeros_signed(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    // 保留至少 3 位小数更符合机械图纸习惯（除非本身是 0），若为 +0.0250 则去末 0 得 +0.025
    if trimmed.is_empty() || trimmed == "+" || trimmed == "-" {
        "0".to_string()
    } else {
        // 如 +0.1 -> +0.100? 实际图纸常用 +0.025 / +0.1 或 +0.0175，直接去尾部多余零即可，但注意 +0.020 -> +0.02 或保留 3 位？
        // 标准需求中明确提到 `(+0.025/0)`，所以对 3 位内精确值直接保持 `format!("{:+.3}")`，仅 4 位小数（如 ±17.5 μm = ±0.0175 mm）保留 4 位！
        s.trim_end_matches('0').to_string()
    }
}

/// 格式化公称尺寸（如 40.0 -> "40"，12.5 -> "12.5"）
pub fn format_nominal(nominal_mm: f64) -> String {
    if (nominal_mm - nominal_mm.round()).abs() < 1e-9 {
        format!("{:.0}", nominal_mm)
    } else {
        let s = format!("{:.4}", nominal_mm);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// 格式化 mm 偏差用于 CAD 标注（保留常规 3 位小数，若含 0.5 μm 则保留 4 位；0 写作 "0"）
pub fn format_cad_dev_mm(um: f64) -> String {
    if um.abs() < 1e-9 {
        return "0".to_string();
    }
    let mm = um / 1000.0;
    if (um - um.round()).abs() > 1e-6 {
        format!("{:+.4}", mm)
    } else {
        format!("{:+.3}", mm)
    }
}

/// 生成单公差带的推荐 CAD 标注格式列表
pub fn zone_cad_copy_formats(z: &ZoneDeviation) -> Vec<(&'static str, String)> {
    let nom = format_nominal(z.nominal_mm);
    let up = format_cad_dev_mm(z.upper_um);
    let lo = format_cad_dev_mm(z.lower_um);

    let sym = if (z.upper_um + z.lower_um).abs() < 1e-9 {
        let half = format_cad_dev_mm(z.upper_um).trim_start_matches('+').to_string();
        vec![
            ("CAD 标注 (AutoCAD)", format!("%%c{}{}(±{})", nom, z.zone_code, half)),
            ("图纸符号标注", format!("Ø{}{}(±{})", nom, z.zone_code, half)),
            ("纯数值偏差", format!("{} ±{}", nom, half)),
            (
                "极限尺寸",
                format!("{:.4} ~ {:.4} mm", z.min_mm, z.max_mm),
            ),
        ]
    } else {
        vec![
            ("CAD 标注 (AutoCAD)", format!("%%c{}{}({}/{})", nom, z.zone_code, up, lo)),
            ("图纸符号标注", format!("Ø{}{}({}/{})", nom, z.zone_code, up, lo)),
            ("纯数值偏差", format!("{} {}/{}", nom, up, lo)),
            (
                "微米偏差",
                format!(
                    "Ø{}{} ({}/{} μm)",
                    nom,
                    z.zone_code,
                    format_dev_um(z.upper_um),
                    format_dev_um(z.lower_um)
                ),
            ),
        ]
    };
    sym
}

/// 生成配合对的推荐 CAD 标注格式列表
pub fn fit_cad_copy_formats(f: &FitEvaluation) -> Vec<(&'static str, String)> {
    let nom = format_nominal(f.nominal_mm);
    let h_up = format_cad_dev_mm(f.hole.upper_um);
    let h_lo = format_cad_dev_mm(f.hole.lower_um);
    let s_up = format_cad_dev_mm(f.shaft.upper_um);
    let s_lo = format_cad_dev_mm(f.shaft.lower_um);

    vec![
        (
            "配合 CAD 标注",
            format!("%%c{}{}/{}", nom, f.hole.zone_code, f.shaft.zone_code),
        ),
        (
            "图纸符号",
            format!("Ø{}{}/{}", nom, f.hole.zone_code, f.shaft.zone_code),
        ),
        (
            "孔标注",
            format!("%%c{}{}({}/{})", nom, f.hole.zone_code, h_up, h_lo),
        ),
        (
            "轴标注",
            format!("%%c{}{}({}/{})", nom, f.shaft.zone_code, s_up, s_lo),
        ),
        (
            "完整偏差文本",
            format!(
                "Ø{}{}/{} [孔 {}/{} mm, 轴 {}/{} mm]",
                nom, f.hole.zone_code, f.shaft.zone_code, h_up, h_lo, s_up, s_lo
            ),
        ),
    ]
}

// ===========================================================================
// GB/T 1804-2000 / ISO 2768-1:1989 一般未注公差（线性尺寸 / 倒圆倒角 / 角度）
// ===========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralToleranceResult {
    pub nominal_mm: f64,
    pub linear_range_label: String,
    pub linear_f: Option<f64>,
    pub linear_m: Option<f64>,
    pub linear_c: Option<f64>,
    pub linear_v: Option<f64>,
    pub chamfer_range_label: Option<String>,
    pub chamfer_fm: Option<f64>,
    pub chamfer_cv: Option<f64>,
    pub angle_range_label: String,
    pub angle_fm: &'static str,
    pub angle_c: &'static str,
    pub angle_v: &'static str,
}

/// 查询 GB/T 1804-2000 / ISO 2768-1 线性、倒角与角度未注公差（单位：mm）
pub fn lookup_general_tolerance(nominal_mm: f64) -> Result<GeneralToleranceResult, String> {
    if !nominal_mm.is_finite() || nominal_mm < 0.5 || nominal_mm > 4000.0 {
        return Err(format!(
            "尺寸 {} mm 超出 GB/T 1804 / ISO 2768-1 线性未注公差范围 (0.5 ~ 4000 mm)",
            nominal_mm
        ));
    }

    // 表 1：线性尺寸极限偏差（±mm）
    let (linear_range_label, linear_f, linear_m, linear_c, linear_v) = if nominal_mm <= 3.0 {
        ("0.5 ~ 3 mm", Some(0.05), Some(0.1), Some(0.2), None)
    } else if nominal_mm <= 6.0 {
        (">3 ~ 6 mm", Some(0.05), Some(0.1), Some(0.3), Some(0.5))
    } else if nominal_mm <= 30.0 {
        (">6 ~ 30 mm", Some(0.1), Some(0.2), Some(0.5), Some(1.0))
    } else if nominal_mm <= 120.0 {
        (">30 ~ 120 mm", Some(0.15), Some(0.3), Some(0.8), Some(1.5))
    } else if nominal_mm <= 400.0 {
        (">120 ~ 400 mm", Some(0.2), Some(0.5), Some(1.2), Some(2.5))
    } else if nominal_mm <= 1000.0 {
        (">400 ~ 1000 mm", Some(0.3), Some(0.8), Some(2.0), Some(4.0))
    } else if nominal_mm <= 2000.0 {
        (">1000 ~ 2000 mm", Some(0.5), Some(1.2), Some(3.0), Some(6.0))
    } else {
        (">2000 ~ 4000 mm", None, Some(2.0), Some(4.0), Some(8.0))
    };

    // 表 2：倒圆半径与倒角高度极限偏差（±mm）
    let (chamfer_range_label, chamfer_fm, chamfer_cv) = if nominal_mm <= 3.0 {
        (Some("0.5 ~ 3 mm".to_string()), Some(0.2), Some(0.4))
    } else if nominal_mm <= 6.0 {
        (Some(">3 ~ 6 mm".to_string()), Some(0.5), Some(1.0))
    } else {
        (Some(">6 mm".to_string()), Some(1.0), Some(2.0))
    };

    // 表 3：角度尺寸极限偏差（按短边长度 mm）
    let (angle_range_label, angle_fm, angle_c, angle_v) = if nominal_mm <= 10.0 {
        ("<= 10 mm", "±1°", "±1°30'", "±3°")
    } else if nominal_mm <= 50.0 {
        (">10 ~ 50 mm", "±30'", "±1°", "±2°")
    } else if nominal_mm <= 120.0 {
        (">50 ~ 120 mm", "±20'", "±30'", "±1°")
    } else if nominal_mm <= 400.0 {
        (">120 ~ 400 mm", "±10'", "±15'", "±30'")
    } else {
        (">400 mm", "±5'", "±10'", "±20'")
    };

    Ok(GeneralToleranceResult {
        nominal_mm,
        linear_range_label: linear_range_label.to_string(),
        linear_f,
        linear_m,
        linear_c,
        linear_v,
        chamfer_range_label,
        chamfer_fm,
        chamfer_cv,
        angle_range_label: angle_range_label.to_string(),
        angle_fm,
        angle_c,
        angle_v,
    })
}

/// 常用推荐孔轴配合（供交互面板快捷点选）
pub const COMMON_HOLE_ZONES: &[&str] = &[
    "H6", "H7", "H8", "H9", "H11", "JS6", "JS7", "K6", "K7", "M7", "N7", "P7", "F7", "G7", "E8",
];

pub const COMMON_SHAFT_ZONES: &[&str] = &[
    "h5", "h6", "h7", "h8", "g5", "g6", "f6", "f7", "e7", "e8", "d8", "js5", "js6", "k5", "k6",
    "m6", "n6", "p6", "r6", "s6", "u6",
];
