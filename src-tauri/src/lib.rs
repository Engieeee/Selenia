mod models;
mod parser;
mod updater;
mod windows_net;
mod xray_config;

use chrono::Local;
use models::{
    AppSettings, AppStateSnapshot, ConnectionInfo, IpInfo, LogEntry, PersistedData, ServerNode,
    SubSyncResult, Subscription,
};
use std::collections::VecDeque;
use std::fs;
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, RunEvent, State, WindowEvent,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command as AsyncCommand};
use tokio::sync::Mutex;
use uuid::Uuid;

const MAX_LOGS: usize = 400;

struct RuntimeState {
    data_dir: PathBuf,
    bin_dir: PathBuf,
    persisted: PersistedData,
    xray_child: Option<Child>,
    tun_child: Option<Child>,
    status: String,
    connected_server_id: Option<String>,
    connected_since: Option<i64>,
    active_mode: String,
    bypass_route_ip: Option<String>,
    logs: VecDeque<LogEntry>,
    hwid: String,
}

type SharedState = Arc<Mutex<RuntimeState>>;

fn now_ts() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn push_log_locked(state: &mut RuntimeState, app: &AppHandle, level: &str, tag: &str, msg: &str) {
    let entry = LogEntry {
        ts: now_ts(),
        level: level.to_string(),
        tag: tag.to_string(),
        message: msg.to_string(),
    };
    state.logs.push_back(entry.clone());
    while state.logs.len() > MAX_LOGS {
        state.logs.pop_front();
    }
    let _ = app.emit("selenia-log", entry);
}

fn save_persisted_locked(state: &RuntimeState) -> Result<(), String> {
    fs::create_dir_all(&state.data_dir).map_err(|e| e.to_string())?;
    let path = state.data_dir.join("state.json");
    let json = serde_json::to_string_pretty(&state.persisted).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}

fn ensure_binaries_copied(app: &AppHandle, bin_dir: &PathBuf) {
    let _ = fs::create_dir_all(bin_dir);
    let mut candidate_dirs: Vec<PathBuf> = Vec::new();

    if let Ok(res_dir) = app.path().resource_dir() {
        candidate_dirs.push(res_dir.join("resources").join("bin"));
        candidate_dirs.push(res_dir.join("bin"));
        candidate_dirs.push(res_dir);
    }
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidate_dirs.push(exe_dir.join("bin"));
            candidate_dirs.push(exe_dir.join("resources").join("bin"));
        }
    }

    let files = ["xray.exe", "tun2socks.exe", "wintun.dll", "geoip.dat", "geosite.dat"];
    for file in files {
        let dest = bin_dir.join(file);
        if dest.exists() {
            continue;
        }
        for dir in &candidate_dirs {
            let src = dir.join(file);
            if src.exists() {
                let _ = fs::copy(&src, &dest);
                break;
            }
        }
    }
}

fn detect_xray_version(bin_dir: &PathBuf) -> String {
    let xray = bin_dir.join(if cfg!(target_os = "windows") { "xray.exe" } else { "xray" });
    if !xray.exists() {
        return "не установлено".to_string();
    }
    let mut cmd = std::process::Command::new(&xray);
    cmd.arg("version");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(windows_net::CREATE_NO_WINDOW);
    }
    match cmd.output() {
        Ok(out) => {
            let txt = String::from_utf8_lossy(&out.stdout);
            if let Some(first_line) = txt.lines().next() {
                let parts: Vec<&str> = first_line.split_whitespace().collect();
                if parts.len() >= 2 && parts[0].eq_ignore_ascii_case("Xray") {
                    return format!("v{}", parts[1]);
                }
                return first_line.trim().to_string();
            }
            "установлено".to_string()
        }
        Err(_) => "ошибка чтения".to_string(),
    }
}

async fn stop_processes_locked(state: &mut RuntimeState, app: &AppHandle) {
    if let Some(mut tun) = state.tun_child.take() {
        let _ = tun.kill().await;
        let _ = tun.wait().await;
        push_log_locked(state, app, "INFO", "TUN", "Wintun интерфейс остановлен");
    }
    if let Some(ip) = state.bypass_route_ip.take() {
        windows_net::delete_host_route(&ip);
    }
    let _ = windows_net::set_system_proxy(false, state.persisted.settings.local_port + 1, "");
    if let Some(mut xray) = state.xray_child.take() {
        let _ = xray.kill().await;
        let _ = xray.wait().await;
        push_log_locked(state, app, "INFO", "XRAY", "Процесс ядра остановлен");
    }
    state.status = "disconnected".to_string();
    state.connected_server_id = None;
    state.connected_since = None;

    let info = ConnectionInfo {
        status: "disconnected".to_string(),
        server_id: None,
        mode: state.persisted.settings.mode.clone(),
        connected_since: None,
        local_port: state.persisted.settings.local_port,
    };
    let _ = app.emit("selenia-status", info);
}

