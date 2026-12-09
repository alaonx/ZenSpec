//! ZenSpec 统一 Spotlight 智能解析器 (`parse_and_evaluate`) 与结构化结果模型。

use serde::{Deserialize, Serialize};

use crate::machining::{
    CuttingInput, calculate_cutting, convert_units, evaluate_math_expr, lookup_roughness_by_ra,
    lookup_roughness_by_rz,
};
use crate::material::{
    MATERIALS, ProfileShape, calculate_profile_weight, find_material,
};
use crate::standard_parts::{
    lookup_bearing, lookup_bearings_by_bore, lookup_bore_circlip, lookup_parallel_key,
    lookup_shaft_circlip,
};
use crate::thread::calculate_metric_thread;
use crate::tolerance::{
    FitEvaluation, FitType, ZoneDeviation, calculate_fit, calculate_zone, fit_cad_copy_formats,
    format_cad_dev_mm, format_dev_um, format_nominal, lookup_general_tolerance,
    zone_cad_copy_formats,
};

/// 速查分类标签（与桌面端顶部分类栏 1:1 对应）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpecCategory {
    All,
    Tolerance,
    Thread,
    StandardPart,
    Material,
    Machining,
}

impl SpecCategory {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::All => "全部速查",
            Self::Tolerance => "公差配合",
            Self::Thread => "螺纹底孔",
            Self::StandardPart => "轴承键槽",
            Self::Material => "材料重量",
            Self::Machining => "切削换算",
        }
    }
}

/// 参数键值对条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecItem {
    pub label: String,
    pub value: String,
    pub note: Option<String>,
    pub highlight: bool,
}

impl SpecItem {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            note: None,
            highlight: false,
        }
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn highlighted(mut self) -> Self {
        self.highlight = true;
        self
    }
}

/// 一键复制动作（第一项作为 Enter 主快捷键复制目标）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CopyAction {
    pub label: String,
    pub text: String,
}

impl CopyAction {
    pub fn new(label: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            text: text.into(),
        }
    }
}

/// 快捷查询示例建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuerySuggestion {
    pub query: String,
    pub description: String,
    pub category: SpecCategory,
}

/// 公差带矢量绘图数据（供 egui::Painter 渲染零线、孔/轴公差带块与间隙/过盈箭头）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToleranceDiagram {
    pub nominal_mm: f64,
    pub hole: Option<DiagramBand>,
    pub shaft: Option<DiagramBand>,
    pub fit_type: Option<FitType>,
    pub max_clearance_um: Option<f64>,
    pub min_clearance_um: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagramBand {
    pub code: String,
    pub upper_um: f64,
    pub lower_um: f64,
    pub is_hole: bool,
}

/// 统一结构化速查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecResult {
    pub query: String,
    pub category: SpecCategory,
    pub title: String,
    pub subtitle: String,
    pub headline_value: String,
    pub summary_badge: Option<String>,
    pub standard_ref: String,
    pub items: Vec<SpecItem>,
    pub copy_actions: Vec<CopyAction>,
    pub diagram: Option<ToleranceDiagram>,
    pub suggestions: Vec<QuerySuggestion>,
    pub notes: Vec<String>,
    pub is_fallback: bool,
}

/// 精选空输入高频示例胶囊
pub fn quick_example_suggestions() -> Vec<QuerySuggestion> {
    vec![
        QuerySuggestion {
            query: "40H7/g6".into(),
            description: "孔轴间隙配合".into(),
            category: SpecCategory::Tolerance,
        },
        QuerySuggestion {
            query: "M8".into(),
            description: "公制螺纹与底孔".into(),
            category: SpecCategory::Thread,
        },
        QuerySuggestion {
            query: "6205".into(),
            description: "深沟球轴承".into(),
            category: SpecCategory::StandardPart,
        },
        QuerySuggestion {
            query: "304 120*50*3".into(),
            description: "不锈钢板重".into(),
            category: SpecCategory::Material,
        },
        QuerySuggestion {
            query: "键 40".into(),
            description: "普通平键与键槽".into(),
            category: SpecCategory::StandardPart,
        },
        QuerySuggestion {
            query: "挡圈 25".into(),
            description: "弹性挡圈沟槽".into(),
            category: SpecCategory::StandardPart,
        },
        QuerySuggestion {
            query: "12.5mm to in".into(),
            description: "长度单位换算".into(),
            category: SpecCategory::Machining,
        },
        QuerySuggestion {
            query: "Ra 1.6".into(),
            description: "粗糙度加工对照".into(),
            category: SpecCategory::Machining,
        },
        QuerySuggestion {
            query: "未注 80".into(),
            description: "ISO 2768 未注公差".into(),
            category: SpecCategory::Tolerance,
        },
    ]
}

/// Spotlight 统一入口：自动识别任意工程表达式并返回结构化卡片结果
pub fn parse_and_evaluate(raw_input: &str) -> SpecResult {
    let input = normalize_input(raw_input);
    if input.is_empty() {
        return SpecResult {
            query: String::new(),
            category: SpecCategory::All,
            title: "ZenSpec 机械工程师极速速查".to_string(),
            subtitle: "输入公差配合、螺纹、轴承、键槽、挡圈、材料重量、切削参数或算式，毫秒级出结果".to_string(),
            headline_value: String::new(),
            summary_badge: Some("100% 离线引擎".to_string()),
            standard_ref: "GB/T 1800 · GB/T 1804 · GB/T 196 · GB/T 276 · GB/T 1096 · GB/T 893/894".to_string(),
            items: Vec::new(),
            copy_actions: Vec::new(),
            diagram: None,
            suggestions: quick_example_suggestions(),
            notes: vec![
                "按 Enter 一键复制主 CAD 标注文本；点击上方分类标签也可使用交互式点选面板。".to_string(),
            ],
            is_fallback: true,
        };
    }

    // 1. GB/T 1804 / ISO 2768 未注公差
    if let Some(res) = try_parse_general_tolerance(&input) {
        return res;
    }

    // 2. 表面粗糙度 Ra / Rz
    if let Some(res) = try_parse_roughness(&input) {
        return res;
    }

    // 3. 车铣钻切削参数
    if let Some(res) = try_parse_cutting(&input) {
        return res;
    }

    // 4. 普通平键 / 键槽
    if let Some(res) = try_parse_key(&input) {
        return res;
    }

    // 5. 弹性挡圈（GB/T 893 / GB/T 894）
    if let Some(res) = try_parse_circlip(&input) {
        return res;
    }

    // 6. 公制螺纹（M2..M64 或 M<d>x<p>）
    if let Some(res) = try_parse_thread(&input) {
        return res;
    }

    // 7. 单位换算（例如 12.5mm to in / 250Nm to kgfm / 10MPa to psi）
    if let Some(res) = try_parse_unit_conversion(&input) {
        return res;
    }

    // 8. GB/T 1800 / ISO 286 公差配合或单公差带（如 40H7/g6、Φ25 g6、100JS7）
    if let Some(res) = try_parse_tolerance(&input) {
        return res;
    }

    // 9. 深沟球轴承（6205、608、轴承 6004、轴承 d25）
    if let Some(res) = try_parse_bearing(&input) {
        return res;
    }

    // 10. 材料密度与型材重量速算（304 120*50*3、45 圆棒 30*200 等）
    if let Some(res) = try_parse_material_weight(&input) {
        return res;
    }

    // 11. 数学表达式求值（sin(30)*50、pi*40、(120+45)/2）
    if let Some(res) = try_parse_math(&input) {
        return res;
    }

    // 12. 兜底模糊建议
    build_fallback_result(&input)
}

fn normalize_input(raw: &str) -> String {
    raw.trim()
        .replace('×', "*")
        .replace('Ｘ', "*")
        .replace('＊', "*")
        .replace('／', "/")
        .replace('（', "(")
        .replace('）', ")")
        .replace('　', " ")
}

