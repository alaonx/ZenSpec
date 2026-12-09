use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Stroke, Vec2};
use spec_core::{FitType, SpecCategory, SpecResult, parse_and_evaluate};

use crate::diagram::paint_tolerance_diagram;
use crate::fonts::load_brand_icon_texture;
use crate::hotkey::{GlobalHotkeyManager, HotkeyStatus};
use crate::interactive::InteractiveState;
use crate::settings::AppSettings;
use crate::single_instance::SingleInstanceGuard;
use crate::theme::{
    ThemePalette, apply_zenspec_theme, badge_chip, category_pill, copy_pill, example_chip,
    mini_icon_btn, paint_keycap, paint_pill, segment_tab, subtle_vsep, sync_native_titlebar_theme,
    toolbar_btn, toolbar_toggle,
};
use crate::updater::{
    GITHUB_ISSUES_URL, GITHUB_REPO_URL, UpdateCheckResult, check_latest_release, open_external_url,
};

const APP_PKG_VERSION: &str = env!("CARGO_PKG_VERSION");
const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const APP_LICENSE: &str = "Apache-2.0";
const APP_TAGLINE: &str = "机械工程师的 Spotlight 级极速离线速查面板";
const APP_PRIVACY_NOTE: &str = "完全本地离线 · 零后台联网 · 查表与计算均在本地完成";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AboutTab {
    About,
    Shortcuts,
}

enum UpdateState {
    Idle,
    Checking,
    Done(UpdateCheckResult),
}

pub struct ZenSpecApp {
    query: String,
    result: SpecResult,
    active_category: SpecCategory,
    interactive: InteractiveState,
    settings: AppSettings,
    brand_icon_tex: Option<egui::TextureHandle>,
    titlebar_synced: bool,
    focus_search_next_frame: bool,
    toast: Option<(String, Instant)>,
    show_about: bool,
    about_tab: AboutTab,
    update_state: UpdateState,
    update_rx: Option<Receiver<UpdateCheckResult>>,
    clipboard: Option<arboard::Clipboard>,
    instance_guard: SingleInstanceGuard,
    hotkey_mgr: GlobalHotkeyManager,
}