fn build_snapshot(state: &RuntimeState) -> AppStateSnapshot {
    let xray_bin = state.bin_dir.join(if cfg!(target_os = "windows") { "xray.exe" } else { "xray" });
    let tun_bin = state.bin_dir.join("tun2socks.exe");
    let wintun_dll = state.bin_dir.join("wintun.dll");
    AppStateSnapshot {
        settings: state.persisted.settings.clone(),
        subscriptions: state.persisted.subscriptions.clone(),
        servers: state.persisted.servers.clone(),
        active_server_id: state.persisted.active_server_id.clone(),
        connection: ConnectionInfo {
            status: state.status.clone(),
            server_id: state.connected_server_id.clone(),
            mode: state.active_mode.clone(),
            connected_since: state.connected_since,
            local_port: state.persisted.settings.local_port,
        },
        is_admin: windows_net::is_admin(),
        xray_version: detect_xray_version(&state.bin_dir),
        core_ready: xray_bin.exists(),
        tun_ready: tun_bin.exists() && wintun_dll.exists(),
        logs: state.logs.iter().cloned().collect(),
    }
}

#[tauri::command]
async fn get_state(state: State<'_, SharedState>) -> Result<AppStateSnapshot, String> {
    let guard = state.lock().await;
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn save_settings(
    settings: AppSettings,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<AppSettings, String> {
    let mut guard = state.lock().await;
    let autostart_changed = guard.persisted.settings.autostart != settings.autostart
        || guard.persisted.settings.start_minimized != settings.start_minimized;

    guard.persisted.settings = settings.clone();
    if guard.status == "disconnected" {
        guard.active_mode = settings.mode.clone();
    }
    save_persisted_locked(&guard)?;

    if autostart_changed {
        if let Err(e) = windows_net::set_autostart(settings.autostart, settings.start_minimized) {
            push_log_locked(&mut guard, &app, "WARN", "APP", &format!("Автозапуск: {}", e));
        }
    }
    Ok(settings)
}

#[tauri::command]
async fn set_active_server(
    server_id: String,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let mut guard = state.lock().await;
    guard.persisted.active_server_id = Some(server_id);
    save_persisted_locked(&guard)
}

#[tauri::command]
async fn add_subscription(
    input: String,
    name: Option<String>,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SubSyncResult, String> {
    let trimmed = input.trim().to_string();
    if trimmed.is_empty() {
        return Err("Вставьте ссылку на подписку (https://...) или ключ сервера (vless://, trojan://, vmess://, ss://)".to_string());
    }

    // Direct proxy URI(s) without HTTP fetch
    if trimmed.starts_with("vless://")
        || trimmed.starts_with("vmess://")
        || trimmed.starts_with("trojan://")
        || trimmed.starts_with("ss://")
    {
        let parsed_nodes = parser::parse_subscription_body(&trimmed, None);
        if parsed_nodes.is_empty() {
            return Err("Не удалось распознать ссылку конфигурации".to_string());
        }
        let added_count = parsed_nodes.len();
        let mut guard = state.lock().await;
        for n in parsed_nodes {
            guard.persisted.servers.push(n);
        }
        if guard.persisted.active_server_id.is_none() {
            guard.persisted.active_server_id = guard.persisted.servers.first().map(|s| s.id.clone());
        }
        save_persisted_locked(&guard)?;
        push_log_locked(&mut guard, &app, "INFO", "SUB", &format!("Добавлено серверов вручную: {}", added_count));
        return Ok(SubSyncResult {
            subscription: None,
            added_count,
            servers: guard.persisted.servers.clone(),
            subscriptions: guard.persisted.subscriptions.clone(),
            active_server_id: guard.persisted.active_server_id.clone(),
        });
    }

    if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
        return Err("Поддерживаются URL подписки (https://) или ключи vless://, trojan://, vmess://, ss://".to_string());
    }

    let (send_hwid, hwid) = {
        let guard = state.lock().await;
        (guard.persisted.settings.send_hwid, guard.hwid.clone())
    };

    let (sub_meta, mut nodes) = fetch_subscription_url(&trimmed, name, None, send_hwid, &hwid).await?;
    let added_count = nodes.len();

    let mut guard = state.lock().await;
    // If subscription with same URL exists, replace its nodes
    if let Some(existing_idx) = guard.persisted.subscriptions.iter().position(|s| s.url == trimmed) {
        let existing_id = guard.persisted.subscriptions[existing_idx].id.clone();
        for n in &mut nodes {
            n.sub_id = Some(existing_id.clone());
        }
        guard.persisted.servers.retain(|s| s.sub_id.as_deref() != Some(existing_id.as_str()));
        guard.persisted.servers.extend(nodes);
        let mut updated = sub_meta;
        updated.id = existing_id;
        guard.persisted.subscriptions[existing_idx] = updated.clone();
        if guard.persisted.active_server_id.is_none() {
            guard.persisted.active_server_id = guard.persisted.servers.first().map(|s| s.id.clone());
        }
        save_persisted_locked(&guard)?;
        push_log_locked(&mut guard, &app, "INFO", "SUB", &format!("Подписка '{}' обновлена ({} серв.)", updated.name, added_count));
        return Ok(SubSyncResult {
            subscription: Some(updated),
            added_count,
            servers: guard.persisted.servers.clone(),
            subscriptions: guard.persisted.subscriptions.clone(),
            active_server_id: guard.persisted.active_server_id.clone(),
        });
    }

    guard.persisted.subscriptions.push(sub_meta.clone());
    guard.persisted.servers.extend(nodes);
    if guard.persisted.active_server_id.is_none() {
        guard.persisted.active_server_id = guard.persisted.servers.first().map(|s| s.id.clone());
    }
    save_persisted_locked(&guard)?;
    push_log_locked(&mut guard, &app, "INFO", "SUB", &format!("Подписка '{}' добавлена ({} серв.)", sub_meta.name, added_count));

    Ok(SubSyncResult {
        subscription: Some(sub_meta),
        added_count,
        servers: guard.persisted.servers.clone(),
        subscriptions: guard.persisted.subscriptions.clone(),
        active_server_id: guard.persisted.active_server_id.clone(),
    })
}

async fn fetch_subscription_url(
    url_str: &str,
    custom_name: Option<String>,
    existing_id: Option<String>,
    send_hwid: bool,
    hwid: &str,
) -> Result<(Subscription, Vec<ServerNode>), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("v2rayN/7.0 Selenia/1.0.0")
        .build()
        .map_err(|e| e.to_string())?;

    let mut req = client.get(url_str);
    if send_hwid {
        req = req
            .header("x-hwid", hwid)
            .header("x-device-os", "Windows")
            .header("x-ver-os", "11")
            .header("x-device-model", "PC");
    }

    let resp = req
        .send()
        .await
        .map_err(|e| format!("Не удалось загрузить подписку: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Сервер подписки вернул HTTP {}", resp.status()));
    }

    let userinfo_hdr = resp
        .headers()
        .get("subscription-userinfo")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let title_hdr = resp
        .headers()
        .get("profile-title")
        .and_then(|v| v.to_str().ok())
        .and_then(parser::parse_profile_title);

    let body = resp
        .text()
        .await
        .map_err(|e| format!("Ошибка чтения подписки: {}", e))?;

    let sub_id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let nodes = parser::parse_subscription_body(&body, Some(sub_id.clone()));
    if nodes.is_empty() {
        return Err("В подписке не найдено поддерживаемых серверов (VLESS/VMess/Trojan/SS)".to_string());
    }

    let (upload, download, total, expire) = userinfo_hdr
        .as_deref()
        .map(parser::parse_sub_userinfo)
        .unwrap_or((0, 0, 0, None));

    let fallback_name = url::Url::parse(url_str)
        .ok()
        .and_then(|u| u.host_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "Подписка".to_string());

    let name = custom_name
        .filter(|s| !s.trim().is_empty())
        .or(title_hdr)
        .unwrap_or(fallback_name);

    let sub = Subscription {
        id: sub_id,
        name,
        url: url_str.to_string(),
        updated_at: now_ts(),
        upload_bytes: upload,
        download_bytes: download,
        total_bytes: total,
        expire_ts: expire,
        server_count: nodes.len(),
    };

    Ok((sub, nodes))
}

