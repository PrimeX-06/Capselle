use capselle_model::Language;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::{
        OnceLock,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    Security::*,
    System::{
        LibraryLoader::GetModuleHandleW, ProcessStatus::*, Registry::*, RemoteDesktop::*,
        Threading::*,
    },
    UI::{
        Accessibility::*, HiDpi::*, Input::KeyboardAndMouse::GetDoubleClickTime, Shell::*,
        WindowsAndMessaging::*,
    },
};
use windows_sys::core::BOOL;

// The launcher and standalone tray preview have no running Agent in-process.
pub fn current_language() -> Language {
    if let Some(language) = crate::hook::agent_language() {
        return language;
    }
    capselle_model::read_settings(&capselle_model::config_dir())
        .map_or(Language::System, |settings| settings.language)
        .resolved()
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Read the Windows accent used by the shell and modern system controls.
/// The registry value is ARGB; the UI code uses the RGB portion for Fluent
/// focus, selection and active controls.
pub fn system_accent_color() -> u32 {
    unsafe {
        let mut value = 0xFF5874C9u32;
        let mut size = size_of::<u32>() as u32;
        let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent");
        let name = wide("AccentColorMenu");
        if RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        ) == 0
        {
            crate::accent_color_from_registry(value)
        } else {
            let mut color = 0xFF5874C9u32;
            let mut opaque = 0;
            if DwmGetColorizationColor(&mut color, &mut opaque) >= 0 {
                color & 0x00FF_FFFF
            } else {
                0x5874C9
            }
        }
    }
}
pub fn show_startup_error(message: &str) {
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(message).as_ptr(),
            wide("Capselle").as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}
pub fn elevated() -> bool {
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut e = TOKEN_ELEVATION::default();
        let mut n = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut e as *mut TOKEN_ELEVATION).cast(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut n,
        ) != 0;
        CloseHandle(token);
        ok && e.TokenIsElevated != 0
    }
}
pub fn memory_usage() -> (u64, u64) {
    unsafe {
        let mut p = PROCESS_MEMORY_COUNTERS_EX::default();
        p.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        if GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&mut p as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            p.cb,
        ) != 0
        {
            (p.PrivateUsage as u64, p.WorkingSetSize as u64)
        } else {
            (0, 0)
        }
    }
}
pub fn foreground_info(hwnd: isize) -> (String, String, u32) {
    unsafe {
        let hwnd = hwnd as HWND;
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let mut title = [0; 1024];
        let n = GetWindowTextW(hwnd, title.as_mut_ptr(), 1024).max(0) as usize;
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        let mut path = [0u16; 32768];
        let mut len = 32768;
        let exe = if !process.is_null() {
            let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len) != 0;
            CloseHandle(process);
            if ok {
                String::from_utf16_lossy(&path[..len as usize])
            } else {
                String::new()
            }
        } else {
            String::new()
        };
        (exe, String::from_utf16_lossy(&title[..n]), pid)
    }
}
pub fn is_fullscreen_window(hwnd: isize) -> bool {
    unsafe {
        let hwnd = hwnd as HWND;
        if hwnd.is_null() || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return false;
        }
        let mut window = RECT::default();
        if GetWindowRect(hwnd, &mut window) == 0 {
            return false;
        }
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() {
            return false;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }
        window.left <= info.rcMonitor.left
            && window.top <= info.rcMonitor.top
            && window.right >= info.rcMonitor.right
            && window.bottom >= info.rcMonitor.bottom
    }
}
pub fn process_image(pid: u32) -> Option<PathBuf> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut path = [0u16; 32768];
        let mut len = 32768;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len) != 0;
        CloseHandle(process);
        if ok {
            Some(PathBuf::from(String::from_utf16_lossy(
                &path[..len as usize],
            )))
        } else {
            None
        }
    }
}
fn settings_windows() -> Vec<HWND> {
    struct Search {
        executable: PathBuf,
        property: Vec<u16>,
        windows: Vec<HWND>,
    }
    unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = unsafe { &mut *(data as *mut Search) };
        if unsafe { GetPropW(hwnd, search.property.as_ptr()) }.is_null()
            || unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } & WS_EX_TOOLWINDOW as isize != 0
        {
            return 1;
        }
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if process_image(pid).is_some_and(|path| {
            path.to_string_lossy()
                .eq_ignore_ascii_case(&search.executable.to_string_lossy())
        }) {
            search.windows.push(hwnd);
        }
        1
    }
    let (Ok(executable), Some(property)) = (std::env::current_exe(), settings_window_property())
    else {
        return Vec::new();
    };
    let mut search = Search {
        executable,
        property,
        windows: Vec::new(),
    };
    unsafe { EnumWindows(Some(collect), &mut search as *mut Search as LPARAM) };
    search.windows
}