// ---------------------------------------------------------------------------
// 1. 未注公差解析
// ---------------------------------------------------------------------------
fn try_parse_general_tolerance(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let prefixes = [
        "未注公差",
        "未注",
        "一般公差",
        "iso2768",
        "iso 2768",
        "2768",
        "gbt1804",
        "gb/t1804",
        "gb/t 1804",
        "1804",
    ];
    let mut rest = None;
    for p in prefixes {
        if lower.starts_with(p) {
            let tail = input[p.len()..].trim();
            if !tail.is_empty() {
                rest = Some(tail);
                break;
            }
        }
    }
    let tail = rest?;
    let first_tok = tail
        .split_whitespace()
        .next()?
        .trim_start_matches(['Φ', 'φ', 'Ø', 'ø', 'd', 'D', 'L', '='])
        .trim_end_matches("mm");
    let nominal: f64 = first_tok.parse().ok()?;

    match lookup_general_tolerance(nominal) {
        Ok(g) => {
            let fmt_opt = |v: Option<f64>| {
                v.map(|x| format!("±{} mm", trim_f64(x)))
                    .unwrap_or_else(|| "标准未定义".to_string())
            };
            let nom_str = format_nominal(g.nominal_mm);
            let m_str = fmt_opt(g.linear_m);
            let items = vec![
                SpecItem::new("线性尺寸分段", g.linear_range_label.clone()),
                SpecItem::new("精密级 f", fmt_opt(g.linear_f)),
                SpecItem::new("中等级 m (机械最常用)", m_str.clone()).highlighted(),
                SpecItem::new("粗糙级 c", fmt_opt(g.linear_c)),
                SpecItem::new("最粗级 v", fmt_opt(g.linear_v)),
                SpecItem::new(
                    "倒圆/倒角 (f / m 级)",
                    fmt_opt(g.chamfer_fm),
                )
                .with_note(g.chamfer_range_label.clone().unwrap_or_default()),
                SpecItem::new("倒圆/倒角 (c / v 级)", fmt_opt(g.chamfer_cv)),
                SpecItem::new(
                    format!("角度未注公差 (短边 {})", g.angle_range_label),
                    format!("f/m: {}  |  c: {}  |  v: {}", g.angle_fm, g.angle_c, g.angle_v),
                ),
            ];
            let copy_actions = vec![
                CopyAction::new("m 级标注", format!("{} {}", nom_str, m_str)),
                CopyAction::new("图纸技术要求", "未注线性公差按 GB/T 1804-m (ISO 2768-mK)".to_string()),
                CopyAction::new("f 级标注", format!("{} {}", nom_str, fmt_opt(g.linear_f))),
            ];
            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::Tolerance,
                title: format!("未注公差 · 基本尺寸 {} mm", nom_str),
                subtitle: format!("线性分段 {}，推荐默认采用 m 级", g.linear_range_label),
                headline_value: format!("m 级 {}", m_str),
                summary_badge: Some("GB/T 1804-m".to_string()),
                standard_ref: "GB/T 1804-2000 / ISO 2768-1:1989".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes: vec!["图纸技术要求常标注：未注公差按 ISO 2768-mK（线性 m 级，形位 K 级）。".to_string()],
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::Tolerance, "未注公差范围错误", msg)),
    }
}

// ---------------------------------------------------------------------------
// 2. 表面粗糙度解析
// ---------------------------------------------------------------------------
fn try_parse_roughness(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let (is_rz, num_part) = if let Some(t) = lower.strip_prefix("ra") {
        (false, t.trim())
    } else if let Some(t) = lower.strip_prefix("rz") {
        (true, t.trim())
    } else if let Some(t) = input.strip_prefix("粗糙度") {
        (false, t.trim())
    } else if let Some(t) = lower.strip_prefix("roughness") {
        (false, t.trim())
    } else {
        return None;
    };

    let clean = num_part
        .trim_start_matches(['=', ':'])
        .trim()
        .trim_end_matches("um")
        .trim_end_matches("μm")
        .trim();
    let val: f64 = clean.parse().ok()?;

    let res = if is_rz {
        lookup_roughness_by_rz(val)
    } else {
        lookup_roughness_by_ra(val)
    };

    match res {
        Ok((g, exact)) => {
            let match_note = if exact {
                "精确匹配标准系列".to_string()
            } else {
                format!("已匹配最接近标准值 Ra {} μm", trim_f64(g.ra_um))
            };
            let items = vec![
                SpecItem::new("轮廓算术平均偏差 Ra", format!("{} μm", trim_f64(g.ra_um))).highlighted(),
                SpecItem::new("微观不平度十点高度 Rz (近似)", format!("{} μm", trim_f64(g.rz_approx_um))),
                SpecItem::new("ISO 粗糙度等级", g.n_grade),
                SpecItem::new("旧国标光洁度符号", g.old_symbol),
                SpecItem::new("典型加工方法", g.machining_methods),
                SpecItem::new("典型应用场景", g.typical_application),
            ];
            let copy_actions = vec![
                CopyAction::new("Ra 标注", format!("Ra {}", trim_f64(g.ra_um))),
                CopyAction::new("Ra/Rz 对照", format!("Ra {} μm (≈ Rz {} μm, {})", trim_f64(g.ra_um), trim_f64(g.rz_approx_um), g.n_grade)),
            ];
            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::Machining,
                title: format!("表面粗糙度 Ra {} μm", trim_f64(g.ra_um)),
                subtitle: match_note,
                headline_value: format!("Ra {} ≈ Rz {} μm ({})", trim_f64(g.ra_um), trim_f64(g.rz_approx_um), g.n_grade),
                summary_badge: Some(g.old_symbol.to_string()),
                standard_ref: "GB/T 1031-2009 / ISO 4287".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes: vec!["经验换算：Rz ≈ 4 × Ra；实际应优先采用 Ra 作为评定主参数。".to_string()],
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::Machining, "粗糙度数值超范围", msg)),
    }
}

