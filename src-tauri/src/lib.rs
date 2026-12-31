#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod automation;
mod commands;
mod permission;
mod settings;
mod timer;

#[cfg(any(windows, target_os = "macos"))]
use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{TrayIcon, TrayIconBuilder},
    WebviewUrl, WebviewWindowBuilder,
};
use tauri::{Emitter, Manager};
use std::sync::Arc;
use tokio::sync::Mutex;
#[cfg(any(windows, target_os = "macos"))]
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

#[cfg(any(windows, target_os = "macos"))]
pub(crate) struct RemainingMenuItem(pub std::sync::Mutex<Option<MenuItem<tauri::Wry>>>);

#[cfg(any(windows, target_os = "macos"))]
const TRAY_ICON_ON: Image<'_> = tauri::include_image!("icons/tray-on.png");
#[cfg(any(windows, target_os = "macos"))]
const TRAY_ICON_PAUSED: Image<'_> = tauri::include_image!("icons/tray-paused.png");
#[cfg(any(windows, target_os = "macos"))]
const TRAY_ICON_OFF: Image<'_> = tauri::include_image!("icons/tray-off.png");

/// Target tray icon size (points). Use 44 for @2x retina so content fills the menu bar slot.
#[cfg(any(windows, target_os = "macos"))]
const TRAY_ICON_SIZE: u32 = 44;

