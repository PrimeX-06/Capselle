use crate::protocol::CaptureMode;
use capselle_engine::{CompiledProfile, Engine, KeyEvent, Output};
use capselle_model::{Action, InjectionMethod, Language, key_name, localized_actions};
use std::{
    cell::RefCell,
    fmt::Write,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicU64, Ordering},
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
static INJECTION_METHOD: AtomicU8 = AtomicU8::new(InjectionMethod::ScanCode as u8);
pub static PAUSED: AtomicBool = AtomicBool::new(false);
pub static CALLBACKS: AtomicU64 = AtomicU64::new(0);
pub static DROPPED: AtomicU64 = AtomicU64::new(0);
pub static P99_NS: AtomicU64 = AtomicU64::new(0);
pub static HOOK_INSTALLS: AtomicU64 = AtomicU64::new(0);
pub static LATENCY_BINS: [AtomicU64; 64] = [const { AtomicU64::new(0) }; 64];
pub static CAPTURE_SCAN: AtomicU64 = AtomicU64::new(0);
pub static CAPTURE_MODIFIERS: AtomicU64 = AtomicU64::new(0);
pub static CAPTURE_COMPLETE: AtomicBool = AtomicBool::new(false);
pub static CAPTURE_CAPS: AtomicBool = AtomicBool::new(false);
pub static CAPTURE_WINDOW_PREFIX: AtomicBool = AtomicBool::new(false);
pub fn set_injection_method(method: InjectionMethod) {
    INJECTION_METHOD.store(method as u8, Ordering::Release);
}
fn injection_method() -> InjectionMethod {
    match INJECTION_METHOD.load(Ordering::Acquire) {
        1 => InjectionMethod::VirtualKey,
        2 => InjectionMethod::Legacy,
        _ => InjectionMethod::ScanCode,
    }
}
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
        fullscreen: bool,
    },
    DisableHotkeysFullscreen(bool),
    Pause(bool),
    SuspendSession,
    Capture {
        enabled: bool,
        mode: CaptureMode,
        allow_modifier: bool,
    },
    SubmitCapture,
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
    // Use the VK Windows actually delivered (layout and NumLock dependent).
    virtual_keys: [u8; 512],
    work: SyncSender<HookWork>,
    pending: Option<Arc<CompiledProfile>>,
    capturing: bool,
    capture_mode: CaptureMode,
    allow_modifier_capture: bool,
    window_prefix_capture: WindowPrefixCapture,
    capture_started: Option<Instant>,
    deferred_win: Option<DeferredWin>,
    user_paused: bool,
    session_suspended: bool,
    window_input: crate::window_ops::WindowInput,
    foreground_target: Option<crate::window_ops::TargetIdentity>,
    foreground_bypass: bool,
    foreground_fullscreen: bool,
    disable_hotkeys_fullscreen: bool,
    drag: Option<ActiveDrag>,
    mouse_state: capselle_engine::mouse::MouseState,
    drag_point: crate::window_ops::ScreenPoint,
    pending_wheels: [Option<PendingWheel>; 8],
}
#[derive(Clone, Copy)]
struct DeferredWin {
    scan: u16,
    used: bool,
}

impl HookState {
    fn refresh_bypass(&mut self) {
        self.engine.set_bypass(
            self.foreground_bypass
                || (self.disable_hotkeys_fullscreen && self.foreground_fullscreen),
        );
    }

    fn finish_capture(&mut self) {
        if !CAPTURE_COMPLETE.load(Ordering::Acquire) {
            CAPTURE_CANCELLED.store(true, Ordering::Release);
        }
        self.capturing = false;
        self.capture_started = None;
        self.capture_mode = CaptureMode::Key;
        self.allow_modifier_capture = false;
    }

