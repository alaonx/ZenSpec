//! 车铣钻切削参数速算、工程单位换算、表面粗糙度对照（GB/T 1031 / ISO 4287）
//! 以及轻量零依赖工程数学表达式求值器。

use std::f64::consts::{E, PI};

use serde::{Deserialize, Serialize};

// ===========================================================================
// 1. 车铣钻切削参数速算
// ===========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuttingInput {
    /// 刀具或工件直径 D (mm)
    pub diameter_mm: f64,
    /// 线速度 Vc (m/min)
    pub vc_m_min: f64,
    /// 每齿进给量 fz (mm/z) 或车/钻每转进给 fn (mm/rev)
    pub fz_mm: f64,
    /// 刃数 z（车削/单刃默认 1，立铣刀常见 2/3/4/6）
    pub flutes_z: u32,
    /// 轴向切深 ap (mm，可选)
    pub ap_mm: Option<f64>,
    /// 径向切宽 ae (mm，可选)
    pub ae_mm: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuttingResult {
    pub input: CuttingInput,
    /// 主轴转速 n = 1000 * Vc / (π * D) (rpm)
    pub rpm: f64,
    /// 每转进给 fn = fz * z (mm/rev)
    pub feed_per_rev_mm: f64,
    /// 进给速度 Vf = n * fz * z (mm/min)
    pub feed_rate_mm_min: f64,
    /// 金属去除率 MRR = ap * ae * Vf / 1000 (cm³/min)
    pub mrr_cm3_min: Option<f64>,
}

pub fn calculate_cutting(input: CuttingInput) -> Result<CuttingResult, String> {
    if !input.diameter_mm.is_finite() || input.diameter_mm <= 0.0 {
        return Err("刀具/工件直径 D 必须大于 0 mm".to_string());
    }
    if !input.vc_m_min.is_finite() || input.vc_m_min <= 0.0 {
        return Err("切削线速度 Vc 必须大于 0 m/min".to_string());
    }
    if !input.fz_mm.is_finite() || input.fz_mm <= 0.0 {
        return Err("进给量 fz / f 必须大于 0 mm".to_string());
    }
    let z = input.flutes_z.max(1);
    let rpm = 1000.0 * input.vc_m_min / (PI * input.diameter_mm);
    let feed_per_rev_mm = input.fz_mm * (z as f64);
    let feed_rate_mm_min = rpm * feed_per_rev_mm;

    let mrr_cm3_min = match (input.ap_mm, input.ae_mm) {
        (Some(ap), Some(ae)) if ap > 0.0 && ae > 0.0 => Some(ap * ae * feed_rate_mm_min / 1000.0),
        (Some(ap), None) if ap > 0.0 => {
            // 若仅给 ap，按半径切宽 0.5*D 估算或车削 MRR = Vc * ap * f
            Some(input.vc_m_min * ap * feed_per_rev_mm)
        }
        _ => None,
    };

    Ok(CuttingResult {
        input: CuttingInput { flutes_z: z, ..input },
        rpm,
        feed_per_rev_mm,
        feed_rate_mm_min,
        mrr_cm3_min,
    })
}

// ===========================================================================
// 2. 表面粗糙度对照（GB/T 1031 / ISO 4287）
// ===========================================================================

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RoughnessGrade {
    pub ra_um: f64,
    pub rz_approx_um: f64,
    pub n_grade: &'static str,
    pub old_symbol: &'static str,
    pub machining_methods: &'static str,
    pub typical_application: &'static str,
}

