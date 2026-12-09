//! 分类标签下的紧凑交互式点选联动面板。
//!
//! 用户既可在顶部 Spotlight 搜索框直接输入命令，也可在切到对应分类后用鼠标点选参数，
//! 任意改动立即生成对应的标准查询字符串并同步刷新结果卡片。

use eframe::egui::{self, CornerRadius, Margin, Stroke};
use spec_core::{
    BEARINGS, COARSE_THREADS, COMMON_HOLE_ZONES, COMMON_SHAFT_ZONES, MATERIALS, ProfileShape,
    SpecCategory,
};

use crate::theme::ThemePalette;

pub struct InteractiveState {
    // 公差配合
    pub tol_nominal: String,
    pub tol_hole: String,
    pub tol_shaft: String,
    pub tol_with_shaft: bool,
    // 螺纹
    pub thread_d_idx: usize,
    pub thread_fine_pitch: Option<f64>,
    // 标准件
    pub std_part_mode: usize, // 0=轴承, 1=平键, 2=挡圈
    pub bearing_idx: usize,
    pub shaft_d_input: String,
    // 材料重量
    pub mat_idx: usize,
    pub shape_idx: usize,
    pub dim_a: String,
    pub dim_b: String,
    pub dim_c: String,
    pub dim_d: String,
    // 切削参数
    pub cut_d: String,
    pub cut_vc: String,
    pub cut_fz: String,
    pub cut_z: String,
}

impl Default for InteractiveState {
    fn default() -> Self {
        Self {
            tol_nominal: "40".to_string(),
            tol_hole: "H7".to_string(),
            tol_shaft: "g6".to_string(),
            tol_with_shaft: true,
            thread_d_idx: 8, // M8
            thread_fine_pitch: None,
            std_part_mode: 0,
            bearing_idx: BEARINGS.iter().position(|b| b.code == "6205").unwrap_or(0),
            shaft_d_input: "40".to_string(),
            mat_idx: 0, // 304
            shape_idx: 0,
            dim_a: "120".to_string(),
            dim_b: "50".to_string(),
            dim_c: "3".to_string(),
            dim_d: "6000".to_string(),
            cut_d: "10".to_string(),
            cut_vc: "120".to_string(),
            cut_fz: "0.05".to_string(),
            cut_z: "4".to_string(),
        }
    }
}