/// Scales icon content to fill more of the tray slot: crop transparent edges, then resize content to fill (TRAY_ICON_SIZE - padding).
#[cfg(any(windows, target_os = "macos"))]
fn scale_icon_for_tray(icon: &Image<'_>) -> Image<'static> {
    use image::{imageops, RgbaImage};
    let w = icon.width();
    let h = icon.height();
    let rgba = icon.rgba();
    if w == TRAY_ICON_SIZE && h == TRAY_ICON_SIZE {
        return Image::new_owned(rgba.to_vec(), w, h);
    }
    let img = match RgbaImage::from_raw(w, h, rgba.to_vec()) {
        Some(i) => i,
        None => return Image::new_owned(rgba.to_vec(), w, h),
    };
    const ALPHA_THRESHOLD: u8 = 12;
    let (mut x_min, mut y_min, mut x_max, mut y_max) = (w, h, 0u32, 0u32);
    for y in 0..h {
        for x in 0..w {
            let p = img.get_pixel(x, y);
            if p[3] > ALPHA_THRESHOLD {
                x_min = x_min.min(x);
                y_min = y_min.min(y);
                x_max = x_max.max(x);
                y_max = y_max.max(y);
            }
        }
    }
    if x_max < x_min || y_max < y_min {
        return Image::new_owned(rgba.to_vec(), w, h);
    }
    let cw = x_max - x_min + 1;
    let ch = y_max - y_min + 1;
    let cropped = imageops::crop_imm(&img, x_min, y_min, cw, ch).to_image();
    const PAD: u32 = 2;
    let size = TRAY_ICON_SIZE.saturating_sub(PAD * 2);
    let scaled = imageops::resize(
        &cropped,
        size,
        size,
        imageops::FilterType::Lanczos3,
    );
    let mut out = RgbaImage::new(TRAY_ICON_SIZE, TRAY_ICON_SIZE);
    let dx = (TRAY_ICON_SIZE - scaled.width()) / 2;
    let dy = (TRAY_ICON_SIZE - scaled.height()) / 2;
    imageops::overlay(&mut out, &scaled, dx.into(), dy.into());
    Image::new_owned(out.into_raw(), TRAY_ICON_SIZE, TRAY_ICON_SIZE)
}

/// Menu translations based on language setting.
#[cfg(any(windows, target_os = "macos"))]
struct MenuTranslations {
    stay_active: &'static str,
    paused_user_active: &'static str,
    paused_fullscreen: &'static str,
    timer: &'static str,
    timer_10min: &'static str,
    timer_30min: &'static str,
    timer_1h: &'static str,
    timer_2h: &'static str,
    timer_3h: &'static str,
    timer_until_18: &'static str,
    timer_extend_30m: &'static str,
    timer_custom: &'static str,
    settings: &'static str,
    quit: &'static str,
    remaining: &'static str,
    cancel_countdown_title: &'static str,
    cancel_countdown_message: &'static str,
    tooltip_off: &'static str,
    tooltip_paused: &'static str,
    tooltip_paused_fullscreen: &'static str,
    tooltip_active: &'static str,
}

#[cfg(any(windows, target_os = "macos"))]
fn get_menu_translations(lang: &str) -> MenuTranslations {
    match lang {
        "zh" => MenuTranslations {
            stay_active: "保持活跃",
            paused_user_active: "已暂停（用户操作中）",
            paused_fullscreen: "已暂停（全屏/共享中）",
            timer: "定时器",
            timer_10min: "10 分钟",
            timer_30min: "30 分钟",
            timer_1h: "1 小时",
            timer_2h: "2 小时",
            timer_3h: "3 小时",
            timer_until_18: "直到 18:00",
            timer_extend_30m: "延长 30 分钟",
            timer_custom: "自定义…",
            settings: "设置…",
            quit: "退出",
            remaining: "剩余",
            cancel_countdown_title: "取消倒计时？",
            cancel_countdown_message: "停止自动停止定时器，保持 Stay Active 运行直到手动关闭。",
            tooltip_off: "StayActive：未启用",
            tooltip_paused: "StayActive：已暂停（用户操作中）",
            tooltip_paused_fullscreen: "StayActive：已暂停（全屏/共享中）",
            tooltip_active: "StayActive：运行中",
        },
        _ => MenuTranslations {
            stay_active: "Stay Active",
            paused_user_active: "Paused (user active)",
            paused_fullscreen: "Paused (fullscreen / sharing)",
            timer: "Timer",
            timer_10min: "10 minutes",
            timer_30min: "30 minutes",
            timer_1h: "1 hour",
            timer_2h: "2 hours",
            timer_3h: "3 hours",
            timer_until_18: "Until 18:00",
            timer_extend_30m: "Extend +30 minutes",
            timer_custom: "Custom…",
            settings: "Settings...",
            quit: "Quit",
            remaining: "remaining",
            cancel_countdown_title: "Cancel countdown?",
            cancel_countdown_message: "Stop the auto-stop timer and keep Stay Active running until you turn it off.",
            tooltip_off: "StayActive: Off",
            tooltip_paused: "StayActive: Paused (user active)",
            tooltip_paused_fullscreen: "StayActive: Paused (fullscreen / sharing)",
            tooltip_active: "StayActive: Active",
        },
    }
}

/// Formats remaining seconds as "H:MM:SS remaining" (when >= 1h) or "M:SS remaining" for menu label.
#[cfg(any(windows, target_os = "macos"))]
fn format_remaining(secs: u64, lang: &str) -> String {
    let t = get_menu_translations(lang);
    if secs >= 3600 {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        format!("{}:{:02}:{:02} {}", h, m, s, t.remaining)
    } else {
        let m = secs / 60;
        let s = secs % 60;
        format!("{}:{:02} {}", m, s, t.remaining)
    }
}

/// Writes a line to the debug log file (debug build only). Path: ~/Library/Logs/StayActive/debug.log
#[cfg(debug_assertions)]
pub fn dev_log_write(line: &str) {
    use std::io::Write;
    let _ = (|| {
        let home = std::env::var("HOME").ok().unwrap_or_else(|| "/tmp".into());
        let dir = std::path::Path::new(&home).join("Library/Logs/StayActive");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("debug.log");
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&path).ok()?;
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        writeln!(f, "[{}] {}", ts, line).ok()?;
        Some(())
    })();
}
#[cfg(not(debug_assertions))]
pub fn dev_log_write(_line: &str) {}

/// Dev-only debug log: stderr + file (no-op in release).
#[cfg(all(debug_assertions, any(windows, target_os = "macos")))]
macro_rules! dev_log {
    ($($t:tt)*) => {{
        let _msg = format!("[StayActive] {}", format!($($t)*));
        eprintln!("{}", _msg);
        crate::dev_log_write(&_msg);
    }}
}
#[cfg(not(all(debug_assertions, any(windows, target_os = "macos"))))]
macro_rules! dev_log {
    ($($t:tt)*) => {}
}