pub const ROUGHNESS_TABLE: &[RoughnessGrade] = &[
    RoughnessGrade {
        ra_um: 0.025,
        rz_approx_um: 0.1,
        n_grade: "N1",
        old_symbol: "▽13",
        machining_methods: "超精密研磨、镜面抛光",
        typical_application: "量块工作面、高精度光学反射面、标准塞规",
    },
    RoughnessGrade {
        ra_um: 0.05,
        rz_approx_um: 0.2,
        n_grade: "N2",
        old_symbol: "▽12",
        machining_methods: "精密研磨、超精加工、镜面磨削",
        typical_application: "精密量具工作面、千分尺测砧、高压液压柱塞",
    },
    RoughnessGrade {
        ra_um: 0.1,
        rz_approx_um: 0.4,
        n_grade: "N3",
        old_symbol: "▽11",
        machining_methods: "研磨、珩磨、超精磨、抛光",
        typical_application: "高精度滚动轴承滚道、精密主轴轴颈、阀芯配合面",
    },
    RoughnessGrade {
        ra_um: 0.2,
        rz_approx_um: 0.8,
        n_grade: "N4",
        old_symbol: "▽10",
        machining_methods: "精磨、珩磨、金刚石精车/精镗",
        typical_application: "高速重载轴颈、气缸套内壁、机械密封端面",
    },
    RoughnessGrade {
        ra_um: 0.4,
        rz_approx_um: 1.6,
        n_grade: "N5",
        old_symbol: "▽9",
        machining_methods: "精磨、精密车削/镗削、精密绞孔",
        typical_application: "高精度 IT5~IT6 配合面、精密导轨、O 型圈动密封槽",
    },
    RoughnessGrade {
        ra_um: 0.8,
        rz_approx_um: 3.2,
        n_grade: "N6",
        old_symbol: "▽8",
        machining_methods: "普通磨削、精车、精铣、精镗、绞孔",
        typical_application: "轴承安装轴颈与座孔（IT6~IT7 重要配合面）、静密封面",
    },
    RoughnessGrade {
        ra_um: 1.6,
        rz_approx_um: 6.3,
        n_grade: "N7",
        old_symbol: "▽7",
        machining_methods: "精车、精铣、精镗、粗磨、拉削",
        typical_application: "常用精密配合面（H7/g6、H7/k6）、重要定位端面与键槽侧面",
    },
    RoughnessGrade {
        ra_um: 3.2,
        rz_approx_um: 12.5,
        n_grade: "N8",
        old_symbol: "▽6",
        machining_methods: "半精车、半精铣、扩孔、普通 CNC 精加工",
        typical_application: "一般配合面、安装基准面、非密封法兰端面（最常用机加工面）",
    },
    RoughnessGrade {
        ra_um: 6.3,
        rz_approx_um: 25.0,
        n_grade: "N9",
        old_symbol: "▽5",
        machining_methods: "普通车削、普通铣削、钻孔、刨削",
        typical_application: "一般非配合表面、螺栓支承面、键槽底面、轴肩退刀槽",
    },
    RoughnessGrade {
        ra_um: 12.5,
        rz_approx_um: 50.0,
        n_grade: "N10",
        old_symbol: "▽4",
        machining_methods: "粗车、粗铣、钻孔、锯切、精铸/模锻",
        typical_application: "自由表面、外露非装配加工面、倒角面",
    },
    RoughnessGrade {
        ra_um: 25.0,
        rz_approx_um: 100.0,
        n_grade: "N11",
        old_symbol: "▽3",
        machining_methods: "粗加工、砂型铸造、自由锻造、火焰/等离子切割",
        typical_application: "毛坯非加工面、焊接坡口与结构件外表面",
    },
];

pub fn lookup_roughness_by_ra(ra: f64) -> Result<(RoughnessGrade, bool), String> {
    if !ra.is_finite() || ra <= 0.0 || ra > 200.0 {
        return Err(format!("Ra 值 {} μm 超出常用工程范围 (0.012 ~ 100 μm)", ra));
    }
    let mut best = ROUGHNESS_TABLE[0];
    let mut best_ratio = f64::INFINITY;
    for &g in ROUGHNESS_TABLE {
        let ratio = (g.ra_um / ra).ln().abs();
        if ratio < best_ratio {
            best_ratio = ratio;
            best = g;
        }
    }
    let exact = (best.ra_um - ra).abs() / best.ra_um < 0.05;
    Ok((best, exact))
}

pub fn lookup_roughness_by_rz(rz: f64) -> Result<(RoughnessGrade, bool), String> {
    if !rz.is_finite() || rz <= 0.0 || rz > 800.0 {
        return Err(format!("Rz 值 {} μm 超出常用工程范围 (0.05 ~ 400 μm)", rz));
    }
    let mut best = ROUGHNESS_TABLE[0];
    let mut best_ratio = f64::INFINITY;
    for &g in ROUGHNESS_TABLE {
        let ratio = (g.rz_approx_um / rz).ln().abs();
        if ratio < best_ratio {
            best_ratio = ratio;
            best = g;
        }
    }
    let exact = (best.rz_approx_um - rz).abs() / best.rz_approx_um < 0.08;
    Ok((best, exact))
}

// ===========================================================================
// 3. 工程单位换算
// ===========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitDimension {
    Length,
    Mass,
    Force,
    Torque,
    Pressure,
    Power,
    Angle,
    Temperature,
}

