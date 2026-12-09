//! Windows 原生全局热键管理（`RegisterHotKey`：默认 `Alt+Q`，冲突时回退 `Alt+Space` / `Ctrl+Alt+S`）。
//!
//! - 独立消息泵线程监听 `WM_HOTKEY`，收到后唤醒并聚焦 ZenSpec 窗口；
//! - 若候选热键均已被其他软件占用，不崩溃，只记录友好提示状态；
//! - 非 Windows 平台优雅降级。

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use eframe::egui;

#[derive(Debug, Clone)]
pub enum HotkeyStatus {
    Active(&'static str),
    Conflict(&'static str),
    #[allow(dead_code)]
    Unsupported,
}

pub struct GlobalHotkeyManager {
    pub rx: Receiver<()>,
    pub status: HotkeyStatus,
    ctx_slot: Arc<Mutex<Option<egui::Context>>>,
    #[cfg(target_os = "windows")]
    thread_id: Option<u32>,
}

impl GlobalHotkeyManager {
    pub fn start_default() -> Self {
        let (tx, rx) = mpsc::channel::<()>();
        let ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));

        #[cfg(target_os = "windows")]
        {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::System::Threading::GetCurrentThreadId;
            use windows::Win32::UI::Input::KeyboardAndMouse::{
                MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey, VK_Q, VK_S,
                VK_SPACE,
            };
            use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

            let (init_tx, init_rx) = mpsc::channel::<Result<(u32, &'static str), ()>>();
            let ctx_clone = Arc::clone(&ctx_slot);

            std::thread::spawn(move || {
                const HOTKEY_ID: i32 = 0x5A53; // "ZS"
                // 依次尝试 Alt+Q（Windows 冲突极少）、Alt+Space、Ctrl+Alt+S
                let candidates = [
                    (MOD_ALT | MOD_NOREPEAT, VK_Q.0 as u32, "Alt+Q"),
                    (MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32, "Alt+Space"),
                    (
                        MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
                        VK_S.0 as u32,
                        "Ctrl+Alt+S",
                    ),
                ];
                unsafe {
                    let tid = GetCurrentThreadId();
                    let mut bound: Option<&'static str> = None;
                    for (mods, vk, label) in candidates {
                        if RegisterHotKey(Some(HWND::default()), HOTKEY_ID, mods, vk).is_ok() {
                            bound = Some(label);
                            break;
                        }
                    }
                    let Some(label) = bound else {
                        let _ = init_tx.send(Err(()));
                        return;
                    };
                    let _ = init_tx.send(Ok((tid, label)));

                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                        if msg.message == WM_HOTKEY && msg.wParam.0 as i32 == HOTKEY_ID {
                            let _ = tx.send(());
                            if let Ok(guard) = ctx_clone.lock() {
                                if let Some(ref ctx) = *guard {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                                    ctx.request_repaint();
                                }
                            }
                        }
                    }
                    let _ = UnregisterHotKey(Some(HWND::default()), HOTKEY_ID);
                }
            });

            match init_rx.recv() {
                Ok(Ok((tid, label))) => Self {
                    rx,
                    status: HotkeyStatus::Active(label),
                    ctx_slot,
                    thread_id: Some(tid),
                },
                _ => Self {
                    rx,
                    status: HotkeyStatus::Conflict("全局热键被占用，可手动点击窗口使用"),
                    ctx_slot,
                    thread_id: None,
                },
            }
        }

        #[cfg(not(target_os = "windows"))]
        {
            let _ = tx;
            Self {
                rx,
                status: HotkeyStatus::Unsupported,
                ctx_slot,
            }
        }
    }

    pub fn attach_egui_context(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.ctx_slot.lock() {
            *guard = Some(ctx);
        }
    }
}

impl Drop for GlobalHotkeyManager {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")]
        if let Some(tid) = self.thread_id.take() {
            use windows::Win32::Foundation::{LPARAM, WPARAM};
            use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
            unsafe {
                let _ = PostThreadMessageW(tid, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
    }
}
