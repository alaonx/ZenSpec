use eframe::egui::{
    self, Color32, CornerRadius, FontId, Margin, Pos2, Sense, Stroke, Vec2,
};

/// ZenSpec 双高定视觉色板（继承 Zen 家族 Studio Light / Cad Dark 规范）
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub dark: bool,
    pub surface_bar: Color32,
    pub surface_panel: Color32,
    pub surface_card: Color32,
    pub surface_subtle: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_border: Color32,
    pub accent_text: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub hole_fill: Color32,
    pub hole_stroke: Color32,
    pub shaft_clearance_fill: Color32,
    pub shaft_clearance_stroke: Color32,
    pub shaft_transition_fill: Color32,
    pub shaft_transition_stroke: Color32,
    pub shaft_interference_fill: Color32,
    pub shaft_interference_stroke: Color32,
    pub success: Color32,
    pub danger: Color32,
}

impl ThemePalette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self::dark()
        } else {
            Self::light()
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            surface_bar: Color32::from_rgb(255, 255, 255),
            surface_panel: Color32::from_rgb(245, 247, 251),
            surface_card: Color32::from_rgb(255, 255, 255),
            surface_subtle: Color32::from_rgb(237, 241, 248),
            surface_hover: Color32::from_rgb(226, 232, 244),
            border: Color32::from_rgb(222, 229, 240),
            border_strong: Color32::from_rgb(196, 208, 226),
            accent: Color32::from_rgb(47, 84, 235),
            accent_soft: Color32::from_rgb(229, 237, 255),
            accent_border: Color32::from_rgb(148, 179, 255),
            accent_text: Color32::from_rgb(33, 62, 196),
            text_primary: Color32::from_rgb(15, 23, 42),
            text_secondary: Color32::from_rgb(71, 85, 105),
            text_muted: Color32::from_rgb(138, 152, 174),
            hole_fill: Color32::from_rgba_unmultiplied(47, 114, 240, 48),
            hole_stroke: Color32::from_rgb(37, 99, 235),
            shaft_clearance_fill: Color32::from_rgba_unmultiplied(16, 185, 129, 52),
            shaft_clearance_stroke: Color32::from_rgb(5, 150, 105),
            shaft_transition_fill: Color32::from_rgba_unmultiplied(245, 158, 11, 56),
            shaft_transition_stroke: Color32::from_rgb(217, 119, 6),
            shaft_interference_fill: Color32::from_rgba_unmultiplied(239, 68, 68, 52),
            shaft_interference_stroke: Color32::from_rgb(220, 38, 38),
            success: Color32::from_rgb(16, 163, 114),
            danger: Color32::from_rgb(220, 38, 38),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            surface_bar: Color32::from_rgb(20, 24, 33),
            surface_panel: Color32::from_rgb(16, 20, 28),
            surface_card: Color32::from_rgb(24, 29, 41),
            surface_subtle: Color32::from_rgb(30, 36, 50),
            surface_hover: Color32::from_rgb(41, 49, 67),
            border: Color32::from_rgb(39, 47, 65),
            border_strong: Color32::from_rgb(58, 70, 95),
            accent: Color32::from_rgb(79, 134, 255),
            accent_soft: Color32::from_rgba_unmultiplied(79, 134, 255, 42),
            accent_border: Color32::from_rgba_unmultiplied(110, 162, 255, 130),
            accent_text: Color32::from_rgb(156, 198, 255),
            text_primary: Color32::from_rgb(241, 245, 249),
            text_secondary: Color32::from_rgb(156, 169, 190),
            text_muted: Color32::from_rgb(106, 120, 144),
            hole_fill: Color32::from_rgba_unmultiplied(59, 130, 246, 62),
            hole_stroke: Color32::from_rgb(96, 165, 250),
            shaft_clearance_fill: Color32::from_rgba_unmultiplied(52, 211, 153, 56),
            shaft_clearance_stroke: Color32::from_rgb(52, 211, 153),
            shaft_transition_fill: Color32::from_rgba_unmultiplied(251, 191, 36, 56),
            shaft_transition_stroke: Color32::from_rgb(251, 191, 36),
            shaft_interference_fill: Color32::from_rgba_unmultiplied(248, 113, 113, 56),
            shaft_interference_stroke: Color32::from_rgb(248, 113, 113),
            success: Color32::from_rgb(52, 211, 153),
            danger: Color32::from_rgb(248, 113, 113),
        }
    }
}