#[tauri::command]
async fn refresh_subscription(
    sub_id: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<SubSyncResult, String> {
    let (sub_url, sub_name, send_hwid, hwid) = {
        let guard = state.lock().await;
        let sub = guard
            .persisted
            .subscriptions
            .iter()
            .find(|s| s.id == sub_id)
            .ok_or("Подписка не найдена")?;
        (
            sub.url.clone(),
            sub.name.clone(),
            guard.persisted.settings.send_hwid,
            guard.hwid.clone(),
        )
    };

    let (updated_sub, nodes) =
        fetch_subscription_url(&sub_url, Some(sub_name), Some(sub_id.clone()), send_hwid, &hwid)
            .await?;
    let added_count = nodes.len();

    let mut guard = state.lock().await;
    let prev_active_name = guard
        .persisted
        .active_server_id
        .as_ref()
        .and_then(|aid| guard.persisted.servers.iter().find(|s| &s.id == aid))
        .map(|s| s.name.clone());

    guard.persisted.servers.retain(|s| s.sub_id.as_deref() != Some(sub_id.as_str()));
    guard.persisted.servers.extend(nodes);

    if let Some(sub) = guard.persisted.subscriptions.iter_mut().find(|s| s.id == sub_id) {
        *sub = updated_sub.clone();
    }

    // Preserve active server selection by matching server name
    if let Some(prev_name) = prev_active_name {
        if let Some(found) = guard.persisted.servers.iter().find(|s| s.name == prev_name) {
            guard.persisted.active_server_id = Some(found.id.clone());
        }
    }
    if guard.persisted.active_server_id.is_none()
        || !guard
            .persisted
            .servers
            .iter()
            .any(|s| Some(&s.id) == guard.persisted.active_server_id.as_ref())
    {
        guard.persisted.active_server_id = guard.persisted.servers.first().map(|s| s.id.clone());
    }

    save_persisted_locked(&guard)?;
    push_log_locked(
        &mut guard,
        &app,
        "INFO",
        "SUB",
        &format!("Обновлено '{}': {} серверов", updated_sub.name, added_count),
    );

    Ok(SubSyncResult {
        subscription: Some(updated_sub),
        added_count,
        servers: guard.persisted.servers.clone(),
        subscriptions: guard.persisted.subscriptions.clone(),
        active_server_id: guard.persisted.active_server_id.clone(),
    })
}

#[tauri::command]
async fn delete_subscription(
    sub_id: String,
    state: State<'_, SharedState>,
) -> Result<AppStateSnapshot, String> {
    let mut guard = state.lock().await;
    guard.persisted.subscriptions.retain(|s| s.id != sub_id);
    guard.persisted.servers.retain(|s| s.sub_id.as_deref() != Some(sub_id.as_str()));
    if !guard
        .persisted
        .servers
        .iter()
        .any(|s| Some(&s.id) == guard.persisted.active_server_id.as_ref())
    {
        guard.persisted.active_server_id = guard.persisted.servers.first().map(|s| s.id.clone());
    }
    save_persisted_locked(&guard)?;
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn delete_server(
    server_id: String,
    state: State<'_, SharedState>,
) -> Result<AppStateSnapshot, String> {
    let mut guard = state.lock().await;
    guard.persisted.servers.retain(|s| s.id != server_id);
    if guard.persisted.active_server_id.as_deref() == Some(server_id.as_str()) {
        guard.persisted.active_server_id = guard.persisted.servers.first().map(|s| s.id.clone());
    }
    save_persisted_locked(&guard)?;
    Ok(build_snapshot(&guard))
}

async fn tcp_ping(host: &str, port: u16, timeout_ms: u64) -> Option<u64> {
    let start = Instant::now();
    let target = format!("{}:{}", host, port);
    match tokio::time::timeout(Duration::from_millis(timeout_ms), TcpStream::connect(&target)).await {
        Ok(Ok(_)) => Some(start.elapsed().as_millis().max(1) as u64),
        _ => None,
    }
}

#[tauri::command]
async fn ping_server(
    server_id: String,
    state: State<'_, SharedState>,
) -> Result<Option<u64>, String> {
    let (host, port, timeout_ms) = {
        let guard = state.lock().await;
        let node = guard
            .persisted
            .servers
            .iter()
            .find(|s| s.id == server_id)
            .ok_or("Сервер не найден")?;
        (node.host.clone(), node.port, guard.persisted.settings.ping_timeout_ms)
    };

    let ms = tcp_ping(&host, port, timeout_ms).await;
    let mut guard = state.lock().await;
    if let Some(node) = guard.persisted.servers.iter_mut().find(|s| s.id == server_id) {
        node.ping = ms;
    }
    let _ = save_persisted_locked(&guard);
    Ok(ms)
}

#[tauri::command]
async fn ping_all_servers(
    state: State<'_, SharedState>,
) -> Result<Vec<ServerNode>, String> {
    let (targets, timeout_ms) = {
        let guard = state.lock().await;
        let list: Vec<(String, String, u16)> = guard
            .persisted
            .servers
            .iter()
            .map(|s| (s.id.clone(), s.host.clone(), s.port))
            .collect();
        (list, guard.persisted.settings.ping_timeout_ms)
    };

    let mut handles = Vec::with_capacity(targets.len());
    for (id, host, port) in targets {
        handles.push(tokio::spawn(async move {
            let ms = tcp_ping(&host, port, timeout_ms).await;
            (id, ms)
        }));
    }

    let mut results = Vec::new();
    for h in handles {
        if let Ok(res) = h.await {
            results.push(res);
        }
    }

    let mut guard = state.lock().await;
    for (id, ms) in results {
        if let Some(node) = guard.persisted.servers.iter_mut().find(|s| s.id == id) {
            node.ping = ms;
        }
    }
    let _ = save_persisted_locked(&guard);
    Ok(guard.persisted.servers.clone())
}

#[tauri::command]
async fn connect(
    server_id: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<ConnectionInfo, String> {
    let (node, settings, bin_dir, data_dir) = {
        let mut guard = state.lock().await;
        stop_processes_locked(&mut guard, &app).await;

        let node = guard
            .persisted
            .servers
            .iter()
            .find(|s| s.id == server_id)
            .cloned()
            .ok_or("Выберите сервер перед подключением")?;

        guard.persisted.active_server_id = Some(server_id.clone());
        guard.status = "connecting".to_string();
        guard.active_mode = guard.persisted.settings.mode.clone();
        let _ = save_persisted_locked(&guard);

        let mode_label = guard.persisted.settings.mode.to_uppercase();
        push_log_locked(
            &mut guard,
            &app,
            "INFO",
            "SESSION",
            &format!("Запуск {} ({})", node.name, mode_label),
        );
        (
            node,
            guard.persisted.settings.clone(),
            guard.bin_dir.clone(),
            guard.data_dir.clone(),
        )
    };

    let xray_bin = bin_dir.join(if cfg!(target_os = "windows") { "xray.exe" } else { "xray" });
    if !xray_bin.exists() {
        let mut guard = state.lock().await;
        guard.status = "disconnected".to_string();
        return Err("Ядро Xray-core не найдено. Откройте Настройки → О приложении и нажмите «Обновить ядро».".to_string());
    }

    if settings.mode == "tun" {
        if !windows_net::is_admin() {
            let mut guard = state.lock().await;
            guard.status = "disconnected".to_string();
            return Err("Для режима TUN требуются права администратора. Нажмите «Запустить от админа» или переключитесь на Системный прокси.".to_string());
        }
        if !bin_dir.join("tun2socks.exe").exists() || !bin_dir.join("wintun.dll").exists() {
            let mut guard = state.lock().await;
            guard.status = "disconnected".to_string();
            return Err("Не найдены tun2socks.exe / wintun.dll в папке bin.".to_string());
        }
    }

    // Build and write Xray config.json
    let cfg = xray_config::build_xray_config(&node, &settings, &bin_dir)?;
    let cfg_path = data_dir.join("config.json");
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let cfg_str = serde_json::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    fs::write(&cfg_path, cfg_str).map_err(|e| e.to_string())?;

    // Spawn xray.exe
    let mut cmd = AsyncCommand::new(&xray_bin);
    cmd.args(["run", "-c", cfg_path.to_string_lossy().as_ref()])
        .current_dir(&bin_dir)
        .env("XRAY_LOCATION_ASSET", &bin_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(target_os = "windows")]
    cmd.creation_flags(windows_net::CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Не удалось запустить Xray-core: {}", e))?;

    // Pipe stdout and stderr to logs
    if let Some(stdout) = child.stdout.take() {
        let st = state.inner().clone();
        let app_c = app.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if !line.trim().is_empty() {
                    let mut g = st.lock().await;
                    push_log_locked(&mut g, &app_c, "CORE", "XRAY", line.trim());
                }
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let st = state.inner().clone();
        let app_c = app.clone();
        tokio::spawn(async move {
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if !line.trim().is_empty() {
                    let mut g = st.lock().await;
                    push_log_locked(&mut g, &app_c, "ERR", "XRAY", line.trim());
                }
            }
        });
    }

    {
        let mut guard = state.lock().await;
        guard.xray_child = Some(child);
    }

    // Wait for local SOCKS5 port to open (up to 3.5s)
    let mut ready = false;
    let check_addr = format!("127.0.0.1:{}", settings.local_port);
    for _ in 0..35 {
        if TcpStream::connect(&check_addr).await.is_ok() {
            ready = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    if !ready {
        let mut guard = state.lock().await;
        stop_processes_locked(&mut guard, &app).await;
        return Err("Xray-core не открыл локальный порт. Проверьте «Логи туннеля» и корректность конфига сервера.".to_string());
    }

    {
        let mut guard = state.lock().await;
        push_log_locked(
            &mut guard,
            &app,
            "INFO",
            "XRAY",
            &format!("SOCKS5 :{} / HTTP :{} готовы", settings.local_port, settings.local_port + 1),
        );
    }

    // Apply either System Proxy or TUN
    if settings.mode == "proxy" {
        if let Err(e) = windows_net::set_system_proxy(true, settings.local_port + 1, &settings.bypass_addresses) {
            let mut guard = state.lock().await;
            stop_processes_locked(&mut guard, &app).await;
            return Err(format!("Ошибка включения системного прокси: {}", e));
        }
        let mut guard = state.lock().await;
        push_log_locked(
            &mut guard,
            &app,
            "INFO",
            "PROXY",
            &format!("Системный прокси Windows активирован (127.0.0.1:{})", settings.local_port + 1),
        );
    } else {
        // TUN mode via tun2socks + Wintun
        let route_info = match windows_net::get_default_route_info() {
            Ok(info) => info,
            Err(e) => {
                let mut guard = state.lock().await;
                stop_processes_locked(&mut guard, &app).await;
                return Err(e);
            }
        };

        // Resolve VPN server IPv4 so we can pin a direct bypass route
        let server_ipv4 = if let Ok(IpAddr::V4(v4)) = node.host.parse::<IpAddr>() {
            Some(v4.to_string())
        } else {
            tokio::net::lookup_host((node.host.as_str(), node.port))
                .await
                .ok()
                .and_then(|mut addrs| {
                    addrs.find_map(|sa| match sa.ip() {
                        IpAddr::V4(v4) => Some(v4.to_string()),
                        _ => None,
                    })
                })
        };

        if let Some(ref ip) = server_ipv4 {
            if let Err(e) = windows_net::add_host_route(ip, &route_info.gateway, route_info.if_index) {
                let mut guard = state.lock().await;
                push_log_locked(&mut guard, &app, "WARN", "TUN", &e);
            } else {
                let mut guard = state.lock().await;
                guard.bypass_route_ip = Some(ip.clone());
                push_log_locked(
                    &mut guard,
                    &app,
                    "INFO",
                    "TUN",
                    &format!("Прямой маршрут до сервера {} через {} ({})", ip, route_info.gateway, route_info.if_alias),
                );
            }
        }

        let tun_socks_port = if settings.socks_auth {
            settings.local_port + 2
        } else {
            settings.local_port
        };
        let proxy_arg = format!("socks5://127.0.0.1:{}", tun_socks_port);
        let t2s_bin = bin_dir.join("tun2socks.exe");

        let mut t2s_cmd = AsyncCommand::new(&t2s_bin);
        t2s_cmd
            .args([
                "-device",
                "tun://SeleniaTUN",
                "-proxy",
                &proxy_arg,
                "-interface",
                &route_info.if_alias,
                "-loglevel",
                "warning",
            ])
            .current_dir(&bin_dir)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        #[cfg(target_os = "windows")]
        t2s_cmd.creation_flags(windows_net::CREATE_NO_WINDOW);

        let t2s_child = match t2s_cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let mut guard = state.lock().await;
                stop_processes_locked(&mut guard, &app).await;
                return Err(format!("Не удалось запустить tun2socks: {}", e));
            }
        };

        {
            let mut guard = state.lock().await;
            guard.tun_child = Some(t2s_child);
        }

        // Wait for Wintun adapter creation and configure IP/gateway/DNS
        let mut tun_ok = false;
        let mut last_err = String::new();
        for attempt in 0..5 {
            tokio::time::sleep(Duration::from_millis(if attempt == 0 { 900 } else { 600 })).await;
            match windows_net::configure_tun_interface("SeleniaTUN", settings.tun_mtu, settings.intercept_dns) {
                Ok(()) => {
                    tun_ok = true;
                    break;
                }
                Err(e) => {
                    last_err = e;
                }
            }
        }

        if !tun_ok {
            let mut guard = state.lock().await;
            stop_processes_locked(&mut guard, &app).await;
            return Err(format!("Не удалось настроить интерфейс SeleniaTUN: {}", last_err));
        }

        let mut guard = state.lock().await;
        push_log_locked(&mut guard, &app, "INFO", "TUN", "Интерфейс SeleniaTUN (Wintun) активен, трафик перенаправлен");
    }

    let now = Local::now().timestamp();
    let info = ConnectionInfo {
        status: "connected".to_string(),
        server_id: Some(server_id.clone()),
        mode: settings.mode.clone(),
        connected_since: Some(now),
        local_port: settings.local_port,
    };

    {
        let mut guard = state.lock().await;
        guard.status = "connected".to_string();
        guard.connected_server_id = Some(server_id);
        guard.connected_since = Some(now);
        guard.active_mode = settings.mode;
    }

    let _ = app.emit("selenia-status", info.clone());
    Ok(info)
}

#[tauri::command]
async fn disconnect(state: State<'_, SharedState>, app: AppHandle) -> Result<(), String> {
    let mut guard = state.lock().await;
    stop_processes_locked(&mut guard, &app).await;
    Ok(())
}

#[tauri::command]
async fn check_external_ip(state: State<'_, SharedState>) -> Result<IpInfo, String> {
    let (status, mode, local_port) = {
        let guard = state.lock().await;
        (
            guard.status.clone(),
            guard.active_mode.clone(),
            guard.persisted.settings.local_port,
        )
    };

    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("Selenia/1.0.0");

    if status == "connected" && mode == "proxy" {
        let proxy_url = format!("http://127.0.0.1:{}", local_port + 1);
        if let Ok(p) = reqwest::Proxy::all(&proxy_url) {
            builder = builder.proxy(p);
        }
    } else {
        builder = builder.no_proxy();
    }

    let client = builder.build().map_err(|e| e.to_string())?;
    let resp: serde_json::Value = client
        .get("https://ipwho.is/")
        .send()
        .await
        .map_err(|e| format!("Не удалось определить IP: {}", e))?
        .json()
        .await
        .map_err(|e| e.to_string())?;

    let ip = resp.get("ip").and_then(|v| v.as_str()).unwrap_or("—").to_string();
    let country = resp.get("country").and_then(|v| v.as_str()).unwrap_or("—").to_string();
    let city = resp.get("city").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let isp = resp
        .get("connection")
        .and_then(|c| c.get("isp"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Ok(IpInfo { ip, country, city, isp })
}

#[tauri::command]
async fn update_xray_core(state: State<'_, SharedState>, app: AppHandle) -> Result<String, String> {
    let bin_dir = {
        let mut guard = state.lock().await;
        if guard.status != "disconnected" {
            stop_processes_locked(&mut guard, &app).await;
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        push_log_locked(&mut guard, &app, "INFO", "CORE", "Загрузка актуального релиза Xray-core с GitHub...");
        guard.bin_dir.clone()
    };

    let tag = updater::download_latest_xray(&bin_dir).await?;
    let detected = detect_xray_version(&bin_dir);

    let mut guard = state.lock().await;
    push_log_locked(&mut guard, &app, "INFO", "CORE", &format!("Ядро обновлено до {} ({})", tag, detected));
    Ok(detected)
}

#[tauri::command]
async fn restart_as_admin(state: State<'_, SharedState>, app: AppHandle) -> Result<(), String> {
    {
        let mut guard = state.lock().await;
        stop_processes_locked(&mut guard, &app).await;
    }
    windows_net::restart_as_admin()?;
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn reset_kill_switch(state: State<'_, SharedState>, app: AppHandle) -> Result<String, String> {
    windows_net::reset_kill_switch()?;
    let mut guard = state.lock().await;
    push_log_locked(&mut guard, &app, "INFO", "KILLSW", "Правила фаервола Kill Switch очищены");
    Ok("Правила Kill Switch сброшены".to_string())
}

#[tauri::command]
async fn clear_logs(state: State<'_, SharedState>) -> Result<(), String> {
    let mut guard = state.lock().await;
    guard.logs.clear();
    Ok(())
}

#[tauri::command]
async fn export_backup(state: State<'_, SharedState>) -> Result<String, String> {
    let guard = state.lock().await;
    serde_json::to_string_pretty(&guard.persisted).map_err(|e| e.to_string())
}

#[tauri::command]
async fn import_backup(
    json_str: String,
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<AppStateSnapshot, String> {
    let parsed: PersistedData =
        serde_json::from_str(&json_str).map_err(|e| format!("Некорректный JSON резервной копии: {}", e))?;
    let mut guard = state.lock().await;
    guard.persisted = parsed;
    save_persisted_locked(&guard)?;
    push_log_locked(&mut guard, &app, "INFO", "BACKUP", "Резервная копия успешно восстановлена");
    Ok(build_snapshot(&guard))
}

#[tauri::command]
async fn reset_all_settings(
    state: State<'_, SharedState>,
    app: AppHandle,
) -> Result<AppStateSnapshot, String> {
    let mut guard = state.lock().await;
    stop_processes_locked(&mut guard, &app).await;
    guard.persisted.settings = AppSettings::default();
    let _ = windows_net::set_autostart(false, false);
    save_persisted_locked(&guard)?;
    push_log_locked(&mut guard, &app, "INFO", "APP", "Настройки сброшены к значениям по умолчанию");
    Ok(build_snapshot(&guard))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let base_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Selenia");
    let bin_dir = base_dir.join("bin");
    let _ = fs::create_dir_all(&base_dir);
    let _ = fs::create_dir_all(&bin_dir);

    let state_path = base_dir.join("state.json");
    let persisted: PersistedData = fs::read_to_string(&state_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let hwid_path = base_dir.join("hwid.txt");
    let hwid = fs::read_to_string(&hwid_path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let id = Uuid::new_v4().to_string().replace('-', "");
            let _ = fs::write(&hwid_path, &id);
            id
        });

    let active_mode = persisted.settings.mode.clone();
    let shared_state: SharedState = Arc::new(Mutex::new(RuntimeState {
        data_dir: base_dir,
        bin_dir: bin_dir.clone(),
        persisted,
        xray_child: None,
        tun_child: None,
        status: "disconnected".to_string(),
        connected_server_id: None,
        connected_since: None,
        active_mode,
        bypass_route_ip: None,
        logs: VecDeque::with_capacity(MAX_LOGS),
        hwid,
    }));

    let state_for_setup = shared_state.clone();
    let state_for_window = shared_state.clone();
    let state_for_exit = shared_state.clone();

    let app = tauri::Builder::default()
        .manage(shared_state)
        .setup(move |app| {
            let handle = app.handle().clone();
            ensure_binaries_copied(&handle, &bin_dir);

            // Initial startup log
            let st_clone = state_for_setup.clone();
            let h_clone = handle.clone();
            tauri::async_runtime::spawn(async move {
                let mut g = st_clone.lock().await;
                let ver = detect_xray_version(&g.bin_dir);
                push_log_locked(&mut g, &h_clone, "INFO", "APP", &format!("Selenia v1.0.0 запущена (ядро {})", ver));
            });

            // Build system tray
            let show_i = MenuItem::with_id(app, "show", "Открыть Selenia", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Выйти из Selenia", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Selenia")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app)?;

            // Hide on startup if launched with --minimized
            let args: Vec<String> = std::env::args().collect();
            if args.iter().any(|a| a == "--minimized") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }

            Ok(())
        })
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let minimize_to_tray = state_for_window
                    .try_lock()
                    .map(|g| g.persisted.settings.minimize_to_tray)
                    .unwrap_or(true);
                if minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            set_active_server,
            add_subscription,
            refresh_subscription,
            delete_subscription,
            delete_server,
            ping_server,
            ping_all_servers,
            connect,
            disconnect,
            check_external_ip,
            update_xray_core,
            restart_as_admin,
            reset_kill_switch,
            clear_logs,
            export_backup,
            import_backup,
            reset_all_settings,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Selenia application");

    app.run(move |app_handle, event| {
        if let RunEvent::Exit = event {
            let st = state_for_exit.clone();
            let h = app_handle.clone();
            tauri::async_runtime::block_on(async move {
                let mut g = st.lock().await;
                stop_processes_locked(&mut g, &h).await;
            });
        }
    });
}
