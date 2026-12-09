use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::settings::app_data_dir;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InstanceInfo {
    port: u16,
    token: String,
    pid: u32,
}

/// 主实例生命周期守卫：接收外部再次启动转发来的查询参数并唤醒主窗口。
pub struct SingleInstanceGuard {
    pub rx: Receiver<Option<String>>,
    ctx_slot: Arc<Mutex<Option<egui::Context>>>,
    info_path: Option<PathBuf>,
    token: String,
}

impl SingleInstanceGuard {
    pub fn attach_egui_context(&self, ctx: egui::Context) {
        if let Ok(mut guard) = self.ctx_slot.lock() {
            *guard = Some(ctx);
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if let Some(ref p) = self.info_path {
            if let Ok(text) = fs::read_to_string(p) {
                if let Ok(info) = serde_json::from_str::<InstanceInfo>(&text) {
                    if info.token == self.token {
                        let _ = fs::remove_file(p);
                    }
                }
            }
        }
    }
}

pub enum InstanceOutcome {
    Primary(SingleInstanceGuard),
    ForwardedToExisting,
}

/// 检查是否已有 ZenSpec 实例运行；若有则唤醒该窗口并传递可选查询表达式。
pub fn acquire_or_forward(initial_query: Option<&str>) -> InstanceOutcome {
    let Some(dir) = app_data_dir() else {
        return InstanceOutcome::Primary(dummy_guard());
    };
    let _ = fs::create_dir_all(&dir);
    let info_path = dir.join("instance.json");
    let lock_path = dir.join("startup.lock");

    if try_forward_to_info(&info_path, initial_query) {
        return InstanceOutcome::ForwardedToExisting;
    }

    let mut acquired_lock = false;
    for attempt in 0..12 {
        match OpenOptions::new().write(true).create_new(true).open(&lock_path) {
            Ok(mut f) => {
                let _ = writeln!(f, "{}", std::process::id());
                acquired_lock = true;
                break;
            }
            Err(_) => {
                if is_file_older_than(&lock_path, Duration::from_secs(4)) {
                    let _ = fs::remove_file(&lock_path);
                    continue;
                }
                std::thread::sleep(Duration::from_millis(45));
                if try_forward_to_info(&info_path, initial_query) {
                    return InstanceOutcome::ForwardedToExisting;
                }
                if attempt == 11 {
                    let _ = fs::remove_file(&lock_path);
                }
            }
        }
    }

    if try_forward_to_info(&info_path, initial_query) {
        if acquired_lock {
            let _ = fs::remove_file(&lock_path);
        }
        return InstanceOutcome::ForwardedToExisting;
    }

    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(_) => {
            if acquired_lock {
                let _ = fs::remove_file(&lock_path);
            }
            return InstanceOutcome::Primary(dummy_guard());
        }
    };
    let port = match listener.local_addr() {
        Ok(a) => a.port(),
        Err(_) => {
            if acquired_lock {
                let _ = fs::remove_file(&lock_path);
            }
            return InstanceOutcome::Primary(dummy_guard());
        }
    };

    let token = generate_token();
    let info = InstanceInfo {
        port,
        token: token.clone(),
        pid: std::process::id(),
    };
    if let Ok(json) = serde_json::to_string(&info) {
        let tmp = dir.join(format!("instance.{}.tmp", std::process::id()));
        if fs::write(&tmp, &json).is_ok() {
            if fs::rename(&tmp, &info_path).is_err() {
                let _ = fs::write(&info_path, &json);
                let _ = fs::remove_file(&tmp);
            }
        }
    }
    if acquired_lock {
        let _ = fs::remove_file(&lock_path);
    }

    let (tx, rx) = mpsc::channel::<Option<String>>();
    let ctx_slot: Arc<Mutex<Option<egui::Context>>> = Arc::new(Mutex::new(None));
    let ctx_clone = Arc::clone(&ctx_slot);
    let expected_token = token.clone();

    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
            let mut reader = BufReader::new(&stream);
            let mut first_line = String::new();
            if reader.read_line(&mut first_line).is_err() {
                continue;
            }
            if first_line.trim() != expected_token {
                continue;
            }
            let mut query_line = String::new();
            let _ = reader.read_line(&mut query_line);
            let q = query_line.trim().to_string();
            let mut writer = &stream;
            let _ = writer.write_all(b"OK\n");
            let _ = writer.flush();

            let _ = tx.send(if q.is_empty() { None } else { Some(q) });
            if let Ok(guard) = ctx_clone.lock() {
                if let Some(ref ctx) = *guard {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx.request_repaint();
                }
            }
        }
    });

    InstanceOutcome::Primary(SingleInstanceGuard {
        rx,
        ctx_slot,
        info_path: Some(info_path),
        token,
    })
}

fn try_forward_to_info(info_path: &Path, query: Option<&str>) -> bool {
    let Ok(text) = fs::read_to_string(info_path) else {
        return false;
    };
    let Ok(info) = serde_json::from_str::<InstanceInfo>(&text) else {
        return false;
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], info.port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(150)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(350)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(350)));

    let clean_q = query.unwrap_or("").replace(['\r', '\n'], "");
    let payload = format!("{}\n{}\n", info.token, clean_q);
    if stream.write_all(payload.as_bytes()).is_err() || stream.flush().is_err() {
        return false;
    }
    let mut reader = BufReader::new(&stream);
    let mut ack = String::new();
    reader.read_line(&mut ack).is_ok() && ack.trim() == "OK"
}

fn is_file_older_than(path: &Path, max_age: Duration) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age > max_age)
}

fn generate_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("zenspec-{:x}-{:x}", std::process::id(), nanos)
}

fn dummy_guard() -> SingleInstanceGuard {
    let (_tx, rx) = mpsc::channel();
    SingleInstanceGuard {
        rx,
        ctx_slot: Arc::new(Mutex::new(None)),
        info_path: None,
        token: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_instance_query_forward() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let token = "zenspec-test-token".to_string();

        let tmp_dir = std::env::temp_dir().join(format!("zenspec_ipc_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp_dir);
        let info_path = tmp_dir.join("instance.json");
        fs::write(
            &info_path,
            serde_json::to_string(&InstanceInfo {
                port,
                token: token.clone(),
                pid: std::process::id(),
            })
            .unwrap(),
        )
        .unwrap();

        let (tx, rx) = mpsc::channel::<String>();
        let t_token = token.clone();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(&stream);
            let mut l1 = String::new();
            reader.read_line(&mut l1).unwrap();
            assert_eq!(l1.trim(), t_token);
            let mut l2 = String::new();
            reader.read_line(&mut l2).unwrap();
            let mut w = &stream;
            w.write_all(b"OK\n").unwrap();
            w.flush().unwrap();
            tx.send(l2.trim().to_string()).unwrap();
        });

        assert!(try_forward_to_info(&info_path, Some("40H7/g6")));
        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), "40H7/g6");
        server.join().unwrap();
        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