/// Forward the destination to the window's UI thread, including when minimized.
pub fn activate_settings_window(keys: bool) -> bool {
    for hwnd in settings_windows() {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            AllowSetForegroundWindow(pid);
            if PostMessageW(hwnd, SHOW_SETTINGS, keys as usize, 0) == 0 {
                continue;
            }
            SetForegroundWindow(hwnd);
            return true;
        }
    }
    false
}

pub fn close_settings_windows() {
    for hwnd in settings_windows() {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != GetCurrentProcessId() {
                PostMessageW(hwnd, EXIT_SETTINGS, 0, 0);
            }
        }
    }
}

const SHOW_SETTINGS: u32 = WM_APP + 52;
const EXIT_SETTINGS: u32 = WM_APP + 53;
static KEYS_REQUESTED: AtomicBool = AtomicBool::new(false);
static EXIT_REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn take_keys_request() -> bool {
    KEYS_REQUESTED.swap(false, Ordering::Relaxed)
}

pub fn settings_exit_requested() -> bool {
    EXIT_REQUESTED.load(Ordering::Relaxed)
}

fn settings_window_property() -> Option<Vec<u16>> {
    let pipe = crate::ipc::pipe_name().ok()?;
    Some(wide(&format!("Capselle.Settings.{pipe}")))
}
pub fn foreground_window() -> isize {
    unsafe { GetForegroundWindow() as isize }
}
pub fn open_target(target: &str) -> Result<(), String> {
    if elevated() {
        return Err(current_language()
            .text(
                "Opening targets is disabled in administrator mode.",
                "管理员模式下无法打开目标。",
                "管理員模式下無法開啟目標。",
                "系統管理員模式下無法開啟目標。",
            )
            .into());
    }
    shell_execute("open", Path::new(target), None)
}
pub fn launch_program(path: &str, args: &[String]) -> Result<(), String> {
    if elevated() {
        return Err(current_language()
            .text(
                "Running programs is disabled in administrator mode.",
                "管理员模式下无法运行程序。",
                "管理員模式下無法執行程式。",
                "系統管理員模式下無法執行程式。",
            )
            .into());
    }
    Command::new(path)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
pub fn elevate_agent(exe: &Path, args: &str) -> Result<(), String> {
    shell_execute("runas", exe, Some(args))
}
fn shell_execute(verb: &str, path: &Path, args: Option<&str>) -> Result<(), String> {
    let v = wide(verb);
    let p = wide(&path.to_string_lossy());
    let a = args.map(wide);
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            v.as_ptr(),
            p.as_ptr(),
            a.as_ref().map_or(std::ptr::null(), |v| v.as_ptr()),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as usize <= 32 {
        let message = current_language().text(
            "Windows could not open the target",
            "Windows 无法打开目标",
            "Windows 無法開啟目標",
            "Windows 無法開啟目標",
        );
        Err(format!("{message} (ShellExecute {})", result as usize))
    } else {
        Ok(())
    }
}
mod desktop;
pub use desktop::launch_desktop_settings;

pub fn show_settings(keys: bool) -> Result<(), String> {
    if activate_settings_window(keys) {
        return Ok(());
    }
    launch_settings(keys)
}

fn launch_settings(keys: bool) -> Result<(), String> {
    if elevated() {
        return launch_desktop_settings(keys);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = Command::new(exe);
    command.arg("--ui");
    if keys {
        command.arg("--cheatsheet");
    }
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|child| unsafe {
            AllowSetForegroundWindow(child.id());
        })
        .map_err(|error| error.to_string())
}
pub fn set_autostart(enabled: bool, exe: &Path) -> Result<(), String> {
    unsafe {
        let key_name = wide(r"Software\Microsoft\Windows\CurrentVersion\Run");
        let value = wide("Capselle");
        let mut key = std::ptr::null_mut();
        let status = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_name.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        );
        if status != 0 {
            let message = current_language().text(
                "Could not open the startup registry key",
                "无法打开启动项注册表项",
                "無法開啟啟動項目的登錄機碼",
                "無法開啟啟動項目的登錄機碼",
            );
            return Err(format!("{message} ({status})"));
        }
        let status = if enabled {
            let cmd = wide(&format!("\"{}\" --agent --hidden", exe.display()));
            RegSetValueExW(
                key,
                value.as_ptr(),
                0,
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteValueW(key, value.as_ptr())
        };
        RegCloseKey(key);
        if status == 0 || (!enabled && status == ERROR_FILE_NOT_FOUND) {
            Ok(())
        } else {
            let message = current_language().text(
                "Could not update the startup registry key",
                "无法更新启动项注册表项",
                "無法更新啟動項目的登錄機碼",
                "無法更新啟動項目的登錄機碼",
            );
            Err(format!("{message} ({status})"))
        }
    }
}
pub fn configure_elevated_autostart(enabled: bool, exe: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let task = format!("Capselle-{}", crate::user_sid()?);
    let mut cmd = Command::new("schtasks.exe");
    cmd.creation_flags(CREATE_NO_WINDOW);
    if enabled {
        cmd.args([
            "/Create",
            "/TN",
            &task,
            "/TR",
            &format!("\"{}\" --agent --hidden --elevated", exe.display()),
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/IT",
            "/F",
        ]);
    } else {
        cmd.args(["/Delete", "/TN", &task, "/F"]);
    }
    let result = cmd.output().map_err(|e| e.to_string())?;
    if result.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&result.stderr).into_owned())
    }
}