impl ZenSpecApp {
    pub fn new(
        ctx: &egui::Context,
        initial_query: Option<String>,
        open_about_on_start: bool,
        settings: AppSettings,
        instance_guard: SingleInstanceGuard,
        hotkey_mgr: GlobalHotkeyManager,
    ) -> Self {
        let query = initial_query.unwrap_or_default();
        let result = parse_and_evaluate(&query);
        let brand_icon_tex = load_brand_icon_texture(ctx);
        Self {
            query,
            result,
            active_category: SpecCategory::All,
            interactive: InteractiveState::default(),
            settings,
            brand_icon_tex,
            titlebar_synced: false,
            focus_search_next_frame: !open_about_on_start,
            toast: None,
            show_about: open_about_on_start,
            about_tab: AboutTab::About,
            update_state: UpdateState::Idle,
            update_rx: None,
            clipboard: arboard::Clipboard::new().ok(),
            instance_guard,
            hotkey_mgr,
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    fn copy_to_clipboard(&mut self, text: &str) -> bool {
        if let Some(ref mut cb) = self.clipboard {
            cb.set_text(text.to_string()).is_ok()
        } else {
            arboard::Clipboard::new()
                .ok()
                .and_then(|mut cb| cb.set_text(text.to_string()).ok())
                .is_some()
        }
    }

    fn paint_brand_icon(&self, ui: &mut egui::Ui, size: f32) {
        if let Some(ref tex) = self.brand_icon_tex {
            ui.add(egui::Image::new((tex.id(), Vec2::splat(size))));
        } else {
            let _ = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
        }
    }

    fn set_query(&mut self, new_query: String, record_history: bool) {
        self.query = new_query;
        self.result = parse_and_evaluate(&self.query);
        if record_history && !self.result.is_fallback && !self.query.trim().is_empty() {
            self.settings.push_recent(&self.query);
            self.settings.save();
        }
    }

    fn select_category(&mut self, cat: SpecCategory) {
        self.active_category = cat;
        // 若当前输入为空且切到了具体分类，自动带入该分类最具代表性的示例方便直观联动
        if self.query.trim().is_empty() && cat != SpecCategory::All {
            let sample = match cat {
                SpecCategory::Tolerance => "40H7/g6",
                SpecCategory::Thread => "M8",
                SpecCategory::StandardPart => "6205",
                SpecCategory::Material => "304 120*50*3",
                SpecCategory::Machining => "切削 d10 vc120 fz0.05 z4",
                SpecCategory::All => "",
            };
            if !sample.is_empty() {
                self.set_query(sample.to_string(), false);
            }
        }
    }

    fn copy_text(&mut self, text: &str) {
        let ok = self.copy_to_clipboard(text);
        let msg = if ok {
            let short: String = if text.chars().count() > 42 {
                let mut s: String = text.chars().take(40).collect();
                s.push('…');
                s
            } else {
                text.to_string()
            };
            format!("已复制：{}", short)
        } else {
            "复制失败，请检查系统剪贴板权限".to_string()
        };
        self.show_toast(msg);

        if !self.result.is_fallback && !self.query.trim().is_empty() {
            self.settings.push_recent(&self.query);
            self.settings.save();
        }
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.settings.dark_theme = !self.settings.dark_theme;
        apply_zenspec_theme(ctx, self.settings.dark_theme);
        self.settings.save();
    }

    fn toggle_topmost(&mut self, ctx: &egui::Context) {
        self.settings.always_on_top = !self.settings.always_on_top;
        let level = if self.settings.always_on_top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        self.settings.save();
    }

    fn toggle_mini_mode(&mut self, ctx: &egui::Context) {
        self.settings.mini_mode = !self.settings.mini_mode;
        let size = if self.settings.mini_mode {
            Vec2::new(590.0, 380.0)
        } else {
            Vec2::new(760.0, 580.0)
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        self.settings.save();
    }

    fn start_manual_update_check(&mut self, ctx: &egui::Context) {
        if matches!(self.update_state, UpdateState::Checking) {
            return;
        }
        self.update_state = UpdateState::Checking;
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        let ctx_clone = ctx.clone();
        std::thread::spawn(move || {
            let res = check_latest_release(APP_PKG_VERSION);
            let _ = tx.send(res);
            ctx_clone.request_repaint();
        });
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        // Esc：优先关闭弹窗，否则清空搜索框并重聚焦
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.show_about {
                self.show_about = false;
            } else if !self.query.is_empty() {
                self.set_query(String::new(), false);
                self.focus_search_next_frame = true;
            }
            return;
        }

        if self.show_about {
            return;
        }

        let cmd = egui::Modifiers::COMMAND;
        let (toggle_mini, toggle_top, toggle_dark, focus_search, cat_idx) = ctx.input_mut(|i| {
            let m = i.consume_key(cmd, egui::Key::M);
            let t = i.consume_key(cmd, egui::Key::T);
            let d = i.consume_key(cmd, egui::Key::D);
            let l = i.consume_key(cmd, egui::Key::L);
            let cat = if i.consume_key(cmd, egui::Key::Num1) {
                Some(0usize)
            } else if i.consume_key(cmd, egui::Key::Num2) {
                Some(1)
            } else if i.consume_key(cmd, egui::Key::Num3) {
                Some(2)
            } else if i.consume_key(cmd, egui::Key::Num4) {
                Some(3)
            } else if i.consume_key(cmd, egui::Key::Num5) {
                Some(4)
            } else if i.consume_key(cmd, egui::Key::Num6) {
                Some(5)
            } else {
                None
            };
            (m, t, d, l, cat)
        });

        if toggle_mini {
            self.toggle_mini_mode(ctx);
        }
        if toggle_top {
            self.toggle_topmost(ctx);
        }
        if toggle_dark {
            self.toggle_theme(ctx);
        }
        if focus_search {
            self.focus_search_next_frame = true;
        }
        if let Some(idx) = cat_idx {
            let cats = [
                SpecCategory::All,
                SpecCategory::Tolerance,
                SpecCategory::Thread,
                SpecCategory::StandardPart,
                SpecCategory::Material,
                SpecCategory::Machining,
            ];
            if let Some(&cat) = cats.get(idx) {
                self.select_category(cat);
            }
        }
    }

    fn poll_background_events(&mut self, ctx: &egui::Context) {
        // 单实例唤醒消息
        while let Ok(incoming_query) = self.instance_guard.rx.try_recv() {
            if let Some(q) = incoming_query {
                self.set_query(q, true);
            }
            self.focus_search_next_frame = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        // Windows 全局热键唤起信号（同时临时提权焦点并聚焦搜索框）
        while self.hotkey_mgr.rx.try_recv().is_ok() {
            self.focus_search_next_frame = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        // 手动更新检查回包
        if let Some(ref rx) = self.update_rx {
            if let Ok(res) = rx.try_recv() {
                self.update_state = UpdateState::Done(res);
                self.update_rx = None;
            }
        }

        // 自动淡出 Toast
        if let Some((_, ts)) = self.toast {
            if ts.elapsed() > Duration::from_millis(2200) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
    }
}

impl eframe::App for ZenSpecApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.titlebar_synced {
            if sync_native_titlebar_theme(self.settings.dark_theme) {
                self.titlebar_synced = true;
            } else {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }
        self.poll_background_events(&ctx);
        let p = ThemePalette::for_mode(self.settings.dark_theme);

        self.handle_shortcuts(&ctx);

        // 顶部精简标题与控制条
        egui::Panel::top("zenspec_top_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.surface_bar)
                    .inner_margin(Margin::symmetric(14, 7))
                    .stroke(Stroke::new(1.0, p.border)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("ZenSpec")
                            .size(14.5)
                            .strong()
                            .color(p.accent_text),
                    );
                    ui.label(
                        egui::RichText::new("机械工程极速速查")
                            .size(11.5)
                            .color(p.text_muted),
                    );

                    // 顶部轻提示 Toast
                    if let Some((ref msg, _)) = self.toast {
                        ui.add_space(8.0);
                        badge_chip(
                            ui,
                            Color32::from_rgba_unmultiplied(16, 185, 129, if p.dark { 46 } else { 32 }),
                            p.success,
                            msg,
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toolbar_btn(ui, &p, "关于")
                            .on_hover_text(format!("关于 ZenSpec ({}) 与快捷键速查", APP_VERSION))
                            .clicked()
                        {
                            self.show_about = true;
                            self.about_tab = AboutTab::About;
                        }
                        subtle_vsep(ui, &p);
                        let theme_lbl = if self.settings.dark_theme { "浅色" } else { "深色" };
                        if toolbar_btn(ui, &p, theme_lbl)
                            .on_hover_text("切换深色 / 浅色主题 (Ctrl+D)")
                            .clicked()
                        {
                            self.toggle_theme(&ctx);
                        }
                        if toolbar_toggle(ui, &p, self.settings.always_on_top, "置顶")
                            .on_hover_text("切换窗口置顶 (Ctrl+T)")
                            .clicked()
                        {
                            self.toggle_topmost(&ctx);
                        }
                        if toolbar_toggle(ui, &p, self.settings.mini_mode, "迷你")
                            .on_hover_text("切换迷你紧凑模式 (Ctrl+M)")
                            .clicked()
                        {
                            self.toggle_mini_mode(&ctx);
                        }
                    });
                });
            });

        // 底部状态与快捷键提示条
        egui::Panel::bottom("zenspec_bottom_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.surface_bar)
                    .inner_margin(Margin::symmetric(14, 5))
                    .stroke(Stroke::new(1.0, p.border)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let hotkey_text = match self.hotkey_mgr.status {
                        HotkeyStatus::Active(k) => format!("全局热键 {} 唤起", k),
                        HotkeyStatus::Conflict(msg) => msg.to_string(),
                        HotkeyStatus::Unsupported => "100% 离线本地运行".to_string(),
                    };
                    ui.label(egui::RichText::new(hotkey_text).size(11.0).color(p.text_muted));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Enter 复制主标注  |  Esc 清空  |  零后台联网")
                                .size(11.0)
                                .color(p.text_muted),
                        );
                    });
                });
            });

        // 中央主工作区
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.surface_panel)
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show(ui, |ui| {
                // 1. 超大圆角 Spotlight 搜索框
                self.render_search_box(ui, &p);
                ui.add_space(8.0);

                // 2. 分类切换胶囊栏
                if !self.settings.mini_mode {
                    self.render_category_tabs(ui, &p);
                    ui.add_space(6.0);

                    // 3. 分类交互点选面板（切到具体分类时展开）
                    if let Some(emitted) =
                        self.interactive.show(ui, &p, self.active_category)
                    {
                        self.set_query(emitted, false);
                    }
                    if self.active_category != SpecCategory::All {
                        ui.add_space(6.0);
                    }
                }

                // 4. 结果滚动主区域
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.query.trim().is_empty() {
                            self.render_empty_home(ui, &p);
                        } else {
                            self.render_result_view(ui, &p);
                        }
                    });
            });

        // 「关于 / 快捷键」双标签居中模态弹窗
        self.draw_about_dialog(&ctx);
    }
}

