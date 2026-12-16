//! Window operations, isolated from keyboard/mouse hooks and from Shell actions.
//!
//! Thread model: `WindowInput` has ONE owner (the hook/message thread); do not
//! wrap it in a mutex or share it between hooks. Every input method is bounded,
//! allocation-free, lock-free and calls no Win32/UI API. A single fixed job slot
//! rejects busy submissions. Coordinates and terminal events use a coherent
//! atomic mailbox; terminal events never depend on queue capacity. The worker
//! polls at 4 ms; only it performs window queries, bounded messages and moves.
//! `WindowWorker` belongs to HookSession: stop/drop joins the worker thread.
//!
//! Call `invalidate()` on focus/session/pause/config changes BEFORE accepting
//! further input. Pass the returned generation to begin/execute. For keyboard
//! actions pass the event-time cached HWND/PID/TID, not a later foreground HWND.
//! Cancel suppresses future updates; it does not undo moves already applied.
//! A Win32 call already in flight when cancellation occurs can finish. Integrate
//! release ownership in the mouse state machine independently of this worker.

use std::{
    cell::Cell,
    marker::PhantomData,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::SeqCst},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use capselle_engine::window_geometry as geometry;

pub const OPACITY_STEP: u8 = 26;
pub const OPACITY_MIN: u8 = 26;