mod tray;
use tray::TrayMenu;

pub fn system_prefers_dark() -> bool {
    let mut light = 1u32;
    let mut size = size_of::<u32>() as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
            wide("AppsUseLightTheme").as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut light as *mut u32).cast(),
            &mut size,
        ) == ERROR_SUCCESS
            && light == 0
    }
}

static HOST_THREAD: AtomicU32 = AtomicU32::new(0);
static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
const TRAY_CALLBACK: u32 = WM_APP + 50;
const TRAY_ICON_ID: u32 = 1;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const REFRESH_TRAY: usize = 103;
const MENU_RESULT: usize = 104;
pub const TRAY_SETTINGS: u32 = 1;
pub const TRAY_KEYS: u32 = 2;
pub const TRAY_TOGGLE_PAUSE: u32 = 3;
pub const TRAY_RESTART: u32 = 4;
pub const TRAY_EXIT: u32 = 5;
pub const TRAY_MENU: u32 = 7;
pub const NATIVE_EVENT: u32 = WM_APP + 51;
#[derive(Clone, Copy, Debug)]
pub enum NativeEvent {
    Sequence,
    Foreground(isize),
    Tray(u32),
    Session(bool),
    Tick(u32),
    Quit,
    Other,
}
pub struct NativeHost {
    hwnd: HWND,
    event_hook: HWINEVENTHOOK,
    tray: bool,
    language: Language,
    menu: Option<TrayMenu>,
    pending_settings: Option<(bool, std::time::Instant)>,
    tray_filter_error: Option<std::io::Error>,
    last_click: Option<(u32, u32)>,
    overlay: HWND,
}
impl NativeHost {
    pub fn new(show_tray: bool) -> Result<Self, String> {
        let mut host = Self::tray_window(show_tray)?;
        unsafe {
            WTSRegisterSessionNotification(host.hwnd, NOTIFY_FOR_THIS_SESSION);
            host.event_hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                std::ptr::null_mut(),
                Some(foreground_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );
        }
        Ok(host)
    }

