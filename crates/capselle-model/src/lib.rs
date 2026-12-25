//! Shared serializable configuration and action metadata.
mod language;
mod store;
pub use language::{DE_KO_TRANSLATION_SOURCE_COUNT, Language};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;
pub use store::*;

pub const SCHEMA_VERSION: u32 = 1;
pub const PRESET_REVISION: u32 = 8;
pub type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Win,
    LeftCtrl,
    RightCtrl,
    LeftShift,
    RightShift,
    LeftAlt,
    RightAlt,
    LeftWin,
    RightWin,
}
impl Modifier {
    pub fn bit(self) -> u16 {
        match self {
            Self::Ctrl => 1,
            Self::Shift => 2,
            Self::Alt => 4,
            Self::Win => 8,
            Self::LeftCtrl => 16,
            Self::RightCtrl => 32,
            Self::LeftShift => 64,
            Self::RightShift => 128,
            Self::LeftAlt => 256,
            Self::RightAlt => 512,
            Self::LeftWin => 1024,
            Self::RightWin => 2048,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum InjectionMethod {
    ScanCode,
    VirtualKey,
    Legacy,
}
impl Default for InjectionMethod {
    fn default() -> Self {
        Self::ScanCode
    }
}
impl InjectionMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ScanCode => "scan_code",
            Self::VirtualKey => "virtual_key",
            Self::Legacy => "legacy",
        }
    }
    pub fn from_str(value: &str) -> Self {
        match value {
            "virtual_key" => Self::VirtualKey,
            "legacy" => Self::Legacy,
            _ => Self::ScanCode,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chord {
    pub key: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<Modifier>,
}
impl Chord {
    pub fn new(key: impl Into<String>, modifiers: &[Modifier]) -> Self {
        Self {
            key: key.into(),
            modifiers: modifiers.to_vec(),
        }
    }
    pub fn mask(&self) -> u16 {
        let mut mask = self.modifiers.iter().fold(0, |m, v| m | v.bit());
        if mask & (Modifier::LeftAlt.bit() | Modifier::RightAlt.bit()) != 0 {
            mask &= !(Modifier::LeftAlt.bit() | Modifier::RightAlt.bit());
            mask |= Modifier::Alt.bit();
        }
        mask
    }
    pub fn label(&self) -> String {
        let mut v = normalized_modifiers(self)
            .iter()
            .map(|m| format!("{m:?}"))
            .collect::<Vec<_>>();
        v.push(self.key.clone());
        v.join("+")
    }
}
pub fn normalized_modifiers(chord: &Chord) -> Vec<Modifier> {
    let mut modifiers = chord.modifiers.clone();
    if modifiers
        .iter()
        .any(|m| matches!(m, Modifier::LeftAlt | Modifier::RightAlt))
    {
        modifiers.retain(|m| !matches!(m, Modifier::LeftAlt | Modifier::RightAlt | Modifier::Alt));
        modifiers.push(Modifier::Alt);
    }
    modifiers
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Builtin {
        id: String,
    },
    SendKeys {
        chords: Vec<Chord>,
        #[serde(default = "one")]
        repeat: u8,
    },
    LayerPush {
        layer: String,
    },
    LayerPop,
    LayerToggle {
        layer: String,
    },
    LayerSwap {
        layer: String,
    },
    Open {
        target: String,
    },
    Program {
        path: String,
        #[serde(default)]
        args: Vec<String>,
    },
    Shell {
        program: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        authorized: bool,
    },
    ActionSequence {
        actions: Vec<Action>,
    },
    Noop,
    Continue,
    Block,
    PassToOs,
}
fn one() -> u8 {
    1
}
impl Action {
    pub fn builtin(id: impl Into<String>) -> Self {
        Self::Builtin { id: id.into() }
    }
    pub fn label(&self) -> String {
        match self {
            Self::Builtin { id } => builtin_actions()
                .iter()
                .find(|a| a.id == *id)
                .map(|a| a.name.clone())
                .unwrap_or_else(|| id.clone()),
            _ => format!("{self:?}"),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activation {
    #[default]
    Always,
    Caps,
    Manual,
    AutoApp,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnMiss {
    #[default]
    Continue,
    PassToOs,
    Block,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppCondition {
    #[serde(default)]
    pub executable: Option<String>,
    #[serde(default)]
    pub title_contains: Option<String>,
}
impl AppCondition {
    pub fn matches(&self, exe: &str, title: &str) -> bool {
        self.executable.as_ref().is_none_or(|s| {
            exe.eq_ignore_ascii_case(s)
                || exe
                    .rsplit(['\\', '/'])
                    .next()
                    .is_some_and(|n| n.eq_ignore_ascii_case(s))
        }) && self
            .title_contains
            .as_ref()
            .is_none_or(|s| title.to_lowercase().contains(&s.to_lowercase()))
    }
    pub fn overlaps(&self, other: &Self) -> bool {
        let same_exe = match (&self.executable, &other.executable) {
            (Some(a), Some(b)) => {
                a.eq_ignore_ascii_case(b)
                    || a.rsplit(['\\', '/'])
                        .next()
                        .zip(b.rsplit(['\\', '/']).next())
                        .is_some_and(|(x, y)| x.eq_ignore_ascii_case(y))
            }
            _ => true,
        };
        same_exe
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub id: String,
    pub trigger: Vec<Chord>,
    pub action: Action,
    #[serde(default = "yes")]
    pub enabled: bool,
}
fn yes() -> bool {
    true
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub id: String,
    #[serde(default)]
    pub activation: Activation,
    #[serde(default)]
    pub priority: i16,
    #[serde(default)]
    pub when: AppCondition,
    #[serde(default)]
    pub on_miss: OnMiss,
    #[serde(default)]
    pub bindings: Vec<Binding>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldMode {
    #[default]
    ModTap,
    LongPress,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapsBehavior {
    pub physical_key: String,
    /// Required trigger modifiers. Missing in schema-1 files means a single key.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<Modifier>,
    pub tap: Action,
    pub timeout_ms: u32,
    #[serde(default)]
    pub hold_mode: HoldMode,
    pub sequence_timeout_ms: u32,
}
impl CapsBehavior {
    pub fn trigger(&self) -> Chord {
        Chord::new(&self.physical_key, &self.modifiers)
    }
}
impl Default for CapsBehavior {
    fn default() -> Self {
        Self {
            physical_key: "caps_lock".into(),
            modifiers: Vec::new(),
            tap: Action::builtin("caps.toggle"),
            timeout_ms: 200,
            hold_mode: HoldMode::ModTap,
            sequence_timeout_ms: 1500,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileKind {
    Builtin,
    Custom,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub kind: ProfileKind,
    #[serde(default)]
    pub based_on: Option<String>,
    #[serde(default)]
    pub based_on_revision: Option<u32>,
    #[serde(default)]
    pub caps: CapsBehavior,
    pub layers: Vec<Layer>,
}
impl Profile {
    pub fn derive_custom(&self, name: impl Into<String>) -> Self {
        let mut p = self.clone();
        p.id = new_id();
        p.name = name.into();
        p.kind = ProfileKind::Custom;
        if self.kind == ProfileKind::Builtin {
            p.based_on = Some(self.id.clone());
            p.based_on_revision = Some(PRESET_REVISION)
        }
        p
    }
    pub fn edit(&self, edit: impl FnOnce(&mut Self)) -> Self {
        let mut candidate = self.clone();
        edit(&mut candidate);
        if candidate == *self {
            return candidate;
        }
        if self.kind == ProfileKind::Builtin {
            let mut p = candidate.derive_custom(format!("{} · 自定义", self.name));
            p.based_on = Some(self.id.clone());
            p.based_on_revision = Some(PRESET_REVISION);
            p
        } else {
            candidate
        }
    }
    pub fn binding_mut(&mut self, id: &str) -> Option<&mut Binding> {
        self.layers
            .iter_mut()
            .flat_map(|l| l.bindings.iter_mut())
            .find(|b| b.id == id)
    }

    /// Allocate against the current draft, including disabled bindings. Insert the
    /// new binding before allocating another ID. Editing a shortcut keeps its ID.
    pub fn allocate_binding_id(&self, layer_id: &str, action: &Action) -> String {
        let mut ids = BindingIds::default();
        ids.used.extend(
            self.layers
                .iter()
                .flat_map(|layer| &layer.bindings)
                .map(|binding| binding.id.clone()),
        );
        ids.allocate(binding_stem(layer_id, action))
    }
}

fn binding_stem(layer_id: &str, action: &Action) -> String {
    let name = match action {
        Action::Builtin { id } => id.as_str(),
        Action::SendKeys { .. } => "send_keys",
        Action::LayerPush { .. } => "layer.push",
        Action::LayerPop => "layer.pop",
        Action::LayerToggle { .. } => "layer.toggle",
        Action::LayerSwap { .. } => "layer.swap",
        Action::Open { .. } => "open",
        Action::Program { .. } => "program",
        Action::Shell { .. } => "shell",
        Action::ActionSequence { .. } => "action_sequence",
        Action::Noop => "noop",
        Action::Continue => "continue",
        Action::Block => "block",
        Action::PassToOs => "pass_to_os",
    };
    format!("{layer_id}.{name}")
}

#[derive(Default)]
struct BindingIds {
    used: HashSet<String>,
    next: HashMap<String, usize>,
}

impl BindingIds {
    fn canonical(id: &str, stem: &str) -> bool {
        let Some(suffix) = id.strip_prefix(stem) else {
            return false;
        };
        suffix.is_empty()
            || suffix == ".alternate"
            || suffix.strip_prefix(".alternate.").is_some_and(|letters| {
                !letters.is_empty() && letters.bytes().all(|c| c.is_ascii_lowercase())
            })
    }

    fn reserve(&mut self, id: &str, stem: &str) -> bool {
        Self::canonical(id, stem) && self.used.insert(id.to_owned())
    }

    fn allocate(&mut self, stem: String) -> String {
        if self.used.insert(stem.clone()) {
            return stem;
        }
        let next = self.next.entry(stem.clone()).or_default();
        loop {
            let id = alternate_id(&stem, *next);
            *next += 1;
            if self.used.insert(id.clone()) {
                return id;
            }
        }
    }
}

fn alternate_id(stem: &str, mut ordinal: usize) -> String {
    let mut id = format!("{stem}.alternate");
    if ordinal == 0 {
        return id;
    }
    // Continue with a..z, aa..az, etc. without depending on the trigger.
    id.push('.');
    let start = id.len();
    while ordinal > 0 {
        ordinal -= 1;
        id.insert(start, char::from(b'a' + (ordinal % 26) as u8));
        ordinal /= 26;
    }
    id
}

fn add_unassigned_actions(bindings: &mut Vec<Binding>) {
    for item in builtin_actions() {
        if item.id == "caps.toggle" {
            continue;
        }
        let action = Action::builtin(item.id.clone());
        if !bindings.iter().any(|b| b.action == action) {
            bindings.push(Binding {
                id: String::new(),
                trigger: Vec::new(),
                action,
                enabled: false,
            });
        }
    }
}

fn complete_bindings(profile: &mut Profile) {
    let mut ids = BindingIds::default();
    let mut pending = Vec::new();
    let window_actions_outside_caps = profile
        .layers
        .iter()
        .filter(|layer| !(layer.id == "caps" && layer.activation == Activation::Caps))
        .flat_map(|layer| &layer.bindings)
        .filter_map(|binding| match &binding.action {
            Action::Builtin { id } if id.starts_with("window.") => Some(id.clone()),
            _ => None,
        })
        .collect::<HashSet<_>>();
    for layer in &mut profile.layers {
        if layer.id == "caps" && layer.activation == Activation::Caps {
            add_unassigned_actions(&mut layer.bindings);
            layer.bindings.retain(|binding| match &binding.action {
                Action::Builtin { id } => {
                    binding.enabled
                        || !binding.trigger.is_empty()
                        || !window_actions_outside_caps.contains(id)
                }
                _ => true,
            });
        }
        // Reserve persisted IDs first, even if an earlier alias has been deleted.
        for binding in &mut layer.bindings {
            let stem = binding_stem(&layer.id, &binding.action);
            if !ids.reserve(&binding.id, &stem) {
                pending.push((binding, stem));
            }
        }
    }
    // Prefer the editor's primary shortcut for the unsuffixed ID. Keep file order.
    pending.sort_by_key(|(binding, _)| {
        (
            !binding.enabled,
            binding.trigger.len(),
            binding
                .trigger
                .iter()
                .map(|c| c.modifiers.len())
                .sum::<usize>(),
        )
    });
    for (binding, stem) in pending {
        binding.id = ids.allocate(stem);
    }
}

// Freeze the two historical menu orders. Removing 10/30-line actions shifted
// the indices of both movement groups, including in profiles saved as revision 3.
fn generated_menu(binding: &Binding) -> bool {
    const MOVEMENT: &[&str] = &[
        "up",
        "up.3",
        "down",
        "down.3",
        "left",
        "left.5",
        "right",
        "right.5",
        "word.left",
        "word.left.3",
        "word.right",
        "word.right.3",
        "line.start",
        "line.end",
        "document.start",
        "document.end",
        "current.word",
        "current.line",
    ];
    const EDIT: &[&str] = &[
        "delete.character.before",
        "delete.character.after",
        "delete.word.before",
        "delete.word.after",
        "delete.to_line_start",
        "delete.to_line_end",
        "delete.to_document_start",
        "delete.to_document_end",
        "delete.current.line",
        "delete.all",
        "edit.enter",
        "edit.line_below",
    ];
    let Some(("default" | "mirror" | "vim", menu)) = binding.id.split_once("-menu-") else {
        return false;
    };
    let (Action::Builtin { id }, [tab, group, key]) = (&binding.action, binding.trigger.as_slice())
    else {
        return false;
    };
    if tab.key != "tab"
        || binding
            .trigger
            .iter()
            .any(|chord| !chord.modifiers.is_empty())
    {
        return false;
    }
    let (category, prefix, order, name) = match id.split_once('.') {
        Some(("cursor", name)) => ("cursor", "m", &MOVEMENT[..16], name),
        Some(("selection", name)) => ("selection", "s", MOVEMENT, name),
        _ => ("edit", "e", EDIT, id.as_str()),
    };
    let Some(index) = order.iter().position(|&item| item == name) else {
        return false;
    };
    let old_index = match (category, index) {
        ("edit", _) | (_, 0..=1) => index,
        (_, 2..=3) => index + 2,
        _ => index + 4,
    };
    group.key == prefix
        && [index, old_index]
            .into_iter()
            .any(|i| menu == format!("{category}-{i}") && key.key.as_bytes() == [b'a' + i as u8])
}

// Only retire an inherited shortcut while its original, simpler route is still active.
fn retire_default_selection_aliases(bindings: &mut Vec<Binding>) {
    use Modifier::{Alt, Ctrl, Shift};
    fn numbered_pair(primary: &str, alias: &str) -> bool {
        ["default-", "mirror-"].into_iter().any(|prefix| {
            [primary, alias].into_iter().all(|id| {
                id.strip_prefix(prefix)
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
        })
    }

    let shift: &[Modifier] = &[Shift];
    let word: &[Modifier] = &[Ctrl, Shift];
    let three_words: &[Modifier] = &[Ctrl, Shift, Alt];
    for (action, key, modifiers, alias_key, alias_modifiers) in [
        ("selection.up", "e", &[][..], "i", shift),
        ("selection.down", "d", &[][..], "k", shift),
        ("selection.left", "s", &[][..], "j", shift),
        ("selection.right", "f", &[][..], "l", shift),
        ("selection.word.left", "a", &[][..], "j", word),
        ("selection.word.right", "g", &[][..], "l", word),
        ("selection.word.left.3", "a", &[Alt][..], "j", three_words),
        ("selection.word.right.3", "g", &[Alt][..], "l", three_words),
    ] {
        let action = Action::builtin(action);
        let find = |chord: Chord| {
            bindings.iter().position(|binding| {
                binding.enabled
                    && binding.action == action
                    && binding.trigger == std::slice::from_ref(&chord)
            })
        };
        let Some(primary) = find(Chord::new(key, modifiers)) else {
            continue;
        };
        let Some(alias) = find(Chord::new(alias_key, alias_modifiers)) else {
            continue;
        };
        let stem = binding_stem("caps", &action);
        let alternate = alternate_id(&stem, 0);
        let primary_id = &bindings[primary].id;
        let alias_id = &bindings[alias].id;
        if (primary_id == &stem && alias_id == &alternate) || numbered_pair(primary_id, alias_id) {
            bindings.remove(alias);
            continue;
        }
        // Preserve handwritten routes across reloads. Otherwise ID normalization
        // could turn them into the exact preset pair on the next migration.
        for index in [primary, alias] {
            if !BindingIds::canonical(&bindings[index].id, &stem) {
                let mut ids = BindingIds::default();
                ids.used.extend(bindings.iter().map(|b| b.id.clone()));
                ids.used.insert(stem.clone());
                ids.used.insert(alternate.clone());
                bindings[index].id = ids.allocate(stem.clone());
            }
        }
    }
}

/// Keep user triggers, including edited menu entries and duplicate actions.
pub fn migrate_profile(profile: &mut Profile) {
    if profile.based_on.as_deref() == Some("builtin.mirror") {
        profile.based_on = Some("builtin.default".into());
    }
    fn retired(id: &str) -> bool {
        (id.starts_with("window.")
            && !matches!(
                id,
                "window.move"
                    | "window.resize"
                    | "window.snap_left"
                    | "window.snap_right"
                    | "window.maximize_restore"
                    | "window.previous_monitor"
                    | "window.next_monitor"
                    | "window.toggle_topmost"
                    | "window.minimize"
                    | "window.opacity_up"
                    | "window.opacity_down"
            ))
            || matches!(
                id,
                "cursor.up.10"
                    | "cursor.down.10"
                    | "cursor.up.30"
                    | "cursor.down.30"
                    | "selection.up.10"
                    | "selection.down.10"
                    | "selection.up.30"
                    | "selection.down.30"
                    | "system.pause"
                    | "system.preferences"
                    | "system.cheatsheet"
            )
    }
    fn clean(action: &mut Action) -> bool {
        match action {
            Action::Builtin { id } if retired(id) => true,
            Action::ActionSequence { actions } => {
                actions.retain_mut(|action| !clean(action));
                actions.is_empty()
            }
            _ => false,
        }
    }
    if clean(&mut profile.caps.tap) {
        profile.caps.tap = Action::Noop;
    }
    let old_default = profile.kind == ProfileKind::Custom
        && profile.based_on.as_deref() == Some("builtin.default")
        && matches!(profile.based_on_revision, Some(2..=4));
    for layer in &mut profile.layers {
        let caps = layer.id == "caps" && layer.activation == Activation::Caps;
        layer.bindings.retain_mut(|binding| {
            !clean(&mut binding.action) && !(caps && generated_menu(binding))
        });
        if caps && old_default {
            retire_default_selection_aliases(&mut layer.bindings);
        }
    }
    complete_bindings(profile);
}

pub fn new_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "user-{:x}-{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub schema_version: u32,
    pub active_profile: String,
    pub start_hidden: bool,
    pub close_to_tray: bool,
    pub disable_hotkeys_fullscreen: bool,
    pub swap_caps_escape: bool,
    pub suppress_modified_caps: bool,
    pub injection_method: InjectionMethod,
    pub show_tray: bool,
    pub launch_on_login: bool,
    pub elevated_agent: bool,
    pub language: Language,
    pub theme: String,
    pub material: String,
    pub animations: bool,
    pub reduce_motion: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            active_profile: "builtin.default".into(),
            start_hidden: false,
            close_to_tray: false,
            disable_hotkeys_fullscreen: false,
            swap_caps_escape: false,
            suppress_modified_caps: false,
            injection_method: InjectionMethod::ScanCode,
            show_tray: true,
            launch_on_login: false,
            elevated_agent: false,
            language: Language::System,
            theme: "system".into(),
            material: "acrylic".into(),
            animations: true,
            reduce_motion: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActionInfo {
    pub id: String,
    pub name: String,
    /// Stable category key used by filters.
    pub category: &'static str,
    /// Localized category label for display.
    pub category_name: &'static str,
    pub output: Vec<Chord>,
    pub repeat: u8,
    pub semantic: bool,
}

/// Shared built-ins with the original Simplified Chinese display names.
pub fn builtin_actions() -> &'static [ActionInfo] {
    static ACTIONS: LazyLock<Vec<ActionInfo>> = LazyLock::new(|| localized_actions(Language::ZhCn));
    &ACTIONS
}

pub fn action_catalog() -> Vec<ActionInfo> {
    builtin_actions().to_vec()
}

/// Build the same actions for every language, translating display names and category labels.
pub fn localized_actions(language: Language) -> Vec<ActionInfo> {
    use Modifier::*;
    let language = language.resolved();
    let mut out = Vec::new();
    let mut add = |id: String,
                   name: String,
                   category: &'static str,
                   key: &str,
                   mods: &[Modifier],
                   repeat: u8| {
        out.push(ActionInfo {
            id,
            name,
            category,
            category_name: localized_category_name(language, category),
            output: if key.is_empty() {
                vec![]
            } else {
                vec![Chord::new(key, mods)]
            },
            repeat,
            semantic: false,
        })
    };
    for (select, category) in [(false, "cursor"), (true, "selection")] {
        let verb = if select {
            language.text("Select", "选择", "選取", "選取")
        } else {
            language.text("Move", "移动", "移動", "移動")
        };
        let movement = |direction: &str, label: &str, n: u8, unit: &str| match language {
            Language::En => {
                let plural = if n == 1 { "" } else { "s" };
                format!("{verb} {n} {unit}{plural} {direction}")
            }
            Language::Ja => {
                let label = match direction {
                    "up" => "上",
                    "down" => "下",
                    "left" => "左",
                    _ => "右",
                };
                format!("{label}へ{verb} {n}{unit}")
            }
            Language::Es => {
                let label = match direction {
                    "up" => "arriba",
                    "down" => "abajo",
                    "left" => "a la izquierda",
                    _ => "a la derecha",
                };
                let unit = if n == 1 {
                    unit
                } else {
                    match unit {
                        "línea" => "líneas",
                        "carácter" => "caracteres",
                        "palabra" => "palabras",
                        other => other,
                    }
                };
                format!("{verb} {n} {unit} {label}")
            }
            Language::Fr => {
                let label = match direction {
                    "up" => "vers le haut",
                    "down" => "vers le bas",
                    "left" => "à gauche",
                    _ => "à droite",
                };
                let unit = if n == 1 {
                    unit
                } else {
                    match unit {
                        "ligne" => "lignes",
                        "caractère" => "caractères",
                        "mot" => "mots",
                        other => other,
                    }
                };
                format!("{verb} {n} {unit} {label}")
            }
            Language::De => {
                let label = match direction {
                    "up" => "nach oben",
                    "down" => "nach unten",
                    "left" => "nach links",
                    _ => "nach rechts",
                };
                let unit = if n == 1 {
                    unit
                } else {
                    match unit {
                        "Zeile" => "Zeilen",
                        "Wort" => "Wörter",
                        other => other,
                    }
                };
                let verb = if select { "auswählen" } else { "bewegen" };
                format!("{n} {unit} {label} {verb}")
            }
            Language::Ko => {
                let label = match direction {
                    "up" => "위쪽으로",
                    "down" => "아래쪽으로",
                    "left" => "왼쪽으로",
                    _ => "오른쪽으로",
                };
                let verb = if select { "선택" } else { "이동" };
                format!("{label} {n}{unit} {verb}")
            }
            _ => format!("向{label}{verb} {n} {unit}"),
        };
        for (direction, key, label) in [
            ("up", "up", "上"),
            ("down", "down", "下"),
            ("left", "left", "左"),
            ("right", "right", "右"),
        ] {
            let (repeats, unit) = if direction == "up" || direction == "down" {
                ([1, 3], language.text("line", "行", "行", "行"))
            } else {
                (
                    [1, 5],
                    language.text("character", "字符", "個字符", "個字元"),
                )
            };
            for n in repeats {
                let mods = if select { vec![Shift] } else { vec![] };
                let suffix = if n == 1 {
                    String::new()
                } else {
                    format!(".{n}")
                };
                add(
                    format!("{category}.{direction}{suffix}"),
                    movement(direction, label, n, unit),
                    category,
                    key,
                    &mods,
                    n,
                )
            }
        }
        let word = language.text("word", "个词", "個字詞", "個單字");
        for (direction, key, label) in [("left", "left", "左"), ("right", "right", "右")] {
            for n in [1, 3] {
                let mods = if select {
                    vec![Ctrl, Shift]
                } else {
                    vec![Ctrl]
                };
                let suffix = if n == 1 {
                    String::new()
                } else {
                    format!(".{n}")
                };
                add(
                    format!("{category}.word.{direction}{suffix}"),
                    movement(direction, label, n, word),
                    category,
                    key,
                    &mods,
                    n,
                )
            }
        }
        let to = language.text(" to ", "至", "至", "至");
        for (suffix, key, doc, label) in [
            (
                "line.start",
                "home",
                false,
                language.text("start of line", "行首", "行首", "行首"),
            ),
            (
                "line.end",
                "end",
                false,
                language.text("end of line", "行尾", "行尾", "行尾"),
            ),
            (
                "document.start",
                "home",
                true,
                language.text("start of document", "文档开头", "文件開首", "文件開頭"),
            ),
            (
                "document.end",
                "end",
                true,
                language.text("end of document", "文档结尾", "文件末端", "文件結尾"),
            ),
        ] {
            let mut mods = Vec::new();
            if doc {
                mods.push(Ctrl)
            }
            if select {
                mods.push(Shift)
            }
            let name = match language {
                Language::De => {
                    let verb = if select { "auswählen" } else { "bewegen" };
                    if select {
                        format!("Bis zum {label} auswählen")
                    } else {
                        format!("Zum {label} {verb}")
                    }
                }
                Language::Ko => {
                    if select {
                        format!("{label}까지 선택")
                    } else {
                        format!("{label}으로 이동")
                    }
                }
                _ => format!("{verb}{to}{label}"),
            };
            add(
                format!("{category}.{suffix}"),
                name,
                category,
                key,
                &mods,
                1,
            )
        }
    }
    drop(add);
    let mut macro_add =
        |id: &str, name: &str, category: &'static str, steps: Vec<Chord>, semantic: bool| {
            out.push(ActionInfo {
                id: id.into(),
                name: name.into(),
                category,
                category_name: localized_category_name(language, category),
                output: steps,
                repeat: 1,
                semantic,
            })
        };
    macro_add(
        "selection.current.word",
        language.text(
            "Select current word",
            "选中当前单词",
            "選取目前的字詞",
            "選取目前的單字",
        ),
        "selection",
        vec![
            Chord::new("left", &[Ctrl]),
            Chord::new("right", &[Ctrl, Shift]),
        ],
        true,
    );
    macro_add(
        "selection.current.line",
        language.text(
            "Select current line",
            "选中当前行",
            "選取本行",
            "選取目前這一行",
        ),
        "selection",
        vec![Chord::new("home", &[]), Chord::new("end", &[Shift])],
        true,
    );
    for (id, name, key, mods) in [
        (
            "delete.character.before",
            language.text(
                "Delete previous character",
                "删除前一个字符",
                "刪除前一個字符",
                "刪除前一個字元",
            ),
            "backspace",
            vec![],
        ),
        (
            "delete.character.after",
            language.text(
                "Delete next character",
                "删除后一个字符",
                "刪除下一個字符",
                "刪除下一個字元",
            ),
            "delete",
            vec![],
        ),
        (
            "delete.word.before",
            language.text(
                "Delete previous word",
                "删除前一个词",
                "刪除前一個字詞",
                "刪除前一個單字",
            ),
            "backspace",
            vec![Ctrl],
        ),
        (
            "delete.word.after",
            language.text(
                "Delete next word",
                "删除后一个词",
                "刪除下一個字詞",
                "刪除下一個單字",
            ),
            "delete",
            vec![Ctrl],
        ),
    ] {
        macro_add(id, name, "edit", vec![Chord::new(key, &mods)], false)
    }
    for (id, name, key, doc) in [
        (
            "delete.to_line_start",
            language.text(
                "Delete to start of line",
                "删除至行首",
                "刪除至行首",
                "刪除至行首",
            ),
            "home",
            false,
        ),
        (
            "delete.to_line_end",
            language.text(
                "Delete to end of line",
                "删除至行尾",
                "刪除至行尾",
                "刪除至行尾",
            ),
            "end",
            false,
        ),
        (
            "delete.to_document_start",
            language.text(
                "Delete to start of document",
                "删除至文档开头",
                "刪除至文件開首",
                "刪除至文件開頭",
            ),
            "home",
            true,
        ),
        (
            "delete.to_document_end",
            language.text(
                "Delete to end of document",
                "删除至文档结尾",
                "刪除至文件末端",
                "刪除至文件結尾",
            ),
            "end",
            true,
        ),
    ] {
        macro_add(
            id,
            name,
            "edit",
            vec![
                Chord::new(key, if doc { &[Ctrl, Shift] } else { &[Shift] }),
                Chord::new("backspace", &[]),
            ],
            true,
        )
    }
    macro_add(
        "delete.current.line",
        language.text(
            "Delete current line",
            "删除当前行",
            "刪除本行",
            "刪除目前這一行",
        ),
        "edit",
        vec![
            Chord::new("home", &[]),
            Chord::new("end", &[Shift]),
            Chord::new("right", &[Shift]),
            Chord::new("backspace", &[]),
        ],
        true,
    );
    macro_add(
        "delete.all",
        language.text(
            "Delete all content",
            "删除全部内容",
            "刪除所有內容",
            "刪除全部內容",
        ),
        "edit",
        vec![Chord::new("a", &[Ctrl]), Chord::new("backspace", &[])],
        false,
    );
    macro_add(
        "edit.enter",
        language.text("Send Enter", "发送 Enter", "傳送 Enter 鍵", "送出 Enter 鍵"),
        "edit",
        vec![Chord::new("enter", &[])],
        false,
    );
    macro_add(
        "edit.line_below",
        language.text(
            "Insert line below",
            "在当前行下方插入新行",
            "在本行下方插入新行",
            "在目前行下方插入新行",
        ),
        "edit",
        vec![Chord::new("end", &[]), Chord::new("enter", &[])],
        true,
    );
    macro_add(
        "caps.toggle",
        language.text(
            "Toggle Caps Lock",
            "切换 Caps Lock",
            "切換 Caps Lock",
            "切換 Caps Lock",
        ),
        "system",
        vec![Chord::new("caps_lock", &[])],
        false,
    );
    for (id, name) in [
        (
            "window.move",
            language.text("Move window", "移动窗口", "移動視窗", "移動視窗"),
        ),
        (
            "window.resize",
            language.text(
                "Resize window",
                "调整窗口大小",
                "調整視窗大小",
                "調整視窗大小",
            ),
        ),
        (
            "window.opacity_up",
            language.text(
                "Increase window opacity",
                "提高窗口不透明度",
                "提高視窗不透明度",
                "提高視窗不透明度",
            ),
        ),
        (
            "window.opacity_down",
            language.text(
                "Decrease window opacity",
                "降低窗口不透明度",
                "降低視窗不透明度",
                "降低視窗不透明度",
            ),
        ),
        (
            "window.minimize",
            language.text(
                "Minimize current window",
                "最小化当前窗口",
                "最小化目前視窗",
                "最小化目前視窗",
            ),
        ),
        (
            "window.maximize_restore",
            language.text(
                "Maximize / restore",
                "最大化/还原窗口",
                "最大化/還原視窗",
                "最大化/還原視窗",
            ),
        ),
        (
            "window.toggle_topmost",
            language.text("Toggle always on top", "切换置顶", "切換置頂", "切換置頂"),
        ),
        (
            "window.snap_left",
            language.text("Snap window left", "窗口靠左", "視窗靠左", "視窗靠左"),
        ),
        (
            "window.snap_right",
            language.text("Snap window right", "窗口靠右", "視窗靠右", "視窗靠右"),
        ),
        (
            "window.previous_monitor",
            language.text(
                "Move to previous monitor",
                "移至上一个显示器",
                "移至上一個顯示器",
                "移至上一個顯示器",
            ),
        ),
        (
            "window.next_monitor",
            language.text(
                "Move to next monitor",
                "移至下一个显示器",
                "移至下一個顯示器",
                "移至下一個顯示器",
            ),
        ),
    ] {
        macro_add(id, name, "window", vec![], false);
    }
    out
}

fn localized_category_name(language: Language, category: &'static str) -> &'static str {
    if !matches!(language, Language::De | Language::Ko) {
        return category;
    }
    let source = match category {
        "cursor" => "Cursor",
        "selection" => "Text Selection",
        "edit" => "Editing",
        "window" => "Window",
        "system" => "System",
        _ => return category,
    };
    language.text(source, source, source, source)
}

pub fn preset(name: &str) -> Result<Profile> {
    let (short, title) = match name.strip_prefix("builtin.").unwrap_or(name) {
        "default" => ("default", "默认"),
        "vim" => ("vim", "Vim"),
        _ => return Err(format!("Unknown preset: {name}")),
    };

    let mut bindings = if short == "vim" {
        vim_bindings()
    } else {
        default_bindings()
    };

    let base = Layer {
        id: "base".into(),
        activation: Activation::Always,
        priority: 0,
        when: AppCondition::default(),
        on_miss: OnMiss::Continue,
        bindings: vec![],
    };
    bindings.extend([
        direct("window.move", "mouse_left", &[]),
        direct("window.resize", "mouse_right", &[]),
        direct("window.opacity_up", "wheel_up", &[]),
        direct("window.opacity_down", "wheel_down", &[]),
    ]);
    let mut profile = Profile {
        schema_version: SCHEMA_VERSION,
        id: format!("builtin.{short}"),
        name: title.into(),
        kind: ProfileKind::Builtin,
        based_on: None,
        based_on_revision: Some(PRESET_REVISION),
        caps: CapsBehavior::default(),
        layers: vec![
            base,
            Layer {
                id: "caps".into(),
                activation: Activation::Caps,
                priority: 10,
                when: AppCondition::default(),
                on_miss: OnMiss::PassToOs,
                bindings,
            },
        ],
    };
    complete_bindings(&mut profile);
    Ok(profile)
}

fn direct(id: &str, key: &str, modifiers: &[Modifier]) -> Binding {
    Binding {
        id: String::new(),
        trigger: vec![Chord::new(key, modifiers)],
        action: Action::builtin(id),
        enabled: true,
    }
}

fn default_bindings() -> Vec<Binding> {
    use Modifier::Alt;
    let mut bindings = Vec::new();
    for (id, key, modifiers) in [
        ("cursor.up", "i", &[][..]),
        ("cursor.down", "k", &[][..]),
        ("cursor.left", "j", &[][..]),
        ("cursor.right", "l", &[][..]),
        ("cursor.up.3", "i", &[Alt][..]),
        ("cursor.down.3", "k", &[Alt][..]),
        ("cursor.left.5", "j", &[Alt][..]),
        ("cursor.right.5", "l", &[Alt][..]),
        ("cursor.word.left", "h", &[][..]),
        ("cursor.word.right", "semicolon", &[][..]),
        ("cursor.word.left.3", "h", &[Alt][..]),
        ("cursor.word.right.3", "semicolon", &[Alt][..]),
        ("cursor.line.start", "u", &[][..]),
        ("cursor.line.end", "o", &[][..]),
        ("cursor.document.start", "u", &[Alt][..]),
        ("cursor.document.end", "o", &[Alt][..]),
        ("selection.up", "e", &[][..]),
        ("selection.down", "d", &[][..]),
        ("selection.left", "s", &[][..]),
        ("selection.right", "f", &[][..]),
        ("selection.up.3", "e", &[Alt][..]),
        ("selection.down.3", "d", &[Alt][..]),
        ("selection.left.5", "s", &[Alt][..]),
        ("selection.right.5", "f", &[Alt][..]),
        ("selection.word.left", "a", &[][..]),
        ("selection.word.right", "g", &[][..]),
        ("selection.word.left.3", "a", &[Alt][..]),
        ("selection.word.right.3", "g", &[Alt][..]),
        ("selection.current.word", "c", &[][..]),
        ("selection.current.line", "c", &[Alt][..]),
        ("selection.line.start", "w", &[][..]),
        ("selection.line.end", "r", &[][..]),
        ("selection.document.start", "q", &[Alt][..]),
        ("selection.document.end", "r", &[Alt][..]),
    ] {
        bindings.push(direct(id, key, modifiers));
    }
    add_edit_bindings(&mut bindings, "right_bracket");
    bindings
}

fn vim_bindings() -> Vec<Binding> {
    use Modifier::{Alt, Ctrl, Shift};
    let mut bindings = Vec::new();
    for (id, key, modifiers) in [
        ("cursor.left", "h", &[][..]),
        ("cursor.down", "j", &[][..]),
        ("cursor.up", "k", &[][..]),
        ("cursor.right", "l", &[][..]),
        ("selection.left", "h", &[Shift][..]),
        ("selection.down", "j", &[Shift][..]),
        ("selection.up", "k", &[Shift][..]),
        ("selection.right", "l", &[Shift][..]),
        ("cursor.word.left", "b", &[Ctrl][..]),
        ("cursor.word.right", "w", &[Ctrl][..]),
        ("cursor.line.start", "0", &[Alt][..]),
        ("cursor.line.end", "4", &[Shift][..]),
        ("cursor.document.start", "0", &[Ctrl, Alt][..]),
        ("cursor.document.end", "4", &[Ctrl, Shift][..]),
    ] {
        bindings.push(direct(id, key, modifiers));
    }
    add_edit_bindings(&mut bindings, "slash");
    bindings
}

fn add_edit_bindings(bindings: &mut Vec<Binding>, end_key: &str) {
    use Modifier::Alt;
    for (id, key, modifiers) in [
        ("delete.to_line_start", "left_bracket", &[][..]),
        ("delete.to_line_end", end_key, &[][..]),
        ("delete.to_document_start", "left_bracket", &[Alt][..]),
        ("delete.to_document_end", end_key, &[Alt][..]),
        ("delete.current.line", "backspace", &[][..]),
        ("delete.all", "backspace", &[Alt][..]),
        ("edit.enter", "space", &[][..]),
        ("edit.line_below", "enter", &[][..]),
    ] {
        bindings.push(direct(id, key, modifiers));
    }
    for (id, key, modifiers) in [
        ("delete.character.before", "backspace", &[][..]),
        ("delete.character.after", "delete", &[][..]),
        ("delete.word.before", "backspace", &[Modifier::Ctrl][..]),
        ("delete.word.after", "delete", &[Modifier::Ctrl][..]),
    ] {
        let mut binding = direct(id, key, modifiers);
        binding.enabled = false;
        bindings.push(binding);
    }
}

/// IBM set-1 make code, bit 8 indicates an E0 prefix. Binding identity is physical.
pub fn scan_code(name: &str) -> Option<u16> {
    Some(match name {
        "escape" => 1,
        "1" => 2,
        "2" => 3,
        "3" => 4,
        "4" => 5,
        "5" => 6,
        "6" => 7,
        "7" => 8,
        "8" => 9,
        "9" => 10,
        "0" => 11,
        "minus" => 12,
        "equals" => 13,
        "backspace" => 14,
        "tab" => 15,
        "q" => 16,
        "w" => 17,
        "e" => 18,
        "r" => 19,
        "t" => 20,
        "y" => 21,
        "u" => 22,
        "i" => 23,
        "o" => 24,
        "p" => 25,
        "left_bracket" => 26,
        "right_bracket" => 27,
        "enter" => 28,
        "left_ctrl" => 29,
        "a" => 30,
        "s" => 31,
        "d" => 32,
        "f" => 33,
        "g" => 34,
        "h" => 35,
        "j" => 36,
        "k" => 37,
        "l" => 38,
        "semicolon" => 39,
        "quote" => 40,
        "backtick" => 41,
        "left_shift" => 42,
        "backslash" => 43,
        "z" => 44,
        "x" => 45,
        "c" => 46,
        "v" => 47,
        "b" => 48,
        "n" => 49,
        "m" => 50,
        "comma" => 51,
        "period" => 52,
        "slash" => 53,
        "right_shift" => 54,
        "left_alt" => 56,
        "space" => 57,
        "caps_lock" => 58,
        "f1" => 59,
        "f2" => 60,
        "f3" => 61,
        "f4" => 62,
        "f5" => 63,
        "f6" => 64,
        "f7" => 65,
        "f8" => 66,
        "f9" => 67,
        "f10" => 68,
        "f11" => 87,
        "f12" => 88,
        "right_ctrl" => 0x11d,
        "right_alt" => 0x138,
        "home" => 0x147,
        "up" => 0x148,
        "page_up" => 0x149,
        "left" => 0x14b,
        "right" => 0x14d,
        "end" => 0x14f,
        "down" => 0x150,
        "page_down" => 0x151,
        "insert" => 0x152,
        "delete" => 0x153,
        "left_win" => 0x15b,
        "right_win" => 0x15c,
        "mouse_middle" => 0x302,
        _ => {
            return name
                .strip_prefix("scan_")
                .and_then(|s| u16::from_str_radix(s, 16).ok())
                .filter(|v| *v > 0 && *v < 512);
        }
    })
}
pub fn key_name(code: u16) -> String {
    if let Some(name) = match code {
        0x302 => Some("mouse_middle"),
        _ => None,
    } {
        return name.into();
    }
    for n in [
        "escape",
        "1",
        "2",
        "3",
        "4",
        "5",
        "6",
        "7",
        "8",
        "9",
        "0",
        "minus",
        "equals",
        "backspace",
        "tab",
        "q",
        "w",
        "e",
        "r",
        "t",
        "y",
        "u",
        "i",
        "o",
        "p",
        "left_bracket",
        "right_bracket",
        "enter",
        "left_ctrl",
        "a",
        "s",
        "d",
        "f",
        "g",
        "h",
        "j",
        "k",
        "l",
        "semicolon",
        "quote",
        "backtick",
        "left_shift",
        "backslash",
        "z",
        "x",
        "c",
        "v",
        "b",
        "n",
        "m",
        "comma",
        "period",
        "slash",
        "right_shift",
        "left_alt",
        "space",
        "caps_lock",
        "right_ctrl",
        "right_alt",
        "home",
        "up",
        "page_up",
        "left",
        "right",
        "end",
        "down",
        "page_down",
        "insert",
        "delete",
        "left_win",
        "right_win",
        "f1",
        "f2",
        "f3",
        "f4",
        "f5",
        "f6",
        "f7",
        "f8",
        "f9",
        "f10",
        "f11",
        "f12",
    ] {
        if scan_code(n) == Some(code) {
            return n.into();
        }
    }
    format!("scan_{code:03x}")
}
pub fn modifier_for_scan(code: u16) -> Option<(u16, u16)> {
    Some(match code {
        29 => (1, 16),
        0x11d => (1, 32),
        42 => (2, 64),
        54 => (2, 128),
        56 => (4, 256),
        0x138 => (4, 512),
        0x15b => (8, 1024),
        0x15c => (8, 2048),
        _ => return None,
    })
}
