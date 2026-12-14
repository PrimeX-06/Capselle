use capselle_engine::{CompiledProfile, Engine, KeyEvent, Output};
use capselle_model::{Action, Language, key_name, localized_actions};
use std::{
    cell::RefCell,
    fmt::Write,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{
        LibraryLoader::GetModuleHandleW, StationsAndDesktops::*, SystemInformation::GetTickCount64,
        Threading::GetCurrentThreadId,
    },
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
pub static FOREGROUND: AtomicIsize = AtomicIsize::new(0);
pub static FOREGROUND_READY: AtomicBool = AtomicBool::new(false);
pub static PHYSICAL_MODIFIERS: AtomicU64 = AtomicU64::new(0);
pub static PAUSED: AtomicBool = AtomicBool::new(false);
pub static CALLBACKS: AtomicU64 = AtomicU64::new(0);
pub static DROPPED: AtomicU64 = AtomicU64::new(0);
pub static P99_NS: AtomicU64 = AtomicU64::new(0);
pub static HOOK_INSTALLS: AtomicU64 = AtomicU64::new(0);
pub static LATENCY_BINS: [AtomicU64; 64] = [const { AtomicU64::new(0) }; 64];
pub static CAPTURE_SCAN: AtomicU64 = AtomicU64::new(0);
pub static CAPTURE_MODIFIERS: AtomicU64 = AtomicU64::new(0);
pub static CAPTURE_CANCELLED: AtomicBool = AtomicBool::new(false);
pub static INPUT_FAILED: AtomicBool = AtomicBool::new(false);

// Published by the Agent after validation. Only the message loop and error
// reporting use this snapshot, never the low-level keyboard callback.
static AGENT_LANGUAGE: RwLock<Option<Language>> = RwLock::new(None);

pub fn set_agent_language(language: Language) {
    *AGENT_LANGUAGE.write().unwrap() = Some(language.resolved());
}

pub(crate) fn agent_language() -> Option<Language> {
    *AGENT_LANGUAGE.read().unwrap()
}

pub struct HookWork {
    pub profile: Arc<CompiledProfile>,
    pub action: usize,
    pub modifiers: u16,
}
pub enum HookControl {
    Replace(Arc<CompiledProfile>),
    Foreground {
        mask: u32,
        hwnd: isize,
        bypass: bool,
    },
    Pause(bool),
    SuspendSession,
    Capture {
        enabled: bool,
        allow_modifier: bool,
    },
    Restart {
        paused: Option<bool>,
        reply: SyncSender<Result<(), String>>,
    },
    Stop,
}
#[derive(Clone)]
pub struct HookController {
    pub thread_id: u32,
    tx: SyncSender<HookControl>,
}
impl HookController {
    pub fn restart(&self) -> Result<(), String> {
        // A manual service restart also restores mapping after an input error
        // left the engine paused. Automatic recovery retains the user's choice.
        self.restart_with_pause(Some(false))
    }

    pub fn recover_session(&self) -> Result<(), String> {
        self.restart_with_pause(None)
    }

    fn restart_with_pause(&self, paused: Option<bool>) -> Result<(), String> {
        let (reply, result) = mpsc::sync_channel(1);
        self.send(HookControl::Restart { paused, reply })?;
        result
            .recv_timeout(std::time::Duration::from_secs(2))
            .map_err(|_| {
                agent_language()
                    .unwrap_or_default()
                    .text(
                        "The input service did not confirm the restart.",
                        "输入服务未确认重启。",
                        "輸入服務未有確認重新啟動。",
                        "輸入服務未確認重新啟動。",
                    )
                    .to_string()
            })?
    }

    pub fn send(&self, c: HookControl) -> Result<(), String> {
        // Shutdown joins the worker, so a busy queue must never discard Stop.
        if matches!(c, HookControl::Stop) {
            self.tx.send(c).map_err(|e| e.to_string())?;
        } else {
            self.tx.try_send(c).map_err(|e| e.to_string())?;
        }
        if unsafe { PostThreadMessageW(self.thread_id, CONTROL_MESSAGE, 0, 0) } == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(())
    }
}
pub const CONTROL_MESSAGE: u32 = WM_APP + 45;
pub const FOREGROUND_MESSAGE: u32 = WM_APP + 46;
struct HookState {
    engine: Engine,
    work: SyncSender<HookWork>,
    pending: Option<Arc<CompiledProfile>>,
    capturing: bool,
    allow_modifier_capture: bool,
    capture_was_paused: bool,
    user_paused: bool,
    session_suspended: bool,
}
thread_local! {static STATE:RefCell<Option<HookState>>=const{RefCell::new(None)};}
fn apply_pending(s: &mut HookState) {
    if s.engine.quiescent() && !s.capturing {
        if let Some(config) = s.pending.take() {
            let paused = s.engine.paused;
            if s.engine.replace(config) {
                s.engine.pause(paused);
                FOREGROUND_READY.store(false, Ordering::Release);
                crate::post_native(101, FOREGROUND.load(Ordering::Relaxed));
            }
        }
    }
}
fn recover_input(s: &mut HookState, paused: Option<bool>, is_down: impl FnMut(u16) -> bool) {
    if let Some(paused) = paused {
        s.user_paused = paused;
    }
    if s.capturing {
        CAPTURE_SCAN.store(0, Ordering::Relaxed);
        CAPTURE_MODIFIERS.store(0, Ordering::Relaxed);
        CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
    }
    s.capturing = false;
    s.allow_modifier_capture = false;
    s.session_suspended = false;
    s.engine.reconcile_released(is_down);
    s.engine.pause(s.user_paused);
    INPUT_FAILED.store(false, Ordering::Relaxed);
    PAUSED.store(s.engine.paused, Ordering::Relaxed);
    PHYSICAL_MODIFIERS.store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
    apply_pending(s);
}

fn physical_key_down(scan: u16) -> bool {
    let scan = if scan & 256 != 0 {
        0xe000 | (scan & 255) as u32
    } else {
        scan as u32
    };
    let vk = unsafe { MapVirtualKeyW(scan, MAPVK_VSC_TO_VK_EX) };
    // Unknown scan codes retain their release ownership.
    vk == 0 || unsafe { GetAsyncKeyState(vk as i32) } < 0
}

/// GetAsyncKeyState is meaningful only on the active input desktop. Do not
/// reconcile held keys or reinstall the hook while Windows is still switching.
pub fn input_desktop_active() -> bool {
    unsafe {
        let input = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS);
        if input.is_null() {
            return false;
        }
        let current = GetThreadDesktop(GetCurrentThreadId());
        let name = |desktop| {
            let mut buffer = [0u16; 256];
            let mut needed = 0;
            (GetUserObjectInformationW(
                desktop,
                UOI_NAME,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                &mut needed,
            ) != 0)
                .then_some(buffer)
        };
        let active = name(input).zip(name(current)).is_some_and(|(a, b)| a == b);
        CloseDesktop(input);
        active
    }
}
pub struct HookSession {
    hook: HHOOK,
    receiver: Receiver<HookControl>,
    pub controller: HookController,
    pub installs: u32,
}
impl HookSession {
    pub fn install(
        config: Arc<CompiledProfile>,
        work: SyncSender<HookWork>,
    ) -> Result<Self, String> {
        let (tx, receiver) = mpsc::sync_channel(32);
        let thread_id = unsafe { GetCurrentThreadId() };
        let mut msg = MSG::default();
        unsafe { PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE) };
        STATE.with(|s| {
            *s.borrow_mut() = Some(HookState {
                engine: Engine::new(config),
                work,
                pending: None,
                capturing: false,
                allow_modifier_capture: false,
                capture_was_paused: false,
                user_paused: false,
                session_suspended: false,
            })
        });
        let hook = install_hook()?;
        Ok(Self {
            hook,
            receiver,
            controller: HookController { thread_id, tx },
            installs: 1,
        })
    }
    pub fn process_controls(&mut self) -> bool {
        let mut stop = false;
        for c in self.receiver.try_iter() {
            match c {
                HookControl::Stop => stop = true,
                HookControl::Restart { paused, reply } => {
                    if !input_desktop_active() {
                        let _ = reply.send(Err(agent_language()
                            .unwrap_or_default()
                            .text(
                                "Unlock Windows before restarting the input service.",
                                "请解锁 Windows 后重启输入服务。",
                                "請解鎖 Windows 後重新啟動輸入服務。",
                                "請解鎖 Windows 後重新啟動輸入服務。",
                            )
                            .into()));
                        continue;
                    }
                    // Both hooks run on this thread. Replace the old one before
                    // pumping more events, and keep it if installation fails.
                    let result = install_hook().map(|replacement| {
                        unsafe { UnhookWindowsHookEx(self.hook) };
                        self.hook = replacement;
                        self.installs += 1;
                        HOOK_INSTALLS.store(self.installs as u64, Ordering::Relaxed);
                    });
                    if result.is_ok() {
                        STATE.with(|slot| {
                            if let Some(s) = slot.borrow_mut().as_mut() {
                                recover_input(s, paused, physical_key_down);
                            }
                        });
                        FOREGROUND_READY.store(false, Ordering::Release);
                        crate::post_native(101, crate::foreground_window());
                    }
                    let _ = reply.send(result);
                }
                c => STATE.with(|s| {
                    if let Some(s) = s.borrow_mut().as_mut() {
                        match c {
                            HookControl::Replace(c) => s.pending = Some(c),
                            HookControl::Foreground { mask, hwnd, bypass } => {
                                FOREGROUND.store(hwnd, Ordering::Relaxed);
                                s.engine.set_app_mask(mask);
                                s.engine.set_bypass(bypass);
                                FOREGROUND_READY.store(true, Ordering::Release)
                            }
                            HookControl::Pause(p) => {
                                s.user_paused = p;
                                if s.capturing {
                                    s.capture_was_paused = p;
                                }
                                s.engine.pause(p || s.session_suspended || s.capturing);
                                PAUSED.store(s.engine.paused, Ordering::Relaxed)
                            }
                            HookControl::SuspendSession => {
                                s.session_suspended = true;
                                if s.capturing {
                                    s.capturing = false;
                                    s.allow_modifier_capture = false;
                                    CAPTURE_SCAN.store(0, Ordering::Relaxed);
                                    CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
                                }
                                s.engine.pause(true);
                                PAUSED.store(true, Ordering::Relaxed);
                            }
                            HookControl::Capture {
                                enabled: true,
                                allow_modifier,
                            } => {
                                if !s.session_suspended && s.engine.quiescent() {
                                    s.capturing = true;
                                    s.allow_modifier_capture = allow_modifier;
                                    s.capture_was_paused = s.engine.paused;
                                    s.engine.pause(true);
                                    CAPTURE_SCAN.store(0, Ordering::Relaxed);
                                    CAPTURE_CANCELLED.store(false, Ordering::Relaxed)
                                }
                            }
                            HookControl::Capture { enabled: false, .. } if s.capturing => {
                                if CAPTURE_SCAN.load(Ordering::Relaxed) == 0 {
                                    CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
                                }
                                s.capturing = false;
                                s.allow_modifier_capture = false;
                                s.engine.pause(s.capture_was_paused);
                                PAUSED.store(s.engine.paused, Ordering::Relaxed)
                            }
                            _ => {}
                        }
                        apply_pending(s)
                    }
                }),
            }
        }
        !stop
    }
    pub fn cancel_transient(&self) {
        STATE.with(|s| {
            if let Some(s) = s.borrow_mut().as_mut() {
                s.engine.cancel_transient()
            }
        })
    }
    pub fn tick(&self) -> bool {
        STATE.with(|s| {
            s.borrow_mut()
                .as_mut()
                .is_some_and(|s| s.engine.tick(unsafe { GetTickCount64() }))
        })
    }
    fn sequence_key(&self) -> Option<(usize, usize, Language)> {
        STATE.with(|slot| {
            let slot = slot.borrow();
            let (layer, node) = slot.as_ref()?.engine.sequence()?;
            Some((layer, node, agent_language().unwrap_or_default().resolved()))
        })
    }
    pub fn sequence_text(&self) -> Option<String> {
        let (li, ni, language) = self.sequence_key()?;
        STATE.with(|s| {
            let s = s.borrow();
            let s = s.as_ref()?;
            let l = &s.engine.config.layers[li];
            let mut text = String::from(language.text(
                "Caps · Esc to cancel\r\n\r\n",
                "Caps · Esc 取消\r\n\r\n",
                "Caps · Esc 取消\r\n\r\n",
                "Caps · Esc 取消\r\n\r\n",
            ));
            let mut actions = None;
            for (t, next) in &l.nodes[ni].edges {
                let n = &l.nodes[*next];
                let key = key_name(t.scan);
                let label = match n.action.map(|a| &s.engine.config.actions[a].action) {
                    Some(Action::Builtin { id }) => actions
                        .get_or_insert_with(|| localized_actions(language))
                        .iter()
                        .find(|a| a.id == *id)
                        .map_or(id.as_str(), |a| a.name.as_str()),
                    Some(action) => custom_action_label(action, language),
                    None => match key.as_str() {
                        "m" => language.text("Cursor", "光标移动", "游標移動", "游標移動"),
                        "s" => language.text("Text Selection", "文字选区", "文字選取", "文字選取"),
                        "e" => language.text("Editing", "删除与编辑", "刪除與編輯", "刪除與編輯"),
                        _ => language.text("More…", "更多…", "更多…", "更多…"),
                    },
                };
                let _ = write!(text, "{key}  {label}\r\n");
            }
            Some(text)
        })
    }
}
fn custom_action_label(action: &Action, language: Language) -> &'static str {
    match action {
        Action::SendKeys { .. } => language.text("Send keys", "发送按键", "傳送按鍵", "傳送按鍵"),
        Action::Open { .. } => language.text("Open", "打开", "開啟", "開啟"),
        Action::Program { .. } => language.text("Run program", "运行程序", "執行程式", "執行程式"),
        Action::Shell { .. } => language.text("Run command", "执行命令", "執行指令", "執行命令"),
        Action::ActionSequence { .. } => {
            language.text("Action sequence", "动作序列", "動作序列", "動作序列")
        }
        Action::LayerPush { .. } => language.text("Enter layer", "进入层", "進入層", "進入層"),
        Action::LayerPop => language.text("Leave layer", "退出层", "離開層", "離開層"),
        Action::LayerToggle { .. } | Action::LayerSwap { .. } => {
            language.text("Switch layer", "切换层", "切換層", "切換層")
        }
        Action::Continue => language.text("Continue", "继续", "繼續", "繼續"),
        Action::Block => language.text("Block", "拦截", "攔截", "攔截"),
        Action::PassToOs => language.text(
            "Pass to Windows",
            "交给 Windows",
            "交給 Windows",
            "交給 Windows",
        ),
        _ => language.text("No action", "无操作", "無動作", "無動作"),
    }
}
impl Drop for HookSession {
    fn drop(&mut self) {
        unsafe {
            if !self.hook.is_null() {
                UnhookWindowsHookEx(self.hook);
            }
        }
        STATE.with(|s| *s.borrow_mut() = None);
    }
}
pub struct HookService {
    pub controller: HookController,
    pub sequence: Arc<Mutex<Option<String>>>,
    handle: Option<std::thread::JoinHandle<()>>,
}
impl HookService {
    pub fn start(config: Arc<CompiledProfile>, work: SyncSender<HookWork>) -> Result<Self, String> {
        let (tx, rx) = mpsc::sync_channel(1);
        let sequence = Arc::new(Mutex::new(None));
        let hint = sequence.clone();
        let handle = std::thread::Builder::new()
            .name("Capselle hook".into())
            .stack_size(256 * 1024)
            .spawn(move || {
                let mut hook = match HookSession::install(config, work) {
                    Ok(h) => h,
                    Err(e) => {
                        let _ = tx.send(Err(e));
                        return;
                    }
                };
                let _ = tx.send(Ok(hook.controller.clone()));
                let mut timer = 0;
                let mut last_sequence = None;
                loop {
                    let mut msg = MSG::default();
                    if unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } <= 0 {
                        break;
                    }
                    if !hook.process_controls() {
                        break;
                    }
                    HOOK_INSTALLS.store(hook.installs as u64, Ordering::Relaxed);
                    if msg.message == FOREGROUND_MESSAGE
                        || msg.message == WM_TIMER
                        || msg.message == CONTROL_MESSAGE
                    {
                        hook.tick();
                        let sequence = hook.sequence_key();
                        let has_sequence = sequence.is_some();
                        if sequence != last_sequence {
                            let text = hook.sequence_text();
                            if let Ok(mut h) = hint.lock() {
                                *h = text;
                            }
                            last_sequence = sequence;
                        }
                        if has_sequence && timer == 0 {
                            timer = unsafe { SetTimer(std::ptr::null_mut(), 0, 100, None) }
                        } else if !has_sequence && timer != 0 {
                            unsafe {
                                KillTimer(std::ptr::null_mut(), timer);
                            }
                            timer = 0
                        }
                        crate::post_native(102, 0);
                    }
                    unsafe {
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }
                if timer != 0 {
                    unsafe {
                        KillTimer(std::ptr::null_mut(), timer);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let controller = rx.recv().map_err(|e| e.to_string())??;
        Ok(Self {
            controller,
            sequence,
            handle: Some(handle),
        })
    }
}
impl Drop for HookService {
    fn drop(&mut self) {
        let _ = self.controller.send(HookControl::Stop);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
fn install_hook() -> Result<HHOOK, String> {
    let h = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            GetModuleHandleW(std::ptr::null()),
            0,
        )
    };
    if h.is_null() {
        Err(std::io::Error::last_os_error().to_string())
    } else {
        Ok(h)
    }
}
unsafe extern "system" fn keyboard_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) };
    }
    let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
    if k.dwExtraInfo == crate::INJECTED_TAG {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) };
    }
    let started = Instant::now();
    let consumed = STATE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(s) = slot.as_mut() else { return false };
        let e = KeyEvent {
            scan: (k.scanCode as u16 & 255)
                | if k.flags & LLKHF_EXTENDED != 0 {
                    256
                } else {
                    0
                },
            down: k.flags & LLKHF_UP == 0,
            time_ms: unsafe { GetTickCount64() },
            own_injected: false,
        };
        if s.capturing {
            let mask = s.engine.modifiers();
            let modifier = capselle_model::modifier_for_scan(e.scan).is_some();
            if !CAPTURE_CANCELLED.load(Ordering::Relaxed)
                && CAPTURE_SCAN.load(Ordering::Relaxed) == 0
                && e.down
                && (!modifier || s.allow_modifier_capture)
            {
                if e.scan == 1 {
                    CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
                } else {
                    CAPTURE_MODIFIERS.store(mask as u64, Ordering::Relaxed);
                    CAPTURE_SCAN.store(e.scan as u64, Ordering::Relaxed);
                }
                unsafe {
                    PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
                }
            }
            s.engine.observe_passthrough(e.scan, e.down);
            PHYSICAL_MODIFIERS.store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
            return false;
        }
        let foreground_ready = FOREGROUND_READY.load(Ordering::Acquire);
        if e.scan == s.engine.config.caps_scan {
            for scan in [29, 0x11d, 42, 54, 56, 0x138, 0x15b, 0x15c] {
                s.engine.sync_modifier_state(scan, physical_key_down(scan));
            }
        }
        let mut d = if foreground_ready || e.scan == s.engine.config.caps_scan {
            s.engine.handle(e)
        } else {
            capselle_engine::Decision {
                consume: s.engine.pass_through(e),
                ..Default::default()
            }
        };
        PHYSICAL_MODIFIERS.store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
        if let Some(scan) = d.replay_down {
            if send_batch(&[Output { scan, down: true }], 0).is_err() {
                s.engine.pause(true);
                INPUT_FAILED.store(true, Ordering::Relaxed);
            }
        }
        if let Some(scan) = d.tap_scan {
            let mut output = [Output {
                scan: 0,
                down: false,
            }; 18];
            let output_len = modified_tap(scan, d.tap_modifiers, &mut output);
            if send_batch(&output[..output_len], s.engine.delivered_modifiers()).is_err() {
                s.engine.pause(true);
                INPUT_FAILED.store(true, Ordering::Relaxed);
            }
        }
        if let Some(a) = d.action {
            let prepared = &s.engine.config.actions[a];
            if !prepared.output.is_empty() {
                if send_batch(&prepared.output, s.engine.delivered_modifiers()).is_err() {
                    s.engine.pause(true);
                    INPUT_FAILED.store(true, Ordering::Relaxed);
                }
            } else if s
                .work
                .try_send(HookWork {
                    profile: s.engine.config.clone(),
                    action: a,
                    modifiers: s.engine.delivered_modifiers(),
                })
                .is_err()
            {
                s.engine.pass_current(e.scan);
                d.consume = false;
                DROPPED.fetch_add(1, Ordering::Relaxed);
            }
        }
        PAUSED.store(s.engine.paused, Ordering::Relaxed);
        if d.sequence_changed {
            unsafe {
                PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
            }
        }
        apply_pending(s);
        d.consume
    });
    let elapsed = started.elapsed().as_nanos() as u64;
    let bin = (63 - elapsed.max(1).leading_zeros()) as usize;
    LATENCY_BINS[bin].fetch_add(1, Ordering::Relaxed);
    CALLBACKS.fetch_add(1, Ordering::Relaxed);
    if consumed {
        1
    } else {
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) }
    }
}
pub fn refresh_p99() {
    let total = LATENCY_BINS
        .iter()
        .map(|x| x.load(Ordering::Relaxed))
        .sum::<u64>();
    if total == 0 {
        return;
    }
    let target = (total * 99).div_ceil(100);
    let mut n = 0;
    for (i, b) in LATENCY_BINS.iter().enumerate() {
        n += b.load(Ordering::Relaxed);
        if n >= target {
            P99_NS.store(1u64 << i, Ordering::Relaxed);
            break;
        }
    }
}
pub fn send_output(output: &[Output], physical_modifiers: u16) -> Result<usize, String> {
    send_batch(output, physical_modifiers).map_err(|error| {
        let language = agent_language().unwrap_or_default();
        match error {
            BatchError::Limit => language
                .text(
                    "Too many keystrokes in one batch.",
                    "单次发送的按键数量超出上限。",
                    "一次傳送的按鍵數目超出上限。",
                    "一次傳送的按鍵數量超出上限。",
                )
                .to_string(),
            BatchError::Partial(sent, total) => {
                let message = language.text(
                    "Windows may have blocked input due to UIPI or desktop isolation.",
                    "UIPI 或桌面隔离可能阻止了部分输入。",
                    "UIPI 或桌面隔離可能阻擋了部分輸入。",
                    "UIPI 或桌面隔離可能封鎖了部分輸入。",
                );
                format!("SendInput {sent}/{total} · {message}")
            }
        }
    })
}
enum BatchError {
    Limit,
    Partial(usize, usize),
}
/// One bounded SendInput batch. Physically held modifiers are temporarily released and
/// restored so injected chords do not send an unmatched release for a user's modifier.
fn send_batch(output: &[Output], physical_modifiers: u16) -> Result<usize, BatchError> {
    if output.len() > 496 {
        return Err(BatchError::Limit);
    }
    let mut batch = [INPUT::default(); 512];
    let mut n = 0;
    let physical = [
        (16, 29),
        (32, 0x11d),
        (64, 42),
        (128, 54),
        (256, 56),
        (512, 0x138),
        (1024, 0x15b),
        (2048, 0x15c),
    ];
    for (bit, scan) in physical {
        if physical_modifiers & bit != 0 {
            batch[n] = input(scan, false);
            n += 1
        }
    }
    for op in output {
        batch[n] = input(op.scan, op.down);
        n += 1
    }
    for (bit, scan) in physical {
        if physical_modifiers & bit != 0 {
            batch[n] = input(scan, true);
            n += 1
        }
    }
    let sent = unsafe { SendInput(n as u32, batch.as_ptr(), size_of::<INPUT>() as i32) } as usize;
    if sent == n {
        return Ok(n);
    }
    let mut repair = [INPUT::default(); 512];
    let mut r = 0;
    let mut held = [false; 512];
    for i in 0..sent {
        let k = unsafe { batch[i].Anonymous.ki };
        let scan = (k.wScan & 255)
            | if k.dwFlags & KEYEVENTF_EXTENDEDKEY != 0 {
                256
            } else {
                0
            };
        held[scan as usize] = k.dwFlags & KEYEVENTF_KEYUP == 0
    }
    for (i, h) in held.iter().enumerate() {
        if *h {
            repair[r] = input(i as u16, false);
            r += 1
        }
    }
    for (bit, scan) in physical {
        if physical_modifiers & bit != 0 {
            repair[r] = input(scan, true);
            r += 1
        }
    }
    if r > 0 {
        unsafe {
            SendInput(r as u32, repair.as_ptr(), size_of::<INPUT>() as i32);
        }
    }
    Err(BatchError::Partial(sent, n))
}

fn modified_tap(scan: u16, modifiers: u16, output: &mut [Output; 18]) -> usize {
    let physical = [
        (16, 29),
        (32, 0x11d),
        (64, 42),
        (128, 54),
        (256, 56),
        (512, 0x138),
        (1024, 0x15b),
        (2048, 0x15c),
    ];
    let mut len = 0;
    for (bit, key) in physical {
        if modifiers & bit != 0 {
            output[len] = Output {
                scan: key,
                down: true,
            };
            len += 1;
        }
    }
    output[len] = Output { scan, down: true };
    len += 1;
    output[len] = Output { scan, down: false };
    len += 1;
    for (bit, key) in physical.into_iter().rev() {
        if modifiers & bit != 0 {
            output[len] = Output {
                scan: key,
                down: false,
            };
            len += 1;
        }
    }
    len
}

fn input(scan: u16, down: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scan & 255,
                dwFlags: KEYEVENTF_SCANCODE
                    | (if scan & 256 != 0 {
                        KEYEVENTF_EXTENDEDKEY
                    } else {
                        0
                    })
                    | (if down { 0 } else { KEYEVENTF_KEYUP }),
                time: 0,
                dwExtraInfo: crate::INJECTED_TAG,
            },
        },
    }
}