    fn use_window_prefix(&mut self, modifiers: u16) -> u16 {
        if let Some(win) = &mut self.deferred_win {
            win.used = true;
            return modifiers & !(8 | 1024 | 2048);
        }
        modifiers
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct WindowPrefixCapture {
    held_modifiers: u16,
    selected_modifiers: u16,
    caps_held: bool,
    caps: bool,
    caps_owned: bool,
    invalid: bool,
}
impl WindowPrefixCapture {
    fn held(self) -> bool {
        self.held_modifiers != 0 || self.caps_held
    }
}
struct PrefixCaptureStep {
    consume: bool,
    complete: Option<(u16, bool)>,
    reject: bool,
}

fn update_window_prefix_capture(
    capture: &mut WindowPrefixCapture,
    event: KeyEvent,
    caps_scan: u16,
) -> PrefixCaptureStep {
    let is_caps = event.scan == caps_scan;
    let modifier = (!is_caps)
        .then(|| capselle_model::modifier_for_scan(event.scan))
        .flatten();
    if !is_caps && modifier.is_none() {
        if event.down {
            capture.invalid = true;
        }
        return PrefixCaptureStep {
            consume: false,
            complete: None,
            reject: event.down,
        };
    }

    if is_caps {
        capture.caps = true;
        capture.caps_held = event.down;
        capture.caps_owned = event.down;
    } else if let Some((generic, side)) = modifier {
        if event.down {
            capture.held_modifiers |= side;
            capture.selected_modifiers |= generic;
        } else {
            capture.held_modifiers &= !side;
        }
    }

    let complete =
        (!capture.held() && !capture.invalid).then_some((capture.selected_modifiers, capture.caps));
    PrefixCaptureStep {
        consume: is_caps,
        complete,
        reject: false,
    }
}

fn publish_window_prefix_capture(modifiers: u16, caps: bool) {
    CAPTURE_SCAN.store(0, Ordering::Relaxed);
    CAPTURE_MODIFIERS.store(modifiers as u64, Ordering::Relaxed);
    CAPTURE_CAPS.store(caps, Ordering::Relaxed);
    CAPTURE_COMPLETE.store(true, Ordering::Release);
    unsafe {
        PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
    }
}
#[derive(Clone, Copy)]
struct ActiveDrag {
    pending_start: Option<crate::window_ops::ScreenPoint>,
    id: crate::window_ops::OperationId,
    modifiers: u16,
    caps_layer: bool,
}
#[derive(Clone, Copy)]
struct PendingWheel {
    target: crate::window_ops::TargetIdentity,
    action: crate::window_ops::WindowAction,
    generation: u64,
    delta: u32,
}
const WHEEL_DELTA: u32 = 120;
const MAX_PENDING_WHEEL_DELTA: u32 = WHEEL_DELTA * 32;
thread_local! {static STATE:RefCell<Option<HookState>>=const{RefCell::new(None)};}
fn cancel_drag(s: &mut HookState) {
    if let Some(drag) = s.drag.take() {
        s.window_input.cancel_drag(drag.id);
    }
    let _ = s.window_input.invalidate();
    s.mouse_state.cancel();
}
fn drain_pending_wheels(s: &mut HookState) {
    let generation = s.window_input.generation();
    for slot in &mut s.pending_wheels {
        let Some(pending) = slot.as_mut() else {
            continue;
        };
        if pending.generation != generation {
            *slot = None;
            continue;
        }
        while pending.delta >= WHEEL_DELTA {
            if s.window_input
                .execute(pending.action, pending.target, pending.generation)
                .is_err()
            {
                return;
            }
            pending.delta -= WHEEL_DELTA;
        }
        if pending.delta == 0 {
            *slot = None;
        }
    }
}
fn apply_pending(s: &mut HookState) {
    if s.engine.quiescent() && s.mouse_state.quiescent() && !s.capturing {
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
        CAPTURE_COMPLETE.store(false, Ordering::Relaxed);
        CAPTURE_CAPS.store(false, Ordering::Relaxed);
        CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
    }
    s.capturing = false;
    s.capture_mode = CaptureMode::Key;
    s.allow_modifier_capture = false;
    let caps_owned = s.window_prefix_capture.caps_owned;
    s.window_prefix_capture = WindowPrefixCapture {
        caps_owned,
        caps_held: caps_owned,
        ..WindowPrefixCapture::default()
    };
    CAPTURE_WINDOW_PREFIX.store(false, Ordering::Relaxed);
    s.session_suspended = false;
    cancel_drag(s);
    s.deferred_win = None;
    s.engine.reconcile_released(is_down);
    s.engine.pause(s.user_paused);
    INPUT_FAILED.store(false, Ordering::Relaxed);
    PAUSED.store(s.engine.paused, Ordering::Relaxed);
    PHYSICAL_MODIFIERS.store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
    apply_pending(s);
}

fn window_action(action: capselle_engine::WindowOp) -> Option<crate::window_ops::WindowAction> {
    use crate::window_ops::WindowAction;
    use capselle_engine::WindowOp as EngineAction;
    Some(match action {
        EngineAction::Move => WindowAction::Move,
        EngineAction::Resize => WindowAction::Resize,
        EngineAction::SnapLeft => WindowAction::SnapLeft,
        EngineAction::SnapRight => WindowAction::SnapRight,
        EngineAction::MaximizeRestore => WindowAction::MaximizeRestore,
        EngineAction::PreviousMonitor => WindowAction::PreviousMonitor,
        EngineAction::NextMonitor => WindowAction::NextMonitor,
        EngineAction::ToggleTopmost => WindowAction::ToggleTopmost,
        EngineAction::Minimize => WindowAction::Minimize,
        EngineAction::OpacityUp => WindowAction::OpacityUp,
        EngineAction::OpacityDown => WindowAction::OpacityDown,
    })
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
    mouse_hook: HHOOK,
    _window_worker: crate::window_ops::WindowWorker,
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
        let mut worker = crate::window_ops::WindowWorker::spawn().map_err(|e| e.to_string())?;
        let window_input = worker
            .take_input()
            .ok_or("window worker input unavailable")?;
        STATE.with(|s| {
            *s.borrow_mut() = Some(HookState {
                engine: Engine::new(config),
                virtual_keys: [0; 512],
                work,
                pending: None,
                capturing: false,
                capture_mode: CaptureMode::Key,
                allow_modifier_capture: false,
                window_prefix_capture: WindowPrefixCapture::default(),
                capture_started: None,
                deferred_win: None,
                user_paused: false,
                session_suspended: false,
                window_input,
                foreground_target: None,
                foreground_bypass: false,
                foreground_fullscreen: false,
                disable_hotkeys_fullscreen: false,
                drag: None,
                mouse_state: capselle_engine::mouse::MouseState::default(),
                drag_point: crate::window_ops::ScreenPoint::default(),
                pending_wheels: [None; 8],
            })
        });
        let hook = match install_hook() {
            Ok(hook) => hook,
            Err(error) => {
                STATE.with(|s| *s.borrow_mut() = None);
                return Err(error);
            }
        };
        let mouse_hook = match install_mouse_hook() {
            Ok(hook) => hook,
            Err(error) => {
                unsafe {
                    UnhookWindowsHookEx(hook);
                }
                STATE.with(|s| *s.borrow_mut() = None);
                return Err(error);
            }
        };
        Ok(Self {
            hook,
            mouse_hook,
            _window_worker: worker,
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
                    STATE.with(|slot| {
                        if let Some(s) = slot.borrow_mut().as_mut() {
                            cancel_drag(s);
                        }
                    });
                    let result =
                        install_hook().and_then(|replacement| match install_mouse_hook() {
                            Ok(mouse) => {
                                unsafe {
                                    UnhookWindowsHookEx(self.hook);
                                    UnhookWindowsHookEx(self.mouse_hook);
                                }
                                self.hook = replacement;
                                self.mouse_hook = mouse;
                                self.installs += 1;
                                HOOK_INSTALLS.store(self.installs as u64, Ordering::Relaxed);
                                Ok(())
                            }
                            Err(error) => {
                                unsafe {
                                    UnhookWindowsHookEx(replacement);
                                }
                                Err(error)
                            }
                        });
                    if result.is_ok() {
                        #[cfg(debug_assertions)]
                        crate::caps_trace::restart();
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
                            HookControl::Replace(c) => {
                                cancel_drag(s);
                                s.pending = Some(c);
                            }
                            HookControl::Foreground {
                                mask,
                                hwnd,
                                bypass,
                                fullscreen,
                            } => {
                                if hwnd != crate::foreground_window() {
                                    FOREGROUND_READY.store(false, Ordering::Release);
                                    cancel_drag(s);
                                    return;
                                }
                                FOREGROUND.store(hwnd, Ordering::Relaxed);
                                cancel_drag(s);
                                let hwnd = hwnd as HWND;
                                let mut process_id = 0;
                                let thread_id = if hwnd.is_null() {
                                    0
                                } else {
                                    unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) }
                                };
                                s.foreground_target = (process_id != 0 && thread_id != 0)
                                    .then_some(crate::window_ops::TargetIdentity {
                                        hwnd: hwnd as isize,
                                        process_id,
                                        thread_id,
                                    });
                                s.engine.set_app_mask(mask);
                                s.foreground_bypass = bypass;
                                s.foreground_fullscreen = fullscreen;
                                s.refresh_bypass();
                                FOREGROUND_READY.store(true, Ordering::Release)
                            }
                            HookControl::DisableHotkeysFullscreen(disabled) => {
                                s.disable_hotkeys_fullscreen = disabled;
                                s.refresh_bypass();
                            }
                            HookControl::Pause(p) => {
                                s.user_paused = p;

                                cancel_drag(s);
                                s.engine.pause(p || s.session_suspended);
                                PAUSED.store(s.engine.paused, Ordering::Relaxed)
                            }
                            HookControl::SuspendSession => {
                                #[cfg(debug_assertions)]
                                crate::caps_trace::suspend();
                                s.session_suspended = true;
                                cancel_drag(s);
                                if s.capturing {
                                    s.capturing = false;
                                    s.capture_mode = CaptureMode::Key;
                                    s.allow_modifier_capture = false;
                                    CAPTURE_SCAN.store(0, Ordering::Relaxed);
                                    CAPTURE_MODIFIERS.store(0, Ordering::Relaxed);
                                    CAPTURE_COMPLETE.store(false, Ordering::Relaxed);
                                    CAPTURE_CAPS.store(false, Ordering::Relaxed);
                                    CAPTURE_WINDOW_PREFIX.store(false, Ordering::Relaxed);
                                    CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
                                }
                                s.engine.pause(true);
                                PAUSED.store(true, Ordering::Relaxed);
                            }
                            HookControl::Capture {
                                enabled: true,
                                mode,
                                allow_modifier,
                            } => {
                                if !s.session_suspended
                                    && s.engine.quiescent()
                                    && s.mouse_state.quiescent()
                                    && !s.window_prefix_capture.caps_owned
                                {
                                    s.capturing = true;
                                    s.capture_mode = mode;
                                    s.allow_modifier_capture = allow_modifier;
                                    s.window_prefix_capture = WindowPrefixCapture::default();
                                    // Capture has its own input path. Never latch its temporary
                                    // suppression into the persistent user pause state.
                                    s.capture_started = Some(Instant::now());
                                    s.engine.cancel_transient();
                                    CAPTURE_SCAN.store(0, Ordering::Relaxed);
                                    CAPTURE_MODIFIERS.store(0, Ordering::Relaxed);
                                    CAPTURE_COMPLETE.store(false, Ordering::Relaxed);
                                    CAPTURE_CAPS.store(false, Ordering::Relaxed);
                                    CAPTURE_WINDOW_PREFIX.store(
                                        mode == CaptureMode::WindowPrefix,
                                        Ordering::Relaxed,
                                    );
                                    CAPTURE_CANCELLED.store(false, Ordering::Relaxed)
                                } else {
                                    CAPTURE_COMPLETE.store(false, Ordering::Release);
                                    CAPTURE_CANCELLED.store(true, Ordering::Release);
                                }
                            }
                            HookControl::Capture { enabled: false, .. } if s.capturing => {
                                s.finish_capture();
                            }
                            HookControl::SubmitCapture
                                if s.capturing
                                    && s.capture_mode == CaptureMode::WindowPrefix
                                    && !CAPTURE_COMPLETE.load(Ordering::Relaxed)
                                    && !CAPTURE_CANCELLED.load(Ordering::Relaxed) =>
                            {
                                publish_window_prefix_capture(0, false);
                            }
                            _ => {}
                        }
                        apply_pending(s)
                    }
                }),
            }
        }
        STATE.with(|slot| {
            if let Some(s) = slot.borrow_mut().as_mut() {
                apply_pending(s);
            }
        });
        !stop
    }
    pub fn cancel_transient(&self) {
        STATE.with(|s| {
            if let Some(s) = s.borrow_mut().as_mut() {
                cancel_drag(s);
                s.engine.cancel_transient()
            }
        })
    }
    pub fn tick(&self) -> bool {
        STATE.with(|s| {
            s.borrow_mut().as_mut().is_some_and(|s| {
                if s.capturing
                    && (CAPTURE_COMPLETE.load(Ordering::Acquire)
                        || CAPTURE_CANCELLED.load(Ordering::Acquire)
                        || s.capture_started
                            .is_some_and(|start| start.elapsed().as_secs() >= 30))
                {
                    s.finish_capture();
                }
                drain_pending_wheels(s);
                s.engine.tick(unsafe { GetTickCount64() })
            })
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
            if !self.mouse_hook.is_null() {
                UnhookWindowsHookEx(self.mouse_hook);
            }
        }
        STATE.with(|s| *s.borrow_mut() = None);
    }
}
pub struct HookService {
    pub controller: HookController,
    pub window_errors: crate::window_ops::WindowErrors,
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
                let _ = tx.send(Ok((hook.controller.clone(), hook._window_worker.errors())));
                let maintenance = unsafe { SetTimer(std::ptr::null_mut(), 0, 50, None) };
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
                if maintenance != 0 {
                    unsafe {
                        KillTimer(std::ptr::null_mut(), maintenance);
                    }
                }
                if timer != 0 {
                    unsafe {
                        KillTimer(std::ptr::null_mut(), timer);
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let (controller, window_errors) = rx.recv().map_err(|e| e.to_string())??;
        Ok(Self {
            controller,
            window_errors,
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
fn install_mouse_hook() -> Result<HHOOK, String> {
    let h = unsafe {
        SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(mouse_proc),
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
// A tagged, unassigned virtual key prevents a used Win/Alt prefix from
// opening Start or the menu bar. Ordinary modifier presses pass through.
fn mark_menu_modifier_used(modifiers: u16) {
    if modifiers & (4 | 8 | 256 | 512 | 1024 | 2048) == 0 {
        return;
    }
    let batch = [0, KEYEVENTF_KEYUP].map(|flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0xe8,
                dwFlags: flags,
                dwExtraInfo: crate::INJECTED_TAG,
                ..Default::default()
            },
        },
    });
    unsafe {
        if SendInput(2, batch.as_ptr(), size_of::<INPUT>() as i32) == 1 {
            SendInput(1, &batch[1], size_of::<INPUT>() as i32);
        }
    }
}

fn crossed_drag_threshold(
    start: crate::window_ops::ScreenPoint,
    point: crate::window_ops::ScreenPoint,
) -> bool {
    start.x.abs_diff(point.x) >= unsafe { GetSystemMetrics(SM_CXDRAG) }.max(1) as u32
        || start.y.abs_diff(point.y) >= unsafe { GetSystemMetrics(SM_CYDRAG) }.max(1) as u32
}
unsafe extern "system" fn mouse_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) };
    }
    let event = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
    if event.flags & LLMHF_INJECTED != 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) };
    }
    let message = w as u32;
    let point = crate::window_ops::ScreenPoint {
        x: event.pt.x,
        y: event.pt.y,
    };
    let mut menu_mask = 0;
    let mut replay_click = None;
    let consumed = STATE.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return false;
        };
        let Some(s) = slot.as_mut() else { return false };
        if s.capturing && s.capture_mode == CaptureMode::Key {
            if message == WM_MBUTTONDOWN
                && !CAPTURE_CANCELLED.load(Ordering::Relaxed)
                && !CAPTURE_COMPLETE.load(Ordering::Relaxed)
                && CAPTURE_SCAN.load(Ordering::Relaxed) == 0
            {
                CAPTURE_MODIFIERS.store(s.engine.recording_modifiers() as u64, Ordering::Relaxed);
                CAPTURE_SCAN.store(0x302, Ordering::Relaxed);
                CAPTURE_COMPLETE.store(true, Ordering::Release);
                unsafe {
                    PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
                }
            }
            return false;
        }
        if message == WM_MBUTTONDOWN
            && FOREGROUND_READY.load(Ordering::Acquire)
            && !s.capturing
            && !s.session_suspended
            && s.pending.is_none()
            && let Some(matched) = s.engine.mouse_down_binding(0x302)
            && s.engine.config.actions[matched.action].window_op
                == Some(capselle_engine::WindowOp::ToggleTopmost)
            && let Some(target) = s.foreground_target
        {
            menu_mask = s.use_window_prefix(matched.modifiers);
            let _ = s.window_input.execute(
                crate::window_ops::WindowAction::ToggleTopmost,
                target,
                s.window_input.generation(),
            );
            return false;
        }
        let (button, down, up) = match message {
            WM_LBUTTONDOWN => (Some(0usize), true, false),
            WM_LBUTTONUP => (Some(0usize), false, true),
            WM_RBUTTONDOWN => (Some(1usize), true, false),
            WM_RBUTTONUP => (Some(1usize), false, true),
            WM_MOUSEMOVE => (None, false, false),
            WM_MOUSEWHEEL => {
                let raw_delta = ((event.mouseData >> 16) as u16 as i16) as i32;
                if raw_delta == 0
                    || !FOREGROUND_READY.load(Ordering::Acquire)
                    || s.capturing
                    || s.session_suspended
                    || s.pending.is_some()
                {
                    return false;
                }
                let target = match s.foreground_target {
                    Some(target) => target,
                    None => return false,
                };
                let (scan, action) = if raw_delta > 0 {
                    (0x306, crate::window_ops::WindowAction::OpacityUp)
                } else {
                    (0x307, crate::window_ops::WindowAction::OpacityDown)
                };
                let Some(matched) = s.engine.wheel_binding(scan) else {
                    return false;
                };
                if s.engine.config.actions[matched.action].window_op
                    != Some(if raw_delta > 0 {
                        capselle_engine::WindowOp::OpacityUp
                    } else {
                        capselle_engine::WindowOp::OpacityDown
                    })
                {
                    return false;
                }
                let generation = s.window_input.generation();
                let slot_index = s
                    .pending_wheels
                    .iter()
                    .position(|slot| {
                        slot.is_some_and(|pending| {
                            pending.target == target
                                && pending.action == action
                                && pending.generation == generation
                        })
                    })
                    .or_else(|| s.pending_wheels.iter().position(Option::is_none));
                let Some(slot_index) = slot_index else {
                    return false;
                };
                let pending = s.pending_wheels[slot_index].get_or_insert(PendingWheel {
                    target,
                    action,
                    generation,
                    delta: 0,
                });
                let next_delta = pending.delta.saturating_add(raw_delta.unsigned_abs());
                if next_delta > MAX_PENDING_WHEEL_DELTA {
                    if pending.delta == 0 {
                        s.pending_wheels[slot_index] = None;
                    }
                    return false;
                }
                pending.delta = next_delta;
                menu_mask = s.use_window_prefix(matched.modifiers);
                drain_pending_wheels(s);
                return true;
            }
            _ => return false,
        };
        if message == WM_MOUSEMOVE {
            if let Some(drag) = s.drag.as_mut() {
                if let Some(start) = drag.pending_start {
                    if !crossed_drag_threshold(start, point) {
                        return false;
                    }
                    drag.pending_start = None;
                }
                s.drag_point = point;
                let _ = s.window_input.update_drag(drag.id, point);
            }
            // Let Windows advance the cursor even when we own the button pair.
            return false;
        }
        let Some(button) = button else { return false };
        if down {
            if !s.mouse_state.down(button) {
                return s.mouse_state.owned(button);
            }
            let scan = if button == 0 { 0x300 } else { 0x301 };
            if !FOREGROUND_READY.load(Ordering::Acquire)
                || s.capturing
                || s.session_suspended
                || s.pending.is_some()
            {
                return false;
            }
            if let Some(matched) = s.engine.mouse_down_binding(scan) {
                let action = s.engine.config.actions[matched.action].window_op;
                if let Some(kind) = action {
                    let drag_kind = if kind == capselle_engine::WindowOp::Move {
                        crate::window_ops::DragKind::Move
                    } else {
                        crate::window_ops::DragKind::Resize
                    };
                    let generation = s.window_input.generation();
                    if let Ok(id) = s.window_input.begin_drag(drag_kind, point, generation) {
                        s.mouse_state.own(button);
                        menu_mask = s.use_window_prefix(matched.modifiers);
                        s.drag = Some(ActiveDrag {
                            pending_start: Some(point),
                            id,
                            modifiers: matched.modifiers,
                            caps_layer: matched.caps_layer,
                        });
                        s.drag_point = point;
                        return true;
                    }
                }
            }
            false
        } else if up {
            let (owned, end) = s.mouse_state.up(button);
            if end {
                if let Some(drag) = s.drag.take() {
                    if drag
                        .pending_start
                        .is_some_and(|start| !crossed_drag_threshold(start, point))
                    {
                        s.window_input.cancel_drag(drag.id);
                        replay_click = Some(button);
                    } else {
                        let _ = s.window_input.end_drag(drag.id, point);
                    }
                }
            } else if s.drag.is_some() && !s.mouse_state.any_down() {
                cancel_drag(s);
            }
            owned
        } else {
            false
        }
    });
    // SendInput may re-enter either low-level hook. Release the state borrow first.
    mark_menu_modifier_used(menu_mask);
    if let Some(button) = replay_click {
        let flags = if button == 0 {
            [MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP]
        } else {
            [MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP]
        };
        let click = flags.map(|flags| INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dwFlags: flags,
                    dwExtraInfo: crate::INJECTED_TAG,
                    ..Default::default()
                },
            },
        });
        unsafe {
            if SendInput(2, click.as_ptr(), size_of::<INPUT>() as i32) == 1 {
                SendInput(1, &click[1], size_of::<INPUT>() as i32);
            }
        }
    }
    if consumed {
        1
    } else {
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) }
    }
}
pub(super) fn is_unicode_packet(vk_code: u32) -> bool {
    // Unicode SendInput events use VK_PACKET and carry a UTF-16 code unit in
    // scanCode. That value is text data, not a physical keyboard scan code.
    vk_code == 0xE7
}

