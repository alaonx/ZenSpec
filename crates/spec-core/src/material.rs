//! 常用工程材料密度库与型材重量/表面积速算引擎。

use std::f64::consts::PI;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub struct EngineeringMaterial {
    pub id: &'static str,
    pub display_name: &'static str,
    pub aliases: &'static [&'static str],
    /// 密度 (g/cm³)
    pub density_g_cm3: f64,
    /// 弹性模量 E (GPa)
    pub elastic_modulus_gpa: f64,
    /// 典型屈服强度参考描述
    pub yield_strength_ref: &'static str,
    /// 典型用途简注
    pub typical_use: &'static str,
}

pub const MATERIALS: &[EngineeringMaterial] = &[
    EngineeringMaterial {
        id: "304",
        display_name: "304 不锈钢 (06Cr19Ni10)",
        aliases: &["304", "sus304", "ss304", "304不锈钢", "不锈钢"],
        density_g_cm3: 7.93,
        elastic_modulus_gpa: 193.0,
        yield_strength_ref: ">= 205 MPa",
        typical_use: "通用耐腐蚀结构件、钣金外壳、食品/化工设备",
    },
    EngineeringMaterial {
        id: "316",
        display_name: "316 / 316L 不锈钢",
        aliases: &["316", "316l", "sus316", "sus316l", "ss316", "316不锈钢"],
        density_g_cm3: 7.98,
        elastic_modulus_gpa: 193.0,
        yield_strength_ref: ">= 170~205 MPa",
        typical_use: "耐氯离子/海水腐蚀环境、医疗与半导体腔体",
    },
    EngineeringMaterial {
        id: "45",
        display_name: "45 钢 (优质碳素结构钢)",
        aliases: &["45", "45#", "45钢", "s45c", "c45", "1045", "钢", "碳钢"],
        density_g_cm3: 7.85,
        elastic_modulus_gpa: 210.0,
        yield_strength_ref: ">= 355 MPa (正火) / ~550 MPa (调质)",
        typical_use: "轴类、齿轮、连杆、治具基座与中载机械零件",
    },
    EngineeringMaterial {
        id: "q235",
        display_name: "Q235 / Q235B 碳素结构钢",
        aliases: &["q235", "q235b", "q235a", "a3", "spcc", "冷轧板", "热轧板"],
        density_g_cm3: 7.85,
        elastic_modulus_gpa: 206.0,
        yield_strength_ref: ">= 235 MPa",
        typical_use: "机架焊接件、型材方管、通用钣金与底座",
    },
    EngineeringMaterial {
        id: "q355",
        display_name: "Q355B (原 Q345 / 16Mn)",
        aliases: &["q355", "q355b", "q345", "q345b", "16mn"],
        density_g_cm3: 7.85,
        elastic_modulus_gpa: 206.0,
        yield_strength_ref: ">= 355 MPa",
        typical_use: "高强度钢结构、重型机架与工程机械构件",
    },
    EngineeringMaterial {
        id: "40cr",
        display_name: "40Cr 合金结构钢",
        aliases: &["40cr", "sc440", "5140"],
        density_g_cm3: 7.85,
        elastic_modulus_gpa: 211.0,
        yield_strength_ref: ">= 785 MPa (调质)",
        typical_use: "中高速重载轴、花键轴、高强度螺栓与主轴",
    },
    EngineeringMaterial {
        id: "cr12mov",
        display_name: "Cr12MoV / SKD11 冷作模具钢",
        aliases: &["cr12mov", "skd11", "d2", "模具钢"],
        density_g_cm3: 7.85,
        elastic_modulus_gpa: 210.0,
        yield_strength_ref: "热处理硬度 58~62 HRC",
        typical_use: "精密冲压模具、耐磨导向块与切刀",
    },
    EngineeringMaterial {
        id: "6061",
        display_name: "6061-T6 铝合金",
        aliases: &["6061", "6061t6", "al6061", "铝", "铝合金"],
        density_g_cm3: 2.70,
        elastic_modulus_gpa: 68.9,
        yield_strength_ref: "~276 MPa (T6)",
        typical_use: "自动化机加工件、阳极氧化治具、轻量化结构",
    },
    EngineeringMaterial {
        id: "7075",
        display_name: "7075-T6 超硬铝合金",
        aliases: &["7075", "7075t6", "al7075"],
        density_g_cm3: 2.81,
        elastic_modulus_gpa: 71.7,
        yield_strength_ref: "~503 MPa (T6)",
        typical_use: "高强航空结构件、精密模架与高速运动机构",
    },
    EngineeringMaterial {
        id: "5052",
        display_name: "5052 铝镁合金板",
        aliases: &["5052", "al5052"],
        density_g_cm3: 2.68,
        elastic_modulus_gpa: 70.3,
        yield_strength_ref: "~193 MPa (H32)",
        typical_use: "钣金折弯外壳、防锈铝板与机箱面板",
    },
    EngineeringMaterial {
        id: "h62",
        display_name: "H62 黄铜 (C2800)",
        aliases: &["h62", "黄铜", "brass", "c2800", "h59"],
        density_g_cm3: 8.43,
        elastic_modulus_gpa: 105.0,
        yield_strength_ref: "~150~300 MPa",
        typical_use: "耐磨衬套、阀门接头、导电五金件",
    },
    EngineeringMaterial {
        id: "t2",
        display_name: "T2 紫铜 (纯铜 C1100)",
        aliases: &["t2", "紫铜", "红铜", "copper", "cu", "c1100"],
        density_g_cm3: 8.92,
        elastic_modulus_gpa: 117.0,
        yield_strength_ref: "~70~200 MPa",
        typical_use: "高导热散热块、汇流排、电极与密封垫",
    },
    EngineeringMaterial {
        id: "ht200",
        display_name: "HT200 灰铸铁",
        aliases: &["ht200", "ht250", "铸铁", "灰铸铁", "castiron"],
        density_g_cm3: 7.20,
        elastic_modulus_gpa: 105.0,
        yield_strength_ref: "抗拉 >= 200 MPa",
        typical_use: "机床床身、减振箱体、减速机壳体",
    },
    EngineeringMaterial {
        id: "tc4",
        display_name: "TC4 钛合金 (Ti-6Al-4V)",
        aliases: &["tc4", "ti6al4v", "ti", "钛", "钛合金"],
        density_g_cm3: 4.43,
        elastic_modulus_gpa: 114.0,
        yield_strength_ref: ">= 825 MPa",
        typical_use: "航空航天高比强度零件、耐蚀与医疗植入件",
    },
    EngineeringMaterial {
        id: "pom",
        display_name: "POM 聚甲醛 (赛钢)",
        aliases: &["pom", "赛钢", "聚甲醛", "delrin"],
        density_g_cm3: 1.41,
        elastic_modulus_gpa: 2.8,
        yield_strength_ref: "~65 MPa",
        typical_use: "自润滑滑块、定位治具、低噪塑料齿轮",
    },
    EngineeringMaterial {
        id: "pa6",
        display_name: "PA6 尼龙 (聚酰胺)",
        aliases: &["pa6", "pa66", "尼龙", "nylon"],
        density_g_cm3: 1.14,
        elastic_modulus_gpa: 2.6,
        yield_strength_ref: "~70 MPa (干态)",
        typical_use: "耐磨导轨、绝缘垫块、轻载滚轮",
    },
    EngineeringMaterial {
        id: "ptfe",
        display_name: "PTFE 聚四氟乙烯 (铁氟龙)",
        aliases: &["ptfe", "铁氟龙", "特氟龙", "teflon", "四氟"],
        density_g_cm3: 2.18,
        elastic_modulus_gpa: 0.5,
        yield_strength_ref: "~20~30 MPa",
        typical_use: "耐强酸碱密封圈、低摩擦衬板、高温绝缘件",
    },
    EngineeringMaterial {
        id: "peek",
        display_name: "PEEK 聚醚醚酮",
        aliases: &["peek"],
        density_g_cm3: 1.32,
        elastic_modulus_gpa: 3.6,
        yield_strength_ref: "~95 MPa",
        typical_use: "半导体耐高温治具、航空轻量化特种工程塑料",
    },
];