    /// Create just the tray message window, without monitoring foreground changes.
    pub fn tray_window(show_tray: bool) -> Result<Self, String> {
        HOST_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::Relaxed);
        let class = wide("Capselle.Agent");
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                style: CS_DBLCLKS,
                lpfnWndProc: Some(host_proc),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..Default::default()
            };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let taskbar_created = *TASKBAR_CREATED
                .get_or_init(|| RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
            // Explorer runs at medium integrity even when the Agent is elevated.
            // Only the two shell notifications may cross that boundary.
            let mut tray_filter_error = None;
            if elevated() {
                for message in [TRAY_CALLBACK, taskbar_created] {
                    if message != 0
                        && ChangeWindowMessageFilterEx(
                            hwnd,
                            message,
                            MSGFLT_ALLOW,
                            std::ptr::null_mut(),
                        ) == 0
                    {
                        tray_filter_error = Some(std::io::Error::last_os_error());
                    }
                }
            }
            SetTimer(hwnd, 2, 500, None);
            let mut host = Self {
                hwnd,
                event_hook: std::ptr::null_mut(),
                tray: false,
                language: current_language(),
                menu: None,
                pending_settings: None,
                tray_filter_error,
                last_click: None,
                overlay: std::ptr::null_mut(),
            };
            host.set_tray(show_tray);
            Ok(host)
        }
    }
    pub fn tray_filter_error(&self) -> Option<&std::io::Error> {
        self.tray_filter_error.as_ref()
    }
    fn tray_icon_data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_ICON_ID,
            ..Default::default()
        }
    }
    fn set_tip(&self, data: &mut NOTIFYICONDATAW) {
        let tip = self.language.text(
            "Capselle · Caps navigation",
            "Capselle · Caps 导航",
            "Capselle · Caps 導覽",
            "Capselle · Caps 導覽",
        );
        data.uFlags |= NIF_TIP | NIF_SHOWTIP;
        for (dest, unit) in data.szTip.iter_mut().zip(tip.encode_utf16()) {
            *dest = unit;
        }
    }
    pub fn set_language(&mut self, language: Language) {
        let language = language.resolved();
        if self.language == language {
            return;
        }
        self.language = language;
        if let Some(menu) = &self.menu {
            menu.set_language(language);
        }
        if self.tray {
            let mut data = self.tray_icon_data();
            self.set_tip(&mut data);
            if unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) } == 0 {
                self.tray = false;
                self.set_tray(true);
            }
        }
    }
    pub fn set_tray(&mut self, visible: bool) {
        if visible == self.tray {
            return;
        }
        unsafe {
            let mut data = self.tray_icon_data();
            self.last_click = None;
            if visible {
                data.uFlags = NIF_MESSAGE | NIF_ICON;
                data.uCallbackMessage = TRAY_CALLBACK;
                data.hIcon = brand_icon(GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()));
                self.set_tip(&mut data);
                self.tray = Shell_NotifyIconW(NIM_ADD, &data) != 0
                    || Shell_NotifyIconW(NIM_MODIFY, &data) != 0;
                if self.tray {
                    data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                    Shell_NotifyIconW(NIM_SETVERSION, &data);
                }
            } else {
                self.menu = None;
                self.pending_settings = None;
                Shell_NotifyIconW(NIM_DELETE, &data);
                self.tray = false;
            }
        }
    }

    pub fn tray_notice(&self, message: &str, error: bool) {
        if !self.tray {
            return;
        }
        unsafe {
            let mut data = self.tray_icon_data();
            data.uFlags = NIF_INFO;
            data.dwInfoFlags = if error { NIIF_ERROR } else { NIIF_INFO };
            let title = wide("Capselle");
            data.szInfoTitle[..title.len()].copy_from_slice(&title);
            let text = wide(message);
            let len = text.len().min(data.szInfo.len() - 1);
            data.szInfo[..len].copy_from_slice(&text[..len]);
            Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    pub fn open_tray_settings(&mut self, keys: bool) -> Result<(), String> {
        let _menu = self.menu.take();
        if activate_settings_window(keys) {
            self.pending_settings = None;
            return Ok(());
        }
        if let Some((destination, _)) = &mut self.pending_settings {
            *destination = keys;
            return Ok(());
        }
        launch_settings(keys)?;
        self.pending_settings = Some((keys, std::time::Instant::now()));
        Ok(())
    }

    fn check_settings_window(&mut self) {
        let Some((keys, started)) = self.pending_settings else {
            return;
        };
        // ShellExecute can succeed before GPUI creates its window. Forward the
        // most recent destination once the window is ready, including a cold start.
        if activate_settings_window(keys) {
            self.pending_settings = None;
        } else if started.elapsed() >= std::time::Duration::from_secs(6) {
            self.pending_settings = None;
            self.tray_notice(
                self.language.text(
                    "Settings could not open. Please reopen Capselle.",
                    "设置窗口未能启动，请重新打开 Capselle。",
                    "未能開啟設定視窗，請重新開啟 Capselle。",
                    "無法開啟設定視窗，請重新開啟 Capselle。",
                ),
                true,
            );
        }
    }

    pub fn show_tray_menu(
        &mut self,
        paused: bool,
        settings: &capselle_model::Settings,
    ) -> Result<(), String> {
        self.set_language(settings.language);
        if !self.tray {
            return Ok(());
        }
        if let Some(menu) = &self.menu {
            menu.activate();
        } else {
            self.menu = Some(TrayMenu::open(paused, settings)?);
        }
        Ok(())
    }

    pub fn next_event(&mut self) -> NativeEvent {
        unsafe {
            let mut msg = MSG::default();
            if GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) <= 0 {
                return NativeEvent::Quit;
            }
            let event = match msg.message {
                NATIVE_EVENT if msg.hwnd.is_null() => match msg.wParam {
                    0 => NativeEvent::Other,
                    100 => NativeEvent::Session(msg.lParam != 0),
                    101 => NativeEvent::Foreground(msg.lParam),
                    102 => NativeEvent::Sequence,
                    MENU_RESULT => {
                        let Some(command) = self.menu.as_ref().and_then(TrayMenu::result) else {
                            return NativeEvent::Other;
                        };
                        // Keep foreground ownership until the UI launch request
                        // has been handed to the receiving window or Explorer.
                        if !matches!(command, TRAY_SETTINGS | TRAY_KEYS) {
                            self.menu = None;
                        }
                        if self.tray && command != 0 {
                            NativeEvent::Tray(command)
                        } else {
                            NativeEvent::Other
                        }
                    }
                    REFRESH_TRAY => {
                        if self.tray {
                            self.tray = false;
                            self.set_tray(true);
                        }
                        NativeEvent::Other
                    }
                    id if matches!(id as u32, TRAY_SETTINGS | TRAY_MENU) => {
                        let action = id as u32;
                        // A single gesture can produce both mouse and semantic callbacks.
                        let repeated = self.last_click.is_some_and(|(last, time)| {
                            last == action && msg.time.wrapping_sub(time) <= GetDoubleClickTime()
                        });
                        if !self.tray || repeated {
                            NativeEvent::Other
                        } else {
                            if action == TRAY_SETTINGS {
                                self.menu = None;
                            }
                            self.last_click = Some((action, msg.time));
                            NativeEvent::Tray(action)
                        }
                    }
                    v => NativeEvent::Tray(v as u32),
                },
                WM_TIMER => {
                    if msg.hwnd == self.hwnd && msg.wParam == 2 {
                        self.check_settings_window();
                    }
                    NativeEvent::Tick(msg.wParam as u32)
                }
                _ => NativeEvent::Other,
            };
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            event
        }
    }
    pub fn sequence_hint(&mut self, text: Option<&str>) {
        unsafe {
            if let Some(text) = text {
                if self.overlay.is_null() {
                    let class = wide("STATIC");
                    let t = wide(text);
                    let mut p = POINT::default();
                    GetCursorPos(&mut p);
                    self.overlay = CreateWindowExW(
                        WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                        class.as_ptr(),
                        t.as_ptr(),
                        WS_POPUP | WS_BORDER,
                        p.x.min(GetSystemMetrics(SM_CXSCREEN) - 440).max(0),
                        p.y.min(GetSystemMetrics(SM_CYSCREEN) - 360).max(0),
                        430,
                        340,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        GetModuleHandleW(std::ptr::null()),
                        std::ptr::null(),
                    );
                    ShowWindow(self.overlay, SW_SHOWNOACTIVATE);
                } else {
                    SetWindowTextW(self.overlay, wide(text).as_ptr());
                }
                SetTimer(self.hwnd, 1, 100, None);
            } else {
                if !self.overlay.is_null() {
                    DestroyWindow(self.overlay);
                    self.overlay = std::ptr::null_mut();
                }
                KillTimer(self.hwnd, 1);
            }
        }
    }
}
impl Drop for NativeHost {
    fn drop(&mut self) {
        self.set_tray(false);
        self.sequence_hint(None);
        unsafe {
            if !self.event_hook.is_null() {
                UnhookWinEvent(self.event_hook);
            }
            WTSUnRegisterSessionNotification(self.hwnd);
            DestroyWindow(self.hwnd);
        }
    }
}
unsafe extern "system" fn foreground_proc(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    crate::FOREGROUND_READY.store(false, Ordering::Release);
    crate::FOREGROUND.store(hwnd as isize, Ordering::Relaxed);
    post_native(101, hwnd as isize);
}
unsafe extern "system" fn host_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        TRAY_CALLBACK => {
            // v4 packs the icon ID and event into lParam. Legacy shells use wParam for the ID.
            let packed_id = (l as u32) >> 16;
            let id = if packed_id == 0 {
                w
            } else {
                packed_id as usize
            };
            if id == TRAY_ICON_ID as usize {
                match l as u32 & 0xffff {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK | NIN_SELECT | NIN_KEYSELECT => {
                        post_native(TRAY_SETTINGS as usize, 0);
                    }
                    WM_RBUTTONUP | WM_CONTEXTMENU => post_native(TRAY_MENU as usize, 0),
                    _ => {}
                }
            }
            0
        }
        m if m != 0 && TASKBAR_CREATED.get() == Some(&m) => {
            post_native(REFRESH_TRAY, 0);
            0
        }
        WM_WTSSESSION_CHANGE => {
            if w as u32 == WTS_SESSION_LOCK {
                post_native(100, 1)
            } else if w as u32 == WTS_SESSION_UNLOCK {
                post_native(100, 0)
            }
            0
        }
        WM_CLOSE => {
            post_native(TRAY_EXIT as usize, 0);
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w, l) },
    }
}
pub fn post_native(command: usize, value: isize) {
    unsafe {
        PostThreadMessageW(
            HOST_THREAD.load(Ordering::Relaxed),
            NATIVE_EVENT,
            command,
            value,
        );
    }
}
pub fn transparency_available() -> bool {
    unsafe {
        let mut composition = 0;
        DwmIsCompositionEnabled(&mut composition) >= 0 && composition != 0
    }
}

