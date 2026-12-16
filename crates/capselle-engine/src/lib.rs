//! Deterministic, platform-independent input state machine. Hook path does no I/O.
pub mod editing;
pub mod mouse;
pub mod window_geometry;
use capselle_model::*;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
    Info,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Source {
    pub layer: String,
    pub binding: String,
    pub action: String,
    pub scope: String,
    pub priority: i16,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub sources: Vec<Source>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token {
    pub scan: u16,
    pub modifiers: u16,
}
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub edges: Vec<(Token, usize)>,
    pub action: Option<usize>,
    pub source: Option<Source>,
}
#[derive(Clone, Debug)]
pub struct CompiledLayer {
    pub activation: Activation,
    pub id: String,
    pub priority: i16,
    pub when: AppCondition,
    pub on_miss: OnMiss,
    pub nodes: Vec<Node>,
    pub mouse_bindings: Vec<(u16, u16, usize)>,
    pub wheel_bindings: Vec<(u16, u16, usize)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Output {
    pub scan: u16,
    pub down: bool,
}
#[derive(Clone, Debug)]
pub struct PreparedAction {
    pub action: Action,
    pub output: Vec<Output>,
    pub repeatable: bool,
    pub window_op: Option<WindowOp>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MouseActionMatch {
    pub action: usize,
    pub modifiers: u16,
    pub caps_layer: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowOp {
    Move,
    Resize,
    SnapLeft,
    SnapRight,
    MaximizeRestore,
    PreviousMonitor,
    NextMonitor,
    ToggleTopmost,
    Minimize,
    OpacityUp,
    OpacityDown,
}
impl WindowOp {
    pub fn from_action(action: &Action) -> Option<Self> {
        match action {
            Action::Builtin { id } if id == "window.move" => Some(Self::Move),
            Action::Builtin { id } if id == "window.resize" => Some(Self::Resize),
            Action::Builtin { id } if id == "window.snap_left" => Some(Self::SnapLeft),
            Action::Builtin { id } if id == "window.snap_right" => Some(Self::SnapRight),
            Action::Builtin { id } if id == "window.maximize_restore" => {
                Some(Self::MaximizeRestore)
            }
            Action::Builtin { id } if id == "window.previous_monitor" => {
                Some(Self::PreviousMonitor)
            }
            Action::Builtin { id } if id == "window.next_monitor" => Some(Self::NextMonitor),
            Action::Builtin { id } if id == "window.toggle_topmost" => Some(Self::ToggleTopmost),
            Action::Builtin { id } if id == "window.minimize" => Some(Self::Minimize),
            Action::Builtin { id } if id == "window.opacity_up" => Some(Self::OpacityUp),
            Action::Builtin { id } if id == "window.opacity_down" => Some(Self::OpacityDown),
            _ => None,
        }
    }
    pub fn is_drag(self) -> bool {
        matches!(self, Self::Move | Self::Resize)
    }
    pub fn is_opacity(self) -> bool {
        matches!(self, Self::OpacityUp | Self::OpacityDown)
    }
}
#[derive(Clone, Debug)]
pub struct CompiledProfile {
    pub profile: Profile,
    pub layers: Vec<CompiledLayer>,
    pub actions: Vec<PreparedAction>,
    pub tap: usize,
    pub swap_caps_escape: bool,
    pub suppress_modified_caps: bool,
    pub caps_scan: u16,
    pub caps_modifiers: u16,
    pub diagnostics: Vec<Diagnostic>,
}
fn source(layer: &Layer, b: &Binding) -> Source {
    Source {
        layer: layer.id.clone(),
        binding: b.id.clone(),
        action: b.action.label(),
        scope: format!("{:?}", layer.when),
        priority: layer.priority,
    }
}
fn expanded_modifiers(mask: u16) -> u16 {
    let mut expanded = mask;
    for (generic, sides) in [(1, 48), (2, 192), (4, 768), (8, 3072)] {
        if mask & generic != 0 {
            expanded |= sides;
        }
    }
    expanded
}
fn trigger_matches(required: u16, actual: u16) -> bool {
    let compatible = [(1, 48), (2, 192), (4, 768), (8, 3072)]
        .iter()
        .all(|(generic, sides)| {
            if required & generic != 0 {
                actual & (generic | sides) != 0
            } else {
                actual & (required & sides) == required & sides
            }
        });
    compatible
        && [(1, 48), (4, 768), (8, 3072)]
            .iter()
            .all(|(generic, sides)| {
                required & (generic | sides) != 0 || actual & (generic | sides) == 0
            })
}
fn trigger_required_held(required: u16, actual: u16) -> bool {
    [(1, 48), (2, 192), (4, 768), (8, 3072)]
        .iter()
        .all(|(generic, sides)| {
            if required & generic != 0 {
                actual & (generic | sides) != 0
            } else {
                actual & (required & sides) == required & sides
            }
        })
}
fn mouse_modifiers_match(required: u16, actual: u16) -> bool {
    [(1, 48), (2, 192), (4, 768), (8, 3072)]
        .iter()
        .all(|(generic, sides)| {
            let required_family = required & (generic | sides);
            let actual_family = actual & (generic | sides);
            if required & generic != 0 {
                actual_family != 0
            } else if required_family & sides != 0 {
                actual_family & sides == required_family & sides
            } else {
                actual_family == 0
            }
        })
}
fn strip_trigger_modifiers(mask: u16, trigger: u16) -> u16 {
    let mut result = mask;
    for (generic, sides) in [(1, 48), (2, 192), (4, 768), (8, 3072)] {
        if trigger & generic != 0 {
            result &= !(generic | sides);
        } else if trigger & sides != 0 {
            result &= !(trigger & sides);
            if result & sides == 0 {
                result &= !generic;
            }
        }
    }
    result
}
fn mouse_trigger(key: &str) -> bool {
    matches!(
        key,
        "mouse_left"
            | "mouse_right"
            | "mouse_middle"
            | "mouse_x1"
            | "mouse_x2"
            | "mouse_wheel_horizontal"
            | "wheel_up"
            | "wheel_down"
    )
}
fn wheel_trigger(key: &str) -> bool {
    matches!(key, "wheel_up" | "wheel_down")
}
fn valid_opacity_binding(layer: &Layer, binding: &Binding) -> bool {
    binding.trigger.len() == 1
        && matches!(
            (
                WindowOp::from_action(&binding.action),
                binding.trigger[0].key.as_str()
            ),
            (Some(WindowOp::OpacityUp), "wheel_up") | (Some(WindowOp::OpacityDown), "wheel_down")
        )
        && match layer.activation {
            Activation::Caps => true,
            Activation::Always => binding.trigger[0].mask() != 0,
            Activation::Manual | Activation::AutoApp => false,
        }
}
fn token(c: &Chord) -> Option<Token> {
    let scan = match c.key.as_str() {
        "mouse_left" => 0x300,
        "mouse_right" => 0x301,
        "mouse_middle" => 0x302,
        "mouse_x1" => 0x303,
        "mouse_x2" => 0x304,
        "mouse_wheel_horizontal" => 0x305,
        "wheel_up" => 0x306,
        "wheel_down" => 0x307,
        _ => scan_code(&c.key)?,
    };
    Some(Token {
        scan,
        modifiers: c.mask(),
    })
}
fn token_overlaps(a: Token, b: Token) -> bool {
    if a.scan != b.scan {
        return false;
    }
    for category in 0..4 {
        let bit = 1 << category;
        let sides = match category {
            0 => 48,
            1 => 192,
            2 => 768,
            _ => 3072,
        };
        let left = match category {
            0 => 16,
            1 => 64,
            2 => 256,
            _ => 1024,
        };
        let right = left << 1;
        let set = |mask: u16| -> u16 {
            if mask & bit != 0 {
                6
            } else {
                let selected = mask & sides;
                let mut result = 0;
                if selected & left != 0 {
                    result |= 2
                }
                if selected & right != 0 {
                    result |= 4
                }
                if selected == 0 { 1 } else { result }
            }
        };
        if set(a.modifiers) & set(b.modifiers) == 0 {
            return false;
        }
    }
    true
}
fn diagnostic(
    code: &str,
    severity: Severity,
    message: impl Into<String>,
    sources: Vec<Source>,
) -> Diagnostic {
    Diagnostic {
        code: code.into(),
        severity,
        message: message.into(),
        sources,
    }
}
pub fn analyze(p: &Profile) -> Vec<Diagnostic> {
    let mut d = Vec::new();
    let mut ids = HashSet::new();
    let layers = p
        .layers
        .iter()
        .map(|l| l.id.as_str())
        .collect::<HashSet<_>>();
    if p.schema_version != SCHEMA_VERSION {
        d.push(diagnostic(
            "schema",
            Severity::Error,
            "Unsupported configuration schema",
            vec![],
        ))
    }
    if scan_code(&p.caps.physical_key).is_none()
        || !(50..=1000).contains(&p.caps.timeout_ms)
        || !(100..=10000).contains(&p.caps.sequence_timeout_ms)
    {
        d.push(diagnostic(
            "caps",
            Severity::Error,
            "Invalid Caps physical key or timeout",
            vec![],
        ))
    }
    let trigger = p.caps.trigger();
    let mut seen_modifiers = HashSet::new();
    if trigger.modifiers.len() > 8
        || scan_code(&trigger.key).is_some_and(|scan| modifier_for_scan(scan).is_some())
        || trigger.modifiers.iter().any(|m| !seen_modifiers.insert(*m))
        || [(1, 48), (2, 192), (4, 768), (8, 3072)]
            .iter()
            .any(|(generic, sides)| {
                let raw = trigger.modifiers.iter().fold(0, |mask, m| mask | m.bit());
                raw & generic != 0 && raw & sides != 0
            })
    {
        d.push(diagnostic(
            "caps",
            Severity::Error,
            "Caps trigger requires one physical key and optional non-duplicate modifiers",
            vec![],
        ));
    }
    if !trigger.modifiers.is_empty() {
        d.push(diagnostic(
            "caps_shortcut",
            Severity::Info,
            "The trigger shortcut is reserved; short taps run Caps tap, not the original shortcut",
            vec![],
        ));
    }
    if p.layers.len() > 32 {
        d.push(diagnostic(
            "limit",
            Severity::Error,
            "At most 32 layers are supported",
            vec![],
        ))
    }
    let mut total = 0;
    for l in &p.layers {
        if !ids.insert(l.id.clone()) {
            d.push(diagnostic(
                "layer_duplicate",
                Severity::Error,
                "Duplicate layer id",
                vec![],
            ))
        }
        if l.activation == Activation::AutoApp && l.when == AppCondition::default() {
            d.push(diagnostic(
                "app_scope",
                Severity::Error,
                "An auto_app layer needs an application condition",
                vec![],
            ))
        }
        if l.activation == Activation::Manual
            && !p
                .layers
                .iter()
                .flat_map(|x| &x.bindings)
                .any(|b| action_targets_layer(&b.action, &l.id))
        {
            d.push(diagnostic(
                "unreachable_layer",
                Severity::Error,
                format!("Manual layer {} has no entry action", l.id),
                vec![],
            ))
        }
        let mut binding_ids = HashSet::new();
        let bs = l.bindings.iter().filter(|b| b.enabled).collect::<Vec<_>>();
        total += bs.len();
        for (i, b) in bs.iter().enumerate() {
            let s = source(l, b);
            if !binding_ids.insert(&b.id) {
                d.push(diagnostic(
                    "binding_id",
                    Severity::Error,
                    "Duplicate binding id in layer",
                    vec![s.clone()],
                ))
            }
            if b.trigger.is_empty() || b.trigger.len() > 8 {
                d.push(diagnostic(
                    "trigger_length",
                    Severity::Error,
                    "Trigger length must be between 1 and 8",
                    vec![s.clone()],
                ))
            }
            for c in &b.trigger {
                let action_window_op = WindowOp::from_action(&b.action);
                let supported_pointer_trigger = action_window_op.is_some_and(|op| {
                    op.is_drag()
                        || (op.is_opacity() && wheel_trigger(&c.key))
                        || (op == WindowOp::ToggleTopmost && c.key == "mouse_middle")
                });
                if mouse_trigger(&c.key) && !supported_pointer_trigger {
                    d.push(diagnostic(
                        "mouse_trigger",
                        Severity::Error,
                        "Mouse triggers are reserved for supported window actions",
                        vec![s.clone()],
                    ));
                }
                if scan_code(&c.key).is_none() && !mouse_trigger(&c.key) {
                    d.push(diagnostic(
                        "key",
                        Severity::Error,
                        format!("Unknown physical key {}", c.key),
                        vec![s.clone()],
                    ))
                }
                if c.modifiers.len() > 8 {
                    d.push(diagnostic(
                        "modifiers",
                        Severity::Error,
                        "Too many modifiers",
                        vec![s.clone()],
                    ))
                }
                if c.modifiers
                    .iter()
                    .any(|m| matches!(m, Modifier::Win | Modifier::LeftWin | Modifier::RightWin))
                    || (c.key == "delete" && c.mask() & 5 == 5)
                    || (c.key == "tab" && c.mask() & 4 != 0)
                    || (c.key == "f4" && c.mask() & 4 != 0)
                {
                    d.push(diagnostic(
                        "reserved_system",
                        Severity::Warning,
                        "Known Windows shortcut; system interception may take priority",
                        vec![s.clone()],
                    ))
                }
                let caps_mask = trigger.mask();
                let stripped = strip_trigger_modifiers(c.mask(), caps_mask);
                if (l.activation == Activation::Caps
                    && (scan_code(&c.key) == scan_code(&p.caps.physical_key)
                        || (stripped != c.mask()
                            && !WindowOp::from_action(&b.action)
                                .is_some_and(|op| op.is_drag() || op.is_opacity()))))
                    || (l.activation != Activation::Caps
                        && b.trigger.first() == Some(c)
                        && scan_code(&c.key) == scan_code(&p.caps.physical_key)
                        && (caps_mask == 0
                            || trigger_matches(caps_mask, expanded_modifiers(c.mask()))))
                {
                    d.push(diagnostic(
                        "unreachable_caps",
                        Severity::Error,
                        "Caps trigger cannot also be a key inside its own layer",
                        vec![s.clone()],
                    ))
                }
            }
            if let Some(window_op) = WindowOp::from_action(&b.action) {
                if window_op.is_opacity() {
                    if !valid_opacity_binding(l, b) {
                        d.push(diagnostic(
                            "window_opacity_trigger",
                            Severity::Warning,
                            "Window opacity requires wheel_up or wheel_down with Caps or at least one Ctrl/Shift/Alt/Win modifier; empty and unsupported prefixes are skipped",
                            vec![s.clone()],
                        ));
                    }
                } else {
                    let fixed_button = match window_op {
                        WindowOp::Move => Some("mouse_left"),
                        WindowOp::Resize => Some("mouse_right"),
                        _ => None,
                    };
                    let mouse_binding = fixed_button.is_some_and(|button| {
                        b.trigger.len() == 1
                            && b.trigger[0].key == button
                            && matches!(l.activation, Activation::Caps | Activation::Always)
                            && (l.activation != Activation::Always || b.trigger[0].mask() != 0)
                    });
                    let invalid_drag_binding = window_op.is_drag() && !mouse_binding;
                    let invalid_direct_binding = !window_op.is_drag()
                        && (l.activation != Activation::Caps
                            || b.trigger.len() != 1
                            || (mouse_trigger(&b.trigger[0].key)
                                && !(window_op == WindowOp::ToggleTopmost
                                    && b.trigger[0].key == "mouse_middle")));
                    if invalid_drag_binding || invalid_direct_binding {
                        d.push(diagnostic(
                            if invalid_drag_binding {
                                "window_drag_trigger"
                            } else {
                                "window_trigger"
                            },
                            if invalid_drag_binding {
                                Severity::Warning
                            } else {
                                Severity::Error
                            },
                            if invalid_drag_binding {
                                "Window move uses the left button and resize uses the right button; enable Caps or choose at least one modifier. Empty or unsupported bindings are skipped"
                            } else {
                                "Window actions require one direct Caps trigger; move and resize use a mouse button"
                            },
                            vec![s.clone()],
                        ));
                    }
                }
            }
            validate_action(&b.action, &layers, 0, &mut d, Some(s.clone()));
            for other in bs.iter().skip(i + 1) {
                let common = b.trigger.iter().zip(&other.trigger).all(|(a, b)| {
                    token(a)
                        .zip(token(b))
                        .is_some_and(|(a, b)| token_overlaps(a, b))
                });
                if common {
                    let code = if b.trigger.len() == other.trigger.len() {
                        "duplicate"
                    } else {
                        "sequence_prefix"
                    };
                    d.push(diagnostic(
                        code,
                        Severity::Error,
                        if code == "duplicate" {
                            "Two bindings match the same trigger"
                        } else {
                            "A sequence endpoint is also a prefix"
                        },
                        vec![s.clone(), source(l, other)],
                    ))
                }
            }
        }
    }
    validate_action(&p.caps.tap, &layers, 0, &mut d, None);
    if total > 2048 {
        d.push(diagnostic(
            "limit",
            Severity::Error,
            "At most 2048 bindings are supported",
            vec![],
        ))
    }
    for (i, a) in p.layers.iter().enumerate() {
        for b in p.layers.iter().skip(i + 1) {
            if a.when.overlaps(&b.when) && a.activation == b.activation {
                if a.priority == b.priority && a.activation == Activation::AutoApp {
                    d.push(diagnostic(
                        "app_overlap",
                        Severity::Warning,
                        "Equal-priority application layers can overlap",
                        vec![
                            Source {
                                layer: a.id.clone(),
                                binding: String::new(),
                                action: String::new(),
                                scope: format!("{:?}", a.when),
                                priority: a.priority,
                            },
                            Source {
                                layer: b.id.clone(),
                                binding: String::new(),
                                action: String::new(),
                                scope: format!("{:?}", b.when),
                                priority: b.priority,
                            },
                        ],
                    ))
                }
                let (high, low) = if a.priority >= b.priority {
                    (a, b)
                } else {
                    (b, a)
                };
                if high.on_miss == OnMiss::Block && !low.bindings.is_empty() {
                    d.push(diagnostic(
                        "shadowed",
                        Severity::Warning,
                        format!("Layer {} can block lower layer {}", high.id, low.id),
                        vec![source(low, &low.bindings[0])],
                    ))
                }
            }
        }
    }
    d
}
fn action_targets_layer(a: &Action, id: &str) -> bool {
    match a {
        Action::LayerPush { layer }
        | Action::LayerToggle { layer }
        | Action::LayerSwap { layer } => layer == id,
        Action::ActionSequence { actions } => actions.iter().any(|a| action_targets_layer(a, id)),
        _ => false,
    }
}
fn validate_action(
    a: &Action,
    layers: &HashSet<&str>,
    depth: usize,
    d: &mut Vec<Diagnostic>,
    s: Option<Source>,
) {
    let mut error = None;
    if depth > 8 {
        error = Some("Action nesting exceeds 8".to_string())
    } else {
        match a {
            Action::Builtin { id } => {
                if !builtin_actions().iter().any(|a| a.id == *id) {
                    error = Some(format!("Unknown action {id}"))
                } else if id.starts_with("window.")
                    && (WindowOp::from_action(a).is_none() || depth != 0 || s.is_none())
                {
                    error = Some("Window actions must be direct bindings in the Caps layer".into());
                }
            }
            Action::SendKeys { chords, repeat } => {
                if chords.is_empty() || chords.len() > 32 || *repeat == 0 || *repeat > 50 {
                    error = Some("Invalid send_keys size or repetition".into())
                }
                for c in chords {
                    if scan_code(&c.key).is_none() {
                        error = Some(format!("Unknown output key {}", c.key))
                    }
                }
            }
            Action::LayerPush { layer }
            | Action::LayerToggle { layer }
            | Action::LayerSwap { layer } => {
                if !layers.contains(layer.as_str()) {
                    error = Some(format!("Unknown layer {layer}"))
                }
            }
            Action::ActionSequence { actions } => {
                if actions.is_empty() || actions.len() > 16 {
                    error = Some("Action sequence must contain 1–16 actions".into())
                }
                for a in actions {
                    validate_action(a, layers, depth + 1, d, s.clone())
                }
            }
            Action::Shell {
                program,
                args,
                authorized,
            } => {
                if !authorized {
                    error =
                        Some("Shell action requires explicit authorization in its profile".into())
                }
                if program.is_empty() || program.len() > 32767 || args.len() > 64 {
                    error = Some("Invalid program action".into())
                }
            }
            Action::Open { target } => {
                if target.is_empty() || target.len() > 8192 {
                    error = Some("Invalid open target".into())
                }
            }
            Action::Program { path, args } => {
                if path.is_empty() || path.len() > 32767 || args.len() > 64 {
                    error = Some("Invalid program action".into())
                }
            }
            _ => {}
        }
    }
    if let Some(e) = error {
        d.push(diagnostic(
            "action",
            Severity::Error,
            e,
            s.into_iter().collect(),
        ))
    }
}
pub fn prepare(a: Action) -> PreparedAction {
    let (chords, repeat) = match &a {
        Action::Builtin { id } => builtin_actions()
            .iter()
            .find(|i| i.id == *id)
            .map(|i| (i.output.clone(), i.repeat))
            .unwrap_or_default(),
        Action::SendKeys { chords, repeat } => (chords.clone(), *repeat),
        _ => (vec![], 1),
    };
    let mut output = Vec::new();
    for _ in 0..repeat {
        for chord in &chords {
            let mods = chord
                .modifiers
                .iter()
                .map(|m| match m {
                    Modifier::Ctrl | Modifier::LeftCtrl => 29,
                    Modifier::RightCtrl => 0x11d,
                    Modifier::Shift | Modifier::LeftShift => 42,
                    Modifier::RightShift => 54,
                    Modifier::Alt | Modifier::LeftAlt | Modifier::RightAlt => 56,
                    Modifier::Win | Modifier::LeftWin => 0x15b,
                    Modifier::RightWin => 0x15c,
                })
                .collect::<Vec<_>>();
            for m in &mods {
                output.push(Output {
                    scan: *m,
                    down: true,
                })
            }
            if let Some(scan) = scan_code(&chord.key) {
                output.push(Output { scan, down: true });
                output.push(Output { scan, down: false })
            }
            for m in mods.iter().rev() {
                output.push(Output {
                    scan: *m,
                    down: false,
                })
            }
        }
    }
    let repeatable = !output.is_empty() && !matches!(&a,Action::Builtin{id}if id=="caps.toggle");
    let window_op = WindowOp::from_action(&a);
    PreparedAction {
        action: a,
        output,
        repeatable,
        window_op,
    }
}
pub fn compile(p: Profile) -> std::result::Result<Arc<CompiledProfile>, Vec<Diagnostic>> {
    compile_with_swap(p, false)
}
pub fn compile_with_swap(
    p: Profile,
    swap_caps_escape: bool,
) -> std::result::Result<Arc<CompiledProfile>, Vec<Diagnostic>> {
    compile_with_options(p, swap_caps_escape, false)
}
pub fn compile_with_options(
    p: Profile,
    swap_caps_escape: bool,
    suppress_modified_caps: bool,
) -> std::result::Result<Arc<CompiledProfile>, Vec<Diagnostic>> {
    let diagnostics = analyze(&p);
    if diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return Err(diagnostics);
    }
    let mut actions = vec![prepare(p.caps.tap.clone())];

    let mut layers = Vec::new();
    for l in &p.layers {
        let mut nodes = vec![Node::default()];
        let mut mouse_bindings = Vec::new();
        let mut wheel_bindings = Vec::new();
        for b in l.bindings.iter().filter(|b| b.enabled) {
            if WindowOp::from_action(&b.action).is_some_and(WindowOp::is_opacity) {
                if valid_opacity_binding(l, b) {
                    let scan = token(&b.trigger[0]).map(|t| t.scan).unwrap_or(0);
                    if scan != 0 {
                        wheel_bindings.push((scan, b.trigger[0].mask(), actions.len()));
                        actions.push(prepare(b.action.clone()));
                    }
                }
                continue;
            }
            if WindowOp::from_action(&b.action).is_some_and(|window_op| {
                if !window_op.is_drag() {
                    return false;
                }
                let button = match window_op {
                    WindowOp::Move => "mouse_left",
                    WindowOp::Resize => "mouse_right",
                    _ => return false,
                };
                !(b.trigger.len() == 1
                    && b.trigger[0].key == button
                    && matches!(l.activation, Activation::Caps | Activation::Always)
                    && (l.activation != Activation::Always || b.trigger[0].mask() != 0))
            }) {
                continue;
            }
            if b.trigger.len() == 1 && mouse_trigger(&b.trigger[0].key) {
                if let Some(window_op) = WindowOp::from_action(&b.action) {
                    let scan = token(&b.trigger[0]).map(|t| t.scan).unwrap_or(0);
                    let supported = window_op.is_drag()
                        || (window_op == WindowOp::ToggleTopmost
                            && scan == 0x302
                            && l.activation == Activation::Caps);
                    if supported {
                        if scan != 0 {
                            mouse_bindings.push((scan, b.trigger[0].mask(), actions.len()));
                        }
                        actions.push(prepare(b.action.clone()));
                        continue;
                    }
                }
            }
            if b.trigger.iter().any(|chord| mouse_trigger(&chord.key)) {
                continue;
            }
            let mut index = 0;
            for c in &b.trigger {
                let t = token(c).unwrap();
                let next = nodes[index]
                    .edges
                    .iter()
                    .find(|(k, _)| *k == t)
                    .map(|(_, n)| *n)
                    .unwrap_or_else(|| {
                        let n = nodes.len();
                        nodes.push(Node::default());
                        nodes[index].edges.push((t, n));
                        n
                    });
                index = next
            }
            let action_index = actions.len();
            nodes[index].action = Some(action_index);
            nodes[index].source = Some(source(l, b));
            actions.push(prepare(b.action.clone()))
        }
        layers.push(CompiledLayer {
            activation: l.activation,
            id: l.id.clone(),
            priority: l.priority,
            when: l.when.clone(),
            on_miss: l.on_miss,
            nodes,
            mouse_bindings,
            wheel_bindings,
        })
    }
    layers.sort_by_key(|l| std::cmp::Reverse(l.priority));
    Ok(Arc::new(CompiledProfile {
        caps_scan: scan_code(&p.caps.physical_key).unwrap(),
        caps_modifiers: p.caps.trigger().mask(),
        profile: p,
        layers,
        actions,
        tap: 0,
        swap_caps_escape,
        suppress_modified_caps,
        diagnostics,
    }))
}
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub scan: u16,
    pub down: bool,
    pub time_ms: u64,
    pub own_injected: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Decision {
    pub consume: bool,
    pub action: Option<usize>,
    pub sequence_changed: bool,
    pub replay_down: Option<u16>,
    pub tap_scan: Option<u16>,
    pub tap_modifiers: u16,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct CapsKeyCheck {
    pub checked: usize,
    pub released: usize,
    pub scans: [u16; 8],
}
#[cfg(debug_assertions)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CapsSnapshot {
    pub bypass: bool,
    pub used: bool,
    pub chord_key_pressed: bool,
    pub repeat: bool,
    pub held_ms: Option<u64>,
    pub other_keys: u16,
    pub swallowed_keys: u16,
}
pub struct Engine {
    pub config: Arc<CompiledProfile>,
    physical: [bool; 512],
    swallowed: [bool; 512],
    caps_down: bool,
    caps_used: bool,
    #[cfg(debug_assertions)]
    chord_key_pressed: bool,
    caps_modifier_chord: bool,
    caps_chord_modifiers: u16,
    caps_since: u64,
    caps_trigger_sides: u16,
    pending_swap: Option<(u16, u64)>,
    sequence: Option<(usize, usize, u64)>,
    active_apps: u32,
    manual: u32,
    momentary: [Option<usize>; 512],
    pub paused: bool,
    bypass: bool,
}
impl Engine {
    pub fn new(config: Arc<CompiledProfile>) -> Self {
        Self {
            config,
            physical: [false; 512],
            swallowed: [false; 512],
            caps_down: false,
            caps_used: false,
            #[cfg(debug_assertions)]
            chord_key_pressed: false,
            caps_modifier_chord: false,
            caps_chord_modifiers: 0,
            caps_since: 0,
            caps_trigger_sides: 0,
            pending_swap: None,
            sequence: None,
            active_apps: u32::MAX,
            manual: 0,
            momentary: [None; 512],
            paused: false,
            bypass: false,
        }
    }
    pub fn quiescent(&self) -> bool {
        !self.physical.iter().any(|v| *v)
    }
    /// Before a fresh Caps press, repair missing releases only for keys that
    /// reached Windows. A swallowed down can look up even while still held.
    pub fn reconcile_caps_press(&mut self, mut is_down: impl FnMut(u16) -> bool) -> CapsKeyCheck {
        let mut check = CapsKeyCheck::default();
        if self.paused || self.bypass || self.physical[self.config.caps_scan as usize] {
            return check;
        }
        for (index, down) in self.physical.iter_mut().enumerate() {
            let scan = index as u16;
            if !*down || self.swallowed[index] || modifier_for_scan(scan).is_some() {
                continue;
            }
            check.checked += 1;
            if !is_down(scan) {
                *down = false;
                check.scans[check.released] = scan;
                check.released += 1;
            }
            if check.checked == check.scans.len() {
                break;
            }
        }
        check
    }
    #[cfg(debug_assertions)]
    pub fn key_down(&self, scan: u16) -> bool {
        self.physical.get(scan as usize).copied().unwrap_or(false)
    }
    #[cfg(debug_assertions)]
    pub fn caps_snapshot(&self, now: u64) -> CapsSnapshot {
        let caps = self.config.caps_scan as usize;
        let mut snapshot = CapsSnapshot {
            bypass: self.bypass,
            used: self.caps_used,
            chord_key_pressed: self.caps_down && self.chord_key_pressed,
            repeat: self.physical[caps],
            held_ms: self.caps_down.then(|| now.saturating_sub(self.caps_since)),
            ..Default::default()
        };
        for (scan, &down) in self.physical.iter().enumerate() {
            if !down || scan == caps || modifier_for_scan(scan as u16).is_some() {
                continue;
            }
            snapshot.other_keys += 1;
            if self.swallowed[scan] {
                snapshot.swallowed_keys += 1;
            }
        }
        snapshot
    }
    /// Only reserve Win when an enabled pointer gesture in this app uses it.
    pub fn can_defer_win(&self, scan: u16) -> bool {
        if self.paused
            || self.bypass
            || !matches!(scan, 0x15b | 0x15c)
            || self.config.caps_scan == scan
            || self.physical[scan as usize]
        {
            return false;
        }
        let win = if scan == 0x15b { 8 | 1024 } else { 8 | 2048 };
        self.config.layers.iter().enumerate().any(|(index, layer)| {
            self.active_apps & (1 << index) != 0
                && layer
                    .mouse_bindings
                    .iter()
                    .chain(&layer.wheel_bindings)
                    .any(|(_, required, _)| {
                        required & win != 0
                            || (layer.activation == Activation::Caps
                                && self.config.caps_modifiers & win != 0)
                    })
        })
    }
    pub fn own_win(&mut self, scan: u16) {
        if matches!(scan, 0x15b | 0x15c) {
            self.swallowed[scan as usize] = true;
        }
    }
    pub fn sync_modifier_state(&mut self, scan: u16, down: bool) {
        if modifier_for_scan(scan).is_some() && (scan as usize) < self.physical.len() {
            self.physical[scan as usize] = down;
            if self.caps_down && !trigger_required_held(self.caps_trigger_sides, self.modifiers()) {
                self.cancel_transient();
            }
        }
    }
    /// Physical state for recording, including a single modifier used as Caps.
    pub fn recording_modifiers(&self) -> u16 {
        let mut mask = 0;
        for scan in [29, 0x11d, 42, 54, 56, 0x138, 0x15b, 0x15c] {
            if self.physical[scan] {
                let (generic, side) = modifier_for_scan(scan as u16).unwrap();
                mask |= generic | side;
            }
        }
        mask
    }
    pub fn modifiers(&self) -> u16 {
        let mut mask = 0;
        for scan in [29, 0x11d, 42, 54, 56, 0x138, 0x15b, 0x15c] {
            if scan as u16 != self.config.caps_scan && self.physical[scan] {
                if let Some((generic, side)) = modifier_for_scan(scan as u16) {
                    mask |= generic | side
                }
            }
        }
        mask
    }
    pub fn delivered_modifiers(&self) -> u16 {
        let mut m = 0;
        for scan in [29, 0x11d, 42, 54, 56, 0x138, 0x15b, 0x15c] {
            if scan as u16 != self.config.caps_scan && self.physical[scan] && !self.swallowed[scan]
            {
                if let Some((_, side)) = modifier_for_scan(scan as u16) {
                    m |= side
                }
            }
        }
        m
    }
    pub fn set_foreground(&mut self, exe: &str, title: &str) {
        self.active_apps = 0;
        for (i, l) in self.config.layers.iter().enumerate() {
            if l.when.matches(exe, title) {
                self.active_apps |= 1 << i
            }
        }
        self.cancel_transient()
    }
    pub fn set_app_mask(&mut self, mask: u32) {
        if self.active_apps != mask {
            self.active_apps = mask;
            self.cancel_transient()
        }
    }
    pub fn set_bypass(&mut self, bypass: bool) {
        if self.bypass != bypass {
            self.bypass = bypass;
            self.cancel_transient()
        }
    }
    pub fn app_mask(config: &CompiledProfile, exe: &str, title: &str) -> u32 {
        config.layers.iter().enumerate().fold(0, |m, (i, l)| {
            if l.when.matches(exe, title) {
                m | (1 << i)
            } else {
                m
            }
        })
    }
    pub fn pause(&mut self, pause: bool) {
        self.paused = pause;
        self.cancel_transient()
    }
    pub fn cancel_transient(&mut self) {
        self.pending_swap = None;
        self.caps_used = true;
        self.caps_down = false;
        self.caps_modifier_chord = false;
        self.caps_chord_modifiers = 0;
        self.caps_trigger_sides = 0;
        self.sequence = None;
        self.momentary.fill(None);
    }
    /// Recover key-up events lost while Windows was on another desktop.
    /// Retain ownership of keys which are still physically held.
    pub fn reconcile_released(&mut self, mut is_down: impl FnMut(u16) -> bool) {
        self.cancel_transient();
        for scan in 0..self.physical.len() {
            if self.physical[scan] && !is_down(scan as u16) {
                self.physical[scan] = false;
                self.swallowed[scan] = false;
            }
        }
    }
    pub fn pass_current(&mut self, scan: u16) {
        if (scan as usize) < 512 {
            self.swallowed[scan as usize] = false;
        }
    }
    pub fn pass_through(&mut self, e: KeyEvent) -> bool {
        if e.scan == 0 || e.scan as usize >= 512 {
            return false;
        }
        let k = e.scan as usize;
        let owned_repeat = e.down && self.physical[k] && self.swallowed[k];
        self.cancel_transient();
        self.physical[k] = e.down;
        if !e.down && self.swallowed[k] {
            self.swallowed[k] = false;
            true
        } else {
            owned_repeat
        }
    }
    pub fn observe_passthrough(&mut self, scan: u16, down: bool) -> bool {
        let k = scan as usize;
        if k >= 512 {
            return false;
        }
        self.physical[k] = down;
        if !down && self.swallowed[k] {
            self.swallowed[k] = false;
            true
        } else {
            false
        }
    }
    pub fn replace(&mut self, c: Arc<CompiledProfile>) -> bool {
        if !self.quiescent() {
            return false;
        }
        *self = Self::new(c);
        true
    }
    pub fn sequence(&self) -> Option<(usize, usize)> {
        self.sequence.map(|(l, n, _)| (l, n))
    }
    /// Resolve a Caps-layer mouse action without feeding synthetic mouse scans
    /// into the keyboard state array.
    pub fn caps_layer_held(&self) -> bool {
        self.caps_down && !self.paused && !self.bypass
    }
    pub fn use_caps_for_mouse(&mut self) {
        if self.caps_down {
            self.caps_used = true;
            self.caps_modifier_chord = false;
            self.caps_chord_modifiers = 0;
        }
    }
    pub fn mouse_down_binding(&mut self, scan: u16) -> Option<MouseActionMatch> {
        if self.paused || self.bypass {
            return None;
        }
        let caps_layer = self.caps_down;
        if caps_layer {
            self.use_caps_for_mouse();
        }
        let modifiers = self.modifiers();
        let caps_modifiers = if caps_layer {
            self.caps_trigger_sides
        } else {
            0
        };
        self.config
            .layers
            .iter()
            .enumerate()
            .find_map(|(i, layer)| {
                (((caps_layer && layer.activation == Activation::Caps)
                    || (!caps_layer && layer.activation == Activation::Always))
                    && self.active_apps & (1 << i) != 0)
                    .then(|| {
                        layer
                            .mouse_bindings
                            .iter()
                            .find(|(button, required, _)| {
                                *button == scan
                                    && mouse_modifiers_match(*required | caps_modifiers, modifiers)
                            })
                            .map(|(_, required, action)| MouseActionMatch {
                                action: *action,
                                modifiers: *required | caps_modifiers,
                                caps_layer,
                            })
                    })
                    .flatten()
            })
    }
    pub fn mouse_down_action(&mut self, scan: u16) -> Option<usize> {
        self.mouse_down_binding(scan).map(|matched| matched.action)
    }
    /// Resolve a fixed wheel direction for Caps or a non-empty modifier prefix.
    /// The direction stays outside the keyboard state array and hook callbacks
    /// only receive a prepared window action index.
    pub fn wheel_binding(&mut self, scan: u16) -> Option<MouseActionMatch> {
        if self.paused || self.bypass {
            return None;
        }
        let caps_layer = self.caps_down;
        if caps_layer {
            self.use_caps_for_mouse();
        }
        let modifiers = self.modifiers();
        let caps_modifiers = if caps_layer {
            self.caps_trigger_sides
        } else {
            0
        };
        self.config
            .layers
            .iter()
            .enumerate()
            .find_map(|(i, layer)| {
                (((caps_layer && layer.activation == Activation::Caps)
                    || (!caps_layer && layer.activation == Activation::Always))
                    && self.active_apps & (1 << i) != 0)
                    .then(|| {
                        layer
                            .wheel_bindings
                            .iter()
                            .find(|(direction, required, _)| {
                                *direction == scan
                                    && mouse_modifiers_match(*required | caps_modifiers, modifiers)
                            })
                            .map(|(_, required, action)| MouseActionMatch {
                                action: *action,
                                modifiers: *required | caps_modifiers,
                                caps_layer,
                            })
                    })
                    .flatten()
            })
    }
    pub fn mouse_drag_prefix_held(&self, caps_layer: bool, required: u16) -> bool {
        if self.paused || self.bypass {
            return false;
        }
        if caps_layer && !self.caps_layer_held() {
            return false;
        }
        let modifiers = self.modifiers();
        mouse_modifiers_match(required, modifiers)
    }
    pub fn tick(&mut self, now: u64) -> bool {
        if self.sequence.is_some_and(|(_, _, t)| {
            now.saturating_sub(t) > self.config.profile.caps.sequence_timeout_ms as u64
        }) {
            self.sequence = None;
            true
        } else {
            false
        }
    }
    pub fn handle(&mut self, e: KeyEvent) -> Decision {
        let mut d = Decision::default();
        if e.own_injected || e.scan as usize >= 512 || e.scan == 0 {
            return d;
        }
        let k = e.scan as usize;
        let repeat = self.physical[k];
        let isolated = e.down && matches!(k, 1 | 58) && self.quiescent();
        self.physical[k] = e.down;
        if self.caps_down
            && e.scan != self.config.caps_scan
            && !trigger_required_held(self.caps_trigger_sides, self.modifiers())
        {
            self.cancel_transient();
        }
        if self.bypass {
            if e.down && repeat && self.swallowed[k] {
                d.consume = true;
            }
            if !e.down && self.swallowed[k] {
                self.swallowed[k] = false;
                d.consume = true
            }
            return d;
        }
        if let Some((scan, start)) = self.pending_swap {
            if e.down {
                // Deliver the original key before the chord or autorepeat.
                d.replay_down = Some(scan);
                self.swallowed[scan as usize] = false;
                self.pending_swap = None;
            } else if e.scan == scan {
                self.pending_swap = None;
                d.tap_scan = Some(
                    if e.time_ms.saturating_sub(start) < self.config.profile.caps.timeout_ms as u64
                    {
                        if scan == 1 { 58 } else { 1 }
                    } else {
                        scan
                    },
                );
            }
        }
        if !e.down {
            self.momentary[k] = None;
            if self.swallowed[k] {
                self.swallowed[k] = false;
                d.consume = true
            }
            if e.scan == self.config.caps_scan && self.caps_down {
                self.caps_down = false;
                self.sequence = None;
                d.sequence_changed = true;
                let short_tap = e.time_ms.saturating_sub(self.caps_since)
                    < self.config.profile.caps.timeout_ms as u64;
                if self.config.caps_modifiers != 0 {
                    // Required-member release cancels the gesture. A short anchor
                    // release runs the configured tap without trigger modifiers.
                    if !self.paused && !self.caps_used && short_tap {
                        d.action = Some(self.config.tap);
                    }
                } else if !self.paused && short_tap && self.caps_modifier_chord && self.caps_used {
                    if self.config.swap_caps_escape {
                        d.tap_scan = Some(1);
                        d.tap_modifiers = self.caps_chord_modifiers;
                    } else if !self.config.suppress_modified_caps {
                        d.tap_scan = Some(self.config.caps_scan);
                        d.tap_modifiers = self.caps_chord_modifiers;
                    }
                } else if !self.paused && !self.caps_used && short_tap {
                    if self.config.swap_caps_escape && k == 58 {
                        d.tap_scan = Some(1);
                    } else if k == 1 && self.config.swap_caps_escape {
                        d.tap_scan = Some(58);
                    } else if k == 58
                        || !matches!(&self.config.profile.caps.tap, Action::Builtin { id } if id == "caps.toggle")
                    {
                        d.action = Some(self.config.tap);
                    }
                }
                self.caps_modifier_chord = false;
                self.caps_chord_modifiers = 0;
            }
            return d;
        }
        let mods = if self.caps_down {
            strip_trigger_modifiers(self.modifiers(), self.caps_trigger_sides)
        } else {
            self.modifiers()
        };
        if self.paused {
            d.consume = repeat && self.swallowed[k];
            return d;
        }
        if self.config.swap_caps_escape
            && self.config.caps_modifiers == 0
            && isolated
            && !self.caps_down
            && self.sequence.is_none()
            && e.scan != self.config.caps_scan
        {
            self.pending_swap = Some((e.scan, e.time_ms));
            self.swallowed[k] = true;
            d.consume = true;
            return d;
        }
        if e.scan == self.config.caps_scan {
            if repeat {
                d.consume = self.swallowed[k];
                return d;
            }
            if self.config.caps_modifiers != 0
                && !trigger_matches(self.config.caps_modifiers, self.modifiers())
            {
                return d;
            }
            let modifier_held = self.modifiers() != 0;
            let other_key_held =
                self.physical.iter().enumerate().any(|(scan, down)| {
                    *down && scan != k && modifier_for_scan(scan as u16).is_none()
                });
            self.swallowed[k] = true;
            d.consume = true;
            if !self.caps_down {
                self.caps_down = true;
                self.caps_trigger_sides = 0;
                for (generic, sides) in [(1, 48), (2, 192), (4, 768), (8, 3072)] {
                    let required = self.config.caps_modifiers;
                    self.caps_trigger_sides |= if required & generic != 0 {
                        generic
                    } else {
                        required & sides
                    };
                }
                #[cfg(debug_assertions)]
                {
                    self.chord_key_pressed = false;
                }
                self.caps_used = if self.config.caps_modifiers != 0 {
                    other_key_held || repeat
                } else {
                    modifier_held || other_key_held || repeat
                };
                self.caps_modifier_chord = modifier_held && !other_key_held;
                self.caps_chord_modifiers = self.delivered_modifiers();
                self.caps_since = e.time_ms
            }
            return d;
        }
        if self.caps_down {
            self.caps_used = true;
            #[cfg(debug_assertions)]
            {
                self.chord_key_pressed = true;
            }
            if modifier_for_scan(e.scan).is_some() {
                self.caps_modifier_chord = true;
                self.caps_chord_modifiers |= self.delivered_modifiers();
            } else {
                self.caps_modifier_chord = false;
                self.caps_chord_modifiers = 0;
            }
        }
        if modifier_for_scan(e.scan).is_some() {
            return d;
        }
        self.tick(e.time_ms);
        if repeat && self.swallowed[k] {
            d.consume = true;
            return self.repeat_action(e, mods, d);
        }
        if let Some((li, ni, _)) = self.sequence {
            d.consume = true;
            d.sequence_changed = true;
            self.swallowed[k] = true;
            if e.scan == 1 {
                self.sequence = None;
                return d;
            }
            let next = find_edge(&self.config.layers[li].nodes[ni], e.scan, mods);
            if let Some(next) = next {
                self.advance(li, next, e.time_ms, &mut d)
            } else {
                self.sequence = None
            }
            if let Some(a) = d.action {
                self.apply_layer_action(a, k);
                if matches!(
                    self.config.actions[a].action,
                    Action::LayerPush { .. }
                        | Action::LayerPop
                        | Action::LayerToggle { .. }
                        | Action::LayerSwap { .. }
                ) {
                    d.action = None
                }
            }
            return d;
        }
        let caps_active = self.caps_down
            && (self.config.profile.caps.hold_mode == HoldMode::ModTap
                || e.time_ms.saturating_sub(self.caps_since)
                    >= self.config.profile.caps.timeout_ms as u64);
        for li in 0..self.config.layers.len() {
            let l = &self.config.layers[li];
            let active = match l.activation {
                Activation::Always | Activation::AutoApp => true,
                Activation::Caps => caps_active,
                Activation::Manual => {
                    (self.manual & (1 << li) != 0) || self.momentary.iter().any(|v| *v == Some(li))
                }
            };
            if !active || self.active_apps & (1 << li) == 0 {
                continue;
            }
            if let Some(next) = find_edge(&l.nodes[0], e.scan, mods) {
                if l.nodes[next]
                    .action
                    .is_some_and(|a| matches!(self.config.actions[a].action, Action::Continue))
                {
                    continue;
                }
                if l.nodes[next]
                    .action
                    .is_some_and(|a| matches!(self.config.actions[a].action, Action::PassToOs))
                {
                    return d;
                }
                d.consume = true;
                self.swallowed[k] = true;
                self.advance(li, next, e.time_ms, &mut d);
                if let Some(a) = d.action {
                    self.apply_layer_action(a, k);
                    if matches!(
                        self.config.actions[a].action,
                        Action::LayerPush { .. }
                            | Action::LayerPop
                            | Action::LayerToggle { .. }
                            | Action::LayerSwap { .. }
                    ) {
                        d.action = None
                    }
                }
                return d;
            }
            match l.on_miss {
                OnMiss::Block => {
                    d.consume = true;
                    self.swallowed[k] = true;
                    return d;
                }
                OnMiss::PassToOs => return d,
                OnMiss::Continue => {}
            }
        }
        d
    }
    fn repeat_action(&mut self, e: KeyEvent, mods: u16, mut d: Decision) -> Decision {
        if self.sequence.is_some() {
            return d;
        }
        for li in 0..self.config.layers.len() {
            let l = &self.config.layers[li];
            if l.activation == Activation::Caps && !self.caps_down {
                continue;
            }
            if self.active_apps & (1 << li) == 0 {
                continue;
            }
            if let Some(n) = find_edge(&l.nodes[0], e.scan, mods) {
                if let Some(a) = l.nodes[n].action {
                    if self.config.actions[a].repeatable {
                        d.action = Some(a)
                    }
                    return d;
                }
            }
        }
        d
    }
    fn advance(&mut self, li: usize, ni: usize, time: u64, d: &mut Decision) {
        let node = &self.config.layers[li].nodes[ni];
        if let Some(a) = node.action {
            d.action = Some(a);
            self.sequence = None
        } else {
            self.sequence = Some((li, ni, time));
            d.sequence_changed = true
        }
    }
    fn apply_layer_action(&mut self, a: usize, scan: usize) {
        let target = match &self.config.actions[a].action {
            Action::LayerPush { layer }
            | Action::LayerToggle { layer }
            | Action::LayerSwap { layer } => self.config.layers.iter().position(|l| l.id == *layer),
            _ => None,
        };
        match self.config.actions[a].action {
            Action::LayerPush { .. } => self.momentary[scan] = target,
            Action::LayerToggle { .. } => {
                if let Some(i) = target {
                    self.manual ^= 1 << i
                }
            }
            Action::LayerSwap { .. } => {
                if let Some(i) = target {
                    self.manual = 1 << i
                }
            }
            Action::LayerPop => {
                self.momentary.fill(None);
                self.manual = 0
            }
            _ => {}
        }
    }
}
fn find_edge(node: &Node, scan: u16, mods: u16) -> Option<usize> {
    node.edges
        .iter()
        .find(|(t, _)| {
            if t.scan != scan {
                return false;
            }
            for (generic, sides) in [(1, 48), (2, 192), (4, 768), (8, 3072)] {
                let wanted = t.modifiers;
                if wanted & generic != 0 {
                    if mods & generic == 0 {
                        return false;
                    }
                } else if wanted & sides != 0 {
                    if mods & sides != wanted & sides {
                        return false;
                    }
                } else if mods & generic != 0 {
                    return false;
                }
            }
            true
        })
        .map(|(_, n)| *n)
}

/// Retains the last valid snapshot when parse/validation fails.
pub struct ConfigManager {
    pub active: Arc<CompiledProfile>,
    pub last_error: Option<String>,
    pub generation: u64,
}
impl ConfigManager {
    pub fn new(p: Profile) -> Result<Self> {
        let active = compile(p).map_err(|d| format!("{d:?}"))?;
        Ok(Self {
            active,
            last_error: None,
            generation: 1,
        })
    }
    pub fn reload_toml(&mut self, text: &str) -> bool {
        match toml::from_str::<Profile>(text)
            .map_err(|e| e.to_string())
            .and_then(|p| compile(p).map_err(|d| format!("{d:?}")))
        {
            Ok(c) => {
                self.active = c;
                self.generation += 1;
                self.last_error = None;
                true
            }
            Err(e) => {
                self.last_error = Some(e);
                false
            }
        }
    }
}