#[derive(Debug, Clone, Copy)]
struct UnitDef {
    canonical: &'static str,
    aliases: &'static [&'static str],
    dim: UnitDimension,
    /// 换算至基准单位的系数（温度除外）
    to_base: f64,
}

const UNITS: &[UnitDef] = &[
    // 长度（基准 mm）
    UnitDef { canonical: "um", aliases: &["um", "μm", "micron", "丝", "微米"], dim: UnitDimension::Length, to_base: 0.001 },
    UnitDef { canonical: "mm", aliases: &["mm", "毫米"], dim: UnitDimension::Length, to_base: 1.0 },
    UnitDef { canonical: "cm", aliases: &["cm", "厘米"], dim: UnitDimension::Length, to_base: 10.0 },
    UnitDef { canonical: "m", aliases: &["m", "米"], dim: UnitDimension::Length, to_base: 1000.0 },
    UnitDef { canonical: "in", aliases: &["in", "inch", "inches", "英寸", "\""], dim: UnitDimension::Length, to_base: 25.4 },
    UnitDef { canonical: "ft", aliases: &["ft", "foot", "feet", "英尺"], dim: UnitDimension::Length, to_base: 304.8 },
    UnitDef { canonical: "mil", aliases: &["mil", "thou"], dim: UnitDimension::Length, to_base: 0.0254 },

    // 质量（基准 kg）
    UnitDef { canonical: "g", aliases: &["g", "克"], dim: UnitDimension::Mass, to_base: 0.001 },
    UnitDef { canonical: "kg", aliases: &["kg", "千克", "公斤"], dim: UnitDimension::Mass, to_base: 1.0 },
    UnitDef { canonical: "t", aliases: &["t", "ton", "吨"], dim: UnitDimension::Mass, to_base: 1000.0 },
    UnitDef { canonical: "lb", aliases: &["lb", "lbs", "磅"], dim: UnitDimension::Mass, to_base: 0.453_592_37 },
    UnitDef { canonical: "oz", aliases: &["oz", "盎司"], dim: UnitDimension::Mass, to_base: 0.028_349_523_125 },

    // 力（基准 N）
    UnitDef { canonical: "N", aliases: &["n", "牛", "牛顿"], dim: UnitDimension::Force, to_base: 1.0 },
    UnitDef { canonical: "kN", aliases: &["kn", "千牛"], dim: UnitDimension::Force, to_base: 1000.0 },
    UnitDef { canonical: "kgf", aliases: &["kgf", "千克力", "公斤力"], dim: UnitDimension::Force, to_base: 9.806_65 },
    UnitDef { canonical: "lbf", aliases: &["lbf", "磅力"], dim: UnitDimension::Force, to_base: 4.448_221_615_260_5 },

    // 扭矩（基准 N·m）
    UnitDef { canonical: "N·m", aliases: &["nm", "n·m", "n*m", "n-m", "牛米"], dim: UnitDimension::Torque, to_base: 1.0 },
    UnitDef { canonical: "N·cm", aliases: &["ncm", "n·cm"], dim: UnitDimension::Torque, to_base: 0.01 },
    UnitDef { canonical: "kgf·m", aliases: &["kgfm", "kgf·m", "kgm", "kg·m", "公斤米"], dim: UnitDimension::Torque, to_base: 9.806_65 },
    UnitDef { canonical: "kgf·cm", aliases: &["kgfcm", "kgf·cm", "kgcm"], dim: UnitDimension::Torque, to_base: 0.098_066_5 },
    UnitDef { canonical: "lbf·ft", aliases: &["lbfft", "ftlb", "ft-lb", "ft·lb", "lb-ft", "lbft"], dim: UnitDimension::Torque, to_base: 1.355_817_948_331_4 },
    UnitDef { canonical: "lbf·in", aliases: &["lbfin", "inlb", "in-lb", "in·lb", "lb-in", "lbin"], dim: UnitDimension::Torque, to_base: 0.112_984_829_027_6 },

    // 压强 / 应力（基准 MPa）
    UnitDef { canonical: "Pa", aliases: &["pa", "帕"], dim: UnitDimension::Pressure, to_base: 1e-6 },
    UnitDef { canonical: "kPa", aliases: &["kpa", "千帕"], dim: UnitDimension::Pressure, to_base: 1e-3 },
    UnitDef { canonical: "MPa", aliases: &["mpa", "n/mm2", "n/mm²", "兆帕"], dim: UnitDimension::Pressure, to_base: 1.0 },
    UnitDef { canonical: "GPa", aliases: &["gpa"], dim: UnitDimension::Pressure, to_base: 1000.0 },
    UnitDef { canonical: "bar", aliases: &["bar", "巴"], dim: UnitDimension::Pressure, to_base: 0.1 },
    UnitDef { canonical: "psi", aliases: &["psi", "lbf/in2"], dim: UnitDimension::Pressure, to_base: 0.006_894_757_293_168 },
    UnitDef { canonical: "ksi", aliases: &["ksi"], dim: UnitDimension::Pressure, to_base: 6.894_757_293_168 },
    UnitDef { canonical: "atm", aliases: &["atm", "标准大气压"], dim: UnitDimension::Pressure, to_base: 0.101_325 },
    UnitDef { canonical: "kgf/cm²", aliases: &["kgf/cm2", "kgf/cm²", "kg/cm2"], dim: UnitDimension::Pressure, to_base: 0.098_066_5 },

    // 功率（基准 kW）
    UnitDef { canonical: "W", aliases: &["w", "瓦"], dim: UnitDimension::Power, to_base: 0.001 },
    UnitDef { canonical: "kW", aliases: &["kw", "千瓦"], dim: UnitDimension::Power, to_base: 1.0 },
    UnitDef { canonical: "hp", aliases: &["hp", "马力", "英制马力"], dim: UnitDimension::Power, to_base: 0.745_699_871_582_27 },
    UnitDef { canonical: "PS", aliases: &["ps", "公制马力"], dim: UnitDimension::Power, to_base: 0.735_498_75 },

    // 角度（基准 deg）
    UnitDef { canonical: "deg", aliases: &["deg", "°", "度"], dim: UnitDimension::Angle, to_base: 1.0 },
    UnitDef { canonical: "rad", aliases: &["rad", "弧度"], dim: UnitDimension::Angle, to_base: 180.0 / PI },
    UnitDef { canonical: "arcmin", aliases: &["arcmin", "分", "'"], dim: UnitDimension::Angle, to_base: 1.0 / 60.0 },

    // 温度（特殊仿射转换）
    UnitDef { canonical: "°C", aliases: &["c", "°c", "℃", "摄氏度"], dim: UnitDimension::Temperature, to_base: 1.0 },
    UnitDef { canonical: "°F", aliases: &["f", "°f", "℉", "华氏度"], dim: UnitDimension::Temperature, to_base: 1.0 },
    UnitDef { canonical: "K", aliases: &["k", "开尔文"], dim: UnitDimension::Temperature, to_base: 1.0 },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitConversionResult {
    pub input_value: f64,
    pub from_unit: String,
    pub output_value: f64,
    pub to_unit: String,
    pub factor_note: String,
    pub extras: Vec<(String, f64)>,
}

fn find_unit(raw: &str) -> Option<&'static UnitDef> {
    let key = raw.trim().to_ascii_lowercase();
    if key == "丝" {
        // 机加工口语 1 丝 = 0.01 mm = 10 μm（单独处理，避免与 1 μm 混淆）
        return None;
    }
    UNITS
        .iter()
        .find(|u| u.aliases.iter().any(|&a| a == key))
}