/// DWM system-backdrop constants: Acrylic, Mica, Mica Alt and no backdrop.
pub fn system_backdrop_type(material: &str) -> u32 {
    match material {
        "acrylic" => 3,  // DWMSBT_TRANSIENTWINDOW
        "mica" => 2,     // DWMSBT_MAINWINDOW
        "mica_alt" => 4, // DWMSBT_TABBEDWINDOW
        _ => 1,          // DWMSBT_NONE
    }
}

/// Keep native taskbar minimize/restore while GPUI draws the title bar.
pub fn style_settings_window(handle: isize, material: &str, dark: bool) -> bool {
    let hwnd = handle as HWND;
    unsafe {
        // GPUI uses WS_EX_TOOLWINDOW for popups, even when they share the window class.
        if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TOOLWINDOW as isize != 0 {
            return apply_backdrop(hwnd, material, dark);
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let integrated_style = (style | (WS_SYSMENU | WS_MINIMIZEBOX) as isize)
            & !((WS_CAPTION | WS_MAXIMIZEBOX) as isize);
        if style != integrated_style {
            SetWindowLongPtrW(hwnd, GWL_STYLE, integrated_style);
        }
        if let Some(property) = settings_window_property() {
            SetPropW(hwnd, property.as_ptr(), 1usize as HANDLE);
        }
        SetWindowSubclass(hwnd, Some(settings_window_proc), 1, 0);
        set_window_icons(hwnd, GetDpiForWindow(hwnd));
    }
    apply_backdrop(hwnd, material, dark)
}

fn set_window_icons(hwnd: HWND, dpi: u32) {
    for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
        let icon = brand_icon(unsafe { GetSystemMetricsForDpi(metric, dpi) });
        if !icon.is_null() {
            unsafe { SendMessageW(hwnd, WM_SETICON, kind as WPARAM, icon as LPARAM) };
        }
    }
}