// ---------------------------------------------------------------------------
// 3. 车铣钻切削参数解析
// ---------------------------------------------------------------------------
fn try_parse_cutting(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let has_kw = lower.starts_with("切削")
        || lower.starts_with("铣削")
        || lower.starts_with("车削")
        || lower.starts_with("钻孔")
        || lower.starts_with("mill")
        || lower.starts_with("turn")
        || lower.starts_with("cut")
        || lower.starts_with("rpm");
    let has_kv = lower.contains("vc") && (lower.contains('d') || lower.contains("fz"));
    if !has_kw && !has_kv {
        return None;
    }

    let mut d: Option<f64> = None;
    let mut vc: Option<f64> = None;
    let mut fz: Option<f64> = None;
    let mut z: Option<u32> = None;
    let mut ap: Option<f64> = None;
    let mut ae: Option<f64> = None;

    for tok in lower.split_whitespace() {
        let t = tok.replace('=', "");
        if let Some(v) = t.strip_prefix("vc").and_then(|s| s.parse::<f64>().ok()) {
            vc = Some(v);
        } else if let Some(v) = t.strip_prefix("fz").and_then(|s| s.parse::<f64>().ok()) {
            fz = Some(v);
        } else if let Some(v) = t.strip_prefix("fn").and_then(|s| s.parse::<f64>().ok()) {
            fz = Some(v);
        } else if let Some(v) = t.strip_prefix("ap").and_then(|s| s.parse::<f64>().ok()) {
            ap = Some(v);
        } else if let Some(v) = t.strip_prefix("ae").and_then(|s| s.parse::<f64>().ok()) {
            ae = Some(v);
        } else if let Some(v) = t.strip_prefix('d').and_then(|s| s.parse::<f64>().ok()) {
            d = Some(v);
        } else if let Some(v) = t.strip_prefix('z').and_then(|s| s.parse::<u32>().ok()) {
            z = Some(v);
        } else if let Some(v) = t.strip_prefix('f').and_then(|s| s.parse::<f64>().ok()) {
            fz = Some(v);
        }
    }

    let (Some(diameter_mm), Some(vc_m_min)) = (d, vc) else {
        if has_kw {
            return Some(error_result(
                input,
                SpecCategory::Machining,
                "切削参数格式提示",
                "请输入直径 d 和线速度 vc，例如：切削 d10 vc120 fz0.05 z4（可选 ap2 ae6）".to_string(),
            ));
        }
        return None;
    };

    let fz_mm = fz.unwrap_or(0.05);
    let flutes_z = z.unwrap_or(if lower.starts_with("车") || lower.starts_with("turn") {
        1
    } else {
        4
    });

    match calculate_cutting(CuttingInput {
        diameter_mm,
        vc_m_min,
        fz_mm,
        flutes_z,
        ap_mm: ap,
        ae_mm: ae,
    }) {
        Ok(c) => {
            let mut items = vec![
                SpecItem::new("主轴转速 n", format!("{:.0} rpm", c.rpm))
                    .with_note("n = 1000 × Vc / (π × D)")
                    .highlighted(),
                SpecItem::new("进给速度 Vf", format!("{:.1} mm/min", c.feed_rate_mm_min))
                    .with_note("Vf = n × fz × z")
                    .highlighted(),
                SpecItem::new("每转进给 fn", format!("{:.3} mm/rev", c.feed_per_rev_mm)),
                SpecItem::new("输入直径 D", format!("Ø{} mm", trim_f64(c.input.diameter_mm))),
                SpecItem::new("切削线速度 Vc", format!("{} m/min", trim_f64(c.input.vc_m_min))),
                SpecItem::new(
                    "每齿进给 fz / 刃数 z",
                    format!("{} mm/z × {} 刃", trim_f64(c.input.fz_mm), c.input.flutes_z),
                ),
            ];
            if let Some(mrr) = c.mrr_cm3_min {
                items.push(
                    SpecItem::new("材料去除率 MRR", format!("{:.2} cm³/min", mrr))
                        .with_note("MRR = ap × ae × Vf / 1000")
                        .highlighted(),
                );
            }
            let copy_actions = vec![
                CopyAction::new("G 代码参数", format!("S{:.0} F{:.0}", c.rpm, c.feed_rate_mm_min)),
                CopyAction::new(
                    "完整工艺参数",
                    format!(
                        "D{} Z{} | Vc={} m/min, n={:.0} rpm, fz={}, Vf={:.0} mm/min",
                        trim_f64(c.input.diameter_mm),
                        c.input.flutes_z,
                        trim_f64(c.input.vc_m_min),
                        c.rpm,
                        trim_f64(c.input.fz_mm),
                        c.feed_rate_mm_min
                    ),
                ),
            ];
            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::Machining,
                title: format!(
                    "切削参数 · Ø{} / Vc={} m/min",
                    trim_f64(c.input.diameter_mm),
                    trim_f64(c.input.vc_m_min)
                ),
                subtitle: format!("{} 刃 · fz={} mm/z", c.input.flutes_z, trim_f64(c.input.fz_mm)),
                headline_value: format!("S{:.0} rpm  ·  F{:.0} mm/min", c.rpm, c.feed_rate_mm_min),
                summary_badge: Some("CNC 工艺速算".to_string()),
                standard_ref: "ISO 3002 金属切削基础公式".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes: vec![
                    "参考线速度 Vc（硬质合金立铣刀）：铝 250~500、碳钢 100~160、304不锈钢 60~100、钛合金 35~60 m/min。".to_string(),
                ],
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::Machining, "切削参数无效", msg)),
    }
}

// ---------------------------------------------------------------------------
// 4. 普通平键与键槽解析（GB/T 1096）
// ---------------------------------------------------------------------------
fn try_parse_key(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let prefixes = ["普通平键", "平键", "键槽", "键", "keyway", "key"];
    let mut rest = None;
    for p in prefixes {
        if lower.starts_with(p) {
            let tail = input[p.len()..].trim();
            if !tail.is_empty() {
                rest = Some(tail);
                break;
            }
        }
    }
    let tail = rest?;
    let num_str = tail
        .split_whitespace()
        .next()?
        .trim_start_matches(['Φ', 'φ', 'Ø', 'ø', 'd', 'D', '='])
        .trim_end_matches("mm");
    let shaft_d: f64 = num_str.parse().ok()?;

    match lookup_parallel_key(shaft_d) {
        Ok(k) => {
            let d_str = format_nominal(shaft_d);
            let shaft_bottom = shaft_d - k.t1;
            let hub_top = shaft_d + k.t2;
            let items = vec![
                SpecItem::new("键截面 b × h", format!("{} × {} mm", trim_f64(k.b), trim_f64(k.h)))
                    .with_note("键宽 b 公差 h9")
                    .highlighted(),
                SpecItem::new("适用轴径范围", format!("({:.0}, {:.0}] mm", k.d_min, k.d_max)),
                SpecItem::new("轴键槽深 t1", format!("{} (+{}/0) mm", trim_f64(k.t1), trim_f64(k.t1_tol)))
                    .with_note(format!("轴槽底至对侧外圆 d - t1 = {:.2} mm", shaft_bottom))
                    .highlighted(),
                SpecItem::new("毂键槽深 t2", format!("{} (+{}/0) mm", trim_f64(k.t2), trim_f64(k.t2_tol)))
                    .with_note(format!("毂槽顶至对侧孔壁 d + t2 = {:.2} mm", hub_top))
                    .highlighted(),
                SpecItem::new("一般联接槽宽公差", "轴槽 N9 / 毂槽 JS9"),
                SpecItem::new("较紧/较松联接槽宽公差", "较紧: P9/P9  |  较松: H9/D10"),
                SpecItem::new("槽底最大圆角 r_max", format!("{} mm", trim_f64(k.r_max))),
            ];
            let copy_actions = vec![
                CopyAction::new(
                    "键槽标注",
                    format!("键 {}×{} (轴槽深 t1={}+{}/0, 毂槽深 t2={}+{}/0)", trim_f64(k.b), trim_f64(k.h), trim_f64(k.t1), trim_f64(k.t1_tol), trim_f64(k.t2), trim_f64(k.t2_tol)),
                ),
                CopyAction::new("平键代号", format!("键 GB/T 1096 A{}×{}×L", trim_f64(k.b), trim_f64(k.h))),
                CopyAction::new("d-t1 / d+t2", format!("d-t1={:.2} mm / d+t2={:.2} mm", shaft_bottom, hub_top)),
            ];
            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::StandardPart,
                title: format!("普通平键与键槽 · 轴径 Ø{} mm", d_str),
                subtitle: format!("适用轴段 ({:.0}, {:.0}] mm", k.d_min, k.d_max),
                headline_value: format!("b×h = {}×{}  |  t1={} / t2={} mm", trim_f64(k.b), trim_f64(k.h), trim_f64(k.t1), trim_f64(k.t2)),
                summary_badge: Some("GB/T 1096".to_string()),
                standard_ref: "GB/T 1096-2003 / GB/T 1095-2003".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes: vec!["键长度 L 应按标准系列选取（略短于轮毂长度 5~10 mm），A 型为双圆头、B 型为平头。".to_string()],
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::StandardPart, "平键轴径超范围", msg)),
    }
}