/// Builds the full tray menu:
///   Stay Active | ---- | [Remaining if enabled] | Timer (submenu) | ---- | Settings | Quit
#[cfg(any(windows, target_os = "macos"))]
fn build_tray_menu(app: &tauri::AppHandle) -> Result<tauri::menu::Menu<tauri::Wry>, tauri::Error> {
    use tauri::menu::IsMenuItem;
    use crate::settings;
    let running = automation::is_running();
    let (active, remaining_secs, _mode, _dur) = timer::state();
    let s = settings::load();
    let lang = s.language.as_str();
    let t = get_menu_translations(lang);
    dev_log!("build_tray_menu: is_running={} timer_active={} remaining_secs={} lang={}", running, active, remaining_secs, lang);
    let accel = if s.toggle_shortcut.is_empty() {
        None
    } else {
        Some(s.toggle_shortcut.as_str())
    };
    let toggle_i = CheckMenuItem::with_id(
        app,
        "toggle",
        t.stay_active,
        true,
        running,
        accel,
    )
    .or_else(|_| {
        CheckMenuItem::with_id(app, "toggle", t.stay_active, true, running, None::<&str>)
    })?;
    let paused_user = running && automation::is_paused_for_user_activity();
    let paused_fs = running && automation::is_paused_for_fullscreen();
    let pause_status_i = if paused_user {
        Some(MenuItem::with_id(
            app,
            "pause_status",
            t.paused_user_active,
            false,
            None::<&str>,
        )?)
    } else if paused_fs {
        Some(MenuItem::with_id(
            app,
            "pause_status",
            t.paused_fullscreen,
            false,
            None::<&str>,
        )?)
    } else {
        None
    };
    let sep1 = PredefinedMenuItem::separator(app)?;
    let t10 = MenuItem::with_id(app, "timer_600", t.timer_10min, true, None::<&str>)?;
    let t30 = MenuItem::with_id(app, "timer_1800", t.timer_30min, true, None::<&str>)?;
    let t1h = MenuItem::with_id(app, "timer_3600", t.timer_1h, true, None::<&str>)?;
    let t2h = MenuItem::with_id(app, "timer_7200", t.timer_2h, true, None::<&str>)?;
    let t3h = MenuItem::with_id(app, "timer_10800", t.timer_3h, true, None::<&str>)?;
    let t_until_18 = MenuItem::with_id(app, "timer_until_18", t.timer_until_18, true, None::<&str>)?;
    let t_custom = MenuItem::with_id(app, "timer_custom", t.timer_custom, true, None::<&str>)?;
    let timer_submenu = Submenu::with_items(app, t.timer, true, &[&t10, &t30, &t1h, &t2h, &t3h, &t_until_18, &t_custom])?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let settings_i = MenuItem::with_id(app, "settings", t.settings, true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", t.quit, true, None::<&str>)?;
    let remaining_i = if active && remaining_secs > 0 {
        Some(MenuItem::with_id(
            app,
            "timer_cancel",
            format_remaining(remaining_secs, lang),
            true,
            None::<&str>,
        )?)
    } else {
        None
    };
    let extend_i = if active && remaining_secs > 0 {
        Some(MenuItem::with_id(
            app,
            "timer_extend_1800",
            t.timer_extend_30m,
            true,
            None::<&str>,
        )?)
    } else {
        None
    };

    if let Some(state) = app.try_state::<RemainingMenuItem>() {
        if let Ok(mut guard) = state.0.lock() {
            *guard = remaining_i.clone();
        }
    }

    let mut items: Vec<&dyn IsMenuItem<_>> = vec![&toggle_i];
    if let Some(ref pause_item) = pause_status_i {
        items.push(pause_item);
    }
    items.push(&sep1);
    if let Some(ref rem_item) = remaining_i {
        items.push(rem_item);
    }
    if let Some(ref ext_item) = extend_i {
        items.push(ext_item);
    }
    items.push(&timer_submenu);
    items.push(&sep2);
    items.push(&settings_i);
    items.push(&quit_i);

    let menu = Menu::with_items(app, &items)?;
    Ok(menu)
}

/// Rebuilds and sets the tray menu (e.g. after timer tick or cancel). Call from timer task or menu handler.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn refresh_tray_menu(app: &tauri::AppHandle) {
    dev_log!("refresh_tray_menu called");
    if let Some(tray) = app.try_state::<TrayIcon<tauri::Wry>>() {
        if let Ok(menu) = build_tray_menu(app) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

/// Updates only the remaining-time menu item's text in place so open menus do not auto-close.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn update_timer_menu_text(app: &tauri::AppHandle, remaining_secs: u64) {
    let lang = settings::load().language;
    let text = format_remaining(remaining_secs, lang.as_str());
    if let Some(state) = app.try_state::<RemainingMenuItem>() {
        if let Ok(guard) = state.0.lock() {
            if let Some(ref item) = *guard {
                let _ = item.set_text(text);
            }
        }
    }
}

/// Toggles Stay Active on/off and syncs tray icon & menu.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) async fn toggle_stay_active_internal(app: tauri::AppHandle) {
    let handle = app.state::<commands::LoopHandle>();
    let running = automation::is_running();
    if running {
        let _ = commands::stop_stay_active(app.clone(), handle).await;
    } else {
        let _ = app.emit(
            "stay_active_state_changed",
            serde_json::json!({ "active": true }),
        );
        if let Err(e) = commands::start_stay_active(app.clone(), handle).await {
            eprintln!("start_stay_active: {}", e);
        }
    }
    update_tray_icon(&app);
    refresh_tray_menu(&app);
}