impl ZenSpecApp {
    fn render_search_box(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        egui::Frame::new()
            .fill(p.surface_card)
            .stroke(Stroke::new(1.5, p.accent_border))
            .corner_radius(CornerRadius::same(11))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // 自绘极简矢量放大镜图标（Spotlight 视觉辨识）
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::new(18.0, 18.0), egui::Sense::hover());
                    let ip = ui.painter();
                    let ic = Pos2::new(icon_rect.min.x + 7.5, icon_rect.center().y - 1.0);
                    ip.circle_stroke(ic, 5.2, Stroke::new(1.7, p.accent));
                    ip.line_segment(
                        [
                            Pos2::new(ic.x + 3.8, ic.y + 3.8),
                            Pos2::new(ic.x + 8.0, ic.y + 8.0),
                        ],
                        Stroke::new(1.9, p.accent),
                    );
                    let edit = egui::TextEdit::singleline(&mut self.query)
                        .id_salt("zenspec_spotlight_input")
                        .frame(egui::Frame::NONE)
                        .font(egui::FontId::proportional(17.0))
                        .hint_text("输入 40H7/g6、M8、6205、304 120*50*3、键 40、挡圈 25、Ra 1.6、sin(30)*50 ...")
                        .desired_width(ui.available_width() - 56.0);