/// 工程单位换算，支持常见长度/质量/力/扭矩/压强/功率/角度/温度
pub fn convert_units(value: f64, from_raw: &str, to_raw: &str) -> Result<UnitConversionResult, String> {
    if !value.is_finite() {
        return Err("换算数值无效".to_string());
    }
    // 特殊支持机加工“丝 / 道”（1 丝 = 0.01 mm）
    let from_is_si = matches!(from_raw.trim(), "丝" | "道");
    let to_is_si = matches!(to_raw.trim(), "丝" | "道");
    if from_is_si || to_is_si {
        let mm_val = if from_is_si {
            value * 0.01
        } else {
            let u = find_unit(from_raw).ok_or_else(|| format!("未知单位: {}", from_raw))?;
            if u.dim != UnitDimension::Length {
                return Err(format!("单位 '{}' 与长度单位不兼容", from_raw));
            }
            value * u.to_base
        };
        let (out_val, to_name) = if to_is_si {
            (mm_val / 0.01, "丝 (0.01 mm)".to_string())
        } else {
            let u = find_unit(to_raw).ok_or_else(|| format!("未知单位: {}", to_raw))?;
            if u.dim != UnitDimension::Length {
                return Err(format!("单位 '{}' 与长度单位不兼容", to_raw));
            }
            (mm_val / u.to_base, u.canonical.to_string())
        };
        let from_name = if from_is_si {
            "丝 (0.01 mm)".to_string()
        } else {
            find_unit(from_raw).map(|u| u.canonical).unwrap_or(from_raw).to_string()
        };
        return Ok(UnitConversionResult {
            input_value: value,
            from_unit: from_name,
            output_value: out_val,
            to_unit: to_name,
            factor_note: "1 丝 = 0.01 mm = 10 μm".to_string(),
            extras: vec![
                ("mm".to_string(), mm_val),
                ("μm".to_string(), mm_val * 1000.0),
                ("in".to_string(), mm_val / 25.4),
            ],
        });
    }

    let from = find_unit(from_raw).ok_or_else(|| format!("未知单位 '{}'", from_raw))?;
    let to = find_unit(to_raw).ok_or_else(|| format!("未知单位 '{}'", to_raw))?;
    if from.dim != to.dim {
        return Err(format!(
            "无法将 '{}' 换算为 '{}'（量纲不一致）",
            from.canonical, to.canonical
        ));
    }

    if from.dim == UnitDimension::Temperature {
        let c = match from.canonical {
            "°C" => value,
            "°F" => (value - 32.0) * 5.0 / 9.0,
            "K" => value - 273.15,
            _ => value,
        };
        let out = match to.canonical {
            "°C" => c,
            "°F" => c * 9.0 / 5.0 + 32.0,
            "K" => c + 273.15,
            _ => c,
        };
        return Ok(UnitConversionResult {
            input_value: value,
            from_unit: from.canonical.to_string(),
            output_value: out,
            to_unit: to.canonical.to_string(),
            factor_note: "°F = °C × 9/5 + 32，K = °C + 273.15".to_string(),
            extras: vec![
                ("°C".to_string(), c),
                ("°F".to_string(), c * 9.0 / 5.0 + 32.0),
                ("K".to_string(), c + 273.15),
            ],
        });
    }

    let base_val = value * from.to_base;
    let out_val = base_val / to.to_base;
    let factor = from.to_base / to.to_base;

    let extras: Vec<(String, f64)> = UNITS
        .iter()
        .filter(|u| u.dim == from.dim && u.canonical != from.canonical && u.canonical != to.canonical)
        .take(4)
        .map(|u| (u.canonical.to_string(), base_val / u.to_base))
        .collect();

    Ok(UnitConversionResult {
        input_value: value,
        from_unit: from.canonical.to_string(),
        output_value: out_val,
        to_unit: to.canonical.to_string(),
        factor_note: format!("1 {} = {:.6} {}", from.canonical, factor, to.canonical),
        extras,
    })
}

