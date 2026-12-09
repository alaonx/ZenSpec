//! `spec-core`: ZenSpec 纯无 UI 机械工程标准查表与计算核心。
//!
//! 严格内置国家标准与 ISO 标准原文数据表：
//! - GB/T 1800 / ISO 286 极限与配合（0 < D <= 3150 mm，IT01..IT18，A..ZC / a..zc）
//! - GB/T 1804 / ISO 2768 一般未注公差（f/m/c/v）
//! - GB/T 196 / ISO 68-1 公制螺纹、底孔、过孔、沉孔与三针测量
//! - GB/T 276 深沟球轴承、GB/T 1096 普通平键与键槽、GB/T 893 / GB/T 894 弹性挡圈
//! - 工程材料密度库与型材重量速算
//! - 车铣钻切削参数、表面粗糙度对照、单位换算与数学表达式求值

pub mod machining;
pub mod material;
pub mod parser;
pub mod standard_parts;
pub mod thread;
pub mod tolerance;

#[cfg(test)]
mod tests;

pub use machining::{
    CuttingInput, CuttingResult, ROUGHNESS_TABLE, RoughnessGrade, UnitConversionResult,
    calculate_cutting, convert_units, evaluate_math_expr, lookup_roughness_by_ra,
    lookup_roughness_by_rz,
};
pub use material::{
    EngineeringMaterial, MATERIALS, ProfileShape, WeightCalcResult, calculate_profile_weight,
    find_material,
};
pub use parser::{
    CopyAction, DiagramBand, QuerySuggestion, SpecCategory, SpecItem, SpecResult, ToleranceDiagram,
    parse_and_evaluate, quick_example_suggestions,
};
pub use standard_parts::{
    BEARINGS, CirclipSpec, DeepGrooveBearing, ParallelKeySpec, lookup_bearing,
    lookup_bearings_by_bore, lookup_bore_circlip, lookup_parallel_key, lookup_shaft_circlip,
};
pub use thread::{COARSE_THREADS, CoarseThreadSpec, MetricThreadResult, calculate_metric_thread};
pub use tolerance::{
    COMMON_HOLE_ZONES, COMMON_SHAFT_ZONES, FitEvaluation, FitType, GeneralToleranceResult, ItGrade,
    ZoneDeviation, calculate_fit, calculate_zone, format_cad_dev_mm, format_dev_mm, format_dev_um,
    format_nominal, lookup_general_tolerance, lookup_it_um,
};
