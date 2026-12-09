//! 高颜值 `egui::Painter` 矢量公差带可视化图组件。
//!
//! 清晰绘制零线、孔公差带蓝块、轴公差带绿/橙/红块、微米偏差标注以及间隙/过盈双向指示箭头。

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use spec_core::{DiagramBand, FitType, ToleranceDiagram, format_dev_um, format_nominal};

use crate::theme::ThemePalette;

pub fn paint_tolerance_diagram(ui: &mut egui::Ui, p: &ThemePalette, diag: &ToleranceDiagram) {
    let desired_w = ui.available_width().max(320.0);
    let desired_h = 152.0_f32;
    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(desired_w, desired_h), Sense::hover());
    let painter = ui.painter_at(rect);

    // 卡片背景与细边框
    painter.rect_filled(rect, CornerRadius::same(8), p.surface_subtle);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, p.border),
        StrokeKind::Inside,
    );

    // 顶部角标
    painter.text(
        Pos2::new(rect.min.x + 12.0, rect.min.y + 13.0),
        Align2::LEFT_CENTER,
        format!("公差带示意图 · 基本尺寸 Ø{} mm (单位: μm)", format_nominal(diag.nominal_mm)),
        FontId::proportional(11.0),
        p.text_secondary,
    );

    if let Some(ft) = diag.fit_type {
        let badge_col = match ft {
            FitType::Clearance => p.shaft_clearance_stroke,
            FitType::Transition => p.shaft_transition_stroke,
            FitType::Interference => p.shaft_interference_stroke,
        };
        painter.text(
            Pos2::new(rect.max.x - 12.0, rect.min.y + 13.0),
            Align2::RIGHT_CENTER,
            ft.label_zh(),
            FontId::proportional(11.5),
            badge_col,
        );
    }

    // 绘图区坐标范围
    let plot = Rect::from_min_max(
        Pos2::new(rect.min.x + 44.0, rect.min.y + 28.0),
        Pos2::new(rect.max.x - 16.0, rect.max.y - 16.0),
    );

    // 计算纵轴微米范围（始终包含 0 零线）
    let mut min_um = 0.0_f64;
    let mut max_um = 0.0_f64;
    for band in [diag.hole.as_ref(), diag.shaft.as_ref()].into_iter().flatten() {
        min_um = min_um.min(band.lower_um);
        max_um = max_um.max(band.upper_um);
    }
    let span = (max_um - min_um).max(12.0);
    let pad = span * 0.24;
    let y_min_um = min_um - pad;
    let y_max_um = max_um + pad;

    let um_to_y = |um: f64| -> f32 {
        let t = ((um - y_min_um) / (y_max_um - y_min_um)) as f32;
        plot.max.y - t * plot.height()
    };

    // 绘制淡网格水平参考线
    let grid_stroke = Stroke::new(1.0, p.border.gamma_multiply(0.55));
    for frac in [0.15_f32, 0.5, 0.85] {
        let gy = plot.min.y + frac * plot.height();
        draw_dashed_h_line(&painter, plot.min.x, plot.max.x, gy, 4.0, 4.0, grid_stroke);
    }

    // 绘制零线（基准尺寸线）
    let zero_y = um_to_y(0.0);
    let zero_col = if p.dark {
        Color32::from_rgb(148, 163, 184)
    } else {
        Color32::from_rgb(71, 85, 105)
    };
    painter.line_segment(
        [Pos2::new(plot.min.x - 6.0, zero_y), Pos2::new(plot.max.x, zero_y)],
        Stroke::new(1.4, zero_col),
    );
    painter.text(
        Pos2::new(plot.min.x - 10.0, zero_y),
        Align2::RIGHT_CENTER,
        "0",
        FontId::monospace(11.0),
        zero_col,
    );

    // 决定孔/轴条形块的水平布局
    let has_both = diag.hole.is_some() && diag.shaft.is_some();
    let band_w = (plot.width() * if has_both { 0.22 } else { 0.30 }).clamp(72.0, 128.0);
    let hole_x0 = if has_both {
        plot.min.x + plot.width() * 0.08
    } else {
        plot.center().x - band_w * 0.5
    };
    let shaft_x0 = if has_both {
        hole_x0 + band_w + (plot.width() * 0.11).clamp(32.0, 76.0)
    } else {
        plot.center().x - band_w * 0.5
    };

    let mut hole_rect_opt = None;
    if let Some(ref hole) = diag.hole {
        let r = draw_band(
            &painter,
            hole,
            hole_x0,
            band_w,
            zero_y,
            &um_to_y,
            p.hole_fill,
            p.hole_stroke,
            p.text_primary,
        );
        hole_rect_opt = Some(r);
    }

    let mut shaft_rect_opt = None;
    if let Some(ref shaft) = diag.shaft {
        let (fill, stroke) = match diag.fit_type {
            Some(FitType::Clearance) => (p.shaft_clearance_fill, p.shaft_clearance_stroke),
            Some(FitType::Interference) => (p.shaft_interference_fill, p.shaft_interference_stroke),
            _ => (p.shaft_transition_fill, p.shaft_transition_stroke),
        };
        let r = draw_band(
            &painter,
            shaft,
            shaft_x0,
            band_w,
            zero_y,
            &um_to_y,
            fill,
            stroke,
            p.text_primary,
        );
        shaft_rect_opt = Some(r);
    }

    // 若为孔轴配合，在右侧绘制直观的间隙/过盈箭头与极值标注
    if let (Some(hole), Some(shaft), Some(_hr), Some(sr)) = (
        diag.hole.as_ref(),
        diag.shaft.as_ref(),
        hole_rect_opt,
        shaft_rect_opt,
    ) {
        let right_x = (sr.max.x + 28.0).min(plot.max.x - 115.0);
        if right_x + 20.0 < plot.max.x {
            let arrow_col = match diag.fit_type {
                Some(FitType::Clearance) => p.shaft_clearance_stroke,
                Some(FitType::Interference) => p.shaft_interference_stroke,
                _ => p.shaft_transition_stroke,
            };

            // 绘制最显著的极值范围（孔上极限至轴下极限，反映最大间隙或最小过盈）
            let y_top = um_to_y(hole.upper_um);
            let y_bot = um_to_y(shaft.lower_um);
            draw_vertical_dim_arrow(&painter, right_x, y_top, y_bot, arrow_col);

            let label_x = right_x + 10.0;
            let mid_y = 0.5 * (y_top + y_bot);
            if let (Some(xmax), Some(xmin)) = (diag.max_clearance_um, diag.min_clearance_um) {
                let (l1, l2) = match diag.fit_type {
                    Some(FitType::Clearance) => (
                        format!("Xmax {} μm", format_dev_um(xmax)),
                        format!("Xmin {} μm", format_dev_um(xmin)),
                    ),
                    Some(FitType::Interference) => (
                        format!("Ymin {} μm", format_dev_um(xmax)),
                        format!("Ymax {} μm", format_dev_um(xmin)),
                    ),
                    _ => (
                        format!("Xmax {} μm", format_dev_um(xmax)),
                        format!("Ymax {} μm", format_dev_um(xmin)),
                    ),
                };
                let text_y = mid_y.clamp(plot.min.y + 18.0, plot.max.y - 18.0);
                // 自动避让零线，确保两行极值标注分居零线上下或留出清晰呼吸间距
                let (y1, y2) = if (text_y - zero_y).abs() < 16.0 {
                    (zero_y - 10.0, zero_y + 11.0)
                } else {
                    (text_y - 9.0, text_y + 9.0)
                };
                painter.text(
                    Pos2::new(label_x, y1),
                    Align2::LEFT_CENTER,
                    l1,
                    FontId::monospace(11.0),
                    arrow_col,
                );
                painter.text(
                    Pos2::new(label_x, y2),
                    Align2::LEFT_CENTER,
                    l2,
                    FontId::monospace(11.0),
                    p.text_secondary,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_band(
    painter: &egui::Painter,
    band: &DiagramBand,
    x0: f32,
    width: f32,
    zero_y: f32,
    um_to_y: &dyn Fn(f64) -> f32,
    fill: Color32,
    stroke: Color32,
    label_fg: Color32,
) -> Rect {
    let y_hi = um_to_y(band.upper_um);
    let y_lo = um_to_y(band.lower_um);
    let min_h = 18.0_f32;
    let (top, bot) = if (y_lo - y_hi) < min_h {
        let mid = 0.5 * (y_hi + y_lo);
        (mid - min_h * 0.5, mid + min_h * 0.5)
    } else {
        (y_hi, y_lo)
    };
    let rect = Rect::from_min_max(Pos2::new(x0, top), Pos2::new(x0 + width, bot));

    painter.rect_filled(rect, CornerRadius::same(4), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.6, stroke),
        StrokeKind::Inside,
    );

    // 内部公差带代号（如 H7 / g6）
    let prefix = if band.is_hole { "孔 " } else { "轴 " };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("{}{}", prefix, band.code),
        FontId::proportional(12.0),
        label_fg,
    );

    // 上/下偏差微米标注：智能避让零线，防止小负偏差文字压在零线上
    let upper_near_zero = rect.min.y > zero_y && (rect.min.y - zero_y) < 16.0;
    if upper_near_zero {
        painter.text(
            Pos2::new(rect.min.x - 5.0, rect.min.y + 4.0),
            Align2::RIGHT_CENTER,
            format_dev_um(band.upper_um),
            FontId::monospace(10.5),
            stroke,
        );
    } else {
        painter.text(
            Pos2::new(rect.center().x, rect.min.y - 3.5),
            Align2::CENTER_BOTTOM,
            format_dev_um(band.upper_um),
            FontId::monospace(10.5),
            stroke,
        );
    }

    let lower_near_zero = rect.max.y < zero_y && (zero_y - rect.max.y) < 16.0;
    if lower_near_zero {
        painter.text(
            Pos2::new(rect.min.x - 5.0, rect.max.y - 4.0),
            Align2::RIGHT_CENTER,
            format_dev_um(band.lower_um),
            FontId::monospace(10.5),
            stroke,
        );
    } else {
        painter.text(
            Pos2::new(rect.center().x, rect.max.y + 3.5),
            Align2::CENTER_TOP,
            format_dev_um(band.lower_um),
            FontId::monospace(10.5),
            stroke,
        );
    }

    rect
}

fn draw_dashed_h_line(
    painter: &egui::Painter,
    x0: f32,
    x1: f32,
    y: f32,
    dash: f32,
    gap: f32,
    stroke: Stroke,
) {
    let mut x = x0;
    while x < x1 {
        let nx = (x + dash).min(x1);
        painter.line_segment([Pos2::new(x, y), Pos2::new(nx, y)], stroke);
        x += dash + gap;
    }
}

fn draw_vertical_dim_arrow(
    painter: &egui::Painter,
    x: f32,
    y1: f32,
    y2: f32,
    color: Color32,
) {
    let (top, bot) = if y1 <= y2 { (y1, y2) } else { (y2, y1) };
    let st = Stroke::new(1.3, color);
    painter.line_segment([Pos2::new(x, top), Pos2::new(x, bot)], st);
    // 端头短横线与小箭头
    painter.line_segment([Pos2::new(x - 4.0, top), Pos2::new(x + 4.0, top)], st);
    painter.line_segment([Pos2::new(x - 4.0, bot), Pos2::new(x + 4.0, bot)], st);
    if (bot - top) > 10.0 {
        painter.line_segment([Pos2::new(x, top), Pos2::new(x - 3.0, top + 4.5)], st);
        painter.line_segment([Pos2::new(x, top), Pos2::new(x + 3.0, top + 4.5)], st);
        painter.line_segment([Pos2::new(x, bot), Pos2::new(x - 3.0, bot - 4.5)], st);
        painter.line_segment([Pos2::new(x, bot), Pos2::new(x + 3.0, bot - 4.5)], st);
    }
}
