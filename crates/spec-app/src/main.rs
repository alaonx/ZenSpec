#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod diagram;
mod fonts;
mod hotkey;
mod interactive;
mod settings;
mod single_instance;
mod theme;
mod updater;

use eframe::egui;
use hotkey::GlobalHotkeyManager;
use settings::AppSettings;
use single_instance::InstanceOutcome;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut settings = AppSettings::load();
    let mut initial_query: Option<String> = None;
    let mut open_about_on_start = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--light" => settings.dark_theme = false,
            "--dark" => settings.dark_theme = true,
            "--topmost" => settings.always_on_top = true,
            "--mini" => settings.mini_mode = true,
            "--about" => open_about_on_start = true,
            "--query" | "-q" => {
                if let Some(val) = args.get(i + 1) {
                    initial_query = Some(val.clone());
                    i += 1;
                }
            }
            other if !other.starts_with('-') => {
                initial_query = Some(match initial_query {
                    Some(prev) => format!("{} {}", prev, other),
                    None => other.to_string(),
                });
            }
            _ => {}
        }
        i += 1;
    }

    let instance_guard = match single_instance::acquire_or_forward(initial_query.as_deref()) {
        InstanceOutcome::ForwardedToExisting => return Ok(()),
        InstanceOutcome::Primary(guard) => guard,
    };

    let hotkey_mgr = GlobalHotkeyManager::start_default();

    let initial_size = if settings.mini_mode {
        [590.0, 380.0]
    } else {
        [760.0, 580.0]
    };

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ZenSpec — 机械工程师极速离线速查面板")
        .with_inner_size(initial_size)
        .with_min_inner_size([540.0, 360.0]);
    if settings.always_on_top {
        viewport = viewport.with_always_on_top();
    }
    if let Some(icon) = fonts::load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "ZenSpec",
        native_options,
        Box::new(move |cc| {
            fonts::setup_cjk_fonts(&cc.egui_ctx);
            theme::apply_zenspec_theme(&cc.egui_ctx, settings.dark_theme);
            instance_guard.attach_egui_context(cc.egui_ctx.clone());
            hotkey_mgr.attach_egui_context(cc.egui_ctx.clone());
            Ok(Box::new(app::ZenSpecApp::new(
                &cc.egui_ctx,
                initial_query,
                open_about_on_start,
                settings,
                instance_guard,
                hotkey_mgr,
            )))
        }),
    )
}