/// Registers (or clears) the global toggle shortcut.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn apply_toggle_shortcut(
    app: &tauri::AppHandle,
    shortcut_str: &str,
) -> Result<(), String> {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let gs = app.global_shortcut();
    gs.unregister_all().map_err(|e| e.to_string())?;
    let trimmed = shortcut_str.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    gs.on_shortcut(trimmed, |app_handle, _shortcut, event| {
        if event.state() == ShortcutState::Pressed {
            let app_clone = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                toggle_stay_active_internal(app_clone).await;
            });
        }
    })
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn apply_toggle_shortcut(
    _app: &tauri::AppHandle,
    _shortcut_str: &str,
) -> Result<(), String> {
    Ok(())
}

#[cfg(any(windows, target_os = "macos"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrayIconState {
    Off,
    Paused,
    Active,
}

#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn tray_icon_state(running: bool, paused: bool) -> TrayIconState {
    if !running {
        TrayIconState::Off
    } else if paused {
        TrayIconState::Paused
    } else {
        TrayIconState::Active
    }
}

#[cfg(any(windows, target_os = "macos"))]
fn current_tray_icon_state() -> TrayIconState {
    tray_icon_state(
        automation::is_running(),
        automation::is_paused_for_user_activity() || automation::is_paused_for_fullscreen(),
    )
}

#[cfg(any(windows, target_os = "macos"))]
fn icon_for_state(state: TrayIconState) -> Image<'static> {
    match state {
        TrayIconState::Off => scale_icon_for_tray(&TRAY_ICON_OFF),
        TrayIconState::Paused => scale_icon_for_tray(&TRAY_ICON_PAUSED),
        TrayIconState::Active => scale_icon_for_tray(&TRAY_ICON_ON),
    }
}

#[cfg(any(windows, target_os = "macos"))]
fn tooltip_for_state(state: TrayIconState, lang: &str) -> &'static str {
    let t = get_menu_translations(lang);
    match state {
        TrayIconState::Off => t.tooltip_off,
        TrayIconState::Paused => {
            if automation::is_paused_for_user_activity() {
                t.tooltip_paused
            } else {
                t.tooltip_paused_fullscreen
            }
        }
        TrayIconState::Active => t.tooltip_active,
    }
}

/// Synchronizes macOS Dock visibility: shows Dock icon only when at least one window is visible and not minimized.
#[cfg(target_os = "macos")]
fn sync_dock_visibility(app: &tauri::AppHandle) {
    let has_visible_window = app.webview_windows().values().any(|w| {
        w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false)
    });
    let policy = if has_visible_window {
        tauri::ActivationPolicy::Regular
    } else {
        tauri::ActivationPolicy::Accessory
    };
    let _ = app.set_activation_policy(policy);
}