                    let resp = ui.add(edit);
                    if self.focus_search_next_frame {
                        resp.request_focus();
                        self.focus_search_next_frame = false;
                    }
                    if resp.changed() {
                        self.result = parse_and_evaluate(&self.query);
                    }
                    // Enter 一键复制主 CAD 标注
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Some(first) = self.result.copy_actions.first() {
                            let text = first.text.clone();
                            self.copy_text(&text);
                        }
                        self.focus_search_next_frame = true;
                    }

                    if !self.query.is_empty() {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new("清空").size(11.5).color(p.text_secondary),
                                )
                                .fill(p.surface_subtle)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            self.set_query(String::new(), false);
                            self.focus_search_next_frame = true;
                        }
                    }
                });
            });
    }

    fn render_category_tabs(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        let cats = [
            SpecCategory::All,
            SpecCategory::Tolerance,
            SpecCategory::Thread,
            SpecCategory::StandardPart,
            SpecCategory::Material,
            SpecCategory::Machining,
        ];
        ui.horizontal_wrapped(|ui| {
            for cat in cats {
                let active = self.active_category == cat;
                if category_pill(ui, p, active, cat.label_zh()).clicked() {
                    self.select_category(cat);
                }
            }
        });
    }

    fn render_empty_home(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("高频快捷示例（点击即查）")
                .size(12.0)
                .strong()
                .color(p.text_secondary),
        );
        ui.add_space(6.0);

        let suggestions = self.result.suggestions.clone();
        let mut clicked_query: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(7.0, 7.0);
            for s in &suggestions {
                if example_chip(ui, p, &s.query, &s.description).clicked() {
                    clicked_query = Some(s.query.clone());
                }
            }
        });

        if !self.settings.recent_queries.is_empty() {
            ui.add_space(14.0);
            ui.label(
                egui::RichText::new("最近查询")
                    .size(12.0)
                    .strong()
                    .color(p.text_secondary),
            );
            ui.add_space(6.0);
            let recents = self.settings.recent_queries.clone();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for q in &recents {
                    if example_chip(ui, p, q, "").clicked() {
                        clicked_query = Some(q.clone());
                    }
                }
            });
        }

        ui.add_space(16.0);
        egui::Frame::new()
            .fill(p.surface_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(14, 11))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    egui::RichText::new("覆盖国家与 ISO 权威标准原文表值")
                        .size(12.5)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(5.0);
                let rows = [
                    ("极限与配合", "GB/T 1800 / ISO 286（0 < D <= 3150 mm 全 21 段 · IT01~IT18 · A~ZC / a~zc）"),
                    ("未注公差", "GB/T 1804 / ISO 2768-1（线性 / 倒圆倒角 / 角度 f·m·c·v 四级）"),
                    ("公制螺纹", "GB/T 196 / ISO 68-1（粗细牙中径小径 · 切削/挤压底孔 · 过孔沉孔 · 三针 M 值）"),
                    ("常用标准件", "GB/T 276 深沟球轴承 · GB/T 1096 普通平键与键槽 · GB/T 893/894 弹性挡圈"),
                    ("材料与切削", "18+ 常用材料板/棒/管/方管算重 · 车铣钻转速进给 MRR · 粗糙度 Ra/Rz · 单位换算"),
                ];
                for (k, v) in rows {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(egui::RichText::new(format!("· {}", k)).size(12.0).strong().color(p.accent_text));
                        ui.label(egui::RichText::new(v).size(11.5).color(p.text_secondary));
                    });
                }
            });

        if let Some(q) = clicked_query {
            self.set_query(q, true);
        }
    }

    fn render_result_view(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        let res = self.result.clone();

        // 主结果抬头卡片
        egui::Frame::new()
            .fill(p.surface_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&res.title)
                            .size(16.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    if let Some(ref badge) = res.summary_badge {
                        let (fill, fg) = match res.diagram.as_ref().and_then(|d| d.fit_type) {
                            Some(FitType::Clearance) => (
                                Color32::from_rgba_unmultiplied(16, 185, 129, if p.dark { 48 } else { 32 }),
                                p.shaft_clearance_stroke,
                            ),
                            Some(FitType::Transition) => (
                                Color32::from_rgba_unmultiplied(245, 158, 11, if p.dark { 50 } else { 34 }),
                                p.shaft_transition_stroke,
                            ),
                            Some(FitType::Interference) => (
                                Color32::from_rgba_unmultiplied(239, 68, 68, if p.dark { 48 } else { 32 }),
                                p.shaft_interference_stroke,
                            ),
                            None => (p.accent_soft, p.accent_text),
                        };
                        badge_chip(ui, fill, fg, badge);
                    }
                });

                if !res.headline_value.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(&res.headline_value)
                            .size(18.5)
                            .strong()
                            .monospace()
                            .color(p.accent_text),
                    );
                }

                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&res.subtitle).size(12.0).color(p.text_secondary));
                    if !res.standard_ref.is_empty() {
                        ui.label(egui::RichText::new("  |  ").size(11.5).color(p.border_strong));
                        ui.label(egui::RichText::new(&res.standard_ref).size(11.5).color(p.text_muted));
                    }
                });

                // 一键复制胶囊区（紧贴主结论，所见即所得）
                if !res.copy_actions.is_empty() {
                    ui.add_space(9.0);
                    let mut to_copy: Option<String> = None;
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for (idx, act) in res.copy_actions.iter().enumerate() {
                            let label = if idx == 0 {
                                format!("复制·{}", act.label)
                            } else {
                                act.label.clone()
                            };
                            if copy_pill(ui, p, idx == 0, &label, &act.text)
                                .on_hover_text(format!("点击复制：{}", act.text))
                                .clicked()
                            {
                                to_copy = Some(act.text.clone());
                            }
                        }
                    });
                    if let Some(t) = to_copy {
                        self.copy_text(&t);
                    }
                }
            });

        // 矢量公差带可视化图
        if let Some(ref diag) = res.diagram {
            ui.add_space(8.0);
            paint_tolerance_diagram(ui, p, diag);
        }

        // 工程参数详情键值表
        if !res.items.is_empty() {
            ui.add_space(8.0);
            egui::Frame::new()
                .fill(p.surface_card)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    egui::Grid::new("zenspec_param_grid")
                        .num_columns(2)
                        .striped(true)
                        .spacing([18.0, 7.0])
                        .min_col_width(170.0)
                        .show(ui, |ui| {
                            for item in &res.items {
                                ui.label(
                                    egui::RichText::new(&item.label)
                                        .size(12.5)
                                        .color(p.text_secondary),
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(&item.value)
                                            .size(13.0)
                                            .monospace()
                                            .strong()
                                            .color(if item.highlight {
                                                p.text_primary
                                            } else {
                                                p.text_secondary
                                            }),
                                    );
                                    if let Some(ref note) = item.note {
                                        if !note.is_empty() {
                                            ui.label(
                                                egui::RichText::new(note)
                                                    .size(11.0)
                                                    .color(p.text_muted),
                                            );
                                        }
                                    }
                                });
                                ui.end_row();
                            }
                        });
                });
        }

        // 模糊建议胶囊
        if !res.suggestions.is_empty() {
            ui.add_space(8.0);
            let mut next_q: Option<String> = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for s in &res.suggestions {
                    if example_chip(ui, p, &s.query, &s.description).clicked() {
                        next_q = Some(s.query.clone());
                    }
                }
            });
            if let Some(q) = next_q {
                self.set_query(q, true);
            }
        }

        // 工艺备注
        if !res.notes.is_empty() {
            ui.add_space(8.0);
            for note in &res.notes {
                ui.label(egui::RichText::new(format!("注：{}", note)).size(11.5).color(p.text_muted));
            }
        }
    }

    fn draw_about_dialog(&mut self, ctx: &egui::Context) {
        if !self.show_about {
            return;
        }
        let p = ThemePalette::for_mode(self.settings.dark_theme);
        let backdrop = if self.settings.dark_theme {
            Color32::from_rgba_unmultiplied(0, 0, 0, 128)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 72)
        };
        let card_shadow = egui::epaint::Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(
                0,
                0,
                0,
                if self.settings.dark_theme { 150 } else { 42 },
            ),
        };
        let modal_frame = egui::Frame::new()
            .fill(p.surface_card)
            .stroke(Stroke::new(1.0, p.border_strong))
            .corner_radius(CornerRadius::same(12))
            .shadow(card_shadow)
            .inner_margin(Margin::same(18));

        let mut close_now = false;
        let modal = egui::Modal::new(egui::Id::new("about_zenspec_modal"))
            .frame(modal_frame)
            .backdrop_color(backdrop)
            .show(ctx, |ui| {
                ui.set_width(430.0);

                // 顶栏：左侧「关于 / 快捷键」双标签胶囊，右侧极简关闭按钮
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(p.surface_subtle)
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::symmetric(3, 2))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if segment_tab(ui, &p, self.about_tab == AboutTab::About, "关于")
                                .clicked()
                            {
                                self.about_tab = AboutTab::About;
                            }
                            if segment_tab(ui, &p, self.about_tab == AboutTab::Shortcuts, "快捷键")
                                .clicked()
                            {
                                self.about_tab = AboutTab::Shortcuts;
                            }
                        });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if mini_icon_btn(ui, &p, "×", false, "关闭 (Esc)").clicked() {
                            close_now = true;
                        }
                    });
                });

                ui.add_space(14.0);

                match self.about_tab {
                    AboutTab::About => {
                        // 1. 品牌标识头：Logo + ZenSpec + 版本/协议胶囊 + 一句话产品定位
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 14.0;
                            self.paint_brand_icon(ui, 52.0);
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 5.0;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 7.0;
                                    ui.label(
                                        egui::RichText::new("ZenSpec")
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    paint_pill(
                                        ui,
                                        p.accent_soft,
                                        Some(p.accent_border),
                                        p.accent_text,
                                        APP_VERSION,
                                    );
                                    paint_pill(
                                        ui,
                                        p.surface_subtle,
                                        Some(p.border),
                                        p.text_secondary,
                                        APP_LICENSE,
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(APP_TAGLINE)
                                        .size(13.0)
                                        .color(p.text_secondary),
                                );
                            });
                        });

                        ui.add_space(16.0);

                        // 2. 信息卡片 3 行标准栏：开源仓库 / 问题反馈 / 手动检查更新
                        egui::Frame::new()
                            .fill(p.surface_subtle)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(CornerRadius::same(9))
                            .inner_margin(Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.spacing_mut().item_spacing.y = 8.0;

                                // 行 1：GitHub 开源仓库 + 复制按钮
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("开源仓库")
                                            .size(12.0)
                                            .color(p.text_muted),
                                    );
                                    ui.add_space(6.0);
                                    let link = ui
                                        .add(
                                            egui::Label::new(
                                                egui::RichText::new("github.com/alaonx/ZenSpec")
                                                    .size(12.5)
                                                    .color(p.accent_text),
                                            )
                                            .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text(format!("在浏览器中打开 {}", GITHUB_REPO_URL));
                                    if link.clicked() {
                                        open_external_url(GITHUB_REPO_URL);
                                        self.show_toast("正在浏览器打开 GitHub 开源仓库");
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        egui::RichText::new("复制")
                                                            .size(11.5)
                                                            .color(p.text_secondary),
                                                    )
                                                    .min_size(Vec2::new(46.0, 22.0)),
                                                )
                                                .on_hover_text("复制 GitHub 仓库地址")
                                                .clicked()
                                            {
                                                if self.copy_to_clipboard(GITHUB_REPO_URL) {
                                                    self.show_toast(format!(
                                                        "已复制仓库地址: {}",
                                                        GITHUB_REPO_URL
                                                    ));
                                                } else {
                                                    self.show_toast("复制失败，请检查系统剪贴板权限");
                                                }
                                            }
                                        },
                                    );
                                });

                                ui.separator();

                                // 行 2：问题反馈 (GitHub Issues)
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("问题反馈")
                                            .size(12.0)
                                            .color(p.text_muted),
                                    );
                                    ui.add_space(6.0);
                                    let issue_link = ui
                                        .add(
                                            egui::Label::new(
                                                egui::RichText::new(
                                                    "GitHub Issues · 反馈标准数据或功能建议",
                                                )
                                                .size(12.5)
                                                .color(p.accent_text),
                                            )
                                            .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text(format!(
                                            "在浏览器中打开 {}",
                                            GITHUB_ISSUES_URL
                                        ));
                                    if issue_link.clicked() {
                                        open_external_url(GITHUB_ISSUES_URL);
                                        self.show_toast("正在浏览器打开 GitHub Issues");
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new("↗")
                                                    .size(12.0)
                                                    .color(p.text_muted),
                                            );
                                        },
                                    );
                                });

                                ui.separator();

                                // 行 3：纯手动检查更新（平时零联网，仅点击触发）
                                let mut trigger_check = false;
                                let mut open_download: Option<String> = None;
                                let mut release_summary: Option<String> = None;

                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("版本更新")
                                            .size(12.0)
                                            .color(p.text_muted),
                                    );
                                    ui.add_space(6.0);
                                    match &self.update_state {
                                        UpdateState::Idle => {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "当前 {}",
                                                    APP_VERSION
                                                ))
                                                .size(12.0)
                                                .color(p.text_secondary),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new("检查更新")
                                                                    .size(11.5)
                                                                    .color(p.text_primary),
                                                            )
                                                            .min_size(Vec2::new(64.0, 22.0)),
                                                        )
                                                        .on_hover_text(
                                                            "手动查询 GitHub Releases 是否有新版本（不会在后台自动联网）",
                                                        )
                                                        .clicked()
                                                    {
                                                        trigger_check = true;
                                                    }
                                                },
                                            );
                                        }
                                        UpdateState::Checking => {
                                            ui.spinner();
                                            ui.label(
                                                egui::RichText::new("正在检查 GitHub 最新版本...")
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                            );
                                        }
                                        UpdateState::Done(UpdateCheckResult::UpToDate {
                                            latest_tag,
                                        }) => {
                                            let msg = match latest_tag {
                                                Some(tag) => format!("已是最新版本 ({})", tag),
                                                None => "已是最新版本".to_string(),
                                            };
                                            ui.label(
                                                egui::RichText::new(msg)
                                                    .size(12.0)
                                                    .color(p.success),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new("重新检查")
                                                                    .size(11.5)
                                                                    .color(p.text_secondary),
                                                            )
                                                            .min_size(Vec2::new(64.0, 22.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        trigger_check = true;
                                                    }
                                                },
                                            );
                                        }
                                        UpdateState::Done(UpdateCheckResult::Available(info)) => {
                                            release_summary = info.summary.clone();
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "发现新版本 {}",
                                                    info.tag_name
                                                ))
                                                .size(12.5)
                                                .strong()
                                                .color(p.accent_text),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new("前往下载 ↗")
                                                                    .size(11.5)
                                                                    .strong()
                                                                    .color(p.accent_text),
                                                            )
                                                            .fill(p.accent_soft)
                                                            .stroke(Stroke::new(
                                                                1.0,
                                                                p.accent_border,
                                                            ))
                                                            .min_size(Vec2::new(76.0, 22.0)),
                                                        )
                                                        .on_hover_text(&info.html_url)
                                                        .clicked()
                                                    {
                                                        open_download = Some(info.html_url.clone());
                                                    }
                                                },
                                            );
                                        }
                                        UpdateState::Done(UpdateCheckResult::Failed(err)) => {
                                            let err_w = (ui.available_width() - 62.0).max(80.0);
                                            ui.allocate_ui_with_layout(
                                                Vec2::new(err_w, 20.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(err)
                                                                .size(11.5)
                                                                .color(p.danger),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(err);
                                                },
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new("重试")
                                                                    .size(11.5)
                                                                    .color(p.text_secondary),
                                                            )
                                                            .min_size(Vec2::new(46.0, 22.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        trigger_check = true;
                                                    }
                                                },
                                            );
                                        }
                                    }
                                });

                                if let Some(summary) = release_summary {
                                    ui.add_space(4.0);
                                    egui::Frame::new()
                                        .fill(p.surface_card)
                                        .stroke(Stroke::new(1.0, p.border))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(Margin::symmetric(9, 6))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(
                                                egui::RichText::new(summary)
                                                    .size(11.5)
                                                    .color(p.text_secondary),
                                            );
                                        });
                                }

                                if trigger_check {
                                    self.start_manual_update_check(ctx);
                                }
                                if let Some(url) = open_download {
                                    open_external_url(&url);
                                    self.show_toast("正在浏览器打开 GitHub Releases 下载页");
                                }
                            });

                        ui.add_space(14.0);

                        // 3. 底栏本地离线隐私承诺
                        ui.horizontal(|ui| {
                            let (dot_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                            ui.painter()
                                .circle_filled(dot_rect.center(), 3.2, p.success);
                            ui.label(
                                egui::RichText::new(APP_PRIVACY_NOTE)
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                        });
                    }
                    AboutTab::Shortcuts => {
                        let sections: &[(&str, &[(&str, &str)])] = &[
                            (
                                "全局呼出与聚焦",
                                &[
                                    ("Alt+Q", "全局热键一键唤起并聚焦（冲突回退 Alt+Space）"),
                                    ("Ctrl+L", "快速聚焦 Spotlight 搜索输入框"),
                                ],
                            ),
                            (
                                "输入与一键复制",
                                &[
                                    ("Enter", "立即复制当前主 CAD 标注或核心结果"),
                                    ("Esc", "清空当前输入并重聚焦，或关闭当前弹窗"),
                                    ("点击复制胶囊", "复制多格式 CAD 标注（%%c / 极限偏差等）"),
                                ],
                            ),
                            (
                                "视图与模式",
                                &[
                                    ("Ctrl+M", "切换迷你紧凑模式 / 完整模式"),
                                    ("Ctrl+T", "开启 / 关闭窗口置顶"),
                                    ("Ctrl+D", "切换深色 / 浅色高定主题"),
                                    ("Ctrl+1 ~ Ctrl+6", "快速切换全部分类与交互点选面板"),
                                ],
                            ),
                        ];

                        ui.spacing_mut().item_spacing.y = 10.0;
                        for (title, rows) in sections {
                            ui.label(
                                egui::RichText::new(*title)
                                    .size(12.0)
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            egui::Frame::new()
                                .fill(p.surface_subtle)
                                .stroke(Stroke::new(1.0, p.border))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(10, 7))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.spacing_mut().item_spacing.y = 5.0;
                                    for (keys, desc) in *rows {
                                        ui.horizontal(|ui| {
                                            paint_keycap(ui, &p, keys);
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        egui::RichText::new(*desc)
                                                            .size(12.0)
                                                            .color(p.text_primary),
                                                    );
                                                },
                                            );
                                        });
                                    }
                                });
                        }
                    }
                }
            });

        if close_now || modal.should_close() {
            self.show_about = false;
        }
    }
}
