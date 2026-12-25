use capselle_engine::{CompiledProfile, Diagnostic, Engine, Severity, compile_with_options};
use capselle_model::*;
use capselle_windows::{
    protocol::{CaptureMode, CapturedKey, Request, Response, Status},
    *,
};
use std::{
    path::Path,
    sync::{
        Arc, Condvar, Mutex, RwLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
};

mod session;
use session::SessionRecovery;

struct AgentState {
    profile: RwLock<Arc<CompiledProfile>>,
    last_error: Mutex<Option<String>>,
    controller: Mutex<Option<HookController>>,
    tray_wanted: AtomicBool,
    exit: AtomicBool,
    shutdown_requested: AtomicBool,
    reload: AtomicBool,
    queue_dropped: AtomicU64,
    elevate_after_exit: AtomicBool,
    shutdown_complete: (Mutex<bool>, Condvar),
}
pub fn run() -> std::result::Result<(), String> {
    run_agent()
}
fn run_agent() -> std::result::Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let root = config_dir();
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let requested_cheatsheet = args.iter().any(|a| a == "--cheatsheet");
    let explicit_show = args.iter().any(|a| a == "--show" || a == "--cheatsheet");
    let hidden = args.iter().any(|a| a == "--hidden");
    if explicit_show {
        let command = if requested_cheatsheet {
            Request::ShowCheatsheet
        } else {
            Request::ShowSettings
        };
        if request(&command).is_ok() {
            return Ok(());
        }
    }
    let mutex_name = wide(&agent_mutex_name()?);
    let mutex = unsafe {
        windows_sys::Win32::System::Threading::CreateMutexW(
            std::ptr::null(),
            0,
            mutex_name.as_ptr(),
        )
    };
    if mutex.is_null() {
        return Err(std::io::Error::last_os_error().to_string());
    }
    if unsafe { windows_sys::Win32::Foundation::GetLastError() }
        == windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS
    {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(mutex) };
        if !hidden {
            let _ = request(&Request::ShowSettings);
        }
        return Ok(());
    }
    let settings_stamp = file_stamp(&root.join("settings.toml"));
    let loaded = read_settings(&root);
    let valid_settings = loaded.is_ok();
    let mut settings = loaded.unwrap_or_default();
    set_agent_language(settings.language);
    let language = current_language();
    if valid_settings
        && !root
            .join("settings.toml")
            .try_exists()
            .map_err(|e| e.to_string())?
    {
        save_settings(&root, &settings)?
    }
    if args.iter().any(|a| a == "--elevated") {
        settings.elevated_agent = true;
        save_settings(&root, &settings)?;
    }
    if args.iter().any(|a| a == "--normal") {
        settings.elevated_agent = false;
        save_settings(&root, &settings)?;
    }
    let initial = Fingerprint {
        settings: settings_stamp,
        profile: profile_stamp(&root, &settings),
    };
    let profile = read_profile(&root, &settings.active_profile);
    let mut applied_fingerprint = (valid_settings && profile.is_ok()).then_some(initial);
    let profile = profile.unwrap_or_else(|_| preset("default").unwrap());
    let compiled = compile_with_options(
        profile,
        settings.swap_caps_escape,
        settings.suppress_modified_caps,
    )
    .map_err(|d| {
        profile_error(
            &d,
            language.text(
                "The active profile is invalid.",
                "当前方案无效。",
                "目前方案無效。",
                "目前方案無效。",
            ),
        )
    })?;
    set_injection_method(settings.injection_method);
    let state = Arc::new(AgentState {
        profile: RwLock::new(compiled.clone()),
        last_error: Mutex::new(None),
        controller: Mutex::new(None),
        tray_wanted: AtomicBool::new(settings.show_tray || settings.close_to_tray),
        exit: AtomicBool::new(false),
        shutdown_requested: AtomicBool::new(false),
        reload: AtomicBool::new(false),
        queue_dropped: AtomicU64::new(0),
        elevate_after_exit: AtomicBool::new(false),
        shutdown_complete: (Mutex::new(false), Condvar::new()),
    });
    if settings.launch_on_login {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let result = if elevated() {
            configure_elevated_autostart(true, &exe)
        } else {
            set_autostart(true, &exe)
        };
        if let Err(e) = result {
            *state.last_error.lock().unwrap() = Some(autostart_error(e));
        }
    }
    let (work_tx, work_rx) = mpsc::sync_channel(128);
    let work_state = state.clone();
    std::thread::Builder::new()
        .name("Capselle actions".into())
        .stack_size(256 * 1024)
        .spawn(move || action_worker(work_rx, work_state))
        .map_err(|e| e.to_string())?;
    let mut host = NativeHost::new(settings.show_tray || settings.close_to_tray)?;
    if let Some(error) = host.tray_filter_error() {
        let message = language.text(
            "Could not set tray message permissions.",
            "托盘消息权限设置失败。",
            "無法設定通知區訊息權限。",
            "無法設定通知區訊息權限。",
        );
        *state.last_error.lock().unwrap() = Some(format!("{message} {error}"));
    }
    let hooks = HookService::start(compiled.clone(), work_tx).map_err(|e| {
        let message = language.text(
            "Could not install the global keyboard hook.",
            "无法安装全局键盘钩子。",
            "無法安裝全域鍵盤掛鈎。",
            "無法安裝全域鍵盤掛鉤。",
        );
        format!("{message} {e}")
    })?;
    *state.controller.lock().unwrap() = Some(hooks.controller.clone());
    hooks
        .controller
        .send(HookControl::DisableHotkeysFullscreen(
            settings.disable_hotkeys_fullscreen,
        ))?;
    let server = PipeServer::bind().map_err(|e| {
        let message = language.text(
            "Could not initialize IPC.",
            "进程间通信初始化失败。",
            "處理程序間通訊初始化失敗。",
            "處理程序間通訊初始化失敗。",
        );
        format!("{message} {e}")
    })?;
    let ipc_state = state.clone();
    let ipc_controller = hooks.controller.clone();
    let (shutdown_reply, shutdown_reply_rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("Capselle IPC".into())
        .stack_size(128 * 1024)
        .spawn(move || {
            if server
                .serve(|request, pid| handle_request(request, pid, &ipc_state, &ipc_controller))
            {
                let _ = shutdown_reply.send(());
            }
        })
        .map_err(|e| e.to_string())?;
    update_foreground(&state, &hooks.controller, foreground_window());
    if explicit_show || (!hidden && !settings.start_hidden) {
        let _ = show_settings(requested_cheatsheet);
    }
    let mut applied_settings = settings;
    let mut session = SessionRecovery::default();
    let mut refresh_at = std::time::Instant::now();
    let mut window_error_sequence = 0;
    'agent: loop {
        match host.next_event() {
            NativeEvent::Quit => break,
            NativeEvent::Foreground(hwnd) => {
                update_foreground(&state, &hooks.controller, hwnd);
            }
            NativeEvent::Sequence => {
                let hint = hooks.sequence.lock().ok().and_then(|v| v.clone());
                host.sequence_hint(hint.as_deref());
            }
            NativeEvent::Session(is_locked) => {
                if is_locked {
                    if session.lock() {
                        if let Err(error) = hooks.controller.send(HookControl::SuspendSession) {
                            *state.last_error.lock().unwrap() = Some(error);
                        }
                        host.sequence_hint(None);
                    }
                } else {
                    session.unlock(std::time::Instant::now());
                }
            }
            NativeEvent::Tick(1) => host.sequence_hint(None),
            NativeEvent::Tick(2) => {
                // Recover from a dropped foreground notification or a full control queue.
                if !FOREGROUND_READY.load(Ordering::Acquire) && input_desktop_active() {
                    update_foreground(&state, &hooks.controller, foreground_window());
                }
                if let Some(result) =
                    session.recover(std::time::Instant::now(), input_desktop_active, || {
                        hooks.controller.recover_session()
                    })
                {
                    match result {
                        Ok(()) => *state.last_error.lock().unwrap() = None,
                        Err(error) => *state.last_error.lock().unwrap() = Some(error),
                    }
                }
                if refresh_tick(
                    &root,
                    &state,
                    &hooks,
                    &mut applied_settings,
                    &mut applied_fingerprint,
                    &mut refresh_at,
                ) {
                    break 'agent;
                }
                if let Some(report) = hooks.window_errors.last_error() {
                    if report.sequence != window_error_sequence {
                        window_error_sequence = report.sequence;
                        *state.last_error.lock().unwrap() = Some(format!(
                            "Window operation {}: {:?}",
                            report.operation.0, report.error
                        ));
                    }
                }
                host.set_language(current_language());
                host.set_tray(state.tray_wanted.load(Ordering::Relaxed));
            }
            NativeEvent::Tick(_) => {}
            NativeEvent::Tray(id) => match id {
                TRAY_SETTINGS | TRAY_KEYS | TRAY_MENU | TRAY_RESTART => {
                    let result = match id {
                        TRAY_MENU => {
                            host.show_tray_menu(PAUSED.load(Ordering::Relaxed), &applied_settings)
                        }
                        TRAY_RESTART => hooks.controller.restart(),
                        _ => host.open_tray_settings(id == TRAY_KEYS),
                    };
                    if let Err(error) = result {
                        let prefix = current_language().text(
                            "Tray action failed.",
                            "托盘操作失败。",
                            "通知區操作失敗。",
                            "通知區操作失敗。",
                        );
                        let message = format!("{prefix} {error}");
                        host.tray_notice(&message, true);
                        *state.last_error.lock().unwrap() = Some(message);
                    } else if id == TRAY_RESTART {
                        host.tray_notice(
                            current_language().text(
                                "Input service restarted.",
                                "输入服务已重启",
                                "輸入服務已重新啟動",
                                "輸入服務已重新啟動",
                            ),
                            false,
                        );
                    }
                }
                TRAY_TOGGLE_PAUSE => {
                    let next = !PAUSED.load(Ordering::Relaxed);
                    if let Err(error) = hooks.controller.send(HookControl::Pause(next)) {
                        let prefix = current_language().text(
                            "Tray action failed.",
                            "托盘操作失败。",
                            "通知區操作失敗。",
                            "通知區操作失敗。",
                        );
                        host.tray_notice(&format!("{prefix} {error}"), true);
                    }
                }
                TRAY_EXIT => {
                    close_settings_windows();
                    state.exit.store(true, Ordering::Relaxed);
                    break 'agent;
                }
                6 => {
                    state.elevate_after_exit.store(true, Ordering::Relaxed);
                    state.exit.store(true, Ordering::Relaxed);
                    break 'agent;
                }
                _ => {}
            },
            NativeEvent::Other => {
                if state.exit.load(Ordering::Relaxed) {
                    break;
                }
            }
        }
    }
    host.sequence_hint(None);
    drop(hooks);
    #[cfg(debug_assertions)]
    let _ = caps_trace::control(&root, Some(false));
    drop(host);
    if state.shutdown_requested.load(Ordering::Relaxed) {
        close_settings_windows();
    }
    {
        let (complete, ready) = &state.shutdown_complete;
        *complete.lock().unwrap() = true;
        ready.notify_all();
    }
    if state.shutdown_requested.load(Ordering::Relaxed) {
        shutdown_reply_rx
            .recv_timeout(std::time::Duration::from_secs(5))
            .map_err(|_| {
                current_language()
                    .text(
                        "Could not confirm shutdown with the settings window.",
                        "Capselle 退出确认未能送达设置窗口。",
                        "未能向設定視窗確認 Capselle 已結束。",
                        "無法向設定視窗確認 Capselle 已結束。",
                    )
                    .to_string()
            })?;
    }
    unsafe { windows_sys::Win32::Foundation::CloseHandle(mutex) };
    if state.elevate_after_exit.load(Ordering::Relaxed) {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        if elevated() {
            if let Err(e) = show_medium_agent(&exe, "--agent --normal --hidden") {
                let _ = std::process::Command::new(&exe)
                    .args(["--agent", "--elevated", "--hidden"])
                    .spawn();
                return Err(e);
            }
        } else if let Err(e) = elevate_agent(&exe, "--agent --elevated --hidden") {
            let mut fallback = read_settings(&root).unwrap_or_default();
            fallback.elevated_agent = false;
            let _ = save_settings(&root, &fallback);
            let _ = std::process::Command::new(&exe)
                .args(["--agent", "--normal", "--hidden"])
                .spawn();
            return Err(e);
        }
    }
    Ok(())
}
fn autostart_error(error: String) -> String {
    let message = current_language().text(
        "Could not update startup settings.",
        "登录启动设置失败。",
        "無法更新登入時的啟動設定。",
        "無法更新登入時的啟動設定。",
    );
    format!("{message} {error}")
}
fn profile_error(diagnostics: &[Diagnostic], message: &str) -> String {
    let Some(error) = diagnostics.iter().find(|d| d.severity == Severity::Error) else {
        return message.into();
    };
    let mut detail = error.code.clone();
    for source in &error.sources {
        detail.push_str(&format!(" {}/{}", source.layer, source.binding));
    }
    format!("{message} ({detail})")
}
fn update_foreground(state: &AgentState, controller: &HookController, hwnd: isize) {
    let (exe, title, _) = if hwnd == 0 {
        Default::default()
    } else {
        foreground_info(hwnd)
    };
    #[cfg(debug_assertions)]
    caps_trace::foreground(hwnd, &exe);
    let bypass = hwnd == 0 || is_settings_executable(&exe);
    let fullscreen = hwnd != 0 && is_fullscreen_window(hwnd);
    let mask = if bypass {
        0
    } else {
        Engine::app_mask(&state.profile.read().unwrap(), &exe, &title)
    };
    if controller
        .send(HookControl::Foreground {
            mask,
            hwnd,
            bypass,
            fullscreen,
        })
        .is_err()
    {
        FOREGROUND_READY.store(false, Ordering::Release);
        state.queue_dropped.fetch_add(1, Ordering::Relaxed);
    }
}
fn is_settings_executable(path: &str) -> bool {
    std::env::current_exe().is_ok_and(|executable| {
        Path::new(path)
            .to_string_lossy()
            .eq_ignore_ascii_case(&executable.to_string_lossy())
    })
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FileStamp {
    primary: Option<u64>,
    backup: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fingerprint {
    settings: FileStamp,
    profile: FileStamp,
}
// Editors can preserve both length and modification time. Check contents on
// the agent's refresh timer, with fixed memory even for a large configuration.
fn content_hash(path: &Path) -> Option<u64> {
    use std::{
        hash::{DefaultHasher, Hasher},
        io::Read,
    };
    let mut file = std::fs::File::open(path).ok()?;
    let mut hash = DefaultHasher::new();
    let mut buffer = [0; 8192];
    loop {
        let count = file.read(&mut buffer).ok()?;
        if count == 0 {
            return Some(hash.finish());
        }
        hash.write(&buffer[..count]);
    }
}
fn file_stamp(path: &Path) -> FileStamp {
    FileStamp {
        primary: content_hash(path),
        backup: content_hash(&path.with_extension("toml.bak")),
    }
}
fn profile_stamp(root: &Path, settings: &Settings) -> FileStamp {
    let id = &settings.active_profile;
    if id.starts_with("builtin.") || !valid_id(id) {
        return FileStamp::default();
    }
    file_stamp(&root.join("profiles").join(format!("{id}.toml")))
}
fn fingerprint(root: &Path, settings: &Settings) -> Fingerprint {
    Fingerprint {
        settings: file_stamp(&root.join("settings.toml")),
        profile: profile_stamp(root, settings),
    }
}
fn refresh_config(
    root: &Path,
    settings_stamp: FileStamp,
) -> Result<(Settings, Arc<CompiledProfile>, Fingerprint)> {
    let language = current_language();
    let settings = read_settings(root).map_err(|error| {
        let message = language.text(
            "Could not load settings.",
            "无法加载设置。",
            "無法載入設定。",
            "無法載入設定。",
        );
        format!("{message} {error}")
    })?;
    // A settings change may have selected a different profile. Stamp that file
    // before reading it, keeping the settings stamp from before read_settings.
    let before = Fingerprint {
        settings: settings_stamp,
        profile: profile_stamp(root, &settings),
    };
    let profile = read_profile(root, &settings.active_profile).map_err(|error| {
        let message = language.text(
            "Could not load the profile.",
            "无法加载方案。",
            "無法載入方案。",
            "無法載入方案。",
        );
        format!("{message} {error}")
    })?;
    let compiled = compile_with_options(
        profile,
        settings.swap_caps_escape,
        settings.suppress_modified_caps,
    )
    .map_err(|d| {
        profile_error(
            &d,
            language.text(
                "Invalid profile. The previous profile is still active.",
                "方案无效，继续使用上一份有效方案。",
                "方案無效，繼續使用上一個有效方案。",
                "方案無效，繼續使用上一個有效方案。",
            ),
        )
    })?;
    Ok((settings, compiled, before))
}
fn refresh_tick(
    root: &Path,
    state: &AgentState,
    hooks: &HookService,
    applied: &mut Settings,
    last_fingerprint: &mut Option<Fingerprint>,
    last_check: &mut std::time::Instant,
) -> bool {
    let forced = state.reload.swap(false, Ordering::Relaxed);
    if !forced && last_check.elapsed() < std::time::Duration::from_millis(500) {
        return false;
    }
    *last_check = std::time::Instant::now();
    let observed = fingerprint(root, applied);
    if forced || *last_fingerprint != Some(observed) {
        // Failed and racing reads must be retried even if the files revert to
        // their previous contents or the original request was a forced reload.
        *last_fingerprint = None;
        let (settings, profile, before) = match refresh_config(root, observed.settings) {
            Ok(snapshot) => snapshot,
            Err(error) => {
                *state.last_error.lock().unwrap() = Some(error);
                return false;
            }
        };
        if fingerprint(root, &settings) != before {
            return false;
        }
        if state.profile.read().unwrap().profile != profile.profile
            || applied.swap_caps_escape != settings.swap_caps_escape
            || applied.suppress_modified_caps != settings.suppress_modified_caps
        {
            if let Err(error) = hooks.controller.send(HookControl::Replace(profile.clone())) {
                *state.last_error.lock().unwrap() = Some(error);
                return false;
            }
            *state.profile.write().unwrap() = profile;
        }
        if applied.injection_method != settings.injection_method {
            set_injection_method(settings.injection_method);
        }
        set_agent_language(settings.language);
        if applied.disable_hotkeys_fullscreen != settings.disable_hotkeys_fullscreen {
            if let Some(controller) = state.controller.lock().unwrap().as_ref() {
                if let Err(error) = controller.send(HookControl::DisableHotkeysFullscreen(
                    settings.disable_hotkeys_fullscreen,
                )) {
                    *state.last_error.lock().unwrap() = Some(error);
                    return false;
                }
            }
        }
        state.tray_wanted.store(
            settings.show_tray || settings.close_to_tray,
            Ordering::Relaxed,
        );
        *state.last_error.lock().unwrap() = None;
        if applied.launch_on_login != settings.launch_on_login {
            let exe = std::env::current_exe().unwrap_or_default();
            let result = if elevated() {
                configure_elevated_autostart(settings.launch_on_login, &exe)
            } else {
                set_autostart(settings.launch_on_login, &exe)
            };
            if let Err(error) = result {
                *state.last_error.lock().unwrap() = Some(autostart_error(error));
            }
        }
        *applied = settings;
        *last_fingerprint = Some(before);
    }
    if applied.elevated_agent != elevated() {
        state.elevate_after_exit.store(true, Ordering::Relaxed);
        state.exit.store(true, Ordering::Relaxed);
        post_native(5, 0);
        return true;
    }
    false
}
fn is_ui_client(pid: u32) -> bool {
    let Some(client) = process_image(pid) else {
        return false;
    };
    let Ok(agent) = std::env::current_exe() else {
        return false;
    };
    client
        .to_string_lossy()
        .eq_ignore_ascii_case(&agent.to_string_lossy())
}
fn handle_request(
    request: Request,
    pid: u32,
    state: &AgentState,
    controller: &HookController,
) -> Response {
    let ui = is_ui_client(pid);
    let result = match request {
        #[cfg(debug_assertions)]
        Request::CapsTrace { enabled } => {
            let result = if ui {
                caps_trace::control(&config_dir(), enabled)
            } else {
                Err(client_rejected_message().into())
            };
            return Response {
                ok: result.is_ok(),
                message: result.unwrap_or_else(|error| error),
                status: None,
            };
        }
        Request::Status => {
            return Response {
                ok: true,
                message: "running".into(),
                status: Some(status(state, ui)),
            };
        }
        Request::Pause => controller.send(HookControl::Pause(true)),
        Request::Resume => controller.send(HookControl::Pause(false)),
        Request::TogglePause => {
            controller.send(HookControl::Pause(!PAUSED.load(Ordering::Relaxed)))
        }
        Request::Reload => {
            state.reload.store(true, Ordering::Relaxed);
            Ok(())
        }
        Request::RestartHook => controller.restart(),
        Request::BeginCapture { binding, mode } => {
            let valid_binding = match mode {
                CaptureMode::Key => {
                    matches!(binding.as_str(), "caps-key" | "draft-key")
                        || state.profile.read().ok().is_some_and(|p| {
                            p.profile
                                .layers
                                .iter()
                                .flat_map(|l| &l.bindings)
                                .any(|b| b.id == binding)
                        })
                }
                CaptureMode::WindowPrefix => binding
                    .strip_prefix("window-prefix:")
                    .and_then(|id| id.split_once('.'))
                    .is_some_and(|(_, action)| {
                        matches!(
                            action,
                            "window.move"
                                | "window.resize"
                                | "window.opacity_up"
                                | "window.opacity_down"
                        )
                    }),
            };
            if !ui || !valid_binding {
                Err(current_language()
                    .text(
                        "Select a valid binding in Capselle settings to record a key.",
                        "请在 Capselle 设置窗口中选择有效键位进行录制。",
                        "請在 Capselle 設定視窗選取有效鍵位再錄製。",
                        "請在 Capselle 設定視窗選取有效按鍵再錄製。",
                    )
                    .into())
            } else {
                controller.send(HookControl::Capture {
                    enabled: true,
                    mode,
                    allow_modifier: mode == CaptureMode::Key && binding == "caps-key",
                })
            }
        }
        Request::EndCapture => {
            if ui {
                controller.send(HookControl::Capture {
                    enabled: false,
                    mode: CaptureMode::Key,
                    allow_modifier: false,
                })
            } else {
                Err(client_rejected_message().into())
            }
        }
        Request::SubmitCapture => {
            if ui {
                controller.send(HookControl::SubmitCapture)
            } else {
                Err(client_rejected_message().into())
            }
        }
        Request::ShowSettings => show_settings(false),
        Request::ShowCheatsheet => show_settings(true),
        Request::Shutdown => {
            state.shutdown_requested.store(true, Ordering::Relaxed);
            state.exit.store(true, Ordering::Relaxed);
            post_native(0, 0);
            let (complete, ready) = &state.shutdown_complete;
            let complete = complete.lock().unwrap();
            let (complete, _) = ready
                .wait_timeout_while(complete, std::time::Duration::from_secs(5), |done| !*done)
                .unwrap();
            if *complete {
                Ok(())
            } else {
                Err(current_language()
                    .text(
                        "Capselle timed out while stopping keyboard mapping.",
                        "Capselle 后台未能及时停止键位映射。",
                        "Capselle 背景服務未能及時停止按鍵對應。",
                        "Capselle 背景服務未能及時停止按鍵對應。",
                    )
                    .into())
            }
        }
        Request::SetTray { visible } => {
            state.tray_wanted.store(visible, Ordering::Relaxed);
            Ok(())
        }
    };
    Response {
        ok: result.is_ok(),
        message: result.err().unwrap_or_else(|| "ok".into()),
        status: Some(status(state, ui)),
    }
}
fn status(state: &AgentState, include_capture: bool) -> Status {
    refresh_p99();
    let (private, working) = memory_usage();
    let profile = state
        .profile
        .read()
        .map(|p| p.profile.id.clone())
        .unwrap_or_default();
    Status {
        running: !state.exit.load(Ordering::Relaxed),
        paused: PAUSED.load(Ordering::Relaxed),
        elevated: elevated(),
        profile,
        last_error: state.last_error.lock().ok().and_then(|v| v.clone()).or_else(|| {
            INPUT_FAILED.load(Ordering::Relaxed).then(|| current_language().text(
                "Windows blocked simulated input; mapping is paused. Restart the input service to restore it.",
                "Windows 阻止了模拟输入，映射已暂停。请重启输入服务恢复。",
                "Windows 阻擋了模擬輸入，按鍵對應已暫停。請重新啟動輸入服務以恢復。",
                "Windows 封鎖了模擬輸入，按鍵對應已暫停。請重新啟動輸入服務以恢復。",
            ).into())
        }),
        callbacks: CALLBACKS.load(Ordering::Relaxed),
        p99_us: P99_NS.load(Ordering::Relaxed) as f64 / 1000.0,
        queue_dropped: DROPPED.load(Ordering::Relaxed)
            + state.queue_dropped.load(Ordering::Relaxed),
        hook_installs: HOOK_INSTALLS.load(Ordering::Relaxed) as u32,
        private_bytes: private,
        working_set: working,
        captured: (include_capture && CAPTURE_COMPLETE.load(Ordering::Acquire)).then_some(CapturedKey {
            scan_code: CAPTURE_SCAN.load(Ordering::Relaxed) as u16,
            modifier_mask: CAPTURE_MODIFIERS.load(Ordering::Relaxed) as u16,
            mode: if CAPTURE_WINDOW_PREFIX.load(Ordering::Relaxed) {
                CaptureMode::WindowPrefix
            } else {
                CaptureMode::Key
            },
            caps: CAPTURE_CAPS.load(Ordering::Relaxed),
        }),
        capture_cancelled: include_capture && CAPTURE_CANCELLED.load(Ordering::Relaxed),
    }
}
fn action_worker(rx: mpsc::Receiver<HookWork>, state: Arc<AgentState>) {
    while let Ok(job) = rx.recv() {
        let action = job.profile.actions[job.action].action.clone();
        if let Err(e) = execute(&action, &job.profile.profile, &state) {
            *state.last_error.lock().unwrap() = Some(e);
        }
    }
}
fn execute(
    action: &Action,
    profile: &Profile,
    state: &AgentState,
) -> std::result::Result<(), String> {
    match action {
        Action::Builtin { id } if id.starts_with("window.") => {
            Err("Window actions require a direct Caps + mouse binding.".into())
        }
        Action::Builtin { .. } => Ok(()),
        Action::ActionSequence { actions } => {
            for a in actions {
                execute(a, profile, state)?
            }
            Ok(())
        }
        Action::Open { target } => open_target(target),
        Action::Program { path, args } => launch_program(path, args),
        Action::Shell {
            program,
            args,
            authorized,
        } => {
            if !authorized {
                return Err(current_language()
                    .text(
                        "The profile does not explicitly authorize this command.",
                        "此命令未得到配置文件的明确授权。",
                        "設定檔未明確授權執行此指令。",
                        "設定檔未明確授權執行此命令。",
                    )
                    .into());
            }
            launch_program(program, args)
        }
        Action::SendKeys { chords, repeat } => {
            let action = Action::SendKeys {
                chords: chords.clone(),
                repeat: *repeat,
            };
            let prepared = capselle_engine::prepare(action);
            send_output(
                &prepared.output,
                PHYSICAL_MODIFIERS.load(Ordering::Relaxed) as u16,
            )
            .map(|_| ())
        }
        Action::LayerPush { .. }
        | Action::LayerPop
        | Action::LayerToggle { .. }
        | Action::LayerSwap { .. }
        | Action::Noop
        | Action::Continue
        | Action::Block
        | Action::PassToOs => {
            let _ = profile;
            Ok(())
        }
    }
}
fn show_medium_agent(exe: &Path, args: &str) -> std::result::Result<(), String> {
    let shell = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetShellWindow() };
    if shell.is_null() {
        return Err(current_language()
            .text(
                "File Explorer is unavailable.",
                "文件资源管理器不可用。",
                "檔案總管暫時無法使用。",
                "檔案總管目前無法使用。",
            )
            .into());
    }
    unsafe {
        let mut pid = 0;
        windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(shell, &mut pid);
        let p = windows_sys::Win32::System::Threading::OpenProcess(
            windows_sys::Win32::System::Threading::PROCESS_QUERY_LIMITED_INFORMATION,
            0,
            pid,
        );
        let mut token = std::ptr::null_mut();
        if p.is_null()
            || windows_sys::Win32::System::Threading::OpenProcessToken(
                p,
                windows_sys::Win32::Security::TOKEN_QUERY
                    | windows_sys::Win32::Security::TOKEN_DUPLICATE
                    | windows_sys::Win32::Security::TOKEN_ASSIGN_PRIMARY,
                &mut token,
            ) == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
        if !p.is_null() {
            windows_sys::Win32::Foundation::CloseHandle(p);
        }
        let app = wide(&exe.to_string_lossy());
        let mut command = wide(&format!("\"{}\" {args}", exe.display()));
        let mut si = windows_sys::Win32::System::Threading::STARTUPINFOW::default();
        si.cb = std::mem::size_of_val(&si) as u32;
        let mut pi = windows_sys::Win32::System::Threading::PROCESS_INFORMATION::default();
        let ok = windows_sys::Win32::System::Threading::CreateProcessWithTokenW(
            token,
            0,
            app.as_ptr(),
            command.as_mut_ptr(),
            0,
            std::ptr::null(),
            std::ptr::null(),
            &si,
            &mut pi,
        ) != 0;
        windows_sys::Win32::Foundation::CloseHandle(token);
        if ok {
            windows_sys::Win32::Foundation::CloseHandle(pi.hProcess);
            windows_sys::Win32::Foundation::CloseHandle(pi.hThread);
            Ok(())
        } else {
            Err(std::io::Error::last_os_error().to_string())
        }
    }
}