#[cfg(any(windows, target_os = "macos"))]
fn show_and_focus_window(app: &tauri::AppHandle, win: &tauri::WebviewWindow) {
    let _ = win.unminimize();
    let _ = win.show();
    let _ = win.set_focus();
    #[cfg(target_os = "macos")]
    sync_dock_visibility(app);
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// Updates the tray icon and tooltip to match stay-active & smart-pause state.
#[cfg(any(windows, target_os = "macos"))]
pub(crate) fn update_tray_icon(app: &tauri::AppHandle) {
    let state = current_tray_icon_state();
    let lang = settings::load().language;
    dev_log!("update_tray_icon: state={:?}", state);
    if let Some(tray) = app.try_state::<TrayIcon<tauri::Wry>>() {
        let icon = icon_for_state(state);
        #[cfg(target_os = "macos")]
        let _ = tray.set_icon_templated(Some(icon));
        #[cfg(not(target_os = "macos"))]
        let _ = tray.set_icon(Some(icon));
        let _ = tray.set_tooltip(Some(tooltip_for_state(state, lang.as_str())));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(commands::LoopHandle(Arc::new(Mutex::new(None::<std::thread::JoinHandle<()>>))))
        .invoke_handler(tauri::generate_handler![
            commands::check_accessibility_permission,
            commands::open_system_preferences_accessibility,
            commands::get_stay_active_state,
            commands::get_settings,
            commands::set_settings,
            commands::set_language,
            commands::start_region_selection,
            commands::set_movement_region,
            commands::clear_movement_region,
            commands::get_timer_state,
            commands::set_timer_preset,
            commands::extend_timer,
            commands::set_timer_custom,
            commands::cancel_timer,
            commands::start_stay_active,
            commands::stop_stay_active,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            #[cfg(any(windows, target_os = "macos"))]
            {
                app.manage(RemainingMenuItem(std::sync::Mutex::new(None)));
                let menu = build_tray_menu(app.handle())?;
                let initial_state = current_tray_icon_state();
                let initial_icon = icon_for_state(initial_state);
                let initial_lang = settings::load().language;
                let tray = TrayIconBuilder::new()
                    .icon(initial_icon)
                    .tooltip(tooltip_for_state(initial_state, initial_lang.as_str()))
                    .menu(&menu)
                    .on_menu_event(move |app, event| {
                        dev_log!("menu_event: id={}", event.id.as_ref());
                        match event.id.as_ref() {
                            "toggle" => {
                                tauri::async_runtime::block_on(async {
                                    toggle_stay_active_internal(app.clone()).await;
                                });
                            }
                            "timer_custom" => {
                                if let Some(win) = app.get_webview_window("timer-picker") {
                                    let _ = win.emit("timer_picker_opened", ());
                                    show_and_focus_window(app, &win);
                                } else if WebviewWindowBuilder::new(app, "timer-picker", WebviewUrl::App("index.html".into()))
                                    .title("Set auto-stop time")
                                    .inner_size(320.0, 160.0)
                                    .build()
                                    .is_ok()
                                {
                                    #[cfg(target_os = "macos")]
                                    sync_dock_visibility(app);
                                }
                            }
                            "timer_600" | "timer_1800" | "timer_3600" | "timer_7200" | "timer_10800" => {
                                let secs: u64 = match event.id.as_ref() {
                                    "timer_600" => 600,
                                    "timer_1800" => 1800,
                                    "timer_3600" => 3600,
                                    "timer_7200" => 7200,
                                    "timer_10800" => 10800,
                                    _ => return,
                                };
                                tauri::async_runtime::block_on(async {
                                    let handle = app.state::<commands::LoopHandle>();
                                    if let Err(e) = commands::set_timer_preset(app.clone(), handle, secs).await {
                                        eprintln!("set_timer_preset: {}", e);
                                    }
                                    update_tray_icon(app);
                                    refresh_tray_menu(app);
                                });
                            }
                            "timer_until_18" => {
                                tauri::async_runtime::block_on(async {
                                    let handle = app.state::<commands::LoopHandle>();
                                    if let Err(e) = commands::set_timer_custom(app.clone(), handle, 18, 0).await {
                                        eprintln!("set_timer_custom(18:00): {}", e);
                                    }
                                    update_tray_icon(app);
                                    refresh_tray_menu(app);
                                });
                            }
                            "timer_extend_1800" => {
                                tauri::async_runtime::block_on(async {
                                    let handle = app.state::<commands::LoopHandle>();
                                    if let Err(e) = commands::extend_timer(app.clone(), handle, 1800).await {
                                        eprintln!("extend_timer: {}", e);
                                    }
                                    update_tray_icon(app);
                                    refresh_tray_menu(app);
                                });
                            }
                            "timer_cancel" => {
                                let app_clone = app.clone();
                                let s = settings::load();
                                let t = get_menu_translations(s.language.as_str());
                                app.dialog()
                                    .message(t.cancel_countdown_message)
                                    .title(t.cancel_countdown_title)
                                    .buttons(MessageDialogButtons::OkCancel)
                                    .show(move |confirmed| {
                                        if confirmed {
                                            let _ = commands::cancel_timer();
                                            refresh_tray_menu(&app_clone);
                                        }
                                    });
                            }
                            "settings" => {
                                if let Some(win) = app.get_webview_window("settings") {
                                    show_and_focus_window(app, &win);
                                } else if WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
                                    .title("StayActive Settings")
                                    .inner_size(520.0, 650.0)
                                    .build()
                                    .is_ok()
                                {
                                    #[cfg(target_os = "macos")]
                                    sync_dock_visibility(app);
                                }
                            }
                            "quit" => {
                                tauri::async_runtime::block_on(async {
                                    let handle = app.state::<commands::LoopHandle>();
                                    let _ = commands::stop_stay_active(app.clone(), handle).await;
                                });
                                app.exit(0);
                            }
                            _ => {}
                        }
                    })
                    .build(app)?;
                #[cfg(target_os = "macos")]
                let _ = tray.set_icon_templated(Some(icon_for_state(initial_state)));
                app.manage(tray);

                let s = settings::load();
                if let Err(e) = apply_toggle_shortcut(app.handle(), &s.toggle_shortcut) {
                    dev_log!(
                        "Failed to register toggle shortcut '{}': {}",
                        s.toggle_shortcut,
                        e
                    );
                }
            }

            if settings::requires_accessibility_permission(&settings::load())
                && !permission::check_accessibility_permission()
            {
                let _ = app.emit("permission_required", ());
            } else {
                let _ = app.emit("permission_granted", ());
            }

            // Permission-revoked detection: require two consecutive failures (with 2s gap) before
            // stopping, to avoid transient AXIsProcessTrustedWithOptions false causing unexpected stop.
            // Sleep-prevention-only mode does not require Accessibility permission and must never be stopped.
            let app_guard = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
                loop {
                    interval.tick().await;
                    if !automation::is_running() {
                        #[cfg(any(windows, target_os = "macos"))]
                        update_tray_icon(&app_guard);
                        continue;
                    }
                    if !settings::requires_accessibility_permission(&settings::load()) {
                        continue;
                    }
                    if permission::check_accessibility_permission() {
                        continue;
                    }
                    // Second check after 2s to avoid transient false
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    if permission::check_accessibility_permission() {
                        continue;
                    }
                    automation::cancel();
                    automation::set_paused_for_user_activity(false);
                    automation::set_paused_for_fullscreen(false);
                    let handle = app_guard.state::<commands::LoopHandle>();
                    let join_handle = {
                        let mut h = handle.0.lock().await;
                        h.take()
                    };
                    if let Some(join) = join_handle {
                        let _ = tokio::task::spawn_blocking(move || {
                            let _ = join.join();
                        })
                        .await;
                    }
                    #[cfg(any(windows, target_os = "macos"))]
                    update_tray_icon(&app_guard);
                    #[cfg(any(windows, target_os = "macos"))]
                    refresh_tray_menu(&app_guard);
                    let _ = app_guard.emit("permission_required", ());
                    let _ = app_guard.emit("stay_active_state_changed", serde_json::json!({ "active": false }));
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                if matches!(window.label(), "main" | "settings") {
                    api.prevent_close();
                    let _ = window.hide();
                    #[cfg(target_os = "macos")]
                    sync_dock_visibility(window.app_handle());
                }
            }
            tauri::WindowEvent::Destroyed => {
                #[cfg(target_os = "macos")]
                sync_dock_visibility(window.app_handle());
            }
            tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Focused(false)
                if {
                    #[cfg(target_os = "macos")]
                    {
                        window.is_minimized().unwrap_or(false)
                    }
                    #[cfg(not(target_os = "macos"))]
                    {
                        false
                    }
                } =>
            {
                #[cfg(target_os = "macos")]
                {
                    let _ = window.unminimize();
                    let _ = window.hide();
                    sync_dock_visibility(window.app_handle());
                }
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(all(test, any(windows, target_os = "macos")))]
mod tests {
    use super::{format_remaining, tray_icon_state, TrayIconState};

    #[test]
    fn format_remaining_displays_minutes_and_hours() {
        assert_eq!(format_remaining(45, "en"), "0:45 remaining");
        assert_eq!(format_remaining(605, "en"), "10:05 remaining");
        assert_eq!(format_remaining(3661, "en"), "1:01:01 remaining");
        assert_eq!(format_remaining(3661, "zh"), "1:01:01 剩余");
    }

    #[test]
    fn tray_icon_state_maps_off_paused_and_active() {
        assert_eq!(tray_icon_state(false, false), TrayIconState::Off);
        assert_eq!(tray_icon_state(false, true), TrayIconState::Off);
        assert_eq!(tray_icon_state(true, true), TrayIconState::Paused);
        assert_eq!(tray_icon_state(true, false), TrayIconState::Active);
    }
}
