//! Opt-in diagnostics. Only Caps events and confirmed repairs go to disk.
use capselle_engine::{CapsKeyCheck, CapsSnapshot, Decision, Engine, KeyEvent};
use capselle_model::{key_name, modifier_for_scan};
use std::{
    fmt::Write as _,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
};
use windows_sys::Win32::{
    System::SystemInformation::{GetLocalTime, GetTickCount64},
    UI::WindowsAndMessaging::{KBDLLHOOKSTRUCT, LLKHF_INJECTED},
};

const MAX_BYTES: u64 = 1024 * 1024;
static DROPPED: AtomicU64 = AtomicU64::new(0);
struct TraceState {
    focus: Focus,
    session: Option<Session>,
}
static TRACE: Mutex<TraceState> = Mutex::new(TraceState {
    focus: Focus {
        hwnd: 0,
        app: [0; 48],
        changes: 0,
    },
    session: None,
});

fn try_trace() -> Option<std::sync::MutexGuard<'static, TraceState>> {
    TRACE
        .try_lock()
        .map_err(|_| DROPPED.fetch_add(1, Ordering::Relaxed))
        .ok()
}

#[derive(Clone, Copy)]
struct Focus {
    hwnd: isize,
    app: [u8; 48],
    changes: u64,
}

impl Focus {
    fn name(&self) -> &str {
        std::str::from_utf8(&self.app)
            .unwrap()
            .trim_end_matches('\0')
    }
}