// ===========================================================================
// 4. 零依赖轻量数学表达式求值器（默认角度制三角函数，贴合机械工程直觉）
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

fn tokenize_math(input: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => { toks.push(Tok::Plus); i += 1; }
            '-' => { toks.push(Tok::Minus); i += 1; }
            '*' | '×' => { toks.push(Tok::Star); i += 1; }
            '/' | '÷' => { toks.push(Tok::Slash); i += 1; }
            '^' => { toks.push(Tok::Caret); i += 1; }
            '(' => { toks.push(Tok::LParen); i += 1; }
            ')' => { toks.push(Tok::RParen); i += 1; }
            ',' => { toks.push(Tok::Comma); i += 1; }
            'π' => { toks.push(Tok::Ident("pi".to_string())); i += 1; }
            _ if c.is_ascii_digit() || c == '.' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                    let save = i;
                    i += 1;
                    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
                        i += 1;
                    }
                    let exp_start = i;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                    if i == exp_start {
                        i = save;
                    }
                }
                let s: String = chars[start..i].iter().collect();
                let v: f64 = s.parse().map_err(|_| format!("无效数字: {}", s))?;
                toks.push(Tok::Num(v));
            }
            _ if c.is_ascii_alphabetic() => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                toks.push(Tok::Ident(ident.to_ascii_lowercase()));
            }
            _ => return Err(format!("无法识别的数学字符: '{}'", c)),
        }
    }
    Ok(toks)
}

struct MathParser<'a> {
    toks: &'a [Tok],
    pos: usize,
    used_trig_deg: bool,
}