pub fn adjusted_opacity(current: u8, increase: bool) -> u8 {
    if increase {
        current.saturating_add(OPACITY_STEP)
    } else {
        current.saturating_sub(OPACITY_STEP).max(OPACITY_MIN)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DragKind {
    Move,
    Resize,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ScreenPoint {
    pub x: i32,
    pub y: i32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum WindowAction {
    /// Enter the target's native keyboard move loop (dragging uses begin_drag).
    Move = 1,
    /// Enter the target's native keyboard size loop (requires a sizing frame).
    Resize,
    SnapLeft,
    SnapRight,
    MaximizeRestore,
    PreviousMonitor,
    NextMonitor,
    ToggleTopmost,
    Minimize = 9,
    OpacityUp = 10,
    OpacityDown = 11,
}
impl WindowAction {
    fn decode(value: u8) -> Option<Self> {
        Some(match value {
            1 => Self::Move,
            2 => Self::Resize,
            3 => Self::SnapLeft,
            4 => Self::SnapRight,
            5 => Self::MaximizeRestore,
            6 => Self::PreviousMonitor,
            7 => Self::NextMonitor,
            8 => Self::ToggleTopmost,
            9 => Self::Minimize,
            10 => Self::OpacityUp,
            11 => Self::OpacityDown,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum WindowError {
    Busy = 1,
    Stopped,
    StaleGeneration,
    GenerationExhausted,
    InvalidTarget,
    AccessDenied,
    Unsupported,
    ApiFailure,
    Timeout,
    DpiUnavailable,
    CoordinateOverflow,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TargetIdentity {
    pub hwnd: isize,
    pub process_id: u32,
    pub thread_id: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationId(pub u64);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ErrorReport {
    pub sequence: u64,
    pub operation: OperationId,
    pub error: WindowError,
}

const EMPTY: u8 = 0;
const WRITING: u8 = 1;
const READY: u8 = 2;
const ACTIVE: u8 = 3;
const RUNNING: u8 = 0;
const ENDED: u8 = 1;
const CANCELLED: u8 = 2;

fn pack(point: ScreenPoint) -> u64 {
    ((point.x as u32 as u64) << 32) | point.y as u32 as u64
}
fn unpack(value: u64) -> ScreenPoint {
    ScreenPoint {
        x: (value >> 32) as u32 as i32,
        y: value as u32 as i32,
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Snapshot {
    point: ScreenPoint,
    terminal: u8,
}
struct Mailbox {
    sequence: AtomicU64,
    point: AtomicU64,
    terminal: AtomicU8,
}
impl Mailbox {
    fn new() -> Self {
        Self {
            sequence: AtomicU64::new(0),
            point: AtomicU64::new(0),
            terminal: AtomicU8::new(RUNNING),
        }
    }
    // Single writer only. SeqCst on all fields deliberately makes the seqlock's
    // memory ordering simple: a matching even sequence brackets one full write.
    fn publish(&self, point: ScreenPoint, terminal: u8) {
        self.sequence.fetch_add(1, SeqCst);
        self.point.store(pack(point), SeqCst);
        self.terminal.store(terminal, SeqCst);
        self.sequence.fetch_add(1, SeqCst);
    }
    fn snapshot(&self) -> Option<Snapshot> {
        for _ in 0..4 {
            let seq = self.sequence.load(SeqCst);
            if seq & 1 != 0 {
                continue;
            }
            let value = Snapshot {
                point: unpack(self.point.load(SeqCst)),
                terminal: self.terminal.load(SeqCst),
            };
            if seq == self.sequence.load(SeqCst) {
                return Some(value);
            }
        }
        None
    }
}
struct Shared {
    slot: AtomicU8,
    stop: AtomicBool,
    generation: AtomicU64,
    id: AtomicU64,
    job_generation: AtomicU64,
    // kind 1/2 = drag move/resize, 3 = discrete action.
    kind: AtomicU8,
    start: AtomicU64,
    action: AtomicU8,
    hwnd: AtomicUsize,
    pid: AtomicU32,
    tid: AtomicU32,
    mailbox: Mailbox,
    // Worker-only writer. Agent reads with an even-sequence snapshot.
    error_sequence: AtomicU64,
    error_code: AtomicU32,
    error_operation: AtomicU64,
}
impl Shared {
    fn new() -> Self {
        Self {
            slot: AtomicU8::new(EMPTY),
            stop: AtomicBool::new(false),
            generation: AtomicU64::new(1),
            id: AtomicU64::new(0),
            job_generation: AtomicU64::new(0),
            kind: AtomicU8::new(0),
            start: AtomicU64::new(0),
            action: AtomicU8::new(0),
            hwnd: AtomicUsize::new(0),
            pid: AtomicU32::new(0),
            tid: AtomicU32::new(0),
            mailbox: Mailbox::new(),
            error_sequence: AtomicU64::new(0),
            error_code: AtomicU32::new(0),
            error_operation: AtomicU64::new(0),
        }
    }
    fn report(&self, id: OperationId, error: WindowError) {
        self.error_sequence.fetch_add(1, SeqCst);
        self.error_operation.store(id.0, SeqCst);
        self.error_code.store(error as u32, SeqCst);
        self.error_sequence.fetch_add(1, SeqCst);
    }
    fn current(&self, generation: u64) -> bool {
        !self.stop.load(SeqCst) && self.generation.load(SeqCst) == generation
    }
}

/// Unique producer, movable to the hook thread but deliberately !Sync/!Clone.
/// Methods take &mut self to prevent concurrent/reentrant mailbox publication.
pub struct WindowInput {
    shared: Arc<Shared>,
    next_id: u64,
    drag: Option<(OperationId, u64, bool)>,
    _single_writer: PhantomData<Cell<()>>,
}
impl WindowInput {
    pub fn generation(&self) -> u64 {
        self.shared.generation.load(SeqCst)
    }
    /// Invalidate queued/active work after focus, pause, session or config change.
    /// Generation exhaustion fails closed rather than recycling an old ID.
    pub fn invalidate(&mut self) -> Result<u64, WindowError> {
        let next = self
            .generation()
            .checked_add(1)
            .ok_or(WindowError::GenerationExhausted)?;
        self.shared.generation.store(next, SeqCst);
        self.drag = None;
        Ok(next)
    }
    fn reserve(&mut self, generation: u64) -> Result<OperationId, WindowError> {
        if self.shared.stop.load(SeqCst) {
            return Err(WindowError::Stopped);
        }
        if generation != self.generation() {
            return Err(WindowError::StaleGeneration);
        }
        let next = self
            .next_id
            .checked_add(1)
            .ok_or(WindowError::GenerationExhausted)?;
        self.shared
            .slot
            .compare_exchange(EMPTY, WRITING, SeqCst, SeqCst)
            .map_err(|_| WindowError::Busy)?;
        let id = OperationId(self.next_id);
        self.next_id = next;
        self.shared.id.store(id.0, SeqCst);
        self.shared.job_generation.store(generation, SeqCst);
        Ok(id)
    }
    pub fn begin_drag(
        &mut self,
        kind: DragKind,
        start: ScreenPoint,
        generation: u64,
    ) -> Result<OperationId, WindowError> {
        let id = self.reserve(generation)?;
        self.shared
            .kind
            .store(if kind == DragKind::Move { 1 } else { 2 }, SeqCst);
        self.shared.start.store(pack(start), SeqCst);
        self.shared.mailbox.publish(start, RUNNING);
        self.drag = Some((id, generation, false));
        self.shared.slot.store(READY, SeqCst);
        Ok(id)
    }
    fn publish(&mut self, id: OperationId, point: ScreenPoint, terminal: u8) -> bool {
        let Some((current, generation, ended)) = self.drag else {
            return false;
        };
        if id != current || ended || !self.shared.current(generation) {
            return false;
        }
        if !matches!(self.shared.slot.load(SeqCst), READY | ACTIVE)
            || self.shared.id.load(SeqCst) != id.0
        {
            return false;
        }
        self.shared.mailbox.publish(point, terminal);
        if terminal != RUNNING {
            self.drag = Some((id, generation, true));
        }
        true
    }
    pub fn update_drag(&mut self, id: OperationId, point: ScreenPoint) -> bool {
        self.publish(id, point, RUNNING)
    }
    /// Durable terminal point; repeated end/cancel/update cannot resurrect a drag.
    pub fn end_drag(&mut self, id: OperationId, final_point: ScreenPoint) -> bool {
        self.publish(id, final_point, ENDED)
    }
    pub fn cancel_drag(&mut self, id: OperationId) -> bool {
        self.publish(id, ScreenPoint::default(), CANCELLED)
    }
    /// Target is captured by input integration at event time; this never queries foreground.
    pub fn execute(
        &mut self,
        action: WindowAction,
        target: TargetIdentity,
        generation: u64,
    ) -> Result<OperationId, WindowError> {
        let id = self.reserve(generation)?;
        self.shared.kind.store(3, SeqCst);
        self.shared.action.store(action as u8, SeqCst);
        self.shared.hwnd.store(target.hwnd as usize, SeqCst);
        self.shared.pid.store(target.process_id, SeqCst);
        self.shared.tid.store(target.thread_id, SeqCst);
        self.drag = None;
        self.shared.slot.store(READY, SeqCst);
        Ok(id)
    }
    pub fn busy(&self) -> bool {
        self.shared.slot.load(SeqCst) != EMPTY
    }
}
impl Drop for WindowInput {
    fn drop(&mut self) {
        self.shared.stop.store(true, SeqCst);
    }
}

/// Worker backend seam for deterministic private tests. All methods run solely on
/// the worker; they may allocate/query Windows, but must not install hooks or elevate.
pub trait WindowBackend: Send + 'static {
    type Drag;
    fn tick(&mut self, _current: bool) {}
    fn initialize(&mut self) -> Result<(), WindowError> {
        Ok(())
    }
    fn begin(&mut self, kind: DragKind, point: ScreenPoint) -> Result<Self::Drag, WindowError>;
    /// Advance a drag transaction. Implementations may retain one in-flight
    /// native update and coalesce `point` while it settles. Return true only
    /// when an Ended or Cancelled transaction has fully settled.
    fn update(
        &mut self,
        drag: &mut Self::Drag,
        point: ScreenPoint,
        terminal: DragTerminal,
    ) -> Result<bool, WindowError>;
    fn execute(&mut self, action: WindowAction, target: TargetIdentity) -> Result<(), WindowError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DragTerminal {
    Running,
    Ended,
    Cancelled,
}

pub struct WindowWorker {
    shared: Arc<Shared>,
    input: Option<WindowInput>,
    join: Option<JoinHandle<()>>,
}
impl WindowWorker {
    /// Does not install any input hook, change process DPI awareness or move a window.
    /// It creates an idle worker; initialization only sets that worker thread's DPI.
    pub fn spawn() -> std::io::Result<Self> {
        Self::with_backend(NativeBackend::default())
    }
    pub fn with_backend<B: WindowBackend>(backend: B) -> std::io::Result<Self> {
        let shared = Arc::new(Shared::new());
        let worker_shared = Arc::clone(&shared);
        let join = thread::Builder::new()
            .name("capselle-window".into())
            .spawn(move || worker_loop(backend, worker_shared))?;
        let input = WindowInput {
            shared: Arc::clone(&shared),
            next_id: 1,
            drag: None,
            _single_writer: PhantomData,
        };
        Ok(Self {
            shared,
            input: Some(input),
            join: Some(join),
        })
    }
    pub fn take_input(&mut self) -> Option<WindowInput> {
        self.input.take()
    }
    /// Latest fixed-code failure plus a monotonic sequence. Poll on Agent, not hook.
    /// Sequence changes reveal failures even if intermediate reports were coalesced.
    pub fn last_error(&self) -> Option<ErrorReport> {
        self.errors().last_error()
    }
    pub fn errors(&self) -> WindowErrors {
        WindowErrors {
            shared: Arc::clone(&self.shared),
        }
    }
    /// Agent-side only. Atomic stop cannot be dropped due to a full queue.
    pub fn shutdown(mut self) -> thread::Result<()> {
        self.stop_and_join()
    }
    fn stop_and_join(&mut self) -> thread::Result<()> {
        self.shared.stop.store(true, SeqCst);
        if let Some(join) = self.join.take() {
            join.thread().unpark();
            join.join()
        } else {
            Ok(())
        }
    }
}
impl Drop for WindowWorker {
    fn drop(&mut self) {
        let _ = self.stop_and_join();
    }
}

/// Read-only atomic error snapshot; safe to poll on the Agent, not in a hook.
#[derive(Clone)]
pub struct WindowErrors {
    shared: Arc<Shared>,
}
impl WindowErrors {
    pub fn last_error(&self) -> Option<ErrorReport> {
        for _ in 0..4 {
            let seq = self.shared.error_sequence.load(SeqCst);
            if seq == 0 || seq & 1 != 0 {
                continue;
            }
            let id = self.shared.error_operation.load(SeqCst);
            let code = self.shared.error_code.load(SeqCst);
            if seq != self.shared.error_sequence.load(SeqCst) {
                continue;
            }
            let error = match code {
                1 => WindowError::Busy,
                2 => WindowError::Stopped,
                3 => WindowError::StaleGeneration,
                4 => WindowError::GenerationExhausted,
                5 => WindowError::InvalidTarget,
                6 => WindowError::AccessDenied,
                7 => WindowError::Unsupported,
                8 => WindowError::ApiFailure,
                9 => WindowError::Timeout,
                10 => WindowError::DpiUnavailable,
                11 => WindowError::CoordinateOverflow,
                _ => return None,
            };
            return Some(ErrorReport {
                sequence: seq / 2,
                operation: OperationId(id),
                error,
            });
        }
        None
    }
}

fn worker_loop<B: WindowBackend>(mut backend: B, shared: Arc<Shared>) {
    let initialized = backend.initialize();
    if let Err(error) = initialized {
        shared.report(OperationId(0), error);
    }
    let mut active: Option<(OperationId, u64, B::Drag, ScreenPoint, bool)> = None;
    while !shared.stop.load(SeqCst) || active.is_some() {
        backend.tick(shared.current(shared.job_generation.load(SeqCst)));
        if !shared.stop.load(SeqCst) && shared.slot.load(SeqCst) == READY {
            let id = OperationId(shared.id.load(SeqCst));
            let generation = shared.job_generation.load(SeqCst);
            shared.slot.store(ACTIVE, SeqCst);
            if !shared.current(generation) || initialized.is_err() {
                shared.report(
                    id,
                    initialized.err().unwrap_or(WindowError::StaleGeneration),
                );
                shared.slot.store(EMPTY, SeqCst);
            } else if shared.kind.load(SeqCst) == 3 {
                let action = WindowAction::decode(shared.action.load(SeqCst));
                let target = TargetIdentity {
                    hwnd: shared.hwnd.load(SeqCst) as isize,
                    process_id: shared.pid.load(SeqCst),
                    thread_id: shared.tid.load(SeqCst),
                };
                if shared.current(generation) {
                    let result = action
                        .ok_or(WindowError::Unsupported)
                        .and_then(|a| backend.execute(a, target));
                    if let Err(error) = result {
                        shared.report(id, error);
                    }
                }
                shared.slot.store(EMPTY, SeqCst);
            } else {
                let state = shared.mailbox.snapshot();
                if matches!(
                    state,
                    Some(Snapshot {
                        terminal: CANCELLED,
                        ..
                    })
                ) {
                    shared.slot.store(EMPTY, SeqCst);
                } else if let Some(state) = state {
                    let kind = if shared.kind.load(SeqCst) == 1 {
                        DragKind::Move
                    } else {
                        DragKind::Resize
                    };
                    let start = unpack(shared.start.load(SeqCst));
                    if shared.current(generation) {
                        match backend.begin(kind, start) {
                            Ok(drag) => active = Some((id, generation, drag, start, false)),
                            Err(error) => {
                                shared.report(id, error);
                                shared.slot.store(EMPTY, SeqCst);
                            }
                        }
                    } else {
                        shared.slot.store(EMPTY, SeqCst);
                    }
                    let _ = state;
                } else {
                    // No coherent snapshot yet. Revisit this same Begin, not a new job.
                    shared.slot.store(READY, SeqCst);
                }
            }
        }
        if let Some((id, generation, drag, last_point, failed)) = active.as_mut() {
            let snapshot = shared.mailbox.snapshot();
            let point = snapshot.map_or(*last_point, |state| state.point);
            *last_point = point;
            let terminal = if shared.stop.load(SeqCst) || !shared.current(*generation) || *failed {
                DragTerminal::Cancelled
            } else {
                match snapshot.map_or(RUNNING, |state| state.terminal) {
                    ENDED => DragTerminal::Ended,
                    CANCELLED => DragTerminal::Cancelled,
                    _ => DragTerminal::Running,
                }
            };
            let settled = match backend.update(drag, point, terminal) {
                Ok(settled) => settled,
                Err(error) => {
                    if !*failed {
                        shared.report(*id, error);
                    }
                    *failed = true;
                    terminal == DragTerminal::Cancelled
                }
            };
            if terminal != DragTerminal::Running && settled {
                active = None;
                shared.slot.store(EMPTY, SeqCst);
            }
        }
        thread::park_timeout(Duration::from_millis(4));
    }
    // Drop the active context before returning. No pending Begin can revive it.
    drop(active);
    shared.slot.store(EMPTY, SeqCst);
}

#[cfg(not(windows))]
#[derive(Default)]
pub struct NativeBackend;
#[cfg(not(windows))]
impl WindowBackend for NativeBackend {
    type Drag = ();
    fn initialize(&mut self) -> Result<(), WindowError> {
        Err(WindowError::Unsupported)
    }
    fn begin(&mut self, _: DragKind, _: ScreenPoint) -> Result<(), WindowError> {
        Err(WindowError::Unsupported)
    }
    fn update(&mut self, _: &mut (), _: ScreenPoint, _: DragTerminal) -> Result<bool, WindowError> {
        Err(WindowError::Unsupported)
    }
    fn execute(&mut self, _: WindowAction, _: TargetIdentity) -> Result<(), WindowError> {
        Err(WindowError::Unsupported)
    }
}

#[cfg(windows)]
pub use native::NativeBackend;

#[cfg(windows)]
mod native {
    use super::*;
    use geometry::{Point, Rect, ResizeEdge, TrackSize};
    use std::{
        collections::HashMap,
        ffi::c_void,
        mem::size_of,
        ptr::{null, null_mut},
        sync::OnceLock,
        time::{Duration, Instant},
    };
    use windows_sys::Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        Security::*,
        System::{
            LibraryLoader::GetModuleHandleW, SystemInformation::GetTickCount64, Threading::*,
        },
        UI::{HiDpi::*, Input::KeyboardAndMouse::IsWindowEnabled, WindowsAndMessaging::*},
    };

    #[derive(Default)]
    pub struct NativeBackend {
        integrity: u32,
        opacity_states: HashMap<(isize, u32, u32), OpacityState>,
        opacity_outline: Option<(TargetIdentity, Instant, DragOverlay)>,
        pinned: HashMap<isize, PinnedWindow>,
        next_pin_refresh: Option<Instant>,
    }
    const UPDATE_SETTLE_TIMEOUT: Duration = Duration::from_millis(200);
    #[derive(Clone, Copy)]
    struct InFlightUpdate {
        before: Rect,
        expected: Rect,
        pointer: ScreenPoint,
        submitted_at: Instant,
    }
    pub struct NativeDrag {
        tag: InstanceTag,
        target: TargetIdentity,
        kind: DragKind,
        start: ScreenPoint,
        rect: Rect,
        edge: ResizeEdge,
        limits: TrackSize,
        maximized: bool,
        normal_size: (i64, i64),
        pointer_fraction: f64,
        pending_pointer: Option<ScreenPoint>,
        in_flight: Option<InFlightUpdate>,
        terminal: Option<DragTerminal>,
        overlay: Option<DragOverlay>,
    }
    impl Drop for NativeDrag {
        fn drop(&mut self) {
            // Ending, cancellation, errors, and worker shutdown all share this cleanup.
            self.overlay.take();
        }
    }
    #[derive(Clone, Copy, Default)]
    struct FrameInsets {
        left: i64,
        top: i64,
        right: i64,
        bottom: i64,
    }
    struct DragOverlay {
        hwnd: isize,
        insets: FrameInsets,
        dpi: u32,
        corner_radius: i64,
        border: i64,
        frame: Option<Rect>,
    }

    struct PinnedWindow {
        tag: InstanceTag,
        pending_until: Option<Instant>,
        outline: Option<DragOverlay>,
        bounds: Option<Rect>,
    }

    fn set_topmost(hwnd: HWND, pinned: bool) -> Result<(), WindowError> {
        let after = if pinned { HWND_TOPMOST } else { HWND_NOTOPMOST };
        if unsafe {
            SetWindowPos(
                hwnd,
                after,
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
            )
        } == 0
        {
            return Err(api_error());
        }
        Ok(())
    }

    impl PinnedWindow {
        fn refresh(&mut self, now: Instant) -> bool {
            if self.tag.check().is_err() {
                return false;
            }
            let hwnd = self.tag.hwnd as HWND;
            if unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST == 0 {
                // The target's UI thread may still be processing our asynchronous request.
                self.outline = None;
                self.bounds = None;
                if self.pending_until.is_none_or(|deadline| now >= deadline) {
                    let retry = if set_topmost(hwnd, true).is_ok() {
                        Duration::from_millis(32)
                    } else {
                        Duration::from_millis(8)
                    };
                    self.pending_until = Some(now + retry);
                }
                return true;
            }
            self.pending_until = None;
            if unsafe { IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 } || is_cloaked(hwnd) {
                self.outline = None;
                self.bounds = None;
                return true;
            }
            let Ok(bounds) = query_rect(hwnd) else {
                self.outline = None;
                return true;
            };
            if let Some(outline) = self.outline.as_mut() {
                if self.bounds != Some(bounds) {
                    outline.follow_actual(hwnd, bounds);
                }
            } else {
                self.outline = DragOverlay::create(hwnd, bounds, crate::system_accent_color()).ok();
            }
            self.bounds = Some(bounds);
            if let Some(outline) = &self.outline {
                // Keep this ring immediately above its target, below other pinned windows.
                let above = unsafe { GetWindow(hwnd, GW_HWNDPREV) };
                if above != outline.hwnd as HWND {
                    let after = if above.is_null() { HWND_TOPMOST } else { above };
                    unsafe {
                        SetWindowPos(
                            outline.hwnd as HWND,
                            after,
                            0,
                            0,
                            0,
                            0,
                            SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE | SWP_NOOWNERZORDER,
                        );
                    }
                }
            }
            true
        }
    }

    impl Drop for DragOverlay {
        fn drop(&mut self) {
            if unsafe { IsWindow(self.hwnd as HWND) } != 0 {
                unsafe { DestroyWindow(self.hwnd as HWND) };
            }
        }
    }
    fn overlay_class_name() -> &'static [u16] {
        static NAME: OnceLock<Vec<u16>> = OnceLock::new();
        NAME.get_or_init(|| {
            "Capselle.DragOutline"
                .encode_utf16()
                .chain(Some(0))
                .collect()
        })
    }
    unsafe extern "system" fn overlay_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        unsafe fn paint(hwnd: HWND, dc: HDC) {
            let mut rect = RECT::default();
            if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
                return;
            }
            let color = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as COLORREF;
            let brush = unsafe { CreateSolidBrush(color) };
            if !brush.is_null() {
                unsafe {
                    FillRect(dc, &rect, brush);
                    DeleteObject(brush);
                }
            }
        }
        match message {
            WM_NCCREATE => {
                let create = unsafe { &*(lparam as *const CREATESTRUCTW) };
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
                }
                1
            }
            WM_ERASEBKGND => {
                unsafe { paint(hwnd, wparam as HDC) };
                1
            }
            WM_PAINT => {
                let mut paint_state = PAINTSTRUCT::default();
                let dc = unsafe { BeginPaint(hwnd, &mut paint_state) };
                unsafe {
                    paint(hwnd, dc);
                    EndPaint(hwnd, &paint_state);
                }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
        }
    }
    fn ensure_overlay_class() -> bool {
        static REGISTERED: OnceLock<bool> = OnceLock::new();
        *REGISTERED.get_or_init(|| unsafe {
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(overlay_proc),
                hInstance: instance,
                lpszClassName: overlay_class_name().as_ptr(),
                ..Default::default()
            };
            if RegisterClassW(&class) != 0 {
                true
            } else {
                GetLastError() == ERROR_CLASS_ALREADY_EXISTS
            }
        })
    }
    fn accent_colorref(rgb: u32) -> COLORREF {
        ((rgb & 0x0000_00ff) << 16) | (rgb & 0x0000_ff00) | ((rgb >> 16) & 0x0000_00ff)
    }
    fn frame_metrics(hwnd: HWND, fallback: Rect) -> (Rect, FrameInsets, u32, i64) {
        let target = query_rect(hwnd).unwrap_or(fallback);
        let mut visible = RECT::default();
        let visible = if unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS as u32,
                (&mut visible as *mut RECT).cast(),
                size_of::<RECT>() as u32,
            )
        } >= 0
            && visible.right > visible.left
            && visible.bottom > visible.top
        {
            rect(visible)
        } else {
            target
        };
        let insets = FrameInsets {
            left: visible.left.saturating_sub(target.left),
            top: visible.top.saturating_sub(target.top),
            right: target.right.saturating_sub(visible.right),
            bottom: target.bottom.saturating_sub(visible.bottom),
        };
        let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
        let mut preference = DWMWCP_DEFAULT;
        let rounded = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&mut preference as *mut i32).cast(),
                size_of::<i32>() as u32,
            )
        } >= 0;
        let logical_radius = if rounded {
            match preference {
                DWMWCP_DONOTROUND => 0,
                DWMWCP_ROUNDSMALL => 4,
                _ => 8,
            }
        } else {
            8
        };
        let radius = (logical_radius * dpi as i64 / 96).max(0);
        (visible, insets, dpi, radius)
    }
    impl DragOverlay {
        fn create(target: HWND, bounds: Rect, rgb: u32) -> Result<Self, WindowError> {
            if !ensure_overlay_class() {
                return Err(api_error());
            }
            let instance = unsafe { GetModuleHandleW(null()) };
            let color = accent_colorref(rgb);
            let hwnd = unsafe {
                CreateWindowExW(
                    WS_EX_LAYERED
                        | WS_EX_TRANSPARENT
                        | WS_EX_TOPMOST
                        | WS_EX_TOOLWINDOW
                        | WS_EX_NOACTIVATE,
                    overlay_class_name().as_ptr(),
                    overlay_class_name().as_ptr(),
                    WS_POPUP,
                    0,
                    0,
                    1,
                    1,
                    null_mut(),
                    null_mut(),
                    instance,
                    color as usize as *const c_void,
                )
            };
            if hwnd.is_null() {
                return Err(api_error());
            }
            if unsafe { SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA) } == 0 {
                unsafe { DestroyWindow(hwnd) };
                return Err(api_error());
            }
            let (visible, insets, dpi, corner_radius) = frame_metrics(target, bounds);
            let mut overlay = Self {
                hwnd: hwnd as isize,
                insets,
                dpi,
                corner_radius,
                border: (2 * dpi as i64 / 96).max(2),
                frame: None,
            };
            overlay.position(visible);
            if overlay.frame.is_none() {
                return Err(api_error());
            }
            Ok(overlay)
        }
        fn predicted_frame(&self, target: Rect) -> Rect {
            Rect {
                left: target.left.saturating_add(self.insets.left),
                top: target.top.saturating_add(self.insets.top),
                right: target.right.saturating_sub(self.insets.right),
                bottom: target.bottom.saturating_sub(self.insets.bottom),
            }
        }
        fn follow_expected(&mut self, target: Rect) {
            self.position(self.predicted_frame(target));
        }
        fn follow_actual(&mut self, hwnd: HWND, target: Rect) {
            let (visible, insets, dpi, corner_radius) = frame_metrics(hwnd, target);
            self.insets = insets;
            self.dpi = dpi;
            self.corner_radius = corner_radius;
            self.border = (2 * dpi as i64 / 96).max(2);
            self.position(visible);
        }
        fn position(&mut self, bounds: Rect) {
            let Ok(x) = i32::try_from(bounds.left) else {
                return;
            };
            let Ok(y) = i32::try_from(bounds.top) else {
                return;
            };
            let Ok(width) = i32::try_from(bounds.width()) else {
                return;
            };
            let Ok(height) = i32::try_from(bounds.height()) else {
                return;
            };
            if width <= 0 || height <= 0 || self.hwnd == 0 {
                return;
            }
            let size_changed = self.frame.is_none_or(|frame| {
                frame.width() != bounds.width() || frame.height() != bounds.height()
            });
            if size_changed && !self.update_ring(width, height) {
                unsafe { ShowWindow(self.hwnd as HWND, SW_HIDE) };
                return;
            }
            if unsafe {
                SetWindowPos(
                    self.hwnd as HWND,
                    HWND_TOPMOST,
                    x,
                    y,
                    width,
                    height,
                    SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW,
                )
            } == 0
            {
                return;
            }

            self.frame = Some(bounds);
            self.repaint();
        }
        fn update_ring(&self, width: i32, height: i32) -> bool {
            let outer = unsafe {
                CreateRoundRectRgn(
                    0,
                    0,
                    width + 1,
                    height + 1,
                    (self.corner_radius * 2).clamp(0, width as i64) as i32,
                    (self.corner_radius * 2).clamp(0, height as i64) as i32,
                )
            };
            if outer.is_null() {
                return false;
            }
            let inset = self.border as i32;
            let inner = if width > 2 * inset && height > 2 * inset {
                unsafe {
                    CreateRoundRectRgn(
                        inset,
                        inset,
                        width - inset + 1,
                        height - inset + 1,
                        (self.corner_radius * 2 - 2 * inset as i64).max(0) as i32,
                        (self.corner_radius * 2 - 2 * inset as i64).max(0) as i32,
                    )
                }
            } else {
                unsafe { CreateRectRgn(0, 0, 0, 0) }
            };
            let ring = unsafe { CreateRectRgn(0, 0, 0, 0) };
            if inner.is_null() || ring.is_null() {
                unsafe {
                    DeleteObject(outer);
                    if !inner.is_null() {
                        DeleteObject(inner);
                    }
                    if !ring.is_null() {
                        DeleteObject(ring);
                    }
                }
                return false;
            }
            let combined = unsafe { CombineRgn(ring, outer, inner, RGN_DIFF) };
            unsafe {
                DeleteObject(outer);
                DeleteObject(inner);
            }
            if combined == ERROR || unsafe { SetWindowRgn(self.hwnd as HWND, ring, 1) } == 0 {
                unsafe { DeleteObject(ring) };
                return false;
            }
            true
        }
        fn repaint(&self) {
            if self.hwnd != 0 {
                unsafe {
                    RedrawWindow(
                        self.hwnd as HWND,
                        null(),
                        null_mut(),
                        RDW_INVALIDATE | RDW_ERASE | RDW_UPDATENOW,
                    );
                }
            }
        }
    }
    /// A private per-operation property disappears with the window instance.
    /// It detects same-thread HWND reuse after acquisition; like every cross-
    /// process Win32 check, the final check/call pair is not atomic with destruction.
    struct InstanceTag {
        hwnd: isize,
        name: Vec<u16>,
        token: Box<u8>,
    }
    #[derive(Clone, Copy)]
    struct OpacityBaseline {
        exstyle: u32,
        alpha: u8,
        color_key: u32,
        flags: u32,
    }
    struct OpacityState {
        tag: InstanceTag,
        baseline: OpacityBaseline,
    }
    impl InstanceTag {
        fn acquire(target: TargetIdentity) -> Result<Self, WindowError> {
            static NEXT: AtomicU64 = AtomicU64::new(1);
            let serial = NEXT.fetch_add(1, SeqCst);
            if serial == u64::MAX {
                return Err(WindowError::GenerationExhausted);
            }
            let tag = Self {
                hwnd: target.hwnd,
                name: format!(
                    "Capselle.Window.{}.{}.{}",
                    unsafe { GetCurrentProcessId() },
                    unsafe { GetTickCount64() },
                    serial
                )
                .encode_utf16()
                .chain(Some(0))
                .collect(),
                token: Box::new(1),
            };
            let hwnd = tag.hwnd as HWND;
            if identity(hwnd)? != target {
                return Err(WindowError::InvalidTarget);
            }
            if unsafe { SetPropW(hwnd, tag.name.as_ptr(), tag.value()) } == 0 {
                return Err(api_error());
            }
            if identity(hwnd)? != target {
                return Err(WindowError::InvalidTarget);
            }
            tag.check()?;
            Ok(tag)
        }
        fn value(&self) -> HANDLE {
            (&*self.token as *const u8 as *mut u8).cast()
        }
        fn check(&self) -> Result<(), WindowError> {
            if unsafe { GetPropW(self.hwnd as HWND, self.name.as_ptr()) } != self.value() {
                Err(WindowError::InvalidTarget)
            } else {
                Ok(())
            }
        }
    }
    impl Drop for InstanceTag {
        fn drop(&mut self) {
            if self.check().is_ok() {
                unsafe {
                    RemovePropW(self.hwnd as HWND, self.name.as_ptr());
                }
            }
        }
    }
    fn point(p: ScreenPoint) -> Point {
        Point {
            x: p.x as i64,
            y: p.y as i64,
        }
    }
    fn rect(r: RECT) -> Rect {
        Rect {
            left: r.left as i64,
            top: r.top as i64,
            right: r.right as i64,
            bottom: r.bottom as i64,
        }
    }
    fn api_error() -> WindowError {
        match unsafe { GetLastError() } {
            ERROR_ACCESS_DENIED => WindowError::AccessDenied,
            ERROR_TIMEOUT => WindowError::Timeout,
            _ => WindowError::ApiFailure,
        }
    }
    fn extended_style(hwnd: HWND) -> Result<isize, WindowError> {
        unsafe {
            SetLastError(0);
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if style == 0 && GetLastError() != 0 {
                Err(api_error())
            } else {
                Ok(style)
            }
        }
    }
    fn set_extended_style(hwnd: HWND, style: isize) -> Result<(), WindowError> {
        unsafe {
            SetLastError(0);
            let previous = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style);
            if previous == 0 && GetLastError() != 0 {
                Err(api_error())
            } else {
                Ok(())
            }
        }
    }
    fn current_layered_attributes(
        hwnd: HWND,
        exstyle: isize,
    ) -> Result<(u32, u8, u32), WindowError> {
        if exstyle as u32 & WS_EX_LAYERED == 0 {
            return Ok((0, u8::MAX, LWA_ALPHA));
        }
        let mut color_key = 0;
        let mut alpha = u8::MAX;
        let mut flags = 0;
        if unsafe { GetLayeredWindowAttributes(hwnd, &mut color_key, &mut alpha, &mut flags) } == 0
        {
            return Err(WindowError::Unsupported);
        }
        if flags & LWA_ALPHA == 0 {
            alpha = u8::MAX;
        }
        Ok((color_key, alpha, flags))
    }
    fn capture_opacity_baseline(
        hwnd: HWND,
        exstyle: isize,
    ) -> Result<OpacityBaseline, WindowError> {
        let (color_key, alpha, flags) = if exstyle as u32 & WS_EX_LAYERED != 0 {
            current_layered_attributes(hwnd, exstyle)?
        } else {
            (0, u8::MAX, LWA_ALPHA)
        };
        Ok(OpacityBaseline {
            exstyle: exstyle as u32,
            alpha,
            color_key,
            flags,
        })
    }
    fn restore_opacity(
        hwnd: HWND,
        current_exstyle: isize,
        baseline: OpacityBaseline,
    ) -> Result<(), WindowError> {
        let current = current_exstyle as u32;
        let original_layered = baseline.exstyle & WS_EX_LAYERED;
        let restored = (current & !WS_EX_LAYERED) | original_layered;
        if restored != current {
            set_extended_style(hwnd, restored as isize)?;
        }
        if original_layered != 0 {
            if unsafe {
                SetLayeredWindowAttributes(hwnd, baseline.color_key, baseline.alpha, baseline.flags)
            } == 0
            {
                return Err(api_error());
            }
        }
        Ok(())
    }
    fn query_rect(hwnd: HWND) -> Result<Rect, WindowError> {
        let mut value = RECT::default();
        if unsafe { GetWindowRect(hwnd, &mut value) } == 0 {
            return Err(api_error());
        }
        let r = rect(value);
        if r.width() == 0 || r.height() == 0 {
            return Err(WindowError::InvalidTarget);
        }
        Ok(r)
    }
    fn is_cloaked(hwnd: HWND) -> bool {
        let mut cloaked: u32 = 0;
        unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED as u32,
                (&mut cloaked as *mut u32).cast(),
                size_of::<u32>() as u32,
            ) >= 0
                && cloaked != 0
        }
    }
    fn identity(hwnd: HWND) -> Result<TargetIdentity, WindowError> {
        unsafe {
            if hwnd.is_null()
                || IsWindow(hwnd) == 0
                || GetAncestor(hwnd, GA_ROOT) != hwnd
                || IsWindowVisible(hwnd) == 0
                || IsWindowEnabled(hwnd) == 0
                || IsIconic(hwnd) != 0
            {
                return Err(WindowError::InvalidTarget);
            }
            if hwnd == GetDesktopWindow() || hwnd == GetShellWindow() {
                return Err(WindowError::InvalidTarget);
            }
            let mut class = [0u16; 96];
            let len = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
            if len == 0 {
                return Err(api_error());
            }
            let class = String::from_utf16_lossy(&class[..len as usize]);
            if matches!(
                class.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "#32768"
            ) {
                return Err(WindowError::InvalidTarget);
            }
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            if style & WS_CHILD != 0 {
                return Err(WindowError::InvalidTarget);
            }
            if is_cloaked(hwnd) {
                return Err(WindowError::InvalidTarget);
            }
            let mut pid = 0;
            let tid = GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 || tid == 0 {
                return Err(WindowError::InvalidTarget);
            }
            Ok(TargetIdentity {
                hwnd: hwnd as isize,
                process_id: pid,
                thread_id: tid,
            })
        }
    }
    fn token_integrity(process: HANDLE) -> Result<u32, WindowError> {
        unsafe {
            let mut token = null_mut();
            if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
                return Err(WindowError::AccessDenied);
            }
            // Aligned storage for TOKEN_MANDATORY_LABEL and its small SID.
            let mut buffer = [0usize; 64];
            let mut needed = 0;
            let ok = GetTokenInformation(
                token,
                TokenIntegrityLevel,
                buffer.as_mut_ptr().cast(),
                size_of_val(&buffer) as u32,
                &mut needed,
            );
            let result = if ok == 0 {
                Err(WindowError::AccessDenied)
            } else {
                let label = &*(buffer.as_ptr() as *const TOKEN_MANDATORY_LABEL);
                let count = GetSidSubAuthorityCount(label.Label.Sid);
                if count.is_null() || *count == 0 {
                    Err(WindowError::AccessDenied)
                } else {
                    Ok(*GetSidSubAuthority(label.Label.Sid, (*count - 1) as u32))
                }
            };
            CloseHandle(token);
            result
        }
    }
    impl NativeBackend {
        fn validate(&self, target: TargetIdentity) -> Result<HWND, WindowError> {
            let hwnd = target.hwnd as HWND;
            if identity(hwnd)? != target {
                return Err(WindowError::InvalidTarget);
            }
            unsafe {
                let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, target.process_id);
                if process.is_null() {
                    return Err(WindowError::AccessDenied);
                }
                let integrity = token_integrity(process);
                CloseHandle(process);
                if integrity? > self.integrity {
                    return Err(WindowError::AccessDenied);
                }
            }
            Ok(hwnd)
        }
        fn apply(
            &self,
            target: TargetIdentity,
            bounds: Rect,
            resize: bool,
            asynchronous: bool,
        ) -> Result<(), WindowError> {
            let hwnd = self.validate(target)?;
            let x = i32::try_from(bounds.left).map_err(|_| WindowError::CoordinateOverflow)?;
            let y = i32::try_from(bounds.top).map_err(|_| WindowError::CoordinateOverflow)?;
            let (w, h, size_flag) = if resize {
                let w =
                    i32::try_from(bounds.width()).map_err(|_| WindowError::CoordinateOverflow)?;
                let h =
                    i32::try_from(bounds.height()).map_err(|_| WindowError::CoordinateOverflow)?;
                if w <= 0 || h <= 0 {
                    return Err(WindowError::CoordinateOverflow);
                }
                (w, h, 0)
            } else {
                // A move must not reapply stale dimensions or trigger size
                // negotiation in the target window on every pointer update.
                (0, 0, SWP_NOSIZE)
            };
            let async_flag = if asynchronous { SWP_ASYNCWINDOWPOS } else { 0 };
            if unsafe {
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    x,
                    y,
                    w,
                    h,
                    SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | size_flag | async_flag,
                )
            } == 0
            {
                return Err(api_error());
            }
            Ok(())
        }
        fn observe_in_flight(
            &self,
            drag: &mut NativeDrag,
            hwnd: HWND,
        ) -> Result<bool, WindowError> {
            let Some(flight) = drag.in_flight else {
                return Ok(true);
            };
            let timed_out = flight.submitted_at.elapsed() >= UPDATE_SETTLE_TIMEOUT;
            if identity(hwnd).is_err() || drag.tag.check().is_err() {
                if timed_out {
                    drag.in_flight = None;
                    return Ok(true);
                }
                return Ok(false);
            }
            let actual = match query_rect(hwnd) {
                Ok(rect) => rect,
                Err(_) if timed_out => {
                    drag.in_flight = None;
                    return Ok(true);
                }
                Err(error) => return Err(error),
            };
            if actual == flight.before && actual != flight.expected && !timed_out {
                return Ok(false);
            }
            drag.rect = actual;
            drag.start = flight.pointer;
            drag.in_flight = None;
            if let Some(overlay) = drag.overlay.as_mut() {
                overlay.follow_actual(hwnd, actual);
            }
            Ok(true)
        }
        fn adjust_opacity(
            &mut self,
            target: TargetIdentity,
            hwnd: HWND,
            increase: bool,
            operation_tag: InstanceTag,
        ) -> Result<(), WindowError> {
            let key = (target.hwnd, target.process_id, target.thread_id);
            if self
                .opacity_states
                .get(&key)
                .is_some_and(|state| state.tag.check().is_err())
            {
                self.opacity_states.remove(&key);
            }

            let exstyle = extended_style(hwnd)?;
            let baseline = if let Some(state) = self.opacity_states.get(&key) {
                state.baseline
            } else {
                if self.opacity_states.len() >= 64 {
                    return Err(WindowError::Busy);
                }
                capture_opacity_baseline(hwnd, exstyle)?
            };
            let (color_key, alpha, flags) = current_layered_attributes(hwnd, exstyle)?;
            let next = adjusted_opacity(alpha, increase);
            if next == alpha {
                if alpha == u8::MAX && self.opacity_states.contains_key(&key) {
                    restore_opacity(hwnd, exstyle, baseline)?;
                    self.opacity_states.remove(&key);
                }
                return Ok(());
            }
            if next == u8::MAX {
                if let Err(error) = restore_opacity(hwnd, exstyle, baseline) {
                    if !self.opacity_states.contains_key(&key) {
                        self.opacity_states.insert(
                            key,
                            OpacityState {
                                tag: operation_tag,
                                baseline,
                            },
                        );
                    }
                    return Err(error);
                }
                self.opacity_states.remove(&key);
                return Ok(());
            }

            let newly_layered = exstyle as u32 & WS_EX_LAYERED == 0;
            if newly_layered {
                set_extended_style(hwnd, (exstyle as u32 | WS_EX_LAYERED) as isize)?;
            }
            if unsafe { SetLayeredWindowAttributes(hwnd, color_key, next, flags | LWA_ALPHA) } == 0
            {
                let error = api_error();
                if newly_layered && set_extended_style(hwnd, exstyle).is_err() {
                    if !self.opacity_states.contains_key(&key) {
                        self.opacity_states.insert(
                            key,
                            OpacityState {
                                tag: operation_tag,
                                baseline,
                            },
                        );
                    }
                }
                return Err(error);
            }
            if !self.opacity_states.contains_key(&key) {
                self.opacity_states.insert(
                    key,
                    OpacityState {
                        tag: operation_tag,
                        baseline,
                    },
                );
            }
            Ok(())
        }
    }
    impl Drop for NativeBackend {
        fn drop(&mut self) {
            for (hwnd, pin) in self.pinned.drain() {
                if pin.tag.check().is_ok() {
                    let _ = set_topmost(hwnd as HWND, false);
                }
            }
            for ((hwnd_value, process_id, thread_id), state) in self.opacity_states.drain() {
                if state.tag.check().is_err() {
                    continue;
                }
                let hwnd = hwnd_value as HWND;
                let mut current_process = 0;
                let current_thread =
                    unsafe { GetWindowThreadProcessId(hwnd, &mut current_process) };
                if unsafe { IsWindow(hwnd) } == 0
                    || current_process != process_id
                    || current_thread != thread_id
                {
                    continue;
                }
                if let Ok(style) = extended_style(hwnd) {
                    let _ = restore_opacity(hwnd, style, state.baseline);
                }
            }
        }
    }
    fn work_area(monitor: HMONITOR) -> Result<Rect, WindowError> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
            return Err(api_error());
        }
        Ok(rect(info.rcWork))
    }
    fn tracking(hwnd: HWND) -> Result<TrackSize, WindowError> {
        unsafe {
            let dpi = GetDpiForWindow(hwnd).max(96);
            let min_w = GetSystemMetricsForDpi(SM_CXMINTRACK, dpi).max(1);
            let min_h = GetSystemMetricsForDpi(SM_CYMINTRACK, dpi).max(1);
            let mut info = MINMAXINFO::default();
            info.ptMinTrackSize = POINT { x: min_w, y: min_h };
            info.ptMaxTrackSize = POINT {
                x: GetSystemMetricsForDpi(SM_CXMAXTRACK, dpi).max(min_w),
                y: GetSystemMetricsForDpi(SM_CYMAXTRACK, dpi).max(min_h),
            };
            let mut result = 0;
            SetLastError(0);
            if SendMessageTimeoutW(
                hwnd,
                WM_GETMINMAXINFO,
                0,
                (&mut info as *mut MINMAXINFO) as isize,
                SMTO_ABORTIFHUNG | SMTO_BLOCK | SMTO_ERRORONEXIT,
                60,
                &mut result,
            ) == 0
            {
                return Err(if GetLastError() == ERROR_ACCESS_DENIED {
                    WindowError::AccessDenied
                } else {
                    WindowError::Timeout
                });
            }
            Ok(TrackSize {
                min_width: (info.ptMinTrackSize.x.max(min_w)) as i64,
                min_height: (info.ptMinTrackSize.y.max(min_h)) as i64,
                max_width: (info.ptMaxTrackSize.x > 0).then_some(info.ptMaxTrackSize.x as i64),
                max_height: (info.ptMaxTrackSize.y > 0).then_some(info.ptMaxTrackSize.y as i64),
            })
        }
    }
    fn restore_no_activate(hwnd: HWND) -> Result<(), WindowError> {
        unsafe {
            if IsZoomed(hwnd) == 0 {
                return Ok(());
            }
            // Unlike ShowWindow(SW_RESTORE), this never blocks the worker on a
            // foreign UI thread, and it does not activate the moved window.
            if ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE) == 0 {
                return Err(api_error());
            }
            let deadline = Instant::now() + Duration::from_millis(200);
            while IsZoomed(hwnd) != 0 {
                if Instant::now() >= deadline {
                    return Err(WindowError::Timeout);
                }
                if IsWindow(hwnd) == 0 {
                    return Err(WindowError::InvalidTarget);
                }
                thread::sleep(Duration::from_millis(2));
            }
        }
        Ok(())
    }
    #[derive(Clone, Copy)]
    struct Monitor {
        handle: HMONITOR,
        work: Rect,
    }
    unsafe extern "system" fn collect_monitor(
        handle: HMONITOR,
        _: HDC,
        _: *mut RECT,
        data: LPARAM,
    ) -> i32 {
        // The callback runs synchronously while this worker-owned Vec is alive.
        let list = unsafe { &mut *(data as *mut Vec<Monitor>) };
        if let Ok(work) = work_area(handle) {
            list.push(Monitor { handle, work });
        }
        1
    }
    fn monitors() -> Result<Vec<Monitor>, WindowError> {
        let mut list: Vec<Monitor> = Vec::new();
        if unsafe {
            EnumDisplayMonitors(
                null_mut(),
                null(),
                Some(collect_monitor),
                (&mut list as *mut Vec<Monitor>) as isize,
            )
        } == 0
        {
            return Err(api_error());
        }
        list.sort_by_key(|m| (m.work.left, m.work.top));
        if list.is_empty() {
            return Err(WindowError::ApiFailure);
        }
        Ok(list)
    }
    impl WindowBackend for NativeBackend {
        type Drag = NativeDrag;
        fn initialize(&mut self) -> Result<(), WindowError> {
            // Thread-local only: never SetProcessDpiAwareness/Context.
            if unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
                .is_null()
            {
                return Err(WindowError::DpiUnavailable);
            }
            self.integrity = token_integrity(unsafe { GetCurrentProcess() })?;
            Ok(())
        }
        fn tick(&mut self, current: bool) {
            if !self.pinned.is_empty() {
                let now = Instant::now();
                if self.next_pin_refresh.is_none_or(|next| now >= next) {
                    self.pinned.retain(|_, pin| pin.refresh(now));
                    self.next_pin_refresh = Some(now + Duration::from_millis(4));
                }
            }
            if self
                .opacity_outline
                .as_ref()
                .is_some_and(|(target, until, _)| {
                    !current
                        || Instant::now() >= *until
                        || unsafe { IsWindow(target.hwnd as HWND) } == 0
                })
            {
                self.opacity_outline = None;
            }
            let mut msg = MSG::default();
            unsafe {
                for _ in 0..16 {
                    if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                        break;
                    }
                    DispatchMessageW(&msg);
                }
            }
        }
        fn begin(&mut self, kind: DragKind, start: ScreenPoint) -> Result<NativeDrag, WindowError> {
            self.opacity_outline = None;
            let hwnd = unsafe {
                GetAncestor(
                    WindowFromPoint(POINT {
                        x: start.x,
                        y: start.y,
                    }),
                    GA_ROOT,
                )
            };
            let target = identity(hwnd)?;
            self.validate(target)?;
            let tag = InstanceTag::acquire(target)?;
            let maximized = unsafe { IsZoomed(hwnd) != 0 };
            if kind == DragKind::Resize
                && (maximized
                    || unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32 & WS_THICKFRAME == 0)
            {
                return Err(WindowError::Unsupported);
            }
            let bounds = query_rect(hwnd)?;
            let mut placement = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if unsafe { GetWindowPlacement(hwnd, &mut placement) } == 0 {
                return Err(api_error());
            }
            let normal = rect(placement.rcNormalPosition);
            let limits = if kind == DragKind::Resize {
                tracking(hwnd)?
            } else {
                TrackSize::default()
            };
            tag.check()?;

            let drag = NativeDrag {
                tag,
                target,
                kind,
                start,
                rect: bounds,
                edge: geometry::resize_edge(bounds, point(start)),
                limits,
                maximized,
                normal_size: (normal.width(), normal.height()),
                pointer_fraction: ((start.x as i64 - bounds.left) as f64 / bounds.width() as f64)
                    .clamp(0.0, 1.0),
                pending_pointer: None,
                in_flight: None,
                terminal: None,
                overlay: None,
            };
            Ok(drag)
        }
        fn update(
            &mut self,
            drag: &mut NativeDrag,
            current: ScreenPoint,
            terminal: DragTerminal,
        ) -> Result<bool, WindowError> {
            if terminal == DragTerminal::Cancelled {
                drag.terminal = Some(DragTerminal::Cancelled);
                drag.pending_pointer = None;
                if drag.in_flight.is_none() {
                    return Ok(true);
                }
                let hwnd = drag.target.hwnd as HWND;
                self.observe_in_flight(drag, hwnd)?;
                return Ok(drag.in_flight.is_none());
            }
            if drag.terminal == Some(DragTerminal::Cancelled) {
                return Ok(drag.in_flight.is_none());
            }
            if drag.terminal.is_none() {
                drag.pending_pointer = Some(current);
                if terminal == DragTerminal::Ended {
                    drag.terminal = Some(DragTerminal::Ended);
                }
            }
            let hwnd = self.validate(drag.target)?;
            drag.tag.check()?;
            if drag.in_flight.is_some() {
                self.observe_in_flight(drag, hwnd)?;
                if drag.in_flight.is_some() {
                    return Ok(false);
                }
            }
            let Some(pointer) = drag.pending_pointer.take() else {
                return Ok(drag.terminal == Some(DragTerminal::Ended));
            };
            let restoring = drag.maximized;
            if pointer == drag.start {
                return Ok(drag.terminal == Some(DragTerminal::Ended));
            }
            if drag.overlay.is_none() && !self.pinned.contains_key(&drag.target.hwnd) {
                drag.overlay =
                    DragOverlay::create(hwnd, drag.rect, crate::system_accent_color()).ok();
            }
            let bounds = if restoring {
                let work = work_area(unsafe {
                    MonitorFromPoint(
                        POINT {
                            x: pointer.x,
                            y: pointer.y,
                        },
                        MONITOR_DEFAULTTONEAREST,
                    )
                })?;
                drag.tag.check()?;
                restore_no_activate(hwnd)?;
                drag.tag.check()?;
                drag.rect = query_rect(hwnd)?;
                drag.maximized = false;
                geometry::restore_anchor(
                    work,
                    drag.normal_size,
                    point(pointer),
                    drag.pointer_fraction,
                )
            } else if drag.kind == DragKind::Move {
                geometry::move_from(drag.rect, point(drag.start), point(pointer))
            } else {
                geometry::resize_by(
                    drag.rect,
                    drag.edge,
                    point(drag.start),
                    point(pointer),
                    drag.limits,
                )
            };
            if bounds == drag.rect {
                // A min/max constraint may absorb pointer motion without a
                // native request. Advance the logical pointer anchor so a
                // reversal moves away from the constraint immediately.
                drag.start = pointer;
                return Ok(drag.terminal == Some(DragTerminal::Ended));
            }
            drag.tag.check()?;
            self.apply(drag.target, bounds, drag.kind == DragKind::Resize, true)?;
            drag.in_flight = Some(InFlightUpdate {
                before: drag.rect,
                expected: bounds,
                pointer,
                submitted_at: Instant::now(),
            });
            if let Some(overlay) = drag.overlay.as_mut() {
                overlay.follow_expected(bounds);
            }
            Ok(false)
        }
        fn execute(
            &mut self,
            action: WindowAction,
            target: TargetIdentity,
        ) -> Result<(), WindowError> {
            if matches!(action, WindowAction::OpacityUp | WindowAction::OpacityDown) {
                let tag = InstanceTag::acquire(target)?;
                tag.check()?;
                let hwnd = self.validate(target)?;
                tag.check()?;
                self.adjust_opacity(target, hwnd, action == WindowAction::OpacityUp, tag)?;
                if self.pinned.contains_key(&target.hwnd) {
                    return Ok(());
                }
                let until = Instant::now() + Duration::from_millis(450);
                if let Ok(bounds) = query_rect(hwnd) {
                    if let Some((previous, deadline, outline)) = &mut self.opacity_outline
                        && *previous == target
                    {
                        *deadline = until;
                        outline.follow_actual(hwnd, bounds);
                    } else {
                        self.opacity_outline =
                            DragOverlay::create(hwnd, bounds, crate::system_accent_color())
                                .ok()
                                .map(|outline| (target, until, outline));
                    }
                }
                return Ok(());
            }
            let tag = InstanceTag::acquire(target)?;
            tag.check()?;
            let hwnd = self.validate(target)?;
            tag.check()?;
            match action {
                WindowAction::Move | WindowAction::Resize => {
                    if action == WindowAction::Resize
                        && (unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32 & WS_THICKFRAME
                            == 0
                            || unsafe { IsZoomed(hwnd) } != 0)
                    {
                        return Err(WindowError::Unsupported);
                    }
                    // Native interactive keyboard loops are intentionally posted,
                    // not synchronously sent: they run until the user accepts/cancels.
                    let command = if action == WindowAction::Move {
                        SC_MOVE | 2
                    } else {
                        SC_SIZE | 8
                    };
                    if unsafe { PostMessageW(hwnd, WM_SYSCOMMAND, command as usize, 0) } == 0 {
                        return Err(api_error());
                    }
                    Ok(())
                }
                WindowAction::MaximizeRestore => {
                    let show = if unsafe { IsZoomed(hwnd) } != 0 {
                        SW_SHOWNOACTIVATE
                    } else {
                        SW_MAXIMIZE
                    };
                    if unsafe { ShowWindowAsync(hwnd, show) } == 0 {
                        Err(api_error())
                    } else {
                        Ok(())
                    }
                }
                WindowAction::ToggleTopmost => {
                    let pending = self
                        .pinned
                        .get(&target.hwnd)
                        .is_some_and(|pin| pin.pending_until.is_some() && pin.tag.check().is_ok());
                    let pin = !pending && extended_style(hwnd)? as u32 & WS_EX_TOPMOST == 0;
                    set_topmost(hwnd, pin)?;
                    if self
                        .opacity_outline
                        .as_ref()
                        .is_some_and(|(previous, _, _)| *previous == target)
                    {
                        self.opacity_outline = None;
                    }
                    if pin {
                        let now = Instant::now();
                        let mut state = PinnedWindow {
                            tag,
                            pending_until: Some(now + UPDATE_SETTLE_TIMEOUT),
                            outline: None,
                            bounds: None,
                        };
                        if state.refresh(now) {
                            self.pinned.insert(target.hwnd, state);
                        }
                    } else {
                        self.pinned.remove(&target.hwnd);
                    }
                    Ok(())
                }
                WindowAction::Minimize => {
                    if unsafe { ShowWindowAsync(hwnd, SW_MINIMIZE) } == 0 {
                        Err(api_error())
                    } else {
                        Ok(())
                    }
                }
                WindowAction::SnapLeft | WindowAction::SnapRight => {
                    if unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32 & WS_THICKFRAME == 0 {
                        return Err(WindowError::Unsupported);
                    }
                    let work =
                        work_area(unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) })?;
                    let mid = work.left + work.width() / 2;
                    let desired = if action == WindowAction::SnapLeft {
                        Rect { right: mid, ..work }
                    } else {
                        Rect { left: mid, ..work }
                    };
                    let limits = tracking(hwnd)?;
                    let desired = geometry::resize_from(
                        desired,
                        ResizeEdge::BottomRight,
                        Point {
                            x: desired.right,
                            y: desired.bottom,
                        },
                        limits,
                    );
                    restore_no_activate(hwnd)?;
                    self.apply(target, desired, true, false)
                }
                WindowAction::PreviousMonitor | WindowAction::NextMonitor => {
                    let list = monitors()?;
                    let source_handle =
                        unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
                    let source_index = list
                        .iter()
                        .position(|m| m.handle == source_handle)
                        .ok_or(WindowError::InvalidTarget)?;
                    let step = if action == WindowAction::NextMonitor {
                        1
                    } else {
                        list.len() - 1
                    };
                    let dest = list[(source_index + step) % list.len()];
                    if dest.handle == source_handle {
                        return Ok(());
                    }
                    let was_maximized = unsafe { IsZoomed(hwnd) != 0 };
                    restore_no_activate(hwnd)?;
                    let bounds = query_rect(hwnd)?;
                    let moved = geometry::keep_title_visible(
                        geometry::translate_work_area(bounds, list[source_index].work, dest.work),
                        dest.work,
                        40,
                    );
                    self.apply(target, moved, true, false)?;
                    if was_maximized {
                        // SetWindowPos is asynchronous across UI threads. Wait only
                        // for monitor selection before posting re-maximize.
                        let deadline = Instant::now() + Duration::from_millis(200);
                        while unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }
                            != dest.handle
                        {
                            self.validate(target)?;
                            if Instant::now() >= deadline {
                                return Err(WindowError::Timeout);
                            }
                            thread::sleep(Duration::from_millis(2));
                        }
                        if unsafe { ShowWindowAsync(hwnd, SW_MAXIMIZE) } == 0 {
                            return Err(api_error());
                        }
                    }
                    Ok(())
                }
                WindowAction::OpacityUp | WindowAction::OpacityDown => unreachable!(),
            }
        }
    }
}