/// 应用 ZenSpec 主题至 egui 0.35（严格使用 set_theme + style_mut_of）
pub fn apply_zenspec_theme(ctx: &egui::Context, dark: bool) {
    let p = ThemePalette::for_mode(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.surface_panel;
    visuals.window_fill = p.surface_card;
    visuals.faint_bg_color = p.surface_subtle;
    visuals.extreme_bg_color = if dark {
        Color32::from_rgb(13, 17, 24)
    } else {
        Color32::from_rgb(255, 255, 255)
    };
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.window_stroke = Stroke::new(1.0, p.border_strong);
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 110 } else { 24 }),
    };
    visuals.window_shadow = visuals.popup_shadow;

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, p.accent);

    let r6 = CornerRadius::same(6);
    visuals.widgets.noninteractive.bg_fill = p.surface_panel;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface_subtle;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = r6;

    visuals.widgets.inactive.bg_fill = if dark {
        Color32::from_rgb(31, 38, 53)
    } else {
        Color32::from_rgb(241, 245, 251)
    };
    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.inactive.corner_radius = r6;

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.hovered.corner_radius = r6;
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.accent_text);
    visuals.widgets.active.corner_radius = r6;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = p.surface_hover;
    visuals.widgets.open.weak_bg_fill = p.surface_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, p.accent_border);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
    visuals.widgets.open.corner_radius = r6;

    let egui_theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(egui_theme);
    ctx.style_mut_of(egui_theme, |s| {
        s.visuals = visuals;
        s.spacing.item_spacing = Vec2::new(6.0, 5.0);
        s.spacing.button_padding = Vec2::new(9.0, 4.5);
        s.spacing.interact_size.y = 26.0;
        s.spacing.scroll.bar_width = 7.0;
        s.spacing.scroll.floating = true;
        s.visuals.button_frame = true;
    });
    let _ = sync_native_titlebar_theme(dark);
}

/// 同步 Windows 10/11 原生标题栏深浅色模式（DWMWA_USE_IMMERSIVE_DARK_MODE），返回是否成功应用到至少一个可见窗口
pub fn sync_native_titlebar_theme(dark: bool) -> bool {
    #[cfg(target_os = "windows")]
    {
        use std::sync::atomic::{AtomicBool, Ordering};

        type Hwnd = isize;
        const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
        const DWMWA_USE_IMMERSIVE_DARK_MODE_OLD: u32 = 19;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_FRAMECHANGED: u32 = 0x0020;

        #[link(name = "user32")]
        unsafe extern "system" {
            fn EnumWindows(
                lp_enum_func: unsafe extern "system" fn(Hwnd, isize) -> i32,
                l_param: isize,
            ) -> i32;
            fn GetWindowThreadProcessId(hwnd: Hwnd, lpdw_process_id: *mut u32) -> u32;
            fn IsWindowVisible(hwnd: Hwnd) -> i32;
            fn SetWindowPos(
                hwnd: Hwnd,
                hwnd_insert_after: Hwnd,
                x: i32,
                y: i32,
                cx: i32,
                cy: i32,
                u_flags: u32,
            ) -> i32;
        }

        #[link(name = "dwmapi")]
        unsafe extern "system" {
            fn DwmSetWindowAttribute(
                hwnd: Hwnd,
                dw_attribute: u32,
                pv_attribute: *const core::ffi::c_void,
                cb_attribute: u32,
            ) -> i32;
        }

        static APPLIED: AtomicBool = AtomicBool::new(false);
        APPLIED.store(false, Ordering::SeqCst);

        unsafe extern "system" fn enum_cb(hwnd: Hwnd, l_param: isize) -> i32 {
            let mut pid: u32 = 0;
            unsafe {
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid == std::process::id() && IsWindowVisible(hwnd) != 0 {
                    let val: i32 = if l_param != 0 { 1 } else { 0 };
                    let ptr = (&val as *const i32).cast::<core::ffi::c_void>();
                    let hr = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, ptr, 4);
                    if hr != 0 {
                        let _ = DwmSetWindowAttribute(
                            hwnd,
                            DWMWA_USE_IMMERSIVE_DARK_MODE_OLD,
                            ptr,
                            4,
                        );
                    }
                    let _ = SetWindowPos(
                        hwnd,
                        0,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
                    );
                    APPLIED.store(true, Ordering::SeqCst);
                }
            }
            1
        }

        unsafe {
            EnumWindows(enum_cb, if dark { 1 } else { 0 });
        }
        APPLIED.load(Ordering::SeqCst)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = dark;
        true
    }
}

pub fn toolbar_btn(ui: &mut egui::Ui, p: &ThemePalette, text: &str) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(text).size(12.0).color(p.text_secondary))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 24.0));
    ui.add(btn)
}

pub fn toolbar_toggle(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    active: bool,
    text: &str,
) -> egui::Response {
    let (fill, stroke, fg) = if active {
        (p.accent_soft, Stroke::new(1.0, p.accent_border), p.accent_text)
    } else {
        (Color32::TRANSPARENT, Stroke::NONE, p.text_secondary)
    };
    let btn = egui::Button::new(egui::RichText::new(text).size(12.0).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(6))
        .min_size(Vec2::new(0.0, 24.0));
    ui.add(btn)
}