unsafe extern "system" fn keyboard_proc(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) };
    }
    let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
    if k.dwExtraInfo == crate::INJECTED_TAG || is_unicode_packet(k.vkCode) {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, w, l) };
    }
    let started = Instant::now();
    let mut menu_mask = 0;
    let mut win_replay = None;
    let consumed = STATE.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return false;
        };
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
        let is_win = matches!(e.scan, 0x15b | 0x15c);
        let recording_win = s.capturing && s.capture_mode == CaptureMode::WindowPrefix && is_win;
        let mut own_win = false;
        if let Some(win) = s.deferred_win {
            if win.scan == e.scan {
                if e.down {
                    return true;
                }
                own_win = true;
                s.deferred_win = None;
                if !win.used && !s.engine.paused && !s.session_suspended {
                    win_replay = Some((win.scan, None));
                }
            }
        } else if e.down
            && is_win
            && (recording_win
                || (!s.capturing
                    && FOREGROUND_READY.load(Ordering::Acquire)
                    && s.engine.can_defer_win(e.scan)))
        {
            s.deferred_win = Some(DeferredWin {
                scan: e.scan,
                used: recording_win,
            });
            own_win = true;
        }
        let owned_caps_release =
            s.window_prefix_capture.caps_owned && e.scan == s.engine.config.caps_scan && !e.down;
        if owned_caps_release && !s.capturing {
            s.window_prefix_capture.caps_owned = false;
            s.window_prefix_capture.caps_held = false;
            return true;
        }
        if e.down {
            s.virtual_keys[e.scan as usize] = u8::try_from(k.vkCode).unwrap_or_default();
        }
        let caps = !s.capturing && e.scan == s.engine.config.caps_scan;
        if caps
            || ((s.capturing || s.engine.config.caps_modifiers != 0)
                && capselle_model::modifier_for_scan(e.scan).is_none())
        {
            for scan in [29, 0x11d, 42, 54, 56, 0x138, 0x15b, 0x15c] {
                if !s.deferred_win.is_some_and(|win| win.scan == scan) {
                    s.engine.sync_modifier_state(scan, physical_key_down(scan));
                }
            }
        }
        let _check = if caps && e.down && !s.session_suspended {
            s.engine.reconcile_caps_press(|scan| {
                let vk = s.virtual_keys[scan as usize];
                // Unknown keys cannot be confirmed released.
                vk == 0 || vk == 0xff || unsafe { GetAsyncKeyState(vk.into()) } < 0
            })
        } else {
            Default::default()
        };
        let foreground_ready = FOREGROUND_READY.load(Ordering::Acquire);
        #[cfg(debug_assertions)]
        let trace = crate::caps_trace::Record::begin(
            &s.engine,
            e,
            k,
            _check,
            foreground_ready,
            s.capturing,
        );
        if s.capturing {
            if s.capture_mode == CaptureMode::WindowPrefix {
                if CAPTURE_COMPLETE.load(Ordering::Acquire)
                    || CAPTURE_CANCELLED.load(Ordering::Relaxed)
                {
                    if owned_caps_release {
                        s.window_prefix_capture.caps_owned = false;
                        s.window_prefix_capture.caps_held = false;
                        return true;
                    }
                    let owned_release = s.engine.observe_passthrough(e.scan, e.down);
                    #[cfg(debug_assertions)]
                    if let Some(trace) = trace {
                        trace.finish(&s.engine, None);
                    }
                    PHYSICAL_MODIFIERS
                        .store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
                    return owned_release;
                }
                if !e.down && matches!(e.scan, 56 | 0x138) {
                    menu_mask = s.window_prefix_capture.selected_modifiers;
                }
                match update_window_prefix_capture(
                    &mut s.window_prefix_capture,
                    e,
                    s.engine.config.caps_scan,
                ) {
                    step => {
                        let owned_release = if step.consume {
                            false
                        } else {
                            s.engine.observe_passthrough(e.scan, e.down)
                        };
                        if let Some((modifiers, caps)) = step.complete {
                            publish_window_prefix_capture(modifiers, caps);
                        }
                        if step.reject {
                            CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
                            unsafe {
                                PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
                            }
                        }
                        #[cfg(debug_assertions)]
                        if let Some(trace) = trace {
                            trace.finish(&s.engine, None);
                        }
                        PHYSICAL_MODIFIERS
                            .store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
                        if own_win && e.down {
                            s.engine.own_win(e.scan);
                        }
                        return own_win || step.consume || owned_release;
                    }
                }
            }
            let mut mask = s.engine.recording_modifiers();
            let modifier = capselle_model::modifier_for_scan(e.scan);
            if let Some((generic, side)) = modifier {
                mask &= !side;
                let sides = match generic {
                    1 => 48,
                    2 => 192,
                    4 => 768,
                    _ => 3072,
                };
                if mask & sides == 0 {
                    mask &= !generic;
                }
            }
            if !CAPTURE_CANCELLED.load(Ordering::Relaxed)
                && !CAPTURE_COMPLETE.load(Ordering::Relaxed)
                && CAPTURE_SCAN.load(Ordering::Relaxed) == 0
                && ((modifier.is_none() && e.down)
                    || (modifier.is_some() && !e.down && s.allow_modifier_capture))
            {
                if e.scan == 1 && mask == 0 {
                    CAPTURE_CANCELLED.store(true, Ordering::Relaxed);
                } else {
                    CAPTURE_MODIFIERS.store(mask as u64, Ordering::Relaxed);
                    CAPTURE_SCAN.store(e.scan as u64, Ordering::Relaxed);
                    CAPTURE_COMPLETE.store(true, Ordering::Release);
                }
                unsafe {
                    PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
                }
            }
            let owned_release = s.engine.observe_passthrough(e.scan, e.down);
            #[cfg(debug_assertions)]
            if let Some(trace) = trace {
                trace.finish(&s.engine, None);
            }
            PHYSICAL_MODIFIERS.store(s.engine.delivered_modifiers() as u64, Ordering::Relaxed);
            return owned_release;
        }
        let mut d = if foreground_ready
            || e.scan == s.engine.config.caps_scan
            || s.engine.config.caps_modifiers != 0
        {
            s.engine.handle(e)
        } else {
            capselle_engine::Decision {
                consume: s.engine.pass_through(e),
                ..Default::default()
            }
        };
        // Queue both downs in order. Sending Win alone and passing the original
        // key can deliver the key first, since SendInput runs after the hook.
        if e.down
            && e.scan != 0
            && !d.consume
            && !s.engine.paused
            && capselle_model::modifier_for_scan(e.scan).is_none()
            && let Some(win) = s.deferred_win
            && !win.used
        {
            s.deferred_win = None;
            s.engine.pass_current(win.scan);
            win_replay = Some((win.scan, Some(e.scan)));
        }
        if own_win {
            d.consume = true;
            if e.down {
                s.engine.own_win(e.scan);
            }
        }
        if let Some(drag) = s.drag {
            if !s
                .engine
                .mouse_drag_prefix_held(drag.caps_layer, drag.modifiers)
            {
                if let Some(drag) = s.drag.take() {
                    let _ = s.window_input.end_drag(drag.id, s.drag_point);
                }
                s.mouse_state.cancel();
            }
        }
        if caps && e.down && s.mouse_state.any_down() {
            s.engine.use_caps_for_mouse();
        }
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
            // Keep modifiers that are still physically held active. Only synthesize
            // modifiers released before Caps, so system shortcuts receive one
            // coherent modifier state instead of a release/repress sequence.
            let held_modifiers = s.engine.delivered_modifiers();
            let output_len = modified_tap(scan, d.tap_modifiers, held_modifiers, &mut output);
            if send_batch(&output[..output_len], 0).is_err() {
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
            } else if s.engine.config.actions[a].window_op.is_some() {
                let op = s.engine.config.actions[a].window_op.unwrap();
                let submitted = s
                    .foreground_target
                    .and_then(|target| window_action(op).map(|window| (target, window)))
                    .is_some_and(|(target, window)| {
                        s.window_input
                            .execute(window, target, s.window_input.generation())
                            .is_ok()
                    });
                if !submitted {
                    s.engine.pass_current(e.scan);
                    d.consume = false;
                    DROPPED.fetch_add(1, Ordering::Relaxed);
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
        if s.engine.paused {
            cancel_drag(s);
        }
        PAUSED.store(s.engine.paused, Ordering::Relaxed);
        if d.sequence_changed {
            unsafe {
                PostThreadMessageW(GetCurrentThreadId(), FOREGROUND_MESSAGE, 0, 0);
            }
        }
        #[cfg(debug_assertions)]
        if let Some(trace) = trace {
            trace.finish(&s.engine, Some(&d));
        }
        apply_pending(s);
        d.consume
    });
    mark_menu_modifier_used(menu_mask);
    let mut consumed = consumed;
    if let Some((scan, shortcut)) = win_replay {
        let keys = [
            Output { scan, down: true },
            Output {
                scan: shortcut.unwrap_or(scan),
                down: shortcut.is_some(),
            },
        ];
        if send_batch(&keys, 0).is_err() {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        } else {
            consumed = true;
        }
    }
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
    let method = injection_method();
    if method == InjectionMethod::Legacy {
        return send_legacy_batch(output, physical_modifiers);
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
            batch[n] = input(scan, false, method);
            n += 1
        }
    }
    for op in output {
        batch[n] = input(op.scan, op.down, method);
        n += 1
    }
    for (bit, scan) in physical {
        if physical_modifiers & bit != 0 {
            batch[n] = input(scan, true, method);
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
            repair[r] = input(i as u16, false, method);
            r += 1
        }
    }
    for (bit, scan) in physical {
        if physical_modifiers & bit != 0 {
            repair[r] = input(scan, true, method);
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

fn send_legacy_batch(output: &[Output], physical_modifiers: u16) -> Result<usize, BatchError> {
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
    let mut count = 0;
    for (bit, scan) in physical {
        if physical_modifiers & bit != 0 {
            legacy_input(scan, false);
            count += 1;
        }
    }
    for op in output {
        legacy_input(op.scan, op.down);
        count += 1;
    }
    for (bit, scan) in physical.into_iter().rev() {
        if physical_modifiers & bit != 0 {
            legacy_input(scan, true);
            count += 1;
        }
    }
    Ok(count)
}

fn modified_tap(
    scan: u16,
    modifiers: u16,
    held_modifiers: u16,
    output: &mut [Output; 18],
) -> usize {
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
    let modifiers = modifiers & !held_modifiers;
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

fn input(scan: u16, down: bool, method: InjectionMethod) -> INPUT {
    if method == InjectionMethod::VirtualKey {
        let mapped_scan = if scan & 256 != 0 {
            0xe000 | (scan & 255) as u32
        } else {
            scan as u32
        };
        let vk = unsafe { MapVirtualKeyW(mapped_scan, MAPVK_VSC_TO_VK_EX) } as u16;
        return INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if down { 0 } else { KEYEVENTF_KEYUP },
                    time: 0,
                    dwExtraInfo: crate::INJECTED_TAG,
                },
            },
        };
    }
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

fn legacy_input(scan: u16, down: bool) {
    let mapped_scan = if scan & 256 != 0 {
        0xe000 | (scan & 255) as u32
    } else {
        scan as u32
    };
    let vk = unsafe { MapVirtualKeyW(mapped_scan, MAPVK_VSC_TO_VK_EX) } as u8;
    let mut flags = if down { 0 } else { KEYEVENTF_KEYUP };
    if scan & 256 != 0 {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    unsafe { keybd_event(vk, (scan & 255) as u8, flags, crate::INJECTED_TAG) };
}