pub fn find_material(token: &str) -> Option<&'static EngineeringMaterial> {
    let key = token.trim().to_ascii_lowercase();
    if key.is_empty() {
        return None;
    }
    MATERIALS
        .iter()
        .find(|m| m.aliases.iter().any(|&a| a.eq_ignore_ascii_case(&key)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProfileShape {
    /// 板材/长方体：长 L × 宽 W × 厚 T
    Plate,
    /// 圆棒：外径 D × 长 L
    RoundBar,
    /// 圆管：外径 OD × 壁厚 t × 长 L
    RoundTube,
    /// 方管/矩形管：宽 A × 高 B × 壁厚 t × 长 L
    RectTube,
    /// 六角棒：对边 S × 长 L
    HexBar,
}

impl ProfileShape {
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Plate => "板材 / 长方体",
            Self::RoundBar => "圆棒",
            Self::RoundTube => "圆管",
            Self::RectTube => "方管 / 矩形管",
            Self::HexBar => "六角棒",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightCalcResult {
    pub material_name: String,
    pub density_g_cm3: f64,
    pub shape: ProfileShape,
    pub dim_summary: String,
    /// 截面积 (mm²)
    pub cross_section_mm2: f64,
    /// 体积 (cm³)
    pub volume_cm3: f64,
    /// 单件重量 (kg)
    pub weight_kg: f64,
    /// 单件重量 (g)
    pub weight_g: f64,
    /// 单米重 (kg/m)
    pub weight_per_meter_kg: f64,
    /// 外表面积 (m²)
    pub surface_area_m2: f64,
}

/// 依据材料、型材类型与尺寸（mm）精确计算体积、单件重、单米重与表面积
pub fn calculate_profile_weight(
    mat: &EngineeringMaterial,
    shape: ProfileShape,
    dims: &[f64],
) -> Result<WeightCalcResult, String> {
    if dims.iter().any(|&d| !d.is_finite() || d <= 0.0) {
        return Err("所有几何尺寸必须为大于 0 的有效数值（单位 mm）".to_string());
    }

    let (dim_summary, area_mm2, length_mm, surface_mm2) = match shape {
        ProfileShape::Plate => {
            if dims.len() != 3 {
                return Err("板材/长方体需要 3 个尺寸：长*宽*厚 (mm)，例如 304 120*50*3".to_string());
            }
            let (l, w, t) = (dims[0], dims[1], dims[2]);
            // 按 L 为长度基准（取最大边作为单米重参考，或按输入首边 L）
            let section = w * t;
            let surf = 2.0 * (l * w + l * t + w * t);
            (
                format!("L={} × W={} × T={} mm", fmt(l), fmt(w), fmt(t)),
                section,
                l,
                surf,
            )
        }
        ProfileShape::RoundBar => {
            if dims.len() != 2 {
                return Err("圆棒需要 2 个尺寸：直径*长度 (mm)，例如 45 圆棒 30*200".to_string());
            }
            let (d, l) = (dims[0], dims[1]);
            let section = PI * d * d / 4.0;
            let surf = PI * d * l + 2.0 * section;
            (format!("Ø{} × L={} mm", fmt(d), fmt(l)), section, l, surf)
        }
        ProfileShape::RoundTube => {
            if dims.len() != 3 {
                return Err(
                    "圆管需要 3 个尺寸：外径*壁厚*长度 (mm)，例如 304 管 50*3*1000".to_string(),
                );
            }
            let (od, t, l) = (dims[0], dims[1], dims[2]);
            if 2.0 * t >= od {
                return Err(format!("圆管壁厚 {} mm 不能大于或等于半径 {:.2} mm", t, od / 2.0));
            }
            let id = od - 2.0 * t;
            let section = PI * (od * od - id * id) / 4.0;
            let surf = PI * od * l; // 外表面积（喷涂/镀膜参考）
            (
                format!("Ø{} × t={} × L={} mm (内径 Ø{})", fmt(od), fmt(t), fmt(l), fmt(id)),
                section,
                l,
                surf,
            )
        }
        ProfileShape::RectTube => {
            let (a, b, t, l) = match dims.len() {
                3 => (dims[0], dims[0], dims[1], dims[2]),
                4 => (dims[0], dims[1], dims[2], dims[3]),
                _ => {
                    return Err(
                        "方管/矩形管需要 4 个尺寸（宽*高*壁厚*长）或 3 个尺寸（边长*壁厚*长），例如 Q235 方管 40*40*2*6000"
                            .to_string(),
                    );
                }
            };
            if 2.0 * t >= a.min(b) {
                return Err("方管壁厚不能大于或等于截面短边的一半".to_string());
            }
            let section = a * b - (a - 2.0 * t) * (b - 2.0 * t);
            let surf = 2.0 * (a + b) * l;
            (
                format!("{}×{} × t={} × L={} mm", fmt(a), fmt(b), fmt(t), fmt(l)),
                section,
                l,
                surf,
            )
        }
        ProfileShape::HexBar => {
            if dims.len() != 2 {
                return Err("六角棒需要 2 个尺寸：对边S*长度L (mm)，例如 45 六角 19*500".to_string());
            }
            let (s, l) = (dims[0], dims[1]);
            // 正六边形面积 = (sqrt(3)/2) * S^2
            let section = 0.866_025_403_784_438_6 * s * s;
            let side = s / 1.732_050_807_568_877_2;
            let surf = 6.0 * side * l + 2.0 * section;
            (format!("S={} × L={} mm", fmt(s), fmt(l)), section, l, surf)
        }
    };

    let volume_mm3 = area_mm2 * length_mm;
    let volume_cm3 = volume_mm3 / 1000.0;
    let weight_g = volume_cm3 * mat.density_g_cm3;
    let weight_kg = weight_g / 1000.0;
    // 单米重 = 截面积(mm²) * 1000(mm) / 1000(mm³/cm³) * 密度(g/cm³) / 1000(g/kg) = area_mm2 * density / 1000
    let weight_per_meter_kg = area_mm2 * mat.density_g_cm3 / 1000.0;
    let surface_area_m2 = surface_mm2 / 1_000_000.0;

    Ok(WeightCalcResult {
        material_name: mat.display_name.to_string(),
        density_g_cm3: mat.density_g_cm3,
        shape,
        dim_summary,
        cross_section_mm2: area_mm2,
        volume_cm3,
        weight_kg,
        weight_g,
        weight_per_meter_kg,
        surface_area_m2,
    })
}

fn fmt(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v)
    } else {
        let s = format!("{:.3}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