pub fn category_pill(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    active: bool,
    text: &str,
) -> egui::Response {
    let (fill, stroke, fg) = if active {
        (p.accent, Stroke::NONE, Color32::WHITE)
    } else {
        (p.surface_subtle, Stroke::new(1.0, p.border), p.text_secondary)
    };
    let btn = egui::Button::new(egui::RichText::new(text).size(12.0).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(13))
        .min_size(Vec2::new(0.0, 24.0));
    ui.add(btn)
}

pub fn example_chip(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    query: &str,
    desc: &str,
) -> egui::Response {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        query,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::monospace(12.5),
            color: p.accent_text,
            ..Default::default()
        },
    );
    if !desc.is_empty() {
        job.append(
            desc,
            6.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(11.5),
                color: p.text_secondary,
                ..Default::default()
            },
        );
    }
    let btn = egui::Button::new(job)
        .fill(p.surface_card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 28.0));
    ui.add(btn)
}

pub fn copy_pill(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    primary: bool,
    label: &str,
    preview: &str,
) -> egui::Response {
    let (fill, stroke, label_fg, text_fg) = if primary {
        (
            p.accent_soft,
            Stroke::new(1.0, p.accent_border),
            p.accent_text,
            p.text_primary,
        )
    } else {
        (
            p.surface_subtle,
            Stroke::new(1.0, p.border),
            p.text_secondary,
            p.text_primary,
        )
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(
        label,
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(11.5),
            color: label_fg,
            ..Default::default()
        },
    );
    let clipped: String = if preview.chars().count() > 28 {
        let mut s: String = preview.chars().take(26).collect();
        s.push('…');
        s
    } else {
        preview.to_string()
    };
    job.append(
        &clipped,
        6.0,
        egui::TextFormat {
            font_id: egui::FontId::monospace(11.5),
            color: text_fg,
            ..Default::default()
        },
    );
    let btn = egui::Button::new(job)
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(7))
        .min_size(Vec2::new(0.0, 26.0));
    ui.add(btn)
}

pub fn badge_chip(ui: &mut egui::Ui, fill: Color32, text_color: Color32, text: &str) {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).strong().color(text_color));
        });
}

pub fn subtle_vsep(ui: &mut egui::Ui, p: &ThemePalette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 16.0), Sense::hover());
    let x = rect.center().x;
    ui.painter().line_segment(
        [Pos2::new(x, rect.min.y + 1.0), Pos2::new(x, rect.max.y - 1.0)],
        Stroke::new(1.0, p.border),
    );
}

/// 分段胶囊槽内的标签切换按钮（用于「关于 / 快捷键」双标签）
pub fn segment_tab(ui: &mut egui::Ui, p: &ThemePalette, active: bool, text: &str) -> egui::Response {
    let (fill, stroke, fg) = if active {
        (
            p.surface_card,
            Stroke::new(1.0, if p.dark { p.accent_border } else { p.border_strong }),
            p.accent_text,
        )
    } else {
        (Color32::TRANSPARENT, Stroke::NONE, p.text_secondary)
    };
    let btn = egui::Button::new(egui::RichText::new(text).size(12.5).color(fg))
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(5))
        .min_size(Vec2::new(0.0, 23.0));
    ui.add(btn)
}

/// 极简 20×20 小图标按钮（用于弹窗顶栏关闭按钮等）
pub fn mini_icon_btn(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    glyph: &str,
    danger_hover: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    let hovered = resp.hovered();
    if hovered {
        let bg = if danger_hover {
            Color32::from_rgba_unmultiplied(239, 68, 68, if p.dark { 52 } else { 32 })
        } else {
            p.surface_hover
        };
        ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    }
    let fg = if hovered && danger_hover {
        p.danger
    } else if hovered {
        p.text_primary
    } else {
        p.text_muted
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(12.5),
        fg,
    );
    resp.on_hover_text(tooltip)
}

/// 精致小胶囊徽章（用于版本号与开源协议展示）
pub fn paint_pill(
    ui: &mut egui::Ui,
    fill: Color32,
    border: Option<Color32>,
    fg: Color32,
    text: &str,
) {
    let mut frame = egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(7, 2));
    if let Some(b) = border {
        frame = frame.stroke(Stroke::new(1.0, b));
    }
    frame.show(ui, |ui| {
        ui.label(egui::RichText::new(text).size(11.0).strong().color(fg));
    });
}

/// 立体键帽（用于快捷键速查面板）
pub fn paint_keycap(ui: &mut egui::Ui, p: &ThemePalette, text: &str) {
    egui::Frame::new()
        .fill(p.surface_card)
        .stroke(Stroke::new(1.0, p.border_strong))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .size(11.0)
                    .monospace()
                    .color(p.text_primary),
            );
        });
}