impl InteractiveState {
    /// 渲染当前分类对应的紧凑交互栏；若用户更改了任意参数，返回新生成的查询表达式。
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        p: &ThemePalette,
        cat: SpecCategory,
    ) -> Option<String> {
        if cat == SpecCategory::All {
            return None;
        }
        let mut emitted: Option<String> = None;

        egui::Frame::new()
            .fill(p.surface_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| match cat {
                SpecCategory::Tolerance => emitted = self.ui_tolerance(ui, p),
                SpecCategory::Thread => emitted = self.ui_thread(ui, p),
                SpecCategory::StandardPart => emitted = self.ui_standard_part(ui, p),
                SpecCategory::Material => emitted = self.ui_material(ui, p),
                SpecCategory::Machining => emitted = self.ui_machining(ui, p),
                SpecCategory::All => {}
            });

        emitted
    }

    fn ui_tolerance(&mut self, ui: &mut egui::Ui, p: &ThemePalette) -> Option<String> {
        let mut changed = false;
        let mut general_tol: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("基本尺寸 Ø").size(12.0).color(p.text_secondary));
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.tol_nominal)
                    .desired_width(54.0)
                    .hint_text("40"),
            );
            if resp.changed() {
                changed = true;
            }

            ui.label(egui::RichText::new("孔").size(12.0).color(p.text_secondary));
            egui::ComboBox::from_id_salt("tol_hole_cb")
                .width(64.0)
                .selected_text(&self.tol_hole)
                .show_ui(ui, |ui| {
                    for &z in COMMON_HOLE_ZONES {
                        if ui.selectable_value(&mut self.tol_hole, z.to_string(), z).clicked() {
                            changed = true;
                        }
                    }
                });

            if ui.checkbox(&mut self.tol_with_shaft, "配轴").changed() {
                changed = true;
            }
            if self.tol_with_shaft {
                egui::ComboBox::from_id_salt("tol_shaft_cb")
                    .width(64.0)
                    .selected_text(&self.tol_shaft)
                    .show_ui(ui, |ui| {
                        for &z in COMMON_SHAFT_ZONES {
                            if ui.selectable_value(&mut self.tol_shaft, z.to_string(), z).clicked() {
                                changed = true;
                            }
                        }
                    });
            }

            if ui.button("未注公差").clicked() {
                let d = self.tol_nominal.trim();
                let d = if d.is_empty() { "80" } else { d };
                general_tol = Some(format!("未注 {}", d));
            }
        });

        if let Some(gt) = general_tol {
            return Some(gt);
        }
        if changed {
            let d = self.tol_nominal.trim();
            if !d.is_empty() {
                if self.tol_with_shaft {
                    return Some(format!("{}{}/{}", d, self.tol_hole, self.tol_shaft));
                } else {
                    return Some(format!("{}{}", d, self.tol_hole));
                }
            }
        }
        None
    }

    fn ui_thread(&mut self, ui: &mut egui::Ui, p: &ThemePalette) -> Option<String> {
        let mut changed = false;
        let cur = COARSE_THREADS[self.thread_d_idx.min(COARSE_THREADS.len() - 1)];

        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("规格").size(12.0).color(p.text_secondary));
            egui::ComboBox::from_id_salt("thread_d_cb")
                .width(74.0)
                .selected_text(format!("M{}", fmt_short(cur.nominal_d)))
                .show_ui(ui, |ui| {
                    for (idx, t) in COARSE_THREADS.iter().enumerate() {
                        let lbl = format!("M{} (P={})", fmt_short(t.nominal_d), fmt_short(t.coarse_pitch));
                        if ui.selectable_value(&mut self.thread_d_idx, idx, lbl).clicked() {
                            self.thread_fine_pitch = None;
                            changed = true;
                        }
                    }
                });

            let cur = COARSE_THREADS[self.thread_d_idx.min(COARSE_THREADS.len() - 1)];
            if ui
                .selectable_label(self.thread_fine_pitch.is_none(), format!("粗牙 P={}", fmt_short(cur.coarse_pitch)))
                .clicked()
            {
                self.thread_fine_pitch = None;
                changed = true;
            }
            for &fp in cur.fine_pitches {
                let active = self.thread_fine_pitch.is_some_and(|v| (v - fp).abs() < 1e-6);
                if ui.selectable_label(active, format!("细牙 x{}", fmt_short(fp))).clicked() {
                    self.thread_fine_pitch = Some(fp);
                    changed = true;
                }
            }
        });

        if changed {
            let cur = COARSE_THREADS[self.thread_d_idx.min(COARSE_THREADS.len() - 1)];
            return match self.thread_fine_pitch {
                Some(fp) => Some(format!("M{}x{}", fmt_short(cur.nominal_d), fmt_short(fp))),
                None => Some(format!("M{}", fmt_short(cur.nominal_d))),
            };
        }
        None
    }

    fn ui_standard_part(&mut self, ui: &mut egui::Ui, p: &ThemePalette) -> Option<String> {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            for (idx, lbl) in [(0, "深沟球轴承"), (1, "普通平键"), (2, "弹性挡圈")] {
                if ui.selectable_label(self.std_part_mode == idx, lbl).clicked() {
                    self.std_part_mode = idx;
                    changed = true;
                }
            }
            ui.separator();

            if self.std_part_mode == 0 {
                let cur = BEARINGS[self.bearing_idx.min(BEARINGS.len() - 1)];
                ui.label(egui::RichText::new("代号").size(12.0).color(p.text_secondary));
                egui::ComboBox::from_id_salt("bearing_cb")
                    .width(120.0)
                    .selected_text(format!("{} (Ø{})", cur.code, fmt_short(cur.d)))
                    .show_ui(ui, |ui| {
                        for (idx, b) in BEARINGS.iter().enumerate() {
                            let lbl = format!("{}  ({}×{}×{})", b.code, fmt_short(b.d), fmt_short(b.outer_d), fmt_short(b.width_b));
                            if ui.selectable_value(&mut self.bearing_idx, idx, lbl).clicked() {
                                changed = true;
                            }
                        }
                    });
            } else {
                ui.label(
                    egui::RichText::new(if self.std_part_mode == 1 { "轴径 Ø(mm)" } else { "公称 Ø(mm)" })
                        .size(12.0)
                        .color(p.text_secondary),
                );
                if ui
                    .add(egui::TextEdit::singleline(&mut self.shaft_d_input).desired_width(60.0))
                    .changed()
                {
                    changed = true;
                }
            }
        });

        if changed {
            return match self.std_part_mode {
                0 => Some(BEARINGS[self.bearing_idx.min(BEARINGS.len() - 1)].code.to_string()),
                1 => Some(format!("键 {}", self.shaft_d_input.trim())),
                _ => Some(format!("挡圈 {}", self.shaft_d_input.trim())),
            };
        }
        None
    }

    fn ui_material(&mut self, ui: &mut egui::Ui, p: &ThemePalette) -> Option<String> {
        let mut changed = false;
        let shapes = [
            (ProfileShape::Plate, "板材", "L", "W", "T", ""),
            (ProfileShape::RoundBar, "圆棒", "D", "L", "", ""),
            (ProfileShape::RoundTube, "圆管", "OD", "t", "L", ""),
            (ProfileShape::RectTube, "方管", "A", "B", "t", "L"),
        ];
        let mat = MATERIALS[self.mat_idx.min(MATERIALS.len() - 1)];

        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("mat_cb")
                .width(116.0)
                .selected_text(mat.id.to_uppercase())
                .show_ui(ui, |ui| {
                    for (idx, m) in MATERIALS.iter().enumerate() {
                        if ui
                            .selectable_value(
                                &mut self.mat_idx,
                                idx,
                                format!("{} ({:.2})", m.display_name, m.density_g_cm3),
                            )
                            .clicked()
                        {
                            changed = true;
                        }
                    }
                });

            for (idx, (_, name, _, _, _, _)) in shapes.iter().enumerate() {
                if ui.selectable_label(self.shape_idx == idx, *name).clicked() {
                    self.shape_idx = idx;
                    changed = true;
                }
            }

            let (_, _, la, lb, lc, ld) = shapes[self.shape_idx.min(shapes.len() - 1)];
            ui.label(egui::RichText::new(la).size(11.5).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut self.dim_a).desired_width(44.0)).changed() {
                changed = true;
            }
            ui.label(egui::RichText::new(lb).size(11.5).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut self.dim_b).desired_width(44.0)).changed() {
                changed = true;
            }
            if !lc.is_empty() {
                ui.label(egui::RichText::new(lc).size(11.5).color(p.text_secondary));
                if ui.add(egui::TextEdit::singleline(&mut self.dim_c).desired_width(44.0)).changed() {
                    changed = true;
                }
            }
            if !ld.is_empty() {
                ui.label(egui::RichText::new(ld).size(11.5).color(p.text_secondary));
                if ui.add(egui::TextEdit::singleline(&mut self.dim_d).desired_width(48.0)).changed() {
                    changed = true;
                }
            }
        });

        if changed {
            let mat = MATERIALS[self.mat_idx.min(MATERIALS.len() - 1)];
            let q = match self.shape_idx {
                0 => format!("{} {}*{}*{}", mat.id, self.dim_a.trim(), self.dim_b.trim(), self.dim_c.trim()),
                1 => format!("{} 圆棒 {}*{}", mat.id, self.dim_a.trim(), self.dim_b.trim()),
                2 => format!("{} 管 {}*{}*{}", mat.id, self.dim_a.trim(), self.dim_b.trim(), self.dim_c.trim()),
                _ => format!("{} 方管 {}*{}*{}*{}", mat.id, self.dim_a.trim(), self.dim_b.trim(), self.dim_c.trim(), self.dim_d.trim()),
            };
            return Some(q);
        }
        None
    }

    fn ui_machining(&mut self, ui: &mut egui::Ui, p: &ThemePalette) -> Option<String> {
        let mut changed = false;
        let mut quick: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("D").size(12.0).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut self.cut_d).desired_width(38.0)).changed() {
                changed = true;
            }
            ui.label(egui::RichText::new("Vc").size(12.0).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut self.cut_vc).desired_width(42.0)).changed() {
                changed = true;
            }
            ui.label(egui::RichText::new("fz").size(12.0).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut self.cut_fz).desired_width(42.0)).changed() {
                changed = true;
            }
            ui.label(egui::RichText::new("Z").size(12.0).color(p.text_secondary));
            if ui.add(egui::TextEdit::singleline(&mut self.cut_z).desired_width(28.0)).changed() {
                changed = true;
            }

            ui.separator();
            for (lbl, q) in [("Ra 1.6", "Ra 1.6"), ("mm->in", "12.5mm to in"), ("Nm->kgfm", "250Nm to kgfm")] {
                if ui.small_button(lbl).clicked() {
                    quick = Some(q.to_string());
                }
            }
        });

        if let Some(q) = quick {
            return Some(q);
        }
        if changed {
            return Some(format!(
                "切削 d{} vc{} fz{} z{}",
                self.cut_d.trim(),
                self.cut_vc.trim(),
                self.cut_fz.trim(),
                self.cut_z.trim()
            ));
        }
        None
    }
}

fn fmt_short(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v)
    } else {
        let s = format!("{:.3}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}