unsafe extern "system" fn settings_window_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    match msg {
        SHOW_SETTINGS => {
            if w != 0 {
                KEYS_REQUESTED.store(true, Ordering::Relaxed);
            }
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                } else if IsWindowVisible(hwnd) == 0 {
                    ShowWindow(hwnd, SW_SHOW);
                }
                SetForegroundWindow(hwnd);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            return 0;
        }
        EXIT_SETTINGS => {
            EXIT_REQUESTED.store(true, Ordering::Relaxed);
            unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) };
            return 0;
        }
        // Explorer can request an icon for a different monitor than the window.
        WM_GETICON if l > 0 => {
            let metric = match w as u32 {
                ICON_SMALL | ICON_SMALL2 => SM_CXSMICON,
                ICON_BIG => SM_CXICON,
                _ => return unsafe { DefSubclassProc(hwnd, msg, w, l) },
            };
            let icon = brand_icon(unsafe { GetSystemMetricsForDpi(metric, l as u32) });
            if !icon.is_null() {
                return icon as LRESULT;
            }
        }
        WM_DPICHANGED => set_window_icons(hwnd, (w & 0xffff) as u32),
        WM_NCDESTROY => unsafe {
            RemoveWindowSubclass(hwnd, Some(settings_window_proc), id);
            if let Some(property) = settings_window_property() {
                RemovePropW(hwnd, property.as_ptr());
            }
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, w, l) }
}