// ---------------------------------------------------------------------------
// 5. 弹性挡圈解析（GB/T 893 / GB/T 894）
// ---------------------------------------------------------------------------
fn try_parse_circlip(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let (mode, tail) = if let Some(t) = input.strip_prefix("轴用挡圈").or_else(|| input.strip_prefix("轴挡圈")) {
        ("shaft", t.trim())
    } else if let Some(t) = input.strip_prefix("孔用挡圈").or_else(|| input.strip_prefix("孔挡圈")) {
        ("bore", t.trim())
    } else if let Some(t) = lower.strip_prefix("gb/t894").or_else(|| lower.strip_prefix("gbt894")).or_else(|| lower.strip_prefix("894")) {
        ("shaft", t.trim())
    } else if let Some(t) = lower.strip_prefix("gb/t893").or_else(|| lower.strip_prefix("gbt893")).or_else(|| lower.strip_prefix("893")) {
        ("bore", t.trim())
    } else if let Some(t) = input.strip_prefix("挡圈").or_else(|| input.strip_prefix("卡簧")) {
        ("both", t.trim())
    } else if let Some(t) = lower.strip_prefix("circlip").or_else(|| lower.strip_prefix("retaining")) {
        ("both", t.trim())
    } else {
        return None;
    };

    if tail.is_empty() {
        return None;
    }
    let num_str = tail
        .split_whitespace()
        .next()?
        .trim_start_matches(['Φ', 'φ', 'Ø', 'ø', 'd', 'D', '='])
        .trim_end_matches("mm");
    let nominal: f64 = num_str.parse().ok()?;

    let shaft = if mode != "bore" { lookup_shaft_circlip(nominal) } else { None };
    let bore = if mode != "shaft" { lookup_bore_circlip(nominal) } else { None };

    if shaft.is_none() && bore.is_none() {
        return Some(error_result(
            input,
            SpecCategory::StandardPart,
            "未收录该挡圈公称规格",
            format!("未找到公称直径 {} mm 的弹性挡圈，请尝试常用标准直径（8~150 mm，如 12/15/20/25/30/35/40/50/52）", format_nominal(nominal)),
        ));
    }

    let mut items = Vec::new();
    let mut copy_actions = Vec::new();
    let mut headline_parts = Vec::new();

    if let Some(s) = shaft {
        headline_parts.push(format!("轴用 d2={} (0/{})", trim_f64(s.groove_d), trim_f64(s.groove_d_tol)));
        items.push(
            SpecItem::new("【轴用 GB/T 894】挡圈厚 s", format!("{} mm", trim_f64(s.s)))
                .with_note("DIN 471 等效"),
        );
        items.push(
            SpecItem::new("【轴用】沟槽直径 d2", format!("Ø{} (0 / {}) mm", trim_f64(s.groove_d), trim_f64(s.groove_d_tol)))
                .highlighted(),
        );
        items.push(SpecItem::new(
            "【轴用】沟槽宽 m / 最小槽肩 n",
            format!("m >= {:.2} mm (H13)  |  n >= {} mm", s.groove_m_min, trim_f64(s.edge_n_min)),
        ));
        copy_actions.push(CopyAction::new(
            "轴用挡圈代号",
            format!("挡圈 {} GB/T 894 (沟槽 Ø{} 0/{}, 宽 {:.2} H13)", format_nominal(nominal), trim_f64(s.groove_d), trim_f64(s.groove_d_tol), s.groove_m_min),
        ));
    }

    if let Some(b) = bore {
        headline_parts.push(format!("孔用 D2={} (+{}/0)", trim_f64(b.groove_d), trim_f64(b.groove_d_tol)));
        items.push(
            SpecItem::new("【孔用 GB/T 893】挡圈厚 s", format!("{} mm", trim_f64(b.s)))
                .with_note("DIN 472 等效"),
        );
        items.push(
            SpecItem::new("【孔用】沟槽直径 D2", format!("Ø{} (+{} / 0) mm", trim_f64(b.groove_d), trim_f64(b.groove_d_tol)))
                .highlighted(),
        );
        items.push(SpecItem::new(
            "【孔用】沟槽宽 m / 最小槽肩 n",
            format!("m >= {:.2} mm (H13)  |  n >= {} mm", b.groove_m_min, trim_f64(b.edge_n_min)),
        ));
        copy_actions.push(CopyAction::new(
            "孔用挡圈代号",
            format!("挡圈 {} GB/T 893 (沟槽 Ø{} +{}/0, 宽 {:.2} H13)", format_nominal(nominal), trim_f64(b.groove_d), trim_f64(b.groove_d_tol), b.groove_m_min),
        ));
    }

    Some(SpecResult {
        query: input.to_string(),
        category: SpecCategory::StandardPart,
        title: format!("弹性挡圈与沟槽 · 公称 Ø{} mm", format_nominal(nominal)),
        subtitle: "同时核对轴用 (GB/T 894) 与孔用 (GB/T 893) 沟槽参数".to_string(),
        headline_value: headline_parts.join("  |  "),
        summary_badge: Some("GB/T 893 / 894".to_string()),
        standard_ref: "GB/T 894-2017 (轴用) / GB/T 893-2017 (孔用)".to_string(),
        items,
        copy_actions,
        diagram: None,
        suggestions: vec![],
        notes: vec!["沟槽宽度公差通常取 H13；高转速或冲击工况建议适当加大槽肩边缘宽度 n。".to_string()],
        is_fallback: false,
    })
}

// ---------------------------------------------------------------------------
// 6. 公制螺纹解析（GB/T 196 / ISO 68-1）
// ---------------------------------------------------------------------------
fn try_parse_thread(input: &str) -> Option<SpecResult> {
    let trimmed = input
        .trim()
        .trim_start_matches("螺纹")
        .trim_start_matches("底孔")
        .trim_start_matches("三针")
        .trim_start_matches("thread")
        .trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() < 2 || !(bytes[0] == b'M' || bytes[0] == b'm') {
        return None;
    }
    let body = &trimmed[1..];
    if !body.chars().next()?.is_ascii_digit() {
        return None;
    }

    // 切分 M<d> 或 M<d>x<p> / M<d>*<p>
    let (d_str, p_opt) = if let Some(idx) = body.find(['x', 'X', '*']) {
        let d_part = body[..idx].trim();
        let p_part = body[idx + 1..].split_whitespace().next()?.trim();
        (d_part, Some(p_part.parse::<f64>().ok()?))
    } else {
        let d_part = body.split_whitespace().next()?.trim();
        (d_part, None)
    };

    let nominal_d: f64 = d_str.parse().ok()?;
    match calculate_metric_thread(nominal_d, p_opt) {
        Ok(t) => {
            let mut items = vec![
                SpecItem::new("公称大径 D / 螺距 P", format!("D = {} mm  |  P = {} mm", trim_f64(t.major_d), trim_f64(t.pitch_p)))
                    .highlighted(),
                SpecItem::new("理论中径 d2", format!("{:.4} mm", t.pitch_d2))
                    .with_note("d2 = D - 0.649519 × P")
                    .highlighted(),
                SpecItem::new("理论小径 d1", format!("{:.4} mm", t.minor_d1))
                    .with_note("d1 = D - 1.082532 × P"),
                SpecItem::new("切削攻丝底孔", format!("Ø{} mm", trim_f64(t.tap_drill_cut)))
                    .with_note("钢件/常规切削丝锥推荐")
                    .highlighted(),
                SpecItem::new(
                    "挤压攻丝底孔",
                    format!("Ø{:.2} mm ({:.2} ~ {:.2})", t.tap_drill_form, t.tap_drill_form_min, t.tap_drill_form_max),
                )
                .with_note("塑性材料无屑挤压丝锥"),
            ];

            if let Some((f, m, c)) = t.clearance_holes {
                items.push(
                    SpecItem::new(
                        "光孔 / 过孔 (GB/T 5277)",
                        format!("精 Ø{}  |  中 Ø{}  |  粗 Ø{} mm", trim_f64(f), trim_f64(m), trim_f64(c)),
                    )
                    .with_note("推荐常规采用中级过孔"),
                );
            }
            if let Some((cb_d, cb_h, hex_s)) = t.socket_head_cbore {
                items.push(
                    SpecItem::new(
                        "内六角圆柱头沉孔 (GB/T 70.1)",
                        format!("沉孔 Ø{} × 深 {} mm (扳手 S={})", trim_f64(cb_d), trim_f64(cb_h), trim_f64(hex_s)),
                    ),
                );
            }

            items.push(
                SpecItem::new(
                    "三针最佳针径 / 推荐标准针径",
                    format!("最佳 d0 = {:.3} mm  |  推荐标准 d0 = {:.3} mm", t.wire_best_d0, t.wire_std_d0),
                )
                .with_note("d0 = 0.57735 × P"),
            );
            items.push(
                SpecItem::new(
                    "三针测量 M 值 (对应理论 d2)",
                    format!("标准针 M = {:.4} mm  |  最佳针 M = {:.4} mm", t.wire_m_std, t.wire_m_best),
                )
                .with_note("M = d2 + 3·d0 - 0.866025·P"),
            );

            let short_code = if t.is_fine {
                format!("M{}×{}", trim_f64(t.major_d), trim_f64(t.pitch_p))
            } else {
                format!("M{}", trim_f64(t.major_d))
            };
            let mut copy_actions = vec![
                CopyAction::new("螺纹+底孔标注", format!("{} 底孔 Ø{}", short_code, trim_f64(t.tap_drill_cut))),
                CopyAction::new("CAD 螺纹代号", format!("{}-6H", short_code)),
                CopyAction::new("三针参数", format!("{} d0={:.3} M={:.4} mm", short_code, t.wire_std_d0, t.wire_m_std)),
            ];
            if let Some((cb_d, cb_h, _)) = t.socket_head_cbore {
                if let Some((_, mid_hole, _)) = t.clearance_holes {
                    copy_actions.push(CopyAction::new(
                        "沉头孔标注",
                        format!("Ø{} 穿 / 沉孔 Ø{}×{} ({})", trim_f64(mid_hole), trim_f64(cb_d), trim_f64(cb_h), short_code),
                    ));
                }
            }

            let mut notes = Vec::new();
            if !t.related_fine_pitches.is_empty() {
                let fines: Vec<String> = t
                    .related_fine_pitches
                    .iter()
                    .map(|p| format!("M{}x{}", trim_f64(t.major_d), trim_f64(*p)))
                    .collect();
                notes.push(format!("常用细牙规格：{}", fines.join("、")));
            }
            notes.push("铸铁或脆性材料攻丝底孔可减小 0.05~0.1 mm，不锈钢粘性材料可适当放大 0.05~0.1 mm。".to_string());

            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::Thread,
                title: format!("公制普通螺纹 · {}", t.designation),
                subtitle: if t.is_fine { "细牙普通螺纹".to_string() } else { "粗牙普通螺纹".to_string() },
                headline_value: format!("切削底孔 Ø{} mm  ·  中径 {:.3} mm", trim_f64(t.tap_drill_cut), t.pitch_d2),
                summary_badge: Some(if t.is_fine { "细牙 Fine".to_string() } else { "粗牙 Coarse".to_string() }),
                standard_ref: "GB/T 196-2003 / ISO 68-1 · GB/T 5277 · GB/T 152.2".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes,
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::Thread, "螺纹规格错误", msg)),
    }
}