impl<'a> MathParser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<&Tok> {
        let t = self.toks.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Plus => {
                    self.next();
                    lhs += self.parse_term()?;
                }
                Tok::Minus => {
                    self.next();
                    lhs -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<f64, String> {
        let mut lhs = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Tok::Star => {
                    self.next();
                    lhs *= self.parse_power()?;
                }
                Tok::Slash => {
                    self.next();
                    let rhs = self.parse_power()?;
                    if rhs.abs() < 1e-15 {
                        return Err("除数不能为 0".to_string());
                    }
                    lhs /= rhs;
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            let exp = self.parse_power()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Tok::Plus) => {
                self.next();
                self.parse_unary()
            }
            Some(Tok::Minus) => {
                self.next();
                Ok(-self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        match self.next().cloned() {
            Some(Tok::Num(v)) => Ok(v),
            Some(Tok::LParen) => {
                let v = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(v),
                    _ => Err("缺少右括号 ')'".to_string()),
                }
            }
            Some(Tok::Ident(name)) => {
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Tok::RParen)) {
                        loop {
                            args.push(self.parse_expr()?);
                            if matches!(self.peek(), Some(Tok::Comma)) {
                                self.next();
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.next(), Some(Tok::RParen)) {
                        return Err(format!("函数 {} 缺少右括号 ')'", name));
                    }
                    self.eval_fn(&name, &args)
                } else {
                    match name.as_str() {
                        "pi" => Ok(PI),
                        "e" => Ok(E),
                        _ => Err(format!("未知常量或函数: '{}'", name)),
                    }
                }
            }
            _ => Err("表达式不完整".to_string()),
        }
    }

    fn eval_fn(&mut self, name: &str, args: &[f64]) -> Result<f64, String> {
        let one = |n: &str| -> Result<f64, String> {
            if args.len() != 1 {
                Err(format!("函数 {} 需要 1 个参数", n))
            } else {
                Ok(args[0])
            }
        };
        match name {
            "sin" => {
                self.used_trig_deg = true;
                Ok(one(name)?.to_radians().sin())
            }
            "cos" => {
                self.used_trig_deg = true;
                Ok(one(name)?.to_radians().cos())
            }
            "tan" => {
                self.used_trig_deg = true;
                Ok(one(name)?.to_radians().tan())
            }
            "asin" => {
                self.used_trig_deg = true;
                let x = one(name)?;
                if !(-1.0..=1.0).contains(&x) {
                    return Err("asin 参数必须在 [-1, 1] 范围内".to_string());
                }
                Ok(x.asin().to_degrees())
            }
            "acos" => {
                self.used_trig_deg = true;
                let x = one(name)?;
                if !(-1.0..=1.0).contains(&x) {
                    return Err("acos 参数必须在 [-1, 1] 范围内".to_string());
                }
                Ok(x.acos().to_degrees())
            }
            "atan" => {
                self.used_trig_deg = true;
                Ok(one(name)?.atan().to_degrees())
            }
            "sinr" => Ok(one(name)?.sin()),
            "cosr" => Ok(one(name)?.cos()),
            "tanr" => Ok(one(name)?.tan()),
            "sqrt" => {
                let x = one(name)?;
                if x < 0.0 {
                    return Err("sqrt 参数不能为负数".to_string());
                }
                Ok(x.sqrt())
            }
            "abs" => Ok(one(name)?.abs()),
            "ln" => {
                let x = one(name)?;
                if x <= 0.0 {
                    return Err("ln 参数必须大于 0".to_string());
                }
                Ok(x.ln())
            }
            "log" | "log10" => {
                let x = one(name)?;
                if x <= 0.0 {
                    return Err("log10 参数必须大于 0".to_string());
                }
                Ok(x.log10())
            }
            "rad" => Ok(one(name)?.to_radians()),
            "deg" => Ok(one(name)?.to_degrees()),
            "hypot" => {
                if args.len() != 2 {
                    return Err("hypot 需要 2 个参数，如 hypot(30, 40)".to_string());
                }
                Ok(args[0].hypot(args[1]))
            }
            _ => Err(format!("不支持的函数: '{}'", name)),
        }
    }
}

/// 数学表达式求值结果：`(结果值, 是否使用了角度制三角函数)`
pub fn evaluate_math_expr(expr: &str) -> Result<(f64, bool), String> {
    let toks = tokenize_math(expr)?;
    if toks.is_empty() {
        return Err("空表达式".to_string());
    }
    let mut parser = MathParser {
        toks: &toks,
        pos: 0,
        used_trig_deg: false,
    };
    let val = parser.parse_expr()?;
    if parser.pos != toks.len() {
        return Err("表达式包含多余的尾部符号".to_string());
    }
    if !val.is_finite() {
        return Err("计算结果溢出或无定义".to_string());
    }
    Ok((val, parser.used_trig_deg))
}