fn apply_backdrop(hwnd: HWND, material: &str, dark: bool) -> bool {
    use std::ffi::c_void;
    #[repr(C)]
    struct Margins {
        left: i32,
        right: i32,
        top: i32,
        bottom: i32,
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmExtendFrameIntoClientArea(hwnd: HWND, margins: *const Margins) -> i32;
    }
    unsafe {
        let immersive = i32::from(dark);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&immersive as *const i32).cast::<c_void>(),
            size_of::<i32>() as u32,
        );
        let backdrop = system_backdrop_type(material);
        let supported = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&backdrop as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        ) >= 0;
        let margin = if supported && material != "solid" {
            -1
        } else {
            0
        };
        let _ = DwmExtendFrameIntoClientArea(
            hwnd,
            &Margins {
                left: margin,
                right: margin,
                top: margin,
                bottom: margin,
            },
        );
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
        supported || material == "solid"
    }
}

/// Prefer an exact frame, then scale down the next larger frame for custom DPI.
pub fn brand_icon(size: i32) -> HICON {
    use std::{
        collections::HashMap,
        sync::{Mutex, OnceLock},
    };
    static ICONS: OnceLock<Mutex<HashMap<i32, usize>>> = OnceLock::new();
    if !(1..=256).contains(&size) {
        return std::ptr::null_mut();
    }
    let cache = ICONS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut icons = cache.lock().unwrap();
    *icons.entry(size).or_insert_with(|| {
        let bytes = include_bytes!("../../../assets/capselle.ico");
        let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let frame = bytes[6..]
            .chunks_exact(16)
            .take(count)
            .map(|entry| {
                let width = if entry[0] == 0 { 256 } else { entry[0] as i32 };
                (width, entry)
            })
            .filter(|(width, _)| *width >= size)
            .min_by_key(|(width, _)| *width);
        let Some((_, entry)) = frame else {
            return 0;
        };
        let length = u32::from_le_bytes(entry[8..12].try_into().unwrap());
        let start = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        let data = &bytes[start..start + length as usize];
        unsafe {
            CreateIconFromResourceEx(
                data.as_ptr(),
                length,
                1,
                0x00030000,
                size,
                size,
                LR_DEFAULTCOLOR,
            ) as usize
        }
    }) as HICON
}