// ---------------------------------------------------------------------------
// 7. 工程单位换算解析
// ---------------------------------------------------------------------------
fn try_parse_unit_conversion(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let sep_positions = [
        (" to ", 4),
        (" -> ", 4),
        ("->", 2),
        (" 转 ", 5),
        ("转", 3),
        (" in ", 4),
    ];

    let (lhs, rhs) = sep_positions.iter().find_map(|(sep, _)| {
        let idx = lower.find(sep)?;
        let left = input[..idx].trim();
        let right = input[idx + sep.len()..].trim();
        if !left.is_empty() && !right.is_empty() {
            Some((left, right))
        } else {
            None
        }
    })?;

    // 从 lhs 拆分数值 + 单位（如 "12.5mm" 或 "12.5 mm"）
    let mut num_end = 0;
    for (i, ch) in lhs.char_indices() {
        if ch.is_ascii_digit() || ch == '.' || (i == 0 && (ch == '-' || ch == '+')) {
            num_end = i + ch.len_utf8();
        } else {
            break;
        }
    }
    if num_end == 0 {
        return None;
    }
    let val: f64 = lhs[..num_end].parse().ok()?;
    let from_unit = lhs[num_end..].trim();
    let to_unit = rhs.trim();
    if from_unit.is_empty() || to_unit.is_empty() {
        return None;
    }

    match convert_units(val, from_unit, to_unit) {
        Ok(u) => {
            let out_str = format_eng_number(u.output_value);
            let mut items = vec![
                SpecItem::new(
                    "换算结果",
                    format!("{} {} = {} {}", format_eng_number(u.input_value), u.from_unit, out_str, u.to_unit),
                )
                .highlighted(),
                SpecItem::new("换算基准系数", u.factor_note.clone()),
            ];
            for (unit, v) in &u.extras {
                items.push(SpecItem::new(format!("等效 ({})", unit), format!("{} {}", format_eng_number(*v), unit)));
            }
            let copy_actions = vec![
                CopyAction::new("纯结果数值", out_str.clone()),
                CopyAction::new("带单位结果", format!("{} {}", out_str, u.to_unit)),
                CopyAction::new("完整等式", format!("{} {} = {} {}", format_eng_number(u.input_value), u.from_unit, out_str, u.to_unit)),
            ];
            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::Machining,
                title: format!("单位换算 · {} -> {}", u.from_unit, u.to_unit),
                subtitle: u.factor_note,
                headline_value: format!("{} {}", out_str, u.to_unit),
                summary_badge: Some("工程换算".to_string()),
                standard_ref: "SI / ISO 80000 国际单位制换算基准".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes: vec![],
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::Machining, "单位换算错误", msg)),
    }
}