// Called by the Agent using the foreground information it already resolved.
pub fn foreground(hwnd: isize, exe: &str) {
    let mut state = TRACE.lock().unwrap();
    let TraceState { focus, session } = &mut *state;
    if focus.hwnd != hwnd {
        focus.changes += 1;
    }
    focus.hwnd = hwnd;
    let name = Path::new(exe)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("?");
    let name = &name[..name.floor_char_boundary(focus.app.len().min(name.len()))];
    focus.app.fill(0);
    focus.app[..name.len()].copy_from_slice(name.as_bytes());
    if let Some(session) = session {
        let now = unsafe { GetTickCount64() };
        for key in session.keys.iter_mut().flatten() {
            if key.focus.changes != focus.changes && key.first_switch.is_none() {
                key.first_switch = Some((now, *focus));
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Press {
    time_ms: u64,
    event_ms: u32,
    last_ms: u64,
    repeats: u32,
    vk: u32,
    injected: bool,
    modifiers: u16,
    context: &'static str,
    focus: Focus,
    first_switch: Option<(u64, Focus)>,
}

enum Entry {
    Caps(Record),
    Repair(Repair),
}

struct Repair {
    scan: u16,
    now: u64,
    press: Option<Press>,
    focus: Focus,
    suspend_ms: Option<u64>,
    restart_ms: Option<u64>,
}

struct Session {
    tx: SyncSender<Entry>,
    worker: thread::JoinHandle<io::Result<()>>,
    keys: Vec<Option<Press>>,
    suspend_ms: Option<u64>,
    restart_ms: Option<u64>,
}

pub(crate) fn suspend() {
    if let Some(session) = TRACE.lock().unwrap().session.as_mut() {
        session.suspend_ms = Some(unsafe { GetTickCount64() });
    }
}

pub(crate) fn restart() {
    if let Some(session) = TRACE.lock().unwrap().session.as_mut() {
        session.restart_ms = Some(unsafe { GetTickCount64() });
    }
}

impl Session {
    fn send(&self, entry: Entry) {
        if self.tx.try_send(entry).is_err() {
            DROPPED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub fn control(root: &Path, enabled: Option<bool>) -> Result<String, String> {
    let path = root.join("caps-trace.log");
    let mut state = TRACE.lock().map_err(|e| e.to_string())?;
    let slot = &mut state.session;
    if enabled == Some(false) || slot.as_ref().is_some_and(|s| s.worker.is_finished()) {
        if let Some(session) = slot.take() {
            drop(session.tx);
            session
                .worker
                .join()
                .map_err(|_| "Trace writer stopped")?
                .map_err(|e| e.to_string())?;
        }
    }
    if enabled == Some(true) && slot.is_none() {
        let file = open_log(&path).map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::sync_channel(128);
        let log = path.clone();
        let worker = thread::Builder::new()
            .name("Caps trace".into())
            .stack_size(128 * 1024)
            .spawn(move || write_log(log, file, rx))
            .map_err(|e| e.to_string())?;
        DROPPED.store(0, Ordering::Relaxed);
        *slot = Some(Session {
            tx,
            worker,
            keys: vec![None; 512],
            suspend_ms: None,
            restart_ms: None,
        });
    }
    let state = if slot.is_some() { "on" } else { "off" };
    let dropped = DROPPED.load(Ordering::Relaxed);
    Ok(format!(
        "Caps trace {state} · dropped={dropped} · {}",
        path.display()
    ))
}

fn open_log(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

fn write_log(path: PathBuf, mut file: File, rx: mpsc::Receiver<Entry>) -> io::Result<()> {
    let mut bytes = file.metadata()?.len();
    for record in rx {
        let line = match record {
            Entry::Caps(record) => record.line(),
            Entry::Repair(repair) => repair.line(),
        };
        if bytes + line.len() as u64 > MAX_BYTES {
            drop(file);
            fs::rename(&path, path.with_extension("previous.log"))?;
            file = open_log(&path)?;
            bytes = 0;
        }
        file.write_all(line.as_bytes())?;
        bytes += line.len() as u64;
    }
    Ok(())
}

impl Repair {
    fn line(self) -> String {
        let Self {
            scan,
            now,
            press,
            focus,
            suspend_ms,
            restart_ms,
        } = self;
        let mut line = format!(
            "repair callback_ms={now} key={} scan={scan:#x} current_app={:?}",
            key_name(scan),
            focus.name()
        );
        let Some(p) = press else {
            return format!("{line} origin=unknown\n");
        };
        let mut chord = Vec::new();
        for modifier in [29, 0x11d, 42, 54, 56, 0x138, 0x15b, 0x15c] {
            if p.modifiers & modifier_for_scan(modifier).unwrap().1 != 0 {
                chord.push(key_name(modifier));
            }
        }
        chord.push(key_name(scan));
        let _ = write!(
            line,
            " chord={} vk={:#x} down_ms={} event_ms={} age_ms={} last_down_ms={} repeats={} injected={} context={} down_app={:?} switches={}",
            chord.join("+"),
            p.vk,
            p.time_ms,
            p.event_ms,
            now.saturating_sub(p.time_ms),
            p.last_ms,
            p.repeats,
            p.injected,
            p.context,
            p.focus.name(),
            focus.changes.saturating_sub(p.focus.changes)
        );
        if let Some((time, target)) = p.first_switch {
            let _ = write!(
                line,
                " first_switch_ms={time} first_app={:?}",
                target.name()
            );
        }
        if let Some(time) = suspend_ms.filter(|t| *t >= p.time_ms) {
            let _ = write!(line, " suspend_ms={time}");
        }
        if let Some(time) = restart_ms.filter(|t| *t >= p.time_ms) {
            let _ = write!(line, " restart_ms={time}");
        }
        line.push('\n');
        line
    }
}

pub(crate) struct Record {
    time: windows_sys::Win32::Foundation::SYSTEMTIME,
    event_ms: u32,
    callback_ms: u64,
    down: bool,
    snapshot: CapsSnapshot,
    check: CapsKeyCheck,
    timeout_ms: u32,
    modifiers: bool,
    paused: bool,
    swap: bool,
    result: &'static str,
}

impl Record {
    pub(crate) fn begin(
        engine: &Engine,
        event: KeyEvent,
        raw: &KBDLLHOOKSTRUCT,
        check: CapsKeyCheck,
        ready: bool,
        capture: bool,
    ) -> Option<Self> {
        let mut slot = try_trace()?;
        let focus = slot.focus;
        let session = slot.session.as_mut()?;
        if event.scan != engine.config.caps_scan {
            let key = &mut session.keys[event.scan as usize];
            if !event.down {
                *key = None;
            } else if engine.key_down(event.scan)
                && let Some(press) = key
            {
                press.repeats = press.repeats.saturating_add(1);
                press.last_ms = event.time_ms;
            } else if modifier_for_scan(event.scan).is_none() {
                let state = engine.caps_snapshot(event.time_ms);
                let context = if capture {
                    "capture"
                } else if !ready {
                    "focus_pending"
                } else if engine.paused {
                    "paused"
                } else if state.bypass {
                    "bypass"
                } else if state.held_ms.is_some() {
                    "caps"
                } else {
                    "normal"
                };
                *key = Some(Press {
                    time_ms: event.time_ms,
                    last_ms: event.time_ms,
                    event_ms: raw.time,
                    repeats: 0,
                    vk: raw.vkCode,
                    injected: raw.flags & LLKHF_INJECTED != 0,
                    modifiers: engine.modifiers(),
                    context,
                    focus,
                    first_switch: None,
                });
            }
            return None;
        }
        for &scan in &check.scans[..check.released] {
            let press = session.keys[scan as usize].take();
            session.send(Entry::Repair(Repair {
                scan,
                now: event.time_ms,
                press,
                focus,
                suspend_ms: session.suspend_ms,
                restart_ms: session.restart_ms,
            }));
        }
        let mut time = Default::default();
        unsafe { GetLocalTime(&mut time) };
        Some(Self {
            time,
            event_ms: raw.time,
            callback_ms: event.time_ms,
            down: event.down,
            snapshot: engine.caps_snapshot(event.time_ms),
            check,
            timeout_ms: engine.config.profile.caps.timeout_ms,
            modifiers: engine.modifiers() != 0,
            paused: engine.paused,
            swap: engine.config.swap_caps_escape,
            result: "capture",
        })
    }

    pub(crate) fn finish(mut self, engine: &Engine, decision: Option<&Decision>) {
        if let Some(d) = decision {
            self.result = self.outcome(engine, d);
        }
        if let Some(slot) = try_trace()
            && let Some(session) = slot.session.as_ref()
        {
            session.send(Entry::Caps(self));
        }
    }

    fn outcome(&self, engine: &Engine, d: &Decision) -> &'static str {
        let state = self.snapshot;
        if self.paused {
            return "paused";
        }
        if state.bypass {
            return "bypass";
        }
        if engine.paused {
            return "send_failed";
        }
        if self.down {
            return if state.repeat { "repeat" } else { "pressed" };
        }
        if let Some(scan) = d.tap_scan {
            return match scan {
                1 => "sent_esc",
                58 => "sent_caps_lock",
                _ => "sent_tap",
            };
        }
        if let Some(action) = d.action {
            return if !d.consume {
                "queue_full"
            } else if engine.config.actions[action].output.is_empty() {
                "queued_action"
            } else {
                "sent_action"
            };
        }
        match state.held_ms {
            None => "cancelled_or_missing_down",
            Some(ms) if ms >= self.timeout_ms as u64 => "timeout",
            Some(_) if state.chord_key_pressed => "used_as_chord",
            Some(_) if state.used => "blocked_at_press",
            _ => "no_tap",
        }
    }

    fn line(&self) -> String {
        let t = self.time;
        let state = self.snapshot;
        let edge = if self.down { "down" } else { "up" };
        let held = state
            .held_ms
            .map_or_else(|| "-".into(), |ms| ms.to_string());
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {edge} {} event_ms={} callback_ms={} held_ms={held} timeout_ms={} swap={} modifiers={} other={} swallowed={} checked={} os_up={} remaining={}\n",
            t.wYear,
            t.wMonth,
            t.wDay,
            t.wHour,
            t.wMinute,
            t.wSecond,
            t.wMilliseconds,
            self.result,
            self.event_ms,
            self.callback_ms,
            self.timeout_ms,
            self.swap,
            self.modifiers,
            usize::from(state.other_keys) + self.check.released,
            state.swallowed_keys,
            self.check.checked,
            self.check.released,
            state.other_keys,
        )
    }
}