// ---------------------------------------------------------------------------
// 8. GB/T 1800 / ISO 286 公差配合解析
// ---------------------------------------------------------------------------
fn try_parse_tolerance(input: &str) -> Option<SpecResult> {
    let cleaned = input
        .trim()
        .trim_start_matches(['Φ', 'φ', 'Ø', 'ø'])
        .trim();

    // 提取开头公称尺寸数值
    let mut num_end = 0;
    for (i, ch) in cleaned.char_indices() {
        if ch.is_ascii_digit() || ch == '.' {
            num_end = i + ch.len_utf8();
        } else {
            break;
        }
    }
    if num_end == 0 {
        return None;
    }
    let nominal_mm: f64 = cleaned[..num_end].parse().ok()?;
    let rest = cleaned[num_end..].trim();
    if rest.is_empty() {
        return None;
    }
    // 排除明显属于其他语法的后缀（如带 * 尺寸串、带中文、带算术运算符）
    if !rest
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | ' '))
    {
        return None;
    }
    // 首字符必须是 ASCII 字母（公差带字母代号）
    if !rest.chars().next()?.is_ascii_alphabetic() {
        return None;
    }

    // 检查是否配合对（通过 `/`、`-` 或空格分隔两个公差带）
    let parts: Vec<&str> = rest
        .split(['/', '-', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();

    if parts.len() == 2 && looks_like_zone_token(parts[0]) && looks_like_zone_token(parts[1]) {
        return match calculate_fit(nominal_mm, parts[0], parts[1]) {
            Ok(fit) => Some(build_fit_spec_result(input, &fit)),
            Err(msg) => Some(error_result(input, SpecCategory::Tolerance, "公差配合参数无效", msg)),
        };
    }

    if parts.len() == 1 && looks_like_zone_token(parts[0]) {
        return match calculate_zone(nominal_mm, parts[0]) {
            Ok(zone) => Some(build_zone_spec_result(input, &zone)),
            Err(msg) => Some(error_result(input, SpecCategory::Tolerance, "公差带查询无效", msg)),
        };
    }

    None
}

fn looks_like_zone_token(tok: &str) -> bool {
    let split = match tok.find(|c: char| c.is_ascii_digit()) {
        Some(i) if i > 0 => i,
        _ => return false,
    };
    let letters = &tok[..split];
    let digits = &tok[split..];
    letters.len() <= 2
        && letters.chars().all(|c| c.is_ascii_alphabetic())
        && !digits.is_empty()
        && digits.len() <= 2
        && digits.chars().all(|c| c.is_ascii_digit())
}

fn build_zone_spec_result(input: &str, z: &ZoneDeviation) -> SpecResult {
    let nom = format_nominal(z.nominal_mm);
    let kind_zh = if z.is_hole { "孔 (Hole)" } else { "轴 (Shaft)" };
    let up_sym = if z.is_hole { "ES" } else { "es" };
    let lo_sym = if z.is_hole { "EI" } else { "ei" };

    let items = vec![
        SpecItem::new(
            format!("上偏差 {}", up_sym),
            format!("{} μm  ({} mm)", format_dev_um(z.upper_um), format_cad_dev_mm(z.upper_um)),
        )
        .highlighted(),
        SpecItem::new(
            format!("下偏差 {}", lo_sym),
            format!("{} μm  ({} mm)", format_dev_um(z.lower_um), format_cad_dev_mm(z.lower_um)),
        )
        .highlighted(),
        SpecItem::new(
            format!("标准公差 {}", z.grade.display_name()),
            format!("{} μm  ({:.4} mm)", trim_f64(z.it_um), z.it_um / 1000.0),
        ),
        SpecItem::new("最大极限尺寸", format!("{:.4} mm", z.max_mm)),
        SpecItem::new("最小极限尺寸", format!("{:.4} mm", z.min_mm)),
        SpecItem::new("中值尺寸 / 分段", format!("{:.4} mm  |  {}", z.mean_mm, z.size_range_label)),
    ];

    let copy_actions = zone_cad_copy_formats(z)
        .into_iter()
        .map(|(l, t)| CopyAction::new(l, t))
        .collect();

    let band = DiagramBand {
        code: z.zone_code.clone(),
        upper_um: z.upper_um,
        lower_um: z.lower_um,
        is_hole: z.is_hole,
    };

    SpecResult {
        query: input.to_string(),
        category: SpecCategory::Tolerance,
        title: format!("Ø{}{} · {}公差带", nom, z.zone_code, kind_zh),
        subtitle: format!("基本尺寸段 {} · 公差等级 {}", z.size_range_label, z.grade.display_name()),
        headline_value: format!(
            "{} / {} μm  ({} / {} mm)",
            format_dev_um(z.upper_um),
            format_dev_um(z.lower_um),
            format_cad_dev_mm(z.upper_um),
            format_cad_dev_mm(z.lower_um)
        ),
        summary_badge: Some(if z.is_hole { "基准孔/孔带".to_string() } else { "基准轴/轴带".to_string() }),
        standard_ref: "GB/T 1800.1 / 1800.2-2020 · ISO 286-1 / 286-2:2010".to_string(),
        items,
        copy_actions,
        diagram: Some(ToleranceDiagram {
            nominal_mm: z.nominal_mm,
            hole: if z.is_hole { Some(band.clone()) } else { None },
            shaft: if !z.is_hole { Some(band) } else { None },
            fit_type: None,
            max_clearance_um: None,
            min_clearance_um: None,
        }),
        suggestions: vec![],
        notes: vec![format!("提示：可输入 {}{}/g6 或 {}{}/k6 直接评估孔轴配合性质。", nom, if z.is_hole { &z.zone_code } else { "H7" }, nom, if z.is_hole { &z.zone_code } else { "H7" })],
        is_fallback: false,
    }
}

fn build_fit_spec_result(input: &str, f: &FitEvaluation) -> SpecResult {
    let nom = format_nominal(f.nominal_mm);
    let (ext1_label, ext1_val, ext2_label, ext2_val) = match f.fit_type {
        FitType::Clearance => (
            "最大间隙 Xmax",
            format!("{} μm ({} mm)", format_dev_um(f.max_clearance_um), format_cad_dev_mm(f.max_clearance_um)),
            "最小间隙 Xmin",
            format!("{} μm ({} mm)", format_dev_um(f.min_clearance_um), format_cad_dev_mm(f.min_clearance_um)),
        ),
        FitType::Transition => (
            "最大间隙 Xmax",
            format!("{} μm ({} mm)", format_dev_um(f.max_clearance_um), format_cad_dev_mm(f.max_clearance_um)),
            "最大过盈 Ymax",
            format!("{} μm ({} mm)", format_dev_um(f.min_clearance_um), format_cad_dev_mm(f.min_clearance_um)),
        ),
        FitType::Interference => (
            "最小过盈 Ymin",
            format!("{} μm ({} mm)", format_dev_um(f.max_clearance_um), format_cad_dev_mm(f.max_clearance_um)),
            "最大过盈 Ymax",
            format!("{} μm ({} mm)", format_dev_um(f.min_clearance_um), format_cad_dev_mm(f.min_clearance_um)),
        ),
    };

    let items = vec![
        SpecItem::new(
            format!("孔 {} (ES / EI)", f.hole.zone_code),
            format!(
                "{} / {} μm  ({:.4} ~ {:.4} mm)",
                format_dev_um(f.hole.upper_um),
                format_dev_um(f.hole.lower_um),
                f.hole.min_mm,
                f.hole.max_mm
            ),
        )
        .highlighted(),
        SpecItem::new(
            format!("轴 {} (es / ei)", f.shaft.zone_code),
            format!(
                "{} / {} μm  ({:.4} ~ {:.4} mm)",
                format_dev_um(f.shaft.upper_um),
                format_dev_um(f.shaft.lower_um),
                f.shaft.min_mm,
                f.shaft.max_mm
            ),
        )
        .highlighted(),
        SpecItem::new(ext1_label, ext1_val.clone()).highlighted(),
        SpecItem::new(ext2_label, ext2_val.clone()).highlighted(),
        SpecItem::new(
            "配合公差 Tf",
            format!(
                "{} μm  ({}={} + {}={})",
                trim_f64(f.fit_tolerance_um),
                f.hole.grade.display_name(),
                trim_f64(f.hole.it_um),
                f.shaft.grade.display_name(),
                trim_f64(f.shaft.it_um)
            ),
        ),
        SpecItem::new("基本尺寸分段", f.hole.size_range_label.clone()),
    ];

    let copy_actions = fit_cad_copy_formats(f)
        .into_iter()
        .map(|(l, t)| CopyAction::new(l, t))
        .collect();

    SpecResult {
        query: input.to_string(),
        category: SpecCategory::Tolerance,
        title: format!("Ø{}{}/{} · {}", nom, f.hole.zone_code, f.shaft.zone_code, f.fit_type.label_zh()),
        subtitle: format!("{} · 尺寸段 {}", f.fit_type.label_en(), f.hole.size_range_label),
        headline_value: format!("{}  |  {}", ext1_val.split(' ').take(2).collect::<Vec<_>>().join(" "), ext2_val.split(' ').take(2).collect::<Vec<_>>().join(" ")),
        summary_badge: Some(f.fit_type.label_zh().to_string()),
        standard_ref: "GB/T 1800.1 / 1800.2-2020 · ISO 286-1 / 286-2:2010".to_string(),
        items,
        copy_actions,
        diagram: Some(ToleranceDiagram {
            nominal_mm: f.nominal_mm,
            hole: Some(DiagramBand {
                code: f.hole.zone_code.clone(),
                upper_um: f.hole.upper_um,
                lower_um: f.hole.lower_um,
                is_hole: true,
            }),
            shaft: Some(DiagramBand {
                code: f.shaft.zone_code.clone(),
                upper_um: f.shaft.upper_um,
                lower_um: f.shaft.lower_um,
                is_hole: false,
            }),
            fit_type: Some(f.fit_type),
            max_clearance_um: Some(f.max_clearance_um),
            min_clearance_um: Some(f.min_clearance_um),
        }),
        suggestions: vec![],
        notes: vec!["正值表示间隙（孔大于轴），负值表示过盈（轴大于孔）。".to_string()],
        is_fallback: false,
    }
}

// ---------------------------------------------------------------------------
// 9. 深沟球轴承解析（GB/T 276）
// ---------------------------------------------------------------------------
fn try_parse_bearing(input: &str) -> Option<SpecResult> {
    let lower = input.to_ascii_lowercase();
    let explicit_kw = input.starts_with("轴承") || lower.starts_with("bearing");
    let token = if explicit_kw {
        input
            .trim_start_matches("轴承")
            .trim_start_matches("bearing")
            .trim_start_matches("BEARING")
            .trim()
    } else {
        input.trim()
    };

    // 直接型号精确匹配（如 6205、608、6004-2RS）
    if let Some(b) = lookup_bearing(token) {
        let items = vec![
            SpecItem::new("外形尺寸 d × D × B", format!("Ø{} × Ø{} × {} mm", trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b)))
                .highlighted(),
            SpecItem::new("最小安装倒角 r_min", format!("{} mm", trim_f64(b.r_min))),
            SpecItem::new("额定动载荷 Cr", format!("{} kN", trim_f64(b.cr_kn))).highlighted(),
            SpecItem::new("额定静载荷 C0r", format!("{} kN", trim_f64(b.c0r_kn))),
            SpecItem::new("推荐轴肩 / 孔肩定位", format!("轴肩 da >= Ø{} mm  |  孔肩 Da <= Ø{} mm", trim_f64(b.shaft_shoulder_min()), trim_f64(b.housing_shoulder_max()))),
            SpecItem::new("常用安装配合推荐", "内圈旋转轴：k5 / k6 / js5  |  座孔：H7 / J7"),
        ];
        let copy_actions = vec![
            CopyAction::new("轴承型号与尺寸", format!("深沟球轴承 {} ({}×{}×{} mm)", b.code, trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b))),
            CopyAction::new("BOM 规格", format!("GB/T 276 轴承 {} (d={} D={} B={})", b.code, trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b))),
            CopyAction::new("配合查询", format!("{}H7/k6", trim_f64(b.d))),
        ];
        return Some(SpecResult {
            query: input.to_string(),
            category: SpecCategory::StandardPart,
            title: format!("深沟球轴承 · {}", b.code),
            subtitle: format!("内径 d={} mm · 外径 D={} mm · 宽度 B={} mm", trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b)),
            headline_value: format!("{} × {} × {} mm", trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b)),
            summary_badge: Some("GB/T 276".to_string()),
            standard_ref: "GB/T 276-2013 / ISO 15 深沟球轴承".to_string(),
            items,
            copy_actions,
            diagram: None,
            suggestions: vec![],
            notes: vec!["常见密封后缀：-2Z / ZZ 为双面防尘盖，-2RS / -2RSH 为双面接触式橡胶密封圈。".to_string()],
            is_fallback: false,
        });
    }

    // 支持按内径反查：如 `轴承 d25` 或 `轴承 25`
    if explicit_kw {
        let bore_str = token.trim_start_matches(['d', 'D', 'Φ', 'φ', 'Ø', 'ø', '=']).trim();
        if let Ok(bore) = bore_str.parse::<f64>() {
            let matches = lookup_bearings_by_bore(bore);
            if !matches.is_empty() {
                let items: Vec<SpecItem> = matches
                    .iter()
                    .map(|b| {
                        SpecItem::new(
                            format!("轴承 {}", b.code),
                            format!("{} × {} × {} mm", trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b)),
                        )
                        .with_note(format!("Cr={} kN, C0r={} kN", trim_f64(b.cr_kn), trim_f64(b.c0r_kn)))
                        .highlighted()
                    })
                    .collect();
                let suggestions = matches
                    .iter()
                    .map(|b| QuerySuggestion {
                        query: b.code.to_string(),
                        description: format!("{}×{}×{}", trim_f64(b.d), trim_f64(b.outer_d), trim_f64(b.width_b)),
                        category: SpecCategory::StandardPart,
                    })
                    .collect();
                return Some(SpecResult {
                    query: input.to_string(),
                    category: SpecCategory::StandardPart,
                    title: format!("内径 Ø{} mm 深沟球轴承系列", trim_f64(bore)),
                    subtitle: format!("共匹配 {} 种常用系列型号", matches.len()),
                    headline_value: matches.iter().map(|b| b.code).collect::<Vec<_>>().join(" / "),
                    summary_badge: Some("按内径检索".to_string()),
                    standard_ref: "GB/T 276-2013 / ISO 15".to_string(),
                    items,
                    copy_actions: vec![CopyAction::new("首个匹配型号", matches[0].code.to_string())],
                    diagram: None,
                    suggestions,
                    notes: vec!["点击下方建议胶囊查看单型号轴肩与配合推荐。".to_string()],
                    is_fallback: false,
                });
            }
        }
    }

    None
}

// ---------------------------------------------------------------------------
// 10. 材料与型材重量速算解析
// ---------------------------------------------------------------------------
fn try_parse_material_weight(input: &str) -> Option<SpecResult> {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.is_empty() {
        return None;
    }

    let mat = find_material(tokens[0])?;

    // 纯材料查询（如 `304`、`6061`、`TC4`、`POM`；排除易与纯算式混淆的两位纯数字如 `45` 若没有后续词）
    if tokens.len() == 1 {
        if tokens[0] == "45" {
            return None;
        }
        let items = vec![
            SpecItem::new("理论密度 ρ", format!("{:.2} g/cm³ ({:.0} kg/m³)", mat.density_g_cm3, mat.density_g_cm3 * 1000.0))
                .highlighted(),
            SpecItem::new("弹性模量 E", format!("{} GPa", trim_f64(mat.elastic_modulus_gpa))),
            SpecItem::new("典型强度参考", mat.yield_strength_ref),
            SpecItem::new("典型工程用途", mat.typical_use),
            SpecItem::new("速算示例 (板材)", format!("{} 120*50*3", mat.id)),
            SpecItem::new("速算示例 (圆棒 / 圆管)", format!("{} 圆棒 30*200  |  {} 管 50*3*1000", mat.id, mat.id)),
        ];
        return Some(SpecResult {
            query: input.to_string(),
            category: SpecCategory::Material,
            title: mat.display_name.to_string(),
            subtitle: format!("密度 {:.2} g/cm³ · 弹性模量 {} GPa", mat.density_g_cm3, trim_f64(mat.elastic_modulus_gpa)),
            headline_value: format!("ρ = {:.2} g/cm³", mat.density_g_cm3),
            summary_badge: Some("工程材料库".to_string()),
            standard_ref: "常用机械工程材料物理性能手册".to_string(),
            items,
            copy_actions: vec![
                CopyAction::new("材料与密度", format!("{} (ρ={:.2} g/cm³)", mat.display_name, mat.density_g_cm3)),
            ],
            diagram: None,
            suggestions: vec![
                QuerySuggestion {
                    query: format!("{} 120*50*3", mat.id),
                    description: "板材算重".into(),
                    category: SpecCategory::Material,
                },
                QuerySuggestion {
                    query: format!("{} 圆棒 30*200", mat.id),
                    description: "圆棒算重".into(),
                    category: SpecCategory::Material,
                },
                QuerySuggestion {
                    query: format!("{} 管 50*3*1000", mat.id),
                    description: "圆管算重".into(),
                    category: SpecCategory::Material,
                },
            ],
            notes: vec!["输入「材料 尺寸」即可立即计算体积、单件重、单米重与表面积。".to_string()],
            is_fallback: false,
        });
    }

    // 识别型材关键词 + 尺寸序列
    let mut shape_opt: Option<ProfileShape> = None;
    let mut dim_tokens: Vec<&str> = Vec::new();
    for &tok in &tokens[1..] {
        let lt = tok.to_ascii_lowercase();
        match lt.as_str() {
            "板" | "板材" | "方" | "块" | "plate" | "sheet" | "bar" => shape_opt = Some(ProfileShape::Plate),
            "圆棒" | "圆钢" | "棒" | "棒材" | "rod" | "round" => shape_opt = Some(ProfileShape::RoundBar),
            "圆管" | "管" | "管材" | "tube" | "pipe" => shape_opt = Some(ProfileShape::RoundTube),
            "方管" | "矩形管" | "矩管" | "rect" | "sqtube" | "box" => shape_opt = Some(ProfileShape::RectTube),
            "六角" | "六角棒" | "hex" => shape_opt = Some(ProfileShape::HexBar),
            _ => dim_tokens.push(tok),
        }
    }

    // 将 `120*50*3`、`120x50x3` 或空格分隔的数字解析为 dims
    let joined_dims = dim_tokens.join(" ");
    let mut dims = Vec::new();
    for part in joined_dims.split(['*', 'x', 'X', ' ']) {
        let p = part
            .trim()
            .trim_start_matches(['Φ', 'φ', 'Ø', 'ø', 'd', 'D', 't', 'T', 'L', 'l', 's', 'S'])
            .trim_end_matches("mm");
        if p.is_empty() {
            continue;
        }
        let Ok(v) = p.parse::<f64>() else {
            return None;
        };
        dims.push(v);
    }
    if dims.is_empty() {
        return None;
    }

    let shape = shape_opt.unwrap_or(match dims.len() {
        2 => ProfileShape::RoundBar,
        4 => ProfileShape::RectTube,
        _ => ProfileShape::Plate,
    });

    match calculate_profile_weight(mat, shape, &dims) {
        Ok(w) => {
            let items = vec![
                SpecItem::new("单件重量", format!("{:.4} kg  ({:.1} g)", w.weight_kg, w.weight_g))
                    .highlighted(),
                SpecItem::new("单米理论重量", format!("{:.4} kg/m", w.weight_per_meter_kg))
                    .highlighted(),
                SpecItem::new("材料与密度", format!("{} · {:.2} g/cm³", w.material_name, w.density_g_cm3)),
                SpecItem::new("型材规格", format!("{} · {}", w.shape.label_zh(), w.dim_summary)),
                SpecItem::new("截面积 / 体积", format!("{:.2} mm²  |  {:.3} cm³", w.cross_section_mm2, w.volume_cm3)),
                SpecItem::new("外表面积 (喷涂/镀层参考)", format!("{:.5} m²  ({:.1} cm²)", w.surface_area_m2, w.surface_area_m2 * 10_000.0)),
            ];
            let copy_actions = vec![
                CopyAction::new("单件重量 (kg)", format!("{:.4} kg", w.weight_kg)),
                CopyAction::new("单件重量 (g)", format!("{:.1} g", w.weight_g)),
                CopyAction::new(
                    "BOM 核算摘要",
                    format!("{} {} {} | 单重 {:.3} kg ({:.3} kg/m)", mat.id.to_uppercase(), w.shape.label_zh(), w.dim_summary, w.weight_kg, w.weight_per_meter_kg),
                ),
            ];
            Some(SpecResult {
                query: input.to_string(),
                category: SpecCategory::Material,
                title: format!("{} · {}重量核算", mat.display_name, w.shape.label_zh()),
                subtitle: w.dim_summary,
                headline_value: format!("{:.4} kg  ({:.1} g)", w.weight_kg, w.weight_g),
                summary_badge: Some(format!("{:.3} kg/m", w.weight_per_meter_kg)),
                standard_ref: "理论质量 m = ρ · V（尺寸单位默认 mm）".to_string(),
                items,
                copy_actions,
                diagram: None,
                suggestions: vec![],
                notes: vec!["所有输入尺寸默认单位为 mm；圆管表面积为外表面积，喷涂内外壁请按约 2 倍估算。".to_string()],
                is_fallback: false,
            })
        }
        Err(msg) => Some(error_result(input, SpecCategory::Material, "型材重量尺寸错误", msg)),
    }
}

// ---------------------------------------------------------------------------
// 11. 数学表达式求值
// ---------------------------------------------------------------------------
fn try_parse_math(input: &str) -> Option<SpecResult> {
    let expr = input.trim().trim_start_matches('=').trim();
    if expr.is_empty() {
        return None;
    }
    let (val, used_deg) = evaluate_math_expr(expr).ok()?;
    let formatted = format_eng_number(val);
    let mut items = vec![
        SpecItem::new("计算结果", formatted.clone()).highlighted(),
        SpecItem::new("科学计数 / 高精度", format!("{:.8}", val)),
    ];
    if used_deg {
        items.push(SpecItem::new(
            "三角函数模式",
            "角度制 (Degrees) — 如需弧度制请使用 sinr/cosr/tanr",
        ));
    }
    let copy_actions = vec![
        CopyAction::new("复制结果", formatted.clone()),
        CopyAction::new("完整算式", format!("{} = {}", expr, formatted)),
    ];
    Some(SpecResult {
        query: input.to_string(),
        category: SpecCategory::Machining,
        title: format!("工程计算器 · {}", expr),
        subtitle: if used_deg { "三角函数按角度制求值".to_string() } else { "实时表达式求值".to_string() },
        headline_value: formatted,
        summary_badge: Some("表达式求值".to_string()),
        standard_ref: "IEEE 754 双精度浮点计算".to_string(),
        items,
        copy_actions,
        diagram: None,
        suggestions: vec![],
        notes: vec!["支持函数：sin/cos/tan (角度)、asin/acos/atan、sqrt、hypot(a,b)、ln、log10、常量 pi/e。".to_string()],
        is_fallback: false,
    })
}

fn error_result(input: &str, category: SpecCategory, title: &str, msg: String) -> SpecResult {
    SpecResult {
        query: input.to_string(),
        category,
        title: title.to_string(),
        subtitle: msg,
        headline_value: "请检查输入参数".to_string(),
        summary_badge: Some("参数提示".to_string()),
        standard_ref: String::new(),
        items: Vec::new(),
        copy_actions: Vec::new(),
        diagram: None,
        suggestions: quick_example_suggestions(),
        notes: Vec::new(),
        is_fallback: true,
    }
}

fn build_fallback_result(input: &str) -> SpecResult {
    let lower = input.to_ascii_lowercase();
    let mut suggestions = Vec::new();
    for m in MATERIALS {
        if m.id.contains(&lower) || m.display_name.to_ascii_lowercase().contains(&lower) {
            suggestions.push(QuerySuggestion {
                query: format!("{} 120*50*3", m.id),
                description: format!("{} 算重", m.display_name),
                category: SpecCategory::Material,
            });
            if suggestions.len() >= 4 {
                break;
            }
        }
    }
    if suggestions.is_empty() {
        suggestions = quick_example_suggestions();
    }

    SpecResult {
        query: input.to_string(),
        category: SpecCategory::All,
        title: format!("未识别查询：\"{}\"", input),
        subtitle: "请参考下方标准输入语法，或直接点击示例胶囊体验".to_string(),
        headline_value: String::new(),
        summary_badge: Some("语法提示".to_string()),
        standard_ref: "ZenSpec 离线智能解析器".to_string(),
        items: vec![
            SpecItem::new("公差与配合", "40H7/g6  |  Φ25 k6  |  100JS7  |  未注 80"),
            SpecItem::new("公制螺纹", "M8  |  M10x1.25  |  M16x1.5"),
            SpecItem::new("轴承 / 键 / 挡圈", "6205  |  轴承 d25  |  键 40  |  挡圈 25"),
            SpecItem::new("材料重量", "304 120*50*3  |  45 圆棒 30*200  |  304 管 50*3*1000"),
            SpecItem::new("切削 / 粗糙度 / 换算", "切削 d10 vc120 fz0.05 z4  |  Ra 1.6  |  12.5mm to in  |  sin(30)*50"),
        ],
        copy_actions: Vec::new(),
        diagram: None,
        suggestions,
        notes: Vec::new(),
        is_fallback: true,
    }
}

fn trim_f64(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v)
    } else {
        let s = format!("{:.4}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn format_eng_number(v: f64) -> String {
    if v.abs() < 1e-12 {
        return "0".to_string();
    }
    if (v - v.round()).abs() < 1e-9 && v.abs() < 1e12 {
        return format!("{:.0}", v);
    }
    let s = if v.abs() >= 1000.0 {
        format!("{:.4}", v)
    } else {
        format!("{:.6}", v)
    };
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}
