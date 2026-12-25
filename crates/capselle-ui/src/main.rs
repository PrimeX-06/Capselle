mod i18n;
mod name_input;
use capselle_engine::{
    Diagnostic, Severity, analyze,
    editing::{primary_binding, replace_recorded_chord},
};
use capselle_model::*;
use capselle_windows::{
    activate_mapping,
    protocol::{CaptureMode, Request, Status},
    request as agent_request, set_mapping_paused, system_accent_color,
};
use gpui::{
    Animation, AnimationExt, App, Bounds, Context, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, PathPromptOptions, Render, Role, SharedString, SpringAnimation, SpringConfig,
    SpringPlayback, Window, WindowBackgroundAppearance, WindowBounds, WindowControlArea,
    WindowOptions, deferred, div, linear_color_stop, linear_gradient, prelude::*, px, rgb, rgba,
    size,
};
use gpui_platform::application;
use name_input::NameInput;
use std::{path::PathBuf, time::Duration};

const LANGUAGES: [Language; 9] = [
    Language::En,
    Language::ZhCn,
    Language::ZhHk,
    Language::ZhTw,
    Language::Ja,
    Language::Es,
    Language::Fr,
    Language::De,
    Language::Ko,
];

fn language_label(language: Language, system: Language) -> &'static str {
    if language == system {
        match language {
            Language::Ja => "日本語（システム）",
            Language::Es => "Español (sistema)",
            Language::Fr => "Français (système)",
            Language::De => "Deutsch (System)",
            Language::Ko => "한국어 (시스템)",
            _ => language.text(
                "English (System)",
                "简体中文（系统）",
                "繁體中文（香港）（系統）",
                "繁體中文（台灣）（系統）",
            ),
        }
    } else {
        match language {
            Language::Ja => "日本語",
            Language::Es => "Español",
            Language::Fr => "Français",
            Language::De => "Deutsch",
            Language::Ko => "한국어",
            _ => language.text(
                "English",
                "简体中文",
                "繁體中文（香港）",
                "繁體中文（台灣）",
            ),
        }
    }
}

// Pane's smooth cubic Bezier (0.2, 0, 0, 1). Invert x before evaluating y.
fn pane_ease(progress: f32) -> f32 {
    let progress = progress.clamp(0., 1.);
    let mut lower = 0.0f32;
    let mut upper = 1.0f32;
    for _ in 0..12 {
        let t = (lower + upper) * 0.5;
        let x = 0.6f32 * (1.0f32 - t).powi(2) * t + t * t * t;
        if x < progress {
            lower = t;
        } else {
            upper = t;
        }
    }
    let t = (lower + upper) * 0.5;
    t * t * (3.0f32 - 2.0f32 * t)
}

fn tr(language: Language, source: &'static str) -> &'static str {
    i18n::text(language, source)
}

fn status_matches(left: &Option<Status>, right: &Option<Status>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => {
            left.running == right.running
                && left.paused == right.paused
                && left.elevated == right.elevated
                && left.profile == right.profile
                && left.last_error == right.last_error
                && left.hook_installs == right.hook_installs
                && left
                    .captured
                    .as_ref()
                    .map(|key| (key.scan_code, key.modifier_mask))
                    == right
                        .captured
                        .as_ref()
                        .map(|key| (key.scan_code, key.modifier_mask))
                && left.captured.as_ref().map(|key| (key.mode, key.caps))
                    == right.captured.as_ref().map(|key| (key.mode, key.caps))
                && left.capture_cancelled == right.capture_cancelled
        }
        (None, None) => true,
        _ => false,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Keys,
    Settings,
}
impl Page {
    fn index(self) -> usize {
        match self {
            Self::Home => 0,
            Self::Keys => 1,
            Self::Settings => 2,
        }
    }
    fn label(self, language: Language) -> &'static str {
        match self {
            Self::Home => tr(language, "主页"),
            Self::Keys => tr(language, "键位编辑"),
            Self::Settings => tr(language, "设置"),
        }
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Home => "\u{E80F}",
            Self::Keys => "\u{E765}",
            Self::Settings => "\u{E713}",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Cursor,
    Selection,
    Edit,
    Window,
    Custom,
}
impl Category {
    fn index(self) -> usize {
        match self {
            Self::Cursor => 0,
            Self::Selection => 1,
            Self::Edit => 2,
            Self::Window => 3,
            Self::Custom => 4,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            Self::Cursor => "cursor",
            Self::Selection => "selection",
            Self::Edit => "edit",
            Self::Window => "window",
            Self::Custom => "custom",
        }
    }
    fn label(self, language: Language) -> &'static str {
        match self {
            Self::Cursor => tr(language, "光标移动"),
            Self::Selection => tr(language, "文字选区"),
            Self::Edit => tr(language, "删除与编辑"),
            Self::Window => tr(language, "窗口操作"),
            Self::Custom => tr(language, "自定义映射"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Palette {
    dark: bool,
    window: u32,
    sidebar: u32,
    surface: u32,
    keycap_face: u32,
    keycap_edge: u32,
    surface_alt: u32,
    border: u32,
    text: u32,
    muted: u32,
    accent: u32,
    accent_text: u32,
    accent_ink: u32,
    accent_soft: u32,
    caps_signal_ink: u32,
    hover: u32,
    danger: u32,
    success: u32,
    switch_off: u32,
}
impl Palette {
    fn new(dark: bool, accent: u32) -> Self {
        // Prefer white on system accents that meet 4.5:1, including Windows blue.
        let linear = |shift: u32| {
            let c = ((accent >> shift) & 255) as f32 / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let luminance = 0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0);
        let accent_text = if 1.05 / (luminance + 0.05) < 4.5 {
            0x000000
        } else {
            0xFFFFFF
        };
        let ink = |shift: u32| {
            let component = (accent >> shift) & 255;
            let value = if dark {
                (component + 2 * 255) / 3
            } else {
                component * 2 / 3
            };
            value << shift
        };
        let accent_ink = ink(16) | ink(8) | ink(0);
        let accent_soft = rgba_from_rgb(accent, if dark { 0x2C } else { 0x19 });
        if dark {
            Self {
                dark: true,
                window: 0x201F1DFF,
                sidebar: 0x201F1DD8,
                surface: 0x2A2927FF,
                keycap_face: 0x383633,
                keycap_edge: 0x1A1918,
                surface_alt: 0xFFFFFF12,
                border: 0xFFFFFF1A,
                text: 0xF4F1EC,
                muted: 0xC5BFB6,
                accent,
                accent_text,
                accent_ink,
                accent_soft,
                caps_signal_ink: 0xE8C15B,
                hover: 0xFFFFFF10,
                danger: 0xFF929B,
                success: 0x79C9AE,
                switch_off: 0x4B4A47FF,
            }
        } else {
            Self {
                dark: false,
                window: 0xF5F5F8FF,
                sidebar: 0xF5F5F8C8,
                surface: 0xFFFFFFFF,
                keycap_face: 0xF3F2F9,
                keycap_edge: 0xD8D9E5,
                surface_alt: 0x2424330A,
                border: 0x2424331A,
                text: 0x242433,
                muted: 0x55576B,
                accent,
                accent_text,
                accent_ink,
                accent_soft,
                caps_signal_ink: 0x906400,
                hover: 0x2424330C,
                danger: 0xB3263A,
                success: 0x137357,
                switch_off: 0xAAACB8FF,
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum Confirmation {
    Rename(gpui::Entity<NameInput>),
    Delete,
    Close,
}

#[derive(Clone, Copy)]
enum ButtonTone {
    Normal,
    Primary,
    Selected,
    Destructive,
}

struct CapselleUi {
    root: PathBuf,
    profile: Profile,
    confirmation: Option<Confirmation>,
    history: EditHistory,
    settings: Settings,
    page: Page,
    category: Category,
    category_revision: u64,
    category_direction: f32,
    focus: FocusHandle,
    recording: Option<String>,
    capture_generation: u64,
    closing: bool,
    restarting_input: bool,
    input_notice: String,
    notice: String,
    material: WindowBackgroundAppearance,
    applied_material: WindowBackgroundAppearance,
    applied_window_style: Option<(String, bool)>,
    backdrop_supported: bool,
    system_dark: bool,
    system_accent: u32,
    system_language: Language,
    language: Language,
    agent: Option<Status>,
    diagnostics: Vec<Diagnostic>,
    page_revision: u64,
    profile_menu: bool,
    language_menu: Option<usize>,
    hovered: Option<SharedString>,
    actions: Vec<ActionInfo>,
    profile_menu_index: usize,
    profiles: Vec<Profile>,
}

impl CapselleUi {
    fn tr(&self, source: &'static str) -> &'static str {
        tr(self.language, source)
    }

    fn update_system_language(&mut self, language: Language) {
        self.system_language = language;
        if self.settings.language == Language::System {
            self.language = language;
            self.actions = localized_actions(language);
            self.language_menu = None;
        }
    }

    fn set_language(&mut self, language: Language) {
        self.settings.language = if language == self.system_language {
            Language::System
        } else {
            language
        };
        self.language = language;
        self.actions = localized_actions(self.language);
        self.language_menu = None;
        self.diagnostics = analyze(self.displayed_profile());
        self.save_settings();
    }

    fn set_hovered(&mut self, id: SharedString, hovered: bool, cx: &mut Context<Self>) {
        if hovered {
            if self.hovered.as_ref() != Some(&id) {
                self.hovered = Some(id);
                cx.notify();
            }
        } else if self.hovered.as_ref() == Some(&id) {
            self.hovered = None;
            cx.notify();
        }
    }

    fn is_hovered(&self, id: &str) -> bool {
        self.hovered.as_deref() == Some(id)
    }

    fn sync_rename_appearance(&self, cx: &mut Context<Self>) {
        if let Some(Confirmation::Rename(input)) = &self.confirmation {
            let palette = self.palette();
            let language = self.language;
            input.update(cx, |input, cx| input.sync_appearance(palette, language, cx));
        }
    }

    fn refresh_profile_menu(&mut self) {
        self.profiles = list_profiles(&self.root);
        self.profile_menu_index = self
            .profiles
            .iter()
            .position(|profile| profile.id == self.profile.id)
            .unwrap_or(0);
    }

    fn new(cx: &mut Context<Self>) -> Self {
        let root = config_dir();
        let settings = read_settings(&root).unwrap_or_default();
        let profile = read_profile(&root, &settings.active_profile)
            .unwrap_or_else(|_| preset("default").unwrap());
        let history = EditHistory::new(profile.clone());
        let diagnostics = analyze(&profile);
        let system_language = Language::System.resolved();
        let language = match settings.language {
            Language::System => system_language,
            fixed => fixed,
        };
        let material = material_from_setting(&settings.material);
        let page = if std::env::args().any(|arg| arg == "--cheatsheet") {
            Page::Keys
        } else {
            Page::Home
        };
        let profiles = list_profiles(&root);
        let agent = read_agent_status().ok();
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(2)).await;
                let (dark, accent, language, result) = cx
                    .background_executor()
                    .spawn(async {
                        (
                            system_prefers_dark(),
                            system_accent_color(),
                            Language::System.resolved(),
                            read_agent_status(),
                        )
                    })
                    .await;
                if this
                    .update(cx, |view, cx| {
                        let mut changed = false;
                        if view.system_dark != dark {
                            view.system_dark = dark;
                            changed = true;
                        }
                        if view.system_accent != accent {
                            view.system_accent = accent;
                            changed = true;
                        }
                        if view.system_language != language {
                            view.update_system_language(language);
                            changed = true;
                        }
                        let agent = result.ok();
                        if !status_matches(&view.agent, &agent) {
                            view.agent = agent;
                            changed = true;
                        }
                        if changed {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        Self {
            root,
            profile,
            confirmation: None,
            history,
            settings,
            page,
            category: Category::Cursor,
            category_revision: 0,
            category_direction: 0.,
            focus: cx.focus_handle(),
            recording: None,
            capture_generation: 0,
            closing: false,
            restarting_input: false,
            input_notice: String::new(),
            notice: String::new(),
            material,
            applied_material: material,
            applied_window_style: None,
            backdrop_supported: true,
            system_dark: system_prefers_dark(),
            system_accent: system_accent_color(),
            language,
            agent,
            diagnostics,
            system_language,
            page_revision: 0,
            profile_menu: false,
            language_menu: None,
            hovered: None,
            actions: localized_actions(language),
            profile_menu_index: 0,
            profiles,
        }
    }

    fn dark_theme(&self) -> bool {
        match self.settings.theme.as_str() {
            "light" => false,
            "dark" => true,
            _ => self.system_dark,
        }
    }
    fn palette(&self) -> Palette {
        Palette::new(self.dark_theme(), self.system_accent)
    }
    fn spring(&self) -> SpringAnimation {
        SpringAnimation::new(SpringConfig::new(620., 45., 1.))
            .with_epsilon(0.003)
            .playback(
                if self.settings.reduce_motion || !self.settings.animations {
                    SpringPlayback::Completed
                } else {
                    SpringPlayback::Running
                },
            )
    }
    fn focus_spring(&self) -> SpringAnimation {
        SpringAnimation::new(SpringConfig::new(340., 33., 1.))
            .with_epsilon(0.0025)
            .playback(
                if self.settings.reduce_motion || !self.settings.animations {
                    SpringPlayback::Completed
                } else {
                    SpringPlayback::Running
                },
            )
    }
    fn displayed_profile(&self) -> &Profile {
        &self.history.current
    }

    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            self.page_revision += 1;
            self.profile_menu = false;
            self.language_menu = None;
            self.cancel_recording();
            cx.notify();
        }
    }

    fn set_category(&mut self, category: Category, window: &mut Window, cx: &mut Context<Self>) {
        if self.category == category {
            return;
        }
        self.category_direction = if category.index() >= self.category.index() {
            1.
        } else {
            -1.
        };
        self.category = category;
        self.category_revision += 1;
        self.focus.focus(window, cx);
        self.cancel_recording();
        cx.notify();
    }

    fn save_settings(&mut self) {
        self.settings.active_profile = self.profile.id.clone();
        if let Err(error) = save_settings(&self.root, &self.settings) {
            self.notice = format!("{}：{error}", self.tr("保存设置失败"));
        } else {
            self.notice.clear();
        }
    }

    fn dirty(&self) -> bool {
        self.history.current != self.profile
    }

    fn stage(&mut self, candidate: Profile) {
        self.history.stage(candidate);
        self.diagnostics = analyze(self.displayed_profile());
        self.notice.clear();
    }

    fn discard(&mut self) {
        self.cancel_recording();
        self.history = EditHistory::new(self.profile.clone());
        self.diagnostics = analyze(&self.profile);
        self.notice.clear();
    }

    fn activate_profile(&mut self, profile: Profile) -> Result<()> {
        self.validate_profile(&profile)?;
        self.select_validated(profile)
    }

    fn validate_profile(&self, profile: &Profile) -> Result<()> {
        if analyze(profile)
            .iter()
            .any(|item| item.severity == Severity::Error)
        {
            return Err(self.tr("方案存在冲突，请先修复标红的按键").into());
        }
        Ok(())
    }

    fn select_validated(&mut self, profile: Profile) -> Result<()> {
        if self.settings.active_profile != profile.id {
            let mut settings = self.settings.clone();
            settings.active_profile = profile.id.clone();
            save_settings(&self.root, &settings)?;
            self.settings = settings;
        }
        self.profile = profile;
        self.discard();
        self.profiles = list_profiles(&self.root);
        Ok(())
    }

    fn save(&mut self) {
        self.cancel_recording();
        if !self.dirty() {
            return;
        }
        let mut candidate = self
            .profile
            .edit(|profile| *profile = self.history.current.clone());
        if candidate.id != self.profile.id {
            candidate.name = unique_name(&candidate.name, &self.profiles, self.language);
        }
        let result = self.persist_profile(candidate);
        self.notice = match result {
            Ok(()) => self.tr("方案已保存").into(),
            Err(error) => format!("{}：{error}", self.tr("保存失败")),
        };
    }

    fn persist_profile(&mut self, profile: Profile) -> Result<()> {
        self.validate_profile(&profile)?;
        let created = profile.id != self.profile.id;
        if !created && read_profile(&self.root, &profile.id)? != self.profile {
            return Err(self.tr("磁盘上的方案已更改，请重新载入后再编辑").into());
        }
        let id = profile.id.clone();
        save_profile(&self.root, &profile)?;
        if let Err(error) = self.select_validated(profile) {
            if created {
                delete_profile(&self.root, &id)?;
            }
            return Err(error);
        }
        Ok(())
    }

    fn choose_profile(&mut self, id: &str) {
        self.profile_menu = false;
        if self.dirty() {
            self.notice = self.tr("请先保存或放弃当前修改").into();
            return;
        }
        self.cancel_recording();
        if let Err(error) = read_profile(&self.root, id).and_then(|p| self.activate_profile(p)) {
            self.notice = format!("{}：{error}", self.tr("切换方案失败"));
        }
    }

    fn begin_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.profile.kind != ProfileKind::Custom || self.dirty() {
            return;
        }
        self.cancel_recording();
        self.profile_menu = false;
        let input =
            cx.new(|cx| NameInput::new(&self.profile.name, self.palette(), self.language, cx));
        input.read(cx).focus.clone().focus(window, cx);
        self.confirmation = Some(Confirmation::Rename(input));
    }

    fn rename_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Confirmation::Rename(input)) = self.confirmation.clone() else {
            return;
        };
        if input.read(cx).composing() || self.dirty() || self.profile.kind != ProfileKind::Custom {
            return;
        }
        let name = input.read(cx).text.trim().to_owned();
        let profiles = list_profiles(&self.root);
        let result = if name.is_empty() {
            Err(self.tr("请输入方案名称").to_owned())
        } else if name == self.profile.name {
            Ok(())
        } else if profiles.iter().any(|other| {
            other.id != self.profile.id
                && (other.name == name
                    || profile_display_name(other, &profiles, self.language) == name)
        }) {
            Err(self.tr("已有同名方案，请换一个名称").to_owned())
        } else {
            let mut profile = self.profile.clone();
            profile.name = name;
            self.persist_profile(profile)
        };
        match result {
            Ok(()) => {
                self.confirmation = None;
                self.focus.focus(window, cx);
            }
            Err(error) => input.update(cx, |field, cx| {
                field.error = error;
                field.focus.focus(window, cx);
                cx.notify();
            }),
        }
        cx.notify();
    }

    fn delete_current(&mut self) {
        self.confirmation = None;
        if self.profile.kind != ProfileKind::Custom || self.dirty() {
            return;
        }
        let previous = self.profile.clone();
        let fallback = previous
            .based_on
            .as_deref()
            .and_then(|id| preset(id).ok())
            .unwrap_or_else(|| preset("default").unwrap());
        if let Err(error) = self.activate_profile(fallback) {
            self.notice = format!("{}：{error}", self.tr("切换至预设失败"));
            return;
        }
        if let Err(error) = delete_profile(&self.root, &previous.id) {
            let _ = self.activate_profile(previous);
            self.notice = format!("{}：{error}", self.tr("删除失败"));
        } else {
            self.profiles.retain(|profile| profile.id != previous.id);
            self.notice = self.tr("已删除自定义方案").into();
        }
    }

    fn update_agent(&mut self, request: Request) {
        match agent_request(&request) {
            Ok(response) => {
                self.notice = if response.ok {
                    String::new()
                } else {
                    response.message
                };
                if response.status.is_some() {
                    self.agent = response.status;
                }
            }
            Err(error) => {
                self.notice = format!("{}：{error}", self.tr("后台未连接"));
            }
        }
    }
    fn restart_input(&mut self, cx: &mut Context<Self>) {
        if self.restarting_input {
            return;
        }
        self.restarting_input = true;
        self.input_notice = self.tr("正在重启输入服务").into();
        let installs = self.agent.as_ref().map_or(0, |status| status.hook_installs);
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async { agent_request(&Request::RestartHook) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.restarting_input = false;
                view.input_notice = match result {
                    Ok(response) => {
                        let recovered = response.ok
                            && response.status.as_ref().is_some_and(|status| {
                                status.running && !status.paused && status.hook_installs > installs
                            });
                        if let Some(status) = response.status {
                            view.agent = Some(status);
                        }
                        if recovered {
                            view.tr("输入服务已重启，键位映射已恢复").into()
                        } else if response.ok {
                            view.tr("输入服务未确认恢复，请退出并重新打开 Capselle")
                                .into()
                        } else {
                            format!("{}：{}", view.tr("重启输入服务失败"), response.message)
                        }
                    }
                    Err(error) => format!("{}：{error}", view.tr("重启输入服务失败")),
                };
                cx.notify();
            });
        })
        .detach();
    }
    fn retry_agent(&mut self, cx: &mut Context<Self>) {
        self.notice = self.tr("正在恢复键位映射").into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async { activate_mapping() })
                .await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(status) => {
                        view.agent = Some(status);
                        view.notice.clear();
                    }
                    Err(error) => {
                        view.agent = None;
                        view.notice = format!("{}：{error}", view.tr("键位映射恢复失败"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn close_window(&mut self, cx: &mut Context<Self>) -> bool {
        if capselle_windows::settings_exit_requested() {
            cx.quit();
            return true;
        }
        if self.closing {
            return true;
        }
        if self.dirty() {
            self.cancel_recording();
            self.profile_menu = false;
            self.confirmation = Some(Confirmation::Close);
            cx.notify();
            return false;
        }
        self.closing = true;
        self.capture_generation += 1;
        let end_capture = self.recording.take().is_some();
        if !self.settings.close_to_tray || end_capture {
            if let Ok(executable) = std::env::current_exe() {
                let mut command = std::process::Command::new(executable);
                if end_capture {
                    command.arg("--end-capture");
                }
                if !self.settings.close_to_tray {
                    command.arg("--shutdown-agent");
                }
                let _ = command
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn();
            }
        }
        cx.quit();
        true
    }

    fn clear_binding(&mut self, id: &str, cx: &mut Context<Self>) {
        self.cancel_recording();
        let mut candidate = self.displayed_profile().clone();
        if let Some(binding) = candidate.binding_mut(id) {
            if matches!(&binding.action, Action::Builtin { id } if matches!(id.as_str(), "window.move" | "window.resize" | "window.opacity_up" | "window.opacity_down"))
            {
                self.finish_window_prefix_recording(id, 0, false, cx);
                return;
            }
            binding.enabled = false;
            self.stage(candidate);
            cx.notify();
        }
    }

    fn add_custom_mapping(&mut self, cx: &mut Context<Self>) {
        let mut candidate = self.displayed_profile().clone();
        self.cancel_recording();
        let action = Action::SendKeys {
            chords: vec![],
            repeat: 1,
        };
        let id = candidate.allocate_binding_id("caps", &action);
        let Some(layer) = candidate.layers.iter_mut().find(|layer| layer.id == "caps") else {
            return;
        };
        layer.bindings.push(Binding {
            id,
            trigger: vec![],
            action,
            enabled: false,
        });
        self.stage(candidate);
        cx.notify();
    }

    fn remove_custom_mapping(&mut self, id: &str, cx: &mut Context<Self>) {
        self.cancel_recording();
        let mut candidate = self.displayed_profile().clone();
        if let Some(layer) = candidate.layers.iter_mut().find(|layer| layer.id == "caps") {
            layer.bindings.retain(|binding| binding.id != id);
        }
        self.stage(candidate);
        cx.notify();
    }

    fn cancel_recording(&mut self) {
        self.capture_generation += 1;
        if self.recording.take().is_some() {
            let _ = agent_request(&Request::EndCapture);
        }
    }

    fn start_recording(&mut self, id: String, cx: &mut Context<Self>) {
        let capture_binding = if id == "caps-key" {
            "caps-key"
        } else {
            "draft-key"
        }
        .to_string();
        self.begin_recording(id, capture_binding, CaptureMode::Key, cx);
    }

    fn start_window_prefix_recording(&mut self, id: String, cx: &mut Context<Self>) {
        self.begin_recording(
            format!("window-prefix:{id}"),
            format!("window-prefix:{id}"),
            CaptureMode::WindowPrefix,
            cx,
        );
    }

    fn begin_recording(
        &mut self,
        id: String,
        capture_binding: String,
        mode: CaptureMode,
        cx: &mut Context<Self>,
    ) {
        self.cancel_recording();
        match agent_request(&Request::BeginCapture {
            binding: capture_binding.clone(),
            mode,
        }) {
            Ok(response) if response.ok => {
                self.recording = Some(id.clone());
                self.notice.clear();
            }
            Ok(response) => {
                self.notice = response.message;
                cx.notify();
                return;
            }
            Err(_) => {
                self.notice = self.tr("映射后台暂不可用，请恢复连接后再录制按键").into();
                cx.notify();
                return;
            }
        }
        let generation = self.capture_generation;
        let recording_id = id.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            // A recorder is bounded even if the Agent disconnects or stops responding.
            for _ in 0..600 {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                if !this
                    .update(cx, |view, _| {
                        view.capture_generation == generation && view.recording.is_some()
                    })
                    .unwrap_or(false)
                {
                    break;
                }
                let status = cx
                    .background_executor()
                    .spawn(async {
                        agent_request(&Request::Status)
                            .ok()
                            .and_then(|response| response.status)
                    })
                    .await;
                if let Some(status) = status {
                    if let Some(captured) = status.captured {
                        let _ = this.update(cx, |view, cx| {
                            if view.capture_generation != generation
                                || view.recording.as_deref() != Some(recording_id.as_str())
                            {
                                return;
                            }
                            let _ = agent_request(&Request::EndCapture);
                            if captured.mode == CaptureMode::WindowPrefix {
                                if let Some(binding_id) =
                                    recording_id.strip_prefix("window-prefix:")
                                {
                                    view.finish_window_prefix_recording(
                                        binding_id,
                                        captured.modifier_mask,
                                        captured.caps,
                                        cx,
                                    );
                                }
                            } else {
                                view.finish_recording(
                                    &recording_id,
                                    key_name(captured.scan_code),
                                    captured.modifier_mask,
                                    cx,
                                );
                            }
                        });
                        return;
                    }
                    if status.capture_cancelled {
                        if recording_id.starts_with("window-prefix:") {
                            let _ = this.update(cx, |view, cx| {
                                if view.capture_generation == generation {
                                    view.notice = view
                                        .tr("窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps")
                                        .into();
                                    view.cancel_recording();
                                    cx.notify();
                                }
                            });
                            return;
                        }
                        break;
                    }
                } else {
                    break;
                }
            }
            let _ = this.update(cx, |view, cx| {
                if view.capture_generation == generation {
                    view.cancel_recording();
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn finish_recording(&mut self, id: &str, key: String, mask: u16, cx: &mut Context<Self>) {
        let mut modifiers = Vec::new();
        for (generic, left, right, left_value, right_value, any) in [
            (
                1,
                16,
                32,
                Modifier::LeftCtrl,
                Modifier::RightCtrl,
                Modifier::Ctrl,
            ),
            (
                2,
                64,
                128,
                Modifier::LeftShift,
                Modifier::RightShift,
                Modifier::Shift,
            ),
            (4, 256, 512, Modifier::Alt, Modifier::Alt, Modifier::Alt),
            (
                8,
                1024,
                2048,
                Modifier::LeftWin,
                Modifier::RightWin,
                Modifier::Win,
            ),
        ] {
            if generic == 4 {
                if mask & (left | right | generic) != 0 {
                    modifiers.push(Modifier::Alt);
                }
                continue;
            }
            if mask & left != 0 {
                modifiers.push(left_value);
            }
            if mask & right != 0 {
                modifiers.push(right_value);
            }
            if mask & (left | right) == 0 && mask & generic != 0 {
                modifiers.push(any);
            }
        }
        self.recording = None;
        if let Some(binding_id) = id.strip_prefix("output:") {
            let mut candidate = self.displayed_profile().clone();
            if let Some(binding) = candidate.binding_mut(binding_id) {
                if let Action::SendKeys { chords, .. } = &mut binding.action {
                    if chords.is_empty() {
                        chords.push(Chord::new(key, &modifiers));
                    } else {
                        chords[0] = Chord::new(key, &modifiers);
                    }
                    binding.enabled = !binding.trigger.is_empty() && !chords.is_empty();
                }
            }
            self.stage(candidate);
        } else {
            match replace_recorded_chord(self.displayed_profile(), id, Chord::new(key, &modifiers))
            {
                Ok(mut candidate) => {
                    if let Some(binding) = candidate.binding_mut(id)
                        && let Action::SendKeys { chords, .. } = &binding.action
                    {
                        binding.enabled = !binding.trigger.is_empty() && !chords.is_empty();
                    }
                    self.stage(candidate)
                }
                Err(error) => self.notice = error,
            }
        }
        cx.notify();
    }

    fn history_action(&mut self, undo: bool, cx: &mut Context<Self>) {
        self.cancel_recording();
        if undo {
            self.history.undo();
        } else {
            self.history.redo();
        }
        self.diagnostics = analyze(self.displayed_profile());
        self.notice.clear();
        cx.notify();
    }

    fn keyboard(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // The native recorder owns shortcuts including Ctrl+S and modified Esc.
        if self.recording.is_some() {
            return;
        }
        if let Some(Confirmation::Rename(input)) = &self.confirmation {
            if input.read(cx).composing() {
                if matches!(event.keystroke.key.as_str(), "enter" | "escape" | "tab") {
                    cx.stop_propagation();
                }
                return;
            }
            if event.keystroke.key == "enter" {
                self.rename_current(window, cx);
                cx.stop_propagation();
                return;
            }
        }
        if event.keystroke.key == "escape" {
            self.focus.focus(window, cx);
            self.confirmation = None;
            self.profile_menu = false;
            self.language_menu = None;
            self.cancel_recording();
            cx.notify();
        } else if event.keystroke.key == "tab" {
            self.profile_menu = false;
            self.language_menu = None;
            if event.keystroke.modifiers.shift {
                window.focus_prev(cx);
            } else {
                window.focus_next(cx);
            }
            cx.stop_propagation();
            cx.notify();
        } else if self.confirmation.is_some() {
            return;
        } else if event.keystroke.modifiers.control && event.keystroke.key == "s" {
            self.save();
            cx.notify();
            cx.stop_propagation();
        } else if let Some(index) = self.language_menu {
            match event.keystroke.key.as_str() {
                "up" => self.language_menu = Some(index.saturating_sub(1)),
                "down" => self.language_menu = Some((index + 1).min(LANGUAGES.len() - 1)),
                "enter" | "space" => self.set_language(LANGUAGES[index]),
                _ => return,
            }
            cx.stop_propagation();
            cx.notify();
        } else if self.profile_menu {
            match event.keystroke.key.as_str() {
                "up" => self.profile_menu_index = self.profile_menu_index.saturating_sub(1),
                "down" => {
                    self.profile_menu_index =
                        (self.profile_menu_index + 1).min(self.profiles.len().saturating_sub(1))
                }
                "enter" => {
                    if let Some(profile) = self.profiles.get(self.profile_menu_index) {
                        self.choose_profile(&profile.id.clone());
                    }
                }
                _ => return,
            }
            cx.stop_propagation();
            cx.notify();
        } else if event.keystroke.modifiers.control
            && event.keystroke.key == "z"
            && self.page == Page::Keys
        {
            self.history_action(!event.keystroke.modifiers.shift, cx);
        }
    }

    fn import_profile(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.tr("导入 Capselle 方案").into()),
        });
        cx.spawn(async move |this, cx| {
            let imported = match receiver.await {
                Ok(Ok(Some(paths))) => paths
                    .first()
                    .cloned()
                    .map(|path| std::fs::read_to_string(path).map_err(|error| error.to_string())),
                Ok(Ok(None)) => None,
                Ok(Err(error)) => Some(Err(error.to_string())),
                Err(error) => Some(Err(error.to_string())),
            };
            if let Some(result) = imported {
                let _ = this.update(cx, move |view, cx| {
                    match result.and_then(|text| import_toml(&text, view.language)) {
                        Ok(mut profile) => {
                            if view.dirty() {
                                view.notice = view.tr("请先保存或放弃当前修改").into();
                            } else {
                                profile.name =
                                    unique_name(&profile.name, &view.profiles, view.language);
                                if let Err(error) = view.persist_profile(profile) {
                                    view.notice = format!("{}：{error}", view.tr("导入失败"));
                                }
                            }
                            cx.notify();
                        }
                        Err(error) => {
                            view.notice = format!("{}：{error}", view.tr("导入失败"));
                            cx.notify();
                        }
                    }
                });
            }
        })
        .detach();
    }

    fn finish_window_prefix_recording(
        &mut self,
        id: &str,
        mask: u16,
        caps: bool,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.displayed_profile().clone();
        let Some(mut binding) = candidate
            .layers
            .iter()
            .flat_map(|layer| &layer.bindings)
            .find(|binding| binding.id == id)
            .cloned()
        else {
            self.recording = None;
            return;
        };
        let inputs: &[(&str, &str)] = match &binding.action {
            Action::Builtin { id } if id == "window.move" => &[("window.move", "mouse_left")],
            Action::Builtin { id } if id == "window.resize" => &[("window.resize", "mouse_right")],
            Action::Builtin { id } if id == "window.opacity_up" || id == "window.opacity_down" => {
                &[
                    ("window.opacity_up", "wheel_up"),
                    ("window.opacity_down", "wheel_down"),
                ]
            }
            _ => {
                self.recording = None;
                return;
            }
        };
        let modifiers = [
            (1, Modifier::Ctrl),
            (2, Modifier::Shift),
            (4, Modifier::Alt),
            (8, Modifier::Win),
        ]
        .into_iter()
        .filter_map(|(bit, modifier)| (mask & bit != 0).then_some(modifier))
        .collect::<Vec<_>>();
        let enabled = caps || !modifiers.is_empty();
        let layer_id = if caps { "caps" } else { "base" };
        for layer in &mut candidate.layers {
            layer.bindings.retain(|existing| {
                existing.id != id && !(inputs.len() == 2 && matches!(layer.id.as_str(), "base" | "caps")
                    && matches!(&existing.action, Action::Builtin { id } if id == "window.opacity_up" || id == "window.opacity_down"))
            });
        }
        let Some(layer) = candidate
            .layers
            .iter_mut()
            .find(|layer| layer.id == layer_id)
        else {
            self.recording = None;
            return;
        };
        for &(action, button) in inputs {
            binding.action = Action::builtin(action);
            binding.id = format!("{layer_id}.{action}");
            binding.trigger = vec![Chord::new(button, &modifiers)];
            binding.enabled = enabled;
            layer.bindings.push(binding.clone());
        }
        self.recording = None;
        self.stage(candidate);
        cx.notify();
    }

    fn export_profile(&mut self, cx: &mut Context<Self>) {
        let (name, text) = match export_toml(&self.profile, &self.profiles, self.language) {
            Ok(export) => export,
            Err(error) => {
                self.notice = format!("{}：{error}", self.tr("导出失败"));
                cx.notify();
                return;
            }
        };
        let root = self.root.clone();
        let receiver = cx.prompt_for_new_path(&root, Some(&name));
        cx.spawn(async move |this, cx| {
            let result = match receiver.await {
                Ok(Ok(Some(path))) => std::fs::write(path, text)
                    .map_err(|error| error.to_string())
                    .map(|_| ()),
                Ok(Ok(None)) => return,
                Ok(Err(error)) => Err(error.to_string()),
                Err(error) => Err(error.to_string()),
            };
            let _ = this.update(cx, move |view, cx| {
                view.notice = result
                    .map(|_| view.tr("方案已导出").into())
                    .unwrap_or_else(|error| format!("{}：{error}", view.tr("导出失败")));
                cx.notify();
            });
        })
        .detach();
    }

    fn button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        tone: ButtonTone,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + Copy + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.button_with_tab_stop(
            id,
            label.into(),
            tone,
            action,
            self.confirmation.is_none(),
            cx,
        )
    }

    fn dialog_button(
        &self,
        id: &'static str,
        label: impl Into<SharedString>,
        tone: ButtonTone,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + Copy + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.button_with_tab_stop(id, label.into(), tone, action, true, cx)
    }

    fn button_with_tab_stop(
        &self,
        id: &'static str,
        label: SharedString,
        tone: ButtonTone,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + Copy + 'static,
        tab_stop: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let p = self.palette();
        let hover_id: SharedString = id.into();
        let hovered = self.is_hovered(id);
        let (background, foreground) = match tone {
            ButtonTone::Primary => (rgb(p.accent), p.accent_text),
            ButtonTone::Selected => (rgba(p.accent_soft), p.accent_ink),
            ButtonTone::Normal => (rgba(p.surface_alt), p.text),
            ButtonTone::Destructive => (rgba(p.surface_alt), p.danger),
        };
        let base_bg = rgba(match tone {
            ButtonTone::Primary => rgba_from_rgb(p.accent, 255),
            ButtonTone::Selected => p.accent_soft,
            ButtonTone::Normal | ButtonTone::Destructive => p.surface_alt,
        });
        let hover_bg = match tone {
            ButtonTone::Primary => blend(
                rgba_from_rgb(p.accent, 255),
                rgba_from_rgb(p.accent_ink, 255),
                0.12,
            ),
            ButtonTone::Selected => rgba(p.accent_soft),
            ButtonTone::Normal | ButtonTone::Destructive => rgba(p.hover),
        };
        let base_border = rgba(p.border);
        let hover_border = match tone {
            ButtonTone::Primary | ButtonTone::Selected => rgb(p.accent),
            ButtonTone::Normal | ButtonTone::Destructive => rgba(p.border),
        };
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .focusable()
            .tab_stop(tab_stop)
            .px_3()
            .h(px(32.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .border_1()
            .border_color(rgba(p.border))
            .text_sm()
            .flex_shrink_0()
            .bg(background)
            .text_color(rgb(foreground))
            .when(matches!(tone, ButtonTone::Primary), |s| {
                s.shadow(elevated_shadow(p))
            })
            .cursor_pointer()
            .active(move |s| match tone {
                ButtonTone::Primary => s
                    .bg(blend(
                        rgba_from_rgb(p.accent, 255),
                        rgba_from_rgb(p.accent_ink, 255),
                        0.2,
                    ))
                    .shadow_none(),
                _ => s
                    .bg(rgba(p.accent_soft))
                    .border_color(rgb(p.accent_ink))
                    .shadow_none(),
            })
            .focus_visible(move |s| {
                let s = s.shadow(focus_ring(p));
                if matches!(tone, ButtonTone::Primary) {
                    s.border_color(rgb(p.accent_text))
                } else {
                    s.border_color(rgb(p.accent))
                }
            })
            .on_hover(cx.listener(move |view, hovered, _, cx| {
                view.set_hovered(hover_id.clone(), *hovered, cx);
            }))
            .on_click(cx.listener(move |view, _, window, cx| {
                view.focus.focus(window, cx);
                action(view, window, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    view.focus.focus(window, cx);
                    action(view, window, cx);
                    cx.notify();
                    cx.stop_propagation();
                }
            }))
            .with_spring(
                format!("{id}-hover"),
                self.focus_spring()
                    .to(if hovered { 1.0f32 } else { 0.0f32 }),
                move |s, progress| {
                    s.bg(mix(base_bg, hover_bg, progress)).border_color(mix(
                        base_border,
                        hover_border,
                        progress,
                    ))
                },
            )
            .child(label)
    }

    fn switch_row<F>(
        &self,
        id: &'static str,
        label: &'static str,
        on: bool,
        action: F,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<F>
    where
        F: Fn(&mut Self, &mut Context<Self>) + Copy + 'static,
    {
        let p = self.palette();
        let hover_id: SharedString = id.into();
        let hovered = self.is_hovered(id);
        div()
            .id(id)
            .role(Role::Switch)
            .aria_label(label)
            .aria_toggled(if on {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .focusable()
            .tab_stop(self.confirmation.is_none())
            .w_full()
            .min_h(px(52.))
            .py_2()
            .px_4()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .cursor_pointer()
            .focus_visible(move |s| s.bg(rgba(p.accent_soft)))
            .on_hover(cx.listener(move |view, hovered, _, cx| {
                view.set_hovered(hover_id.clone(), *hovered, cx);
            }))
            .on_click(cx.listener(move |view, _, _, cx| {
                action(view, cx);
                cx.notify();
            }))
            .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    action(view, cx);
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .with_spring(
                format!("{id}-hover"),
                self.focus_spring()
                    .to(if hovered { 1.0f32 } else { 0.0f32 }),
                move |s, progress| s.bg(blend(0, p.hover, progress)),
            )
            .child(div().flex_1().min_w(px(0.)).text_sm().child(label))
            .child(
                div()
                    .id(format!("{id}-track"))
                    .relative()
                    .w(px(40.))
                    .h(px(20.))
                    .flex_shrink_0()
                    .rounded_full()
                    .border_1()
                    .border_color(rgba(if p.dark { 0xFFFFFF1A } else { 0x2424331F }))
                    .child(
                        div()
                            .id(format!("{id}-thumb"))
                            .absolute()
                            .top(px(3.))
                            .size(px(14.))
                            .rounded_full()
                            .bg(rgb(0xFFFFFF))
                            .shadow(elevated_shadow(p))
                            .with_spring(
                                format!("{id}-thumb-position"),
                                self.spring().to(if on { 1.0f32 } else { 0.0f32 }),
                                |s, progress| {
                                    // Stretch around the moving center, returning to a circle at rest.
                                    let t = progress.clamp(0., 1.);
                                    let stretch = 16. * t * (1. - t);
                                    s.left(px(3. + 20. * t - stretch / 2.)).w(px(14. + stretch))
                                },
                            ),
                    )
                    .with_spring(
                        format!("{id}-track-color"),
                        self.spring().to(if on { 1.0f32 } else { 0.0f32 }),
                        move |s, t| s.bg(blend(p.switch_off, (p.accent << 8) | 0xFF, t)),
                    ),
            )
    }

    fn segmented(
        &self,
        id: &'static str,
        choices: &'static [(&'static str, &'static str)],
        value: &str,
        enabled: bool,
        action: fn(&mut Self, &str, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = self.palette();
        let target = choices
            .iter()
            .position(|&(key, _)| key == value)
            .unwrap_or(0);
        let bounds = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let measured = bounds.clone();
        let group = div()
            .on_children_prepainted(move |children, _, _| {
                *measured.borrow_mut() = children;
            })
            .id(id)
            .relative()
            .flex()
            .flex_shrink_0()
            .p(px(3.))
            .h(px(34.))
            .rounded(px(8.))
            .bg(rgba(p.surface_alt))
            .shadow(vec![
                gpui::BoxShadow::new(
                    px(0.),
                    px(1.),
                    rgba(if p.dark { 0x00000059 } else { 0x24243312 }).into(),
                )
                .blur_radius(px(1.))
                .inset(),
            ]);
        let mut options = Vec::with_capacity(choices.len());
        for (index, &(key, label)) in choices.iter().enumerate() {
            let option_id = format!("{id}-{key}");
            let hover_id: SharedString = option_id.clone().into();
            let hovered = self.is_hovered(&option_id);
            let button = div()
                .id(option_id)
                .role(Role::RadioButton)
                .aria_label(tr(self.language, label))
                .aria_selected(key == value)
                .tab_stop(enabled && self.confirmation.is_none())
                .h(px(28.))
                .px_3()
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .when(index == 0, |style| style.rounded_l(px(6.)))
                .when(index + 1 == choices.len(), |style| style.rounded_r(px(6.)))
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .when(enabled, |s| {
                    s.focusable()
                        .focus_visible(move |style| style.shadow(focus_ring(p)))
                        .cursor_pointer()
                        .on_hover(cx.listener(move |view, hovered, _, cx| {
                            view.set_hovered(hover_id.clone(), *hovered, cx);
                        }))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            action(view, key, cx);
                            cx.notify();
                        }))
                        .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                action(view, key, cx);
                                cx.stop_propagation();
                                cx.notify();
                            }
                        }))
                });
            options.push((button, tr(self.language, label), hovered));
        }
        group.with_spring(
            format!("{id}-position"),
            self.focus_spring().to(target as f32),
            move |group, position| {
                let position = position.clamp(0., (choices.len() - 1) as f32);
                let background = gpui::canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        let children = bounds.borrow();
                        // The absolute canvas is first. Interpolate the measured buttons
                        // so translated labels keep their natural widths.
                        let buttons = &children[1..];
                        let mut track = buttons[0];
                        track.size.width = buttons[buttons.len() - 1].right() - track.left();
                        window.paint_quad(gpui::fill(track, rgba(p.surface)).corner_radii(px(6.)));
                        let from = buttons[position.floor() as usize];
                        let to = buttons[position.ceil() as usize];
                        let t = position.fract();
                        let mut slider = from;
                        slider.origin.x += (to.origin.x - from.origin.x) * t;
                        slider.size.width += (to.size.width - from.size.width) * t;
                        window.paint_quad(gpui::fill(slider, rgb(p.accent)).corner_radii(px(6.)));
                    },
                )
                .absolute()
                .inset_0();
                group
                    .child(background)
                    .children(options.into_iter().enumerate().map(
                        move |(index, (button, label, hovered))| {
                            let distance = (position - index as f32).abs();
                            let normal = if hovered { p.text } else { p.muted };
                            button
                                .text_color(blend(
                                    rgba_from_rgb(normal, 255),
                                    rgba_from_rgb(p.accent_text, 255),
                                    (1. - distance).clamp(0., 1.),
                                ))
                                .child(label)
                        },
                    ))
            },
        )
    }

    fn language_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let current = LANGUAGES
            .iter()
            .position(|language| *language == self.language)
            .unwrap_or(0);
        let expanded = self.language_menu.is_some();
        let menu_height = 40. + 34. * LANGUAGES.len() as f32 + 10.;
        let button_hover_id: SharedString = "language-picker-button".into();
        let button_hovered = self.is_hovered("language-picker-button");
        let mut menu = div().p_1().flex().flex_col();
        for (index, &language) in LANGUAGES.iter().enumerate() {
            let label = language_label(language, self.system_language);
            let option_id = format!("language-option-{index}");
            let hover_id: SharedString = option_id.clone().into();
            let hovered = self.is_hovered(&option_id);
            let selected = index == current;
            let mut option = div()
                .id(option_id)
                .role(Role::ListBoxOption)
                .aria_label(label)
                .aria_selected(selected)
                .min_h(px(34.))
                .py_1()
                .px_3()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .rounded(px(6.))
                .text_sm();
            if expanded {
                option = option
                    .cursor_pointer()
                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                        view.set_hovered(hover_id.clone(), *hovered, cx);
                    }))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.set_language(language);
                        cx.stop_propagation();
                        cx.notify();
                    }));
            }
            menu = menu.child(
                option
                    .with_spring(
                        format!("language-option-{index}-state"),
                        self.focus_spring().to(if selected {
                            1.0f32
                        } else if expanded && hovered {
                            0.5f32
                        } else {
                            0.0f32
                        }),
                        move |style, progress| {
                            let t = progress.clamp(0., 1.);
                            let (background, foreground) = if t >= 0.995 {
                                (rgba(p.accent_soft), rgba(rgba_from_rgb(p.accent_ink, 255)))
                            } else if t <= 0.005 {
                                (rgba(0), rgba(rgba_from_rgb(p.text, 255)))
                            } else if t <= 0.5 {
                                (blend(0, p.hover, t * 2.), rgba(rgba_from_rgb(p.text, 255)))
                            } else {
                                let k = (t - 0.5) * 2.;
                                (
                                    blend(p.hover, p.accent_soft, k),
                                    blend(
                                        rgba_from_rgb(p.text, 255),
                                        rgba_from_rgb(p.accent_ink, 255),
                                        k,
                                    ),
                                )
                            };
                            style.bg(background).text_color(foreground)
                        },
                    )
                    .child(div().flex_1().min_w(px(0.)).child(label))
                    .child(if selected { "✓" } else { "" }),
            );
        }
        div()
            .id("language-picker")
            .relative()
            .w(px(232.))
            .max_w_full()
            .h(px(34.))
            .flex_shrink_0()
            .child(
                deferred(
                    div()
                        .id("language-picker-owner")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .overflow_hidden()
                        .on_mouse_down_out(cx.listener(|view, _, _, cx| {
                            if view.language_menu.take().is_some() {
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .id("language-picker-button")
                                .role(Role::ComboBox)
                                .aria_label(self.tr("语言"))
                                .aria_expanded(expanded)
                                .focusable()
                                .tab_stop(self.confirmation.is_none())
                                .occlude()
                                .h(px(34.))
                                .px_3()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgba(p.border))
                                .bg(rgba(p.surface_alt))
                                .text_sm()
                                .cursor_pointer()
                                .focus_visible(move |s| {
                                    s.border_color(rgb(p.accent)).shadow(focus_ring(p))
                                })
                                .on_hover(cx.listener(move |view, hovered, _, cx| {
                                    view.set_hovered(button_hover_id.clone(), *hovered, cx);
                                }))
                                .on_click(cx.listener(move |view, _, window, cx| {
                                    view.language_menu =
                                        if expanded { None } else { Some(current) };
                                    view.focus.focus(window, cx);
                                    cx.notify();
                                }))
                                .on_key_down(cx.listener(
                                    move |view, event: &KeyDownEvent, window, cx| {
                                        if matches!(
                                            event.keystroke.key.as_str(),
                                            "enter" | "space" | "down"
                                        ) {
                                            view.language_menu = Some(current);
                                            view.focus.focus(window, cx);
                                            cx.stop_propagation();
                                            cx.notify();
                                        }
                                    },
                                ))
                                .with_spring(
                                    "language-picker-button-hover",
                                    self.focus_spring().to(if button_hovered {
                                        1.0f32
                                    } else {
                                        0.0f32
                                    }),
                                    move |s, progress| {
                                        s.border_color(mix(rgba(p.border), rgb(p.accent), progress))
                                    },
                                )
                                .child(language_label(self.language, self.system_language))
                                .child(icon("\u{E70D}", 11.)),
                        )
                        .child(
                            surface(p)
                                .id("language-options")
                                .role(Role::ListBox)
                                .aria_label(self.tr("语言"))
                                .rounded(px(12.))
                                .absolute()
                                .top(px(40.))
                                .w_full()
                                .when(expanded, |s| s.occlude())
                                .child(menu)
                                .with_spring(
                                    "language-options-visibility",
                                    self.focus_spring()
                                        .to(if expanded { 1.0f32 } else { 0.0f32 }),
                                    |style, progress| {
                                        let t = progress.clamp(0., 1.);
                                        style.opacity(t).top(px(40. + 4. * (1. - t)))
                                    },
                                ),
                        )
                        .with_spring(
                            "language-reveal",
                            self.focus_spring().with_epsilon(0.15).to(if expanded {
                                menu_height
                            } else {
                                34.0
                            }),
                            |s, height| s.h(px(height.max(34.))),
                        ),
                )
                .with_priority(2),
            )
    }

    fn close_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let hover_id: SharedString = "window-close".into();
        let hovered = self.is_hovered("window-close");
        div()
            .id("window-close")
            .role(Role::Button)
            .aria_label(self.tr("关闭窗口"))
            .focusable()
            .tab_stop(self.confirmation.is_none())
            .w(px(36.))
            .h(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(9.))
            .text_size(px(21.))
            .text_color(rgb(p.muted))
            .cursor_pointer()
            .focus_visible(move |style| style.bg(rgba(p.accent_soft)).shadow(focus_ring(p)))
            .active(|style| style.bg(rgb(0xA32131)))
            .on_hover(cx.listener(move |view, hovered, _, cx| {
                view.set_hovered(hover_id.clone(), *hovered, cx);
            }))
            .on_click(cx.listener(|view, _, window, cx| {
                view.focus.focus(window, cx);
                view.close_window(cx);
            }))
            .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    view.focus.focus(window, cx);
                    view.close_window(cx);
                    cx.stop_propagation();
                }
            }))
            .with_spring(
                "window-close-hover",
                self.focus_spring()
                    .to(if hovered { 1.0f32 } else { 0.0f32 }),
                move |style, progress| {
                    style.bg(blend(0, 0xC42B3CFF, progress)).text_color(blend(
                        rgba_from_rgb(p.muted, 255),
                        0xFFFFFFFF,
                        progress,
                    ))
                },
            )
            .child(icon("\u{E8BB}", 13.))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let mut nav = div()
            .id("navigation")
            .relative()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h(px(40.))
                    .rounded(px(10.))
                    .bg(rgba(p.accent_soft))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(12.))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded_full()
                            .bg(rgb(p.accent)),
                    )
                    .with_spring(
                        "navigation-highlight",
                        self.focus_spring()
                            .with_epsilon(0.15)
                            .to(px(self.page.index() as f32 * 44.)),
                        |s, y| s.top(y),
                    ),
            );
        for page in [Page::Home, Page::Keys, Page::Settings] {
            let selected = page == self.page;
            let option_id = format!("nav-{}", page.index());
            let hover_id: SharedString = option_id.clone().into();
            let hovered = self.is_hovered(&option_id);
            nav = nav.child(
                div()
                    .id(option_id)
                    .role(Role::Button)
                    .aria_label(page.label(self.language))
                    .aria_selected(selected)
                    .focusable()
                    .tab_stop(self.confirmation.is_none())
                    .h(px(40.))
                    .w_full()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .rounded(px(10.))
                    .cursor_pointer()
                    .text_sm()
                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                        view.set_hovered(hover_id.clone(), *hovered, cx);
                    }))
                    .on_click(cx.listener(move |view, _, _, cx| view.navigate(page, cx)))
                    .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            view.navigate(page, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .border_1()
                    .border_color(rgba(0))
                    .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow(focus_ring(p)))
                    .with_spring(
                        format!("nav-{}-selection", page.index()),
                        self.focus_spring().to(if selected {
                            1.0f32
                        } else if hovered {
                            0.5f32
                        } else {
                            0.0f32
                        }),
                        move |style, progress| {
                            let t = progress.clamp(0., 1.);
                            let (ink, fill) = if t >= 0.995 {
                                (rgba(rgba_from_rgb(p.accent_ink, 255)), rgba(0))
                            } else if t <= 0.005 {
                                (rgba(rgba_from_rgb(p.muted, 255)), rgba(0))
                            } else if t <= 0.5 {
                                let k = t * 2.;
                                (
                                    blend(
                                        rgba_from_rgb(p.muted, 255),
                                        rgba_from_rgb(p.text, 255),
                                        k,
                                    ),
                                    blend(0, p.hover, k),
                                )
                            } else {
                                let k = (t - 0.5) * 2.;
                                (
                                    blend(
                                        rgba_from_rgb(p.text, 255),
                                        rgba_from_rgb(p.accent_ink, 255),
                                        k,
                                    ),
                                    blend(p.hover, 0, k),
                                )
                            };
                            style.text_color(ink).bg(fill)
                        },
                    )
                    .child(icon(page.icon(), 17.))
                    .child(page.label(self.language)),
            );
        }
        div()
            .w(px(184.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .px_3()
            .py_4()
            .bg(rgba(p.sidebar))
            .border_r_1()
            .border_color(rgba(p.border))
            .child(
                div()
                    .id("window-brand")
                    .h(px(48.))
                    .px_2()
                    .mb_4()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .window_control_area(WindowControlArea::Drag)
                    .child(gpui::img(logo_image()).size(px(32.)))
                    .child(
                        div()
                            .text_size(px(18.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Capselle"),
                    ),
            )
            .child(nav)
            .child(div().flex_1())
            .when(self.page != Page::Home, |s| s.child(self.mapping_status()))
    }

    fn mapping_status(&self) -> impl IntoElement {
        let p = self.palette();
        let (message, color, neutral) = match &self.agent {
            Some(status) if status.paused => (self.tr("映射已暂停"), p.muted, true),
            Some(status) if status.running => (self.tr("映射运行中"), p.success, false),
            _ => (self.tr("后台未连接"), p.danger, false),
        };
        let (fill, edge) = if neutral {
            (rgba(p.surface_alt), rgba(p.border))
        } else {
            (
                rgba(rgba_from_rgb(color, 0x1A)),
                rgba(rgba_from_rgb(color, 0x45)),
            )
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .py_2()
            .rounded(px(9.))
            .border_1()
            .border_color(edge)
            .bg(fill)
            .child(
                div()
                    .size(px(8.))
                    .rounded_full()
                    .bg(rgba(rgba_from_rgb(color, 0x38)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(4.)).rounded_full().bg(rgb(color))),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(if neutral { p.muted } else { color }))
                    .child(message),
            )
    }

    fn home(&self, wide: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let profile = &self.profile;
        let running = self.agent.as_ref().is_some_and(|status| status.running);
        let paused = self.agent.as_ref().is_some_and(|status| status.paused);
        let active = running && !paused;
        let toggle = self.button(
            "toggle-mapping",
            if !running {
                self.tr("重新连接")
            } else if paused {
                self.tr("恢复映射")
            } else {
                self.tr("暂停映射")
            },
            if active {
                ButtonTone::Normal
            } else {
                ButtonTone::Primary
            },
            move |view, _, cx| {
                if !running {
                    view.retry_agent(cx);
                } else {
                    match set_mapping_paused(!paused) {
                        Ok(status) => {
                            view.agent = Some(status);
                            view.notice = String::new();
                        }
                        Err(error) => view.notice = error,
                    }
                    cx.notify();
                }
            },
            cx,
        );
        let summary = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(p.muted))
                            .child(self.tr("当前方案")),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(22.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(profile_display_name(profile, &self.profiles, self.language)),
                    ),
            )
            .child(self.mapping_status())
            .child(toggle)
            .child(self.button(
                "home-edit",
                self.tr("编辑键位"),
                if active {
                    ButtonTone::Primary
                } else {
                    ButtonTone::Normal
                },
                |view, _, cx| view.navigate(Page::Keys, cx),
                cx,
            ));
        let mut pads = div().flex().items_center();
        let caps_key = chord_label(&profile.caps.trigger(), self.language);
        for (group, title) in [
            ("cursor", self.tr("移动光标")),
            ("selection", self.tr("选择文字")),
        ] {
            let keys = ["up", "left", "down", "right"]
                .map(|dir| action_key(profile, &format!("{group}.{dir}"), self.language));
            if group == "selection" {
                pads = pads.child(
                    div()
                        .w(px(1.))
                        .h(px(128.))
                        .flex()
                        .flex_col()
                        .child(div().w_full().h(px(64.)).bg(linear_gradient(
                            180.,
                            linear_color_stop(rgba(rgba_with_alpha(p.border, 0)), 0.),
                            linear_color_stop(rgba(p.border), 1.),
                        )))
                        .child(div().w_full().h(px(64.)).bg(linear_gradient(
                            180.,
                            linear_color_stop(rgba(p.border), 0.),
                            linear_color_stop(rgba(rgba_with_alpha(p.border, 0)), 1.),
                        ))),
                );
            }
            pads = pads.child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(section_title(title, p))
                    .child(keypad(keys, p, wide)),
            );
        }
        let overview = surface(p)
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .child(summary)
            .child(div().h(px(1.)).bg(rgba(p.border)))
            .child(
                div()
                    .self_center()
                    .child(modifier_hint(self.tr("按住"), caps_key, p)),
            )
            .child(pads);
        let mut rows = surface(p);
        for (index, (label, id)) in [
            (self.tr("行首"), "cursor.line.start"),
            (self.tr("行尾"), "cursor.line.end"),
            (self.tr("选择当前行"), "selection.current.line"),
            (self.tr("换行"), "edit.enter"),
            (self.tr("在下方插入新行"), "edit.line_below"),
        ]
        .into_iter()
        .enumerate()
        {
            let shortcut = primary_binding(profile, id)
                .map(|binding| shortcut_label(binding, self.language))
                .unwrap_or_else(|| self.tr("未设置").into());
            rows = rows.child(info_row(label, &shortcut, p, index > 0));
        }
        let section = |content: gpui::Div, order: u64| {
            let delay = order * 45;
            content.relative().with_animation(
                format!("home-section-{}-{order}", self.page_revision),
                Animation::new(Duration::from_millis(220 + delay)),
                move |style, progress| {
                    let elapsed = progress * (220 + delay) as f32;
                    let t = pane_ease((elapsed - delay as f32) / 220.);
                    style.top(px(9. * (1. - t))).opacity(t)
                },
            )
        };
        let actions = group(self.tr("常用操作"), rows, p);
        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(section(overview, 0))
            .child(section(actions, 1))
    }

    fn profile_picker(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let menu_height = (self.profiles.len() as f32 * 38. + 8.).min(274.);
        let highlighted_profile = self
            .profile_menu_index
            .min(self.profiles.len().saturating_sub(1));
        let mut menu = div()
            .id("profile-options")
            .role(Role::ListBox)
            .aria_label(self.tr("方案列表"))
            .relative()
            .p_1()
            .flex()
            .flex_col()
            .child(
                div()
                    .id("profile-keyboard-highlight")
                    .absolute()
                    .left(px(4.))
                    .right(px(4.))
                    .top(px(4.))
                    .h(px(38.))
                    .rounded(px(7.))
                    .bg(rgba(p.accent_soft))
                    .with_spring(
                        "profile-keyboard-highlight-position",
                        self.focus_spring()
                            .with_epsilon(0.15)
                            .to(px(highlighted_profile as f32 * 38.)),
                        |style, offset| style.top(px(4.) + offset),
                    ),
            );
        for (index, profile) in self.profiles.iter().enumerate() {
            let id = profile.id.clone();
            let chosen = self.profile.id == id;
            let option_id = format!("profile-option-{index}");
            let hover_id: SharedString = option_id.clone().into();
            let hovered = self.is_hovered(&option_id);
            menu = menu.child(
                div()
                    .id(option_id)
                    .role(Role::ListBoxOption)
                    .aria_label(profile.name.clone())
                    .aria_selected(chosen)
                    .h(px(38.))
                    .flex_shrink_0()
                    .px_3()
                    .rounded(px(7.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .text_sm()
                    .bg(rgba(0))
                    .cursor_pointer()
                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                        view.set_hovered(hover_id.clone(), *hovered, cx);
                    }))
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.choose_profile(&id);
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .with_spring(
                        format!("profile-option-{index}-hover"),
                        self.focus_spring()
                            .to(if hovered { 1.0f32 } else { 0.0f32 }),
                        move |style, progress| style.bg(blend(0, p.hover, progress)),
                    )
                    .child(div().flex_1().truncate().child(profile_display_name(
                        profile,
                        &self.profiles,
                        self.language,
                    )))
                    .child(
                        div()
                            .text_color(rgb(p.accent_ink))
                            .with_spring(
                                format!("profile-selection-check-{}", profile.id),
                                self.focus_spring().with_epsilon(0.15).to(if chosen {
                                    1.
                                } else {
                                    0.
                                }),
                                |style, opacity| {
                                    style.opacity(opacity).left(px(4. * (1. - opacity)))
                                },
                            )
                            .child(if chosen { "✓" } else { "" }),
                    ),
            );
        }
        let button_hover_id: SharedString = "profile-picker-button".into();
        let button_hovered = self.is_hovered("profile-picker-button");
        div()
            .id("profile-picker")
            .relative()
            .w(px(240.))
            .h(px(38.))
            .flex_shrink_0()
            .child(
                deferred(
                    // The owner bounds include both the trigger and the menu. A
                    // 38px trigger-only outside listener dismissed the popup during
                    // mouse-down, before a menu option could receive mouse-up.
                    div()
                        .id("profile-picker-owner")
                        .absolute()
                        .top_0()
                        .left_0()
                        .w_full()
                        .overflow_hidden()
                        .occlude()
                        .on_mouse_down_out(cx.listener(|view, _, _, cx| {
                            if view.profile_menu {
                                view.profile_menu = false;
                                cx.notify();
                            }
                        }))
                        .child(
                            div()
                                .id("profile-picker-button")
                                .role(Role::ComboBox)
                                .aria_label(self.tr("键位方案"))
                                .aria_expanded(self.profile_menu)
                                .focusable()
                                .tab_stop(self.confirmation.is_none())
                                .h(px(38.))
                                .px_3()
                                .rounded(px(8.))
                                .border_1()
                                .border_color(rgba(p.border))
                                .bg(rgba(p.surface))
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap_3()
                                .text_sm()
                                .cursor_pointer()
                                .focus_visible(move |s| {
                                    s.border_color(rgb(p.accent)).shadow(focus_ring(p))
                                })
                                .on_hover(cx.listener(move |view, hovered, _, cx| {
                                    view.set_hovered(button_hover_id.clone(), *hovered, cx);
                                }))
                                .on_click(cx.listener(|view, _, window, cx| {
                                    view.refresh_profile_menu();
                                    view.profile_menu = !view.profile_menu;
                                    view.focus.focus(window, cx);
                                    cx.notify();
                                }))
                                .on_key_down(cx.listener(
                                    |view, event: &KeyDownEvent, window, cx| {
                                        if matches!(
                                            event.keystroke.key.as_str(),
                                            "enter" | "space" | "down"
                                        ) {
                                            view.refresh_profile_menu();
                                            view.profile_menu = true;
                                            view.focus.focus(window, cx);
                                            cx.stop_propagation();
                                            cx.notify();
                                        }
                                    },
                                ))
                                .with_spring(
                                    "profile-picker-button-hover",
                                    self.focus_spring().to(if button_hovered {
                                        1.0f32
                                    } else {
                                        0.0f32
                                    }),
                                    move |s, progress| {
                                        s.border_color(mix(rgba(p.border), rgb(p.accent), progress))
                                    },
                                )
                                .child(div().flex_1().truncate().child(profile_display_name(
                                    &self.profile,
                                    &self.profiles,
                                    self.language,
                                )))
                                .child(icon("\u{E70D}", 11.)),
                        )
                        .child(
                            div()
                                .id("profile-popup")
                                .absolute()
                                .top(px(44.))
                                .left_0()
                                .w_full()
                                .overflow_hidden()
                                .rounded(px(12.))
                                .bg(rgba(p.surface))
                                .when(self.profile_menu, |s| {
                                    s.border_1().border_color(rgba(p.border))
                                })
                                .child(
                                    div()
                                        .id("profile-popup-scroll")
                                        .h(px(menu_height))
                                        .overflow_y_scroll()
                                        .child(menu),
                                )
                                .h(px(menu_height)),
                        )
                        .with_spring(
                            "profile-reveal",
                            self.focus_spring()
                                .with_epsilon(0.15)
                                .to(if self.profile_menu {
                                    menu_height + 6.
                                } else {
                                    0.0
                                }),
                            |s, extra_height| s.h(px(38. + extra_height.max(0.))),
                        ),
                )
                .with_priority(2),
            )
    }

    fn editor_toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let mut tabs = div().flex().flex_wrap().items_center().gap_1().py_3();
        for category in [
            Category::Cursor,
            Category::Selection,
            Category::Edit,
            Category::Window,
            Category::Custom,
        ] {
            let selected = self.category == category;
            let option_id = format!("category-{}", category.as_str());
            let hover_id: SharedString = option_id.clone().into();
            let hovered = self.is_hovered(&option_id);
            tabs = tabs.child(
                div()
                    .id(option_id)
                    .role(Role::Button)
                    .aria_label(category.label(self.language))
                    .aria_selected(selected)
                    .focusable()
                    .tab_stop(self.confirmation.is_none())
                    .px_3()
                    .h(px(32.))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgba(p.border))
                    .text_sm()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .cursor_pointer()
                    .active(move |style| {
                        if selected {
                            style
                        } else {
                            style
                                .bg(rgba(p.accent_soft))
                                .border_color(rgb(p.accent_ink))
                        }
                    })
                    .focus_visible(move |style| {
                        style.border_color(rgb(p.accent)).shadow(focus_ring(p))
                    })
                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                        view.set_hovered(hover_id.clone(), *hovered, cx);
                    }))
                    .on_click(cx.listener(move |view, _, window, cx| {
                        view.set_category(category, window, cx);
                    }))
                    .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                            view.set_category(category, window, cx);
                            cx.stop_propagation();
                        }
                    }))
                    .with_spring(
                        format!("category-{}-selection", category.as_str()),
                        self.focus_spring().to(if selected {
                            1.0f32
                        } else if hovered {
                            0.5f32
                        } else {
                            0.0f32
                        }),
                        move |style, progress| {
                            let t = progress.clamp(0., 1.);
                            let (background, foreground, border) = if t >= 0.995 {
                                (
                                    rgba(p.accent_soft),
                                    rgba(rgba_from_rgb(p.accent_ink, 255)),
                                    if hovered {
                                        rgba(rgba_from_rgb(p.accent, 255))
                                    } else {
                                        rgba(p.border)
                                    },
                                )
                            } else if t <= 0.005 {
                                (
                                    rgba(p.surface_alt),
                                    rgba(rgba_from_rgb(p.muted, 255)),
                                    rgba(p.border),
                                )
                            } else if t <= 0.5 {
                                let k = t * 2.;
                                (
                                    blend(p.surface_alt, p.hover, k),
                                    blend(
                                        rgba_from_rgb(p.muted, 255),
                                        rgba_from_rgb(p.text, 255),
                                        k,
                                    ),
                                    rgba(p.border),
                                )
                            } else {
                                let k = (t - 0.5) * 2.;
                                (
                                    blend(p.hover, p.accent_soft, k),
                                    blend(
                                        rgba_from_rgb(p.text, 255),
                                        rgba_from_rgb(p.accent_ink, 255),
                                        k,
                                    ),
                                    if hovered {
                                        blend(p.border, p.accent, k)
                                    } else {
                                        rgba(p.border)
                                    },
                                )
                            };
                            style
                                .bg(background)
                                .text_color(foreground)
                                .border_color(border)
                        },
                    )
                    .child(category.label(self.language)),
            );
        }
        if self.category == Category::Custom {
            tabs = tabs.child(div().flex_1()).child(self.button(
                "add-custom-mapping",
                self.tr("新增映射"),
                ButtonTone::Normal,
                |view, _, cx| view.add_custom_mapping(cx),
                cx,
            ));
        }
        let mut tools = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(self.profile_picker(cx));
        if self.dirty() {
            tools = tools
                .child(div().flex_1())
                .child(self.button(
                    "undo",
                    self.tr("撤销"),
                    ButtonTone::Normal,
                    |view, _, cx| view.history_action(true, cx),
                    cx,
                ))
                .child(self.button(
                    "redo",
                    self.tr("重做"),
                    ButtonTone::Normal,
                    |view, _, cx| view.history_action(false, cx),
                    cx,
                ));
        } else {
            if self.history.can_redo() {
                tools = tools.child(self.button(
                    "redo",
                    self.tr("重做"),
                    ButtonTone::Normal,
                    |view, _, cx| view.history_action(false, cx),
                    cx,
                ));
            }
            tools = tools
                .child(self.button(
                    "profile-import",
                    self.tr("导入"),
                    ButtonTone::Normal,
                    |view, _, cx| view.import_profile(cx),
                    cx,
                ))
                .child(self.button(
                    "profile-export",
                    self.tr("导出"),
                    ButtonTone::Normal,
                    |view, _, cx| view.export_profile(cx),
                    cx,
                ))
                .child(div().flex_1());
            if self.profile.kind == ProfileKind::Custom {
                tools = tools
                    .child(self.button(
                        "rename-profile",
                        self.tr("重命名"),
                        ButtonTone::Normal,
                        Self::begin_rename,
                        cx,
                    ))
                    .child(self.button(
                        "restore-profile",
                        self.tr("切回预设"),
                        ButtonTone::Normal,
                        |view, _, cx| {
                            let source = view
                                .profile
                                .based_on
                                .clone()
                                .filter(|id| preset(id).is_ok())
                                .unwrap_or_else(|| "builtin.default".into());
                            view.choose_profile(&source);
                            cx.notify();
                        },
                        cx,
                    ))
                    .child(self.button(
                        "delete-profile",
                        self.tr("删除方案"),
                        ButtonTone::Destructive,
                        |view, _, cx| {
                            view.cancel_recording();
                            view.profile_menu = false;
                            view.confirmation = Some(Confirmation::Delete);
                            cx.notify();
                        },
                        cx,
                    ));
            }
        }
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .rounded(px(14.))
                    .border_1()
                    .border_color(rgba(p.border))
                    .bg(rgba(p.surface))
                    .shadow(card_shadow(p))
                    .px_3()
                    .py_2()
                    .child(tools),
            )
            .child(tabs)
    }

    fn draft_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let blocked = self
            .diagnostics
            .iter()
            .any(|item| item.severity == Severity::Error);
        let label = if blocked {
            self.tr("方案存在冲突，请先修复标红的按键")
        } else if self.profile.kind == ProfileKind::Builtin {
            self.tr("将另存为自定义方案")
        } else {
            self.tr("键位修改尚未保存")
        };
        div()
            .relative()
            .min_h(px(60.))
            .py_2()
            .flex_shrink_0()
            .border_t_1()
            .border_color(rgba(p.border))
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .text_sm()
                    .text_color(rgb(if blocked { p.danger } else { p.muted }))
                    .child(label),
            )
            .child(self.button(
                "discard-draft",
                self.tr("放弃修改"),
                ButtonTone::Normal,
                |view, _, cx| {
                    view.discard();
                    cx.notify();
                },
                cx,
            ))
            .child(self.button(
                "save-profile",
                self.tr("保存"),
                ButtonTone::Primary,
                |view, _, cx| {
                    view.save();
                    cx.notify();
                },
                cx,
            ))
            .with_animation(
                "draft-bar-enter",
                Animation::new(Duration::from_millis(180)).with_easing(pane_ease),
                |style, progress| style.top(px(6. * (1. - progress))).opacity(progress),
            )
    }

    fn confirm(&self, kind: Confirmation, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let animation_key = match &kind {
            Confirmation::Rename(_) => "rename",
            Confirmation::Delete => "delete",
            Confirmation::Close => "close",
        };
        let backdrop = if self.dark_theme() {
            0x00000066
        } else {
            0x16182538
        };
        let (title, body): (String, gpui::AnyElement) = match &kind {
            Confirmation::Rename(input) => (
                self.tr("重命名方案").into(),
                input.clone().into_any_element(),
            ),
            Confirmation::Delete => (
                self.tr("删除「{}」？").replace(
                    "{}",
                    &profile_display_name(&self.profile, &self.profiles, self.language),
                ),
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.tr("删除后将切回内置预设。"))
                    .into_any_element(),
            ),
            Confirmation::Close => (
                self.tr("保存键位修改？").into(),
                div()
                    .text_sm()
                    .text_color(rgb(p.muted))
                    .child(self.tr("关闭前可以保存修改，也可以放弃本次编辑。"))
                    .into_any_element(),
            ),
        };
        let mut actions = div().flex().justify_end().gap_2().child(self.dialog_button(
            "cancel-confirmation",
            self.tr("取消"),
            ButtonTone::Normal,
            |view, _, cx| {
                view.confirmation = None;
                cx.notify();
            },
            cx,
        ));
        if matches!(kind, Confirmation::Rename(_)) {
            actions = actions.child(self.dialog_button(
                "confirm-rename",
                self.tr("保存"),
                ButtonTone::Primary,
                Self::rename_current,
                cx,
            ));
        } else if kind == Confirmation::Delete {
            actions = actions.child(self.dialog_button(
                "confirm-delete",
                self.tr("确认删除"),
                ButtonTone::Destructive,
                |view, _, cx| {
                    view.delete_current();
                    cx.notify();
                },
                cx,
            ));
        } else {
            actions = actions
                .child(self.dialog_button(
                    "discard-close",
                    self.tr("放弃并关闭"),
                    ButtonTone::Destructive,
                    |view, _, cx| {
                        view.discard();
                        view.close_window(cx);
                    },
                    cx,
                ))
                .child(self.dialog_button(
                    "save-close",
                    self.tr("保存并关闭"),
                    ButtonTone::Primary,
                    |view, _, cx| {
                        view.confirmation = None;
                        view.save();
                        if !view.dirty() {
                            view.close_window(cx);
                        } else {
                            cx.notify();
                        }
                    },
                    cx,
                ));
        }
        div()
            .id("confirmation")
            .absolute()
            .inset_0()
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                window.prevent_default()
            })
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(backdrop))
            .with_animation(
                format!("confirmation-backdrop-{animation_key}"),
                Animation::new(Duration::from_millis(160)).with_easing(pane_ease),
                move |style, progress| style.bg(blend(0, backdrop, progress)),
            )
            .child(
                surface(p)
                    .id("dialog")
                    .role(Role::Dialog)
                    .aria_label(title.clone())
                    .rounded(px(16.))
                    .shadow_lg()
                    .w(px(460.))
                    .p_5()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .truncate()
                            .text_lg()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(body)
                    .child(actions)
                    .with_animation(
                        format!("confirmation-dialog-{animation_key}"),
                        Animation::new(Duration::from_millis(190)).with_easing(pane_ease),
                        |style, progress| style.top(px(7. * (1. - progress))).opacity(progress),
                    ),
            )
    }

    fn key_rows(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let profile = self.displayed_profile();
        let diagnostics = &self.diagnostics;
        let category_direction = self.category_direction;
        let category_revision = self.category_revision;
        let animate_list = |list: gpui::AnyElement| {
            div()
                .relative()
                .child(list)
                .with_animation(
                    format!("key-list-{}-{category_revision}", self.category.as_str()),
                    Animation::new(Duration::from_millis(210)).with_easing(pane_ease),
                    move |style, progress| {
                        let remaining = 1. - progress;
                        style
                            .left(px(category_direction * 12. * remaining))
                            .opacity(0.35 + 0.65 * progress)
                    },
                )
                .into_any_element()
        };
        if self.category == Category::Custom {
            let list = surface(p).id("custom-mapping-list").flex().flex_col();
            let mut rows = div().flex().flex_col();
            let mappings = profile
                .layers
                .iter()
                .find(|layer| layer.id == "caps")
                .into_iter()
                .flat_map(|layer| &layer.bindings)
                .filter(|binding| matches!(binding.action, Action::SendKeys { .. }))
                .collect::<Vec<_>>();
            if mappings.is_empty() {
                rows = rows.child(
                    div()
                        .px_4()
                        .py_8()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .size(px(36.))
                                .rounded(px(10.))
                                .bg(rgba(p.accent_soft))
                                .text_color(rgb(p.accent_ink))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon("\u{E765}", 17.)),
                        )
                        .child(
                            div()
                                .max_w(px(420.))
                                .text_center()
                                .text_sm()
                                .text_color(rgb(p.muted))
                                .child(self.tr(
                                    "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。",
                                )),
                        ),
                );
            }
            for (index, binding) in mappings.iter().enumerate() {
                let id = binding.id.clone();
                let trigger = binding
                    .trigger
                    .iter()
                    .map(|chord| chord_label(chord, self.language))
                    .collect::<Vec<_>>()
                    .join(" → ");
                let trigger = if trigger.is_empty() {
                    self.tr("未设置").to_string()
                } else {
                    trigger
                };
                let output = match &binding.action {
                    Action::SendKeys { chords, .. } => {
                        let sequence = chords
                            .iter()
                            .map(|chord| chord_label(chord, self.language))
                            .collect::<Vec<_>>()
                            .join(" → ");
                        if sequence.is_empty() {
                            self.tr("未设置").into()
                        } else {
                            sequence
                        }
                    }
                    _ => unreachable!(),
                };
                let trigger_id = binding.id.clone();
                let output_id = format!("output:{}", binding.id);
                let trigger_recording = self.recording.as_deref() == Some(trigger_id.as_str());
                let output_recording = self.recording.as_deref() == Some(output_id.as_str());
                let diagnostics = diagnostics
                    .iter()
                    .filter(|diagnostic| diagnostic.sources.iter().any(|s| s.binding == binding.id))
                    .map(|diagnostic| match diagnostic.code.as_str() {
                        "duplicate" | "duplicate_binding" | "ambiguous_chord" => {
                            self.tr("触发键与现有绑定冲突").to_owned()
                        }
                        "sequence_prefix" => self.tr("触发键与序列前缀冲突").to_owned(),
                        "reserved" | "system_reserved" | "reserved_system" => {
                            self.tr("Windows 保留组合键").to_owned()
                        }
                        _ => i18n::diagnostic(self.language, &diagnostic.message),
                    })
                    .collect::<Vec<_>>();
                let row_id = format!("custom-map-{}", binding.id);
                let row_hover_id: SharedString = row_id.clone().into();
                let row_hovered = self.is_hovered(&row_id);
                let mut row = div()
                    .id(row_id)
                    .px_4()
                    .py_3()
                    .min_h(px(58.))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                        view.set_hovered(row_hover_id.clone(), *hovered, cx);
                    }))
                    .when(index > 0, |s| s.border_t_1().border_color(rgba(p.border)))
                    .child(div().flex_1().text_sm().child(format!(
                        "{} {}",
                        self.tr("映射"),
                        index + 1
                    )));
                for (label, value, recording, target) in [
                    ("Caps +", trigger, trigger_recording, trigger_id),
                    (self.tr("输出"), output, output_recording, output_id),
                ] {
                    let target_id = target.clone();
                    let record_id = format!("record-map-{target_id}");
                    let record_hover_id: SharedString = record_id.clone().into();
                    let record_hovered = self.is_hovered(&record_id);
                    let recording_animation_id = format!("recording-feedback-{target_id}");
                    let recording_label_id = format!("recording-label-{target_id}-{recording}");
                    row = row.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().text_xs().text_color(rgb(p.muted)).child(label))
                            .child(
                                div()
                                    .id(record_id)
                                    .role(Role::Button)
                                    .aria_label(if label == self.tr("输出") {
                                        self.tr("录制映射输出组合键")
                                    } else {
                                        self.tr("录制 Caps 触发组合键")
                                    })
                                    .focusable()
                                    .tab_stop(self.confirmation.is_none())
                                    .min_w(px(112.))
                                    .h(px(32.))
                                    .px_3()
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(rgba(if recording {
                                        rgba_from_rgb(p.accent, 255)
                                    } else {
                                        p.border
                                    }))
                                    .bg(rgba(if recording {
                                        p.accent_soft
                                    } else {
                                        p.surface_alt
                                    }))
                                    .text_sm()
                                    .text_color(rgb(if recording { p.accent_ink } else { p.text }))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .active(move |style| style.bg(rgba(p.accent_soft)))
                                    .focus_visible(move |style| {
                                        style.border_color(rgb(p.accent)).shadow(focus_ring(p))
                                    })
                                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                                        view.set_hovered(record_hover_id.clone(), *hovered, cx);
                                    }))
                                    .on_click(cx.listener(move |view, _, _, cx| {
                                        if recording {
                                            view.cancel_recording();
                                            cx.notify();
                                        } else {
                                            view.start_recording(target_id.clone(), cx);
                                        }
                                    }))
                                    .child(
                                        div()
                                            .with_animation(
                                                recording_label_id,
                                                Animation::new(Duration::from_millis(150))
                                                    .with_easing(pane_ease),
                                                |style, progress| {
                                                    style
                                                        .top(px(3. * (1. - progress)))
                                                        .opacity(progress)
                                                },
                                            )
                                            .child(if recording {
                                                self.tr("按下组合键 · Esc 取消").into()
                                            } else {
                                                value
                                            }),
                                    )
                                    .with_spring(
                                        recording_animation_id,
                                        self.focus_spring().to(if recording {
                                            1.0f32
                                        } else if record_hovered {
                                            0.5f32
                                        } else {
                                            0.0f32
                                        }),
                                        move |style, progress| {
                                            let t = progress.clamp(0., 1.);
                                            let (border, fill, ink) = if t >= 0.995 {
                                                (
                                                    rgba(rgba_from_rgb(p.accent, 255)),
                                                    rgba(p.accent_soft),
                                                    rgba(rgba_from_rgb(p.accent_ink, 255)),
                                                )
                                            } else if t <= 0.005 {
                                                (
                                                    rgba(p.border),
                                                    rgba(p.surface_alt),
                                                    rgba(rgba_from_rgb(p.text, 255)),
                                                )
                                            } else if t <= 0.5 {
                                                let k = t * 2.;
                                                (
                                                    blend(
                                                        p.border,
                                                        rgba_from_rgb(p.accent, 255),
                                                        k,
                                                    ),
                                                    blend(p.surface_alt, p.hover, k),
                                                    rgba(rgba_from_rgb(p.text, 255)),
                                                )
                                            } else {
                                                let k = (t - 0.5) * 2.;
                                                (
                                                    rgba(rgba_from_rgb(p.accent, 255)),
                                                    blend(p.hover, p.accent_soft, k),
                                                    blend(
                                                        rgba_from_rgb(p.text, 255),
                                                        rgba_from_rgb(p.accent_ink, 255),
                                                        k,
                                                    ),
                                                )
                                            };
                                            style.border_color(border).bg(fill).text_color(ink)
                                        },
                                    ),
                            ),
                    );
                }
                let keyboard_id = id.clone();
                let remove_id = format!("remove-map-{}", binding.id);
                let remove_hover_id: SharedString = remove_id.clone().into();
                let remove_hovered = self.is_hovered(&remove_id);
                row = row.child(
                    div()
                        .id(remove_id)
                        .role(Role::Button)
                        .aria_label(format!("{} {}", self.tr("删除自定义映射"), index + 1))
                        .focusable()
                        .tab_stop(self.confirmation.is_none())
                        .size(px(24.))
                        .rounded_full()
                        .text_color(rgb(p.muted))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .focus_visible(move |s| {
                            s.bg(rgba(p.accent_soft))
                                .text_color(rgb(p.accent_ink))
                                .shadow(focus_ring(p))
                        })
                        .on_hover(cx.listener(move |view, hovered, _, cx| {
                            view.set_hovered(remove_hover_id.clone(), *hovered, cx);
                        }))
                        .on_click(
                            cx.listener(move |view, _, _, cx| view.remove_custom_mapping(&id, cx)),
                        )
                        .on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                view.focus.focus(window, cx);
                                view.remove_custom_mapping(&keyboard_id, cx);
                                cx.stop_propagation();
                            }
                        }))
                        .with_spring(
                            format!("remove-map-{}-hover", binding.id),
                            self.focus_spring()
                                .to(if remove_hovered { 1.0f32 } else { 0.0f32 }),
                            move |style, progress| style.bg(blend(0, p.hover, progress)),
                        )
                        .child(icon("\u{EA39}", 15.)),
                );
                if !diagnostics.is_empty() {
                    row = row.child(
                        div()
                            .w_full()
                            .text_xs()
                            .text_color(rgb(p.danger))
                            .child(diagnostics.join(" · ")),
                    );
                }
                rows = rows.child(
                    row.with_spring(
                        format!("custom-map-{}-hover", binding.id),
                        self.focus_spring()
                            .to(if row_hovered { 1.0f32 } else { 0.0f32 }),
                        move |style, progress| style.bg(blend(0, p.hover, progress)),
                    ),
                );
            }
            return animate_list(list.child(rows).into_any_element());
        }
        let mut list = surface(p).id("key-list").flex().flex_col();
        for (index, item) in self
            .actions
            .iter()
            .filter(|a| a.category == self.category.as_str() && a.id != "window.opacity_down")
            .enumerate()
        {
            let action_name = if item.id == "window.opacity_up" {
                self.tr("调整窗口不透明度").to_owned()
            } else {
                item.name.clone()
            };
            let bindings = profile
                .layers
                .iter()
                .flat_map(|l| &l.bindings)
                .filter(|b| matches!(&b.action, Action::Builtin { id } if id == &item.id))
                .collect::<Vec<_>>();
            let mut shortcuts = div().flex().flex_col().gap_2().flex_1().items_end();
            for binding in bindings {
                let binding_id = binding.id.clone();
                let target = binding_id.clone();
                let window_gesture = matches!(&binding.action, Action::Builtin { id } if matches!(id.as_str(), "window.move" | "window.resize" | "window.opacity_up" | "window.opacity_down"));
                let prefix_recording_id = format!("window-prefix:{binding_id}");
                let recording = if window_gesture {
                    self.recording.as_deref() == Some(prefix_recording_id.as_str())
                } else {
                    self.recording.as_deref() == Some(binding_id.as_str())
                };
                let window_caps = window_gesture
                    && profile.layers.iter().any(|layer| {
                        layer.activation == Activation::Caps
                            && layer
                                .bindings
                                .iter()
                                .any(|candidate| candidate.id == binding.id)
                    });
                let mut binding_view = div().flex().flex_col().items_end().gap_1();
                let shortcut = if binding.enabled {
                    if window_gesture {
                        window_shortcut_label(binding, window_caps, self.language)
                    } else {
                        shortcut_label(binding, self.language)
                    }
                } else {
                    self.tr("未设置").to_owned()
                };
                let button_label = if window_gesture && recording {
                    self.tr("录入前缀中 · 松开修饰键提交")
                } else if recording {
                    self.tr("按下组合键 · Esc 取消")
                } else {
                    shortcut.as_str()
                };
                let keyboard_target = binding_id.clone();
                let record_id = format!("record-{binding_id}");
                let record_hover_id: SharedString = record_id.clone().into();
                let record_hovered = self.is_hovered(&record_id);
                let recording_animation_id = format!("recording-feedback-{binding_id}");
                let recording_label_id = format!("recording-label-{binding_id}-{recording}");
                let mut controls = div().flex().items_center().gap_1().child(
                    div()
                        .id(record_id)
                        .role(Role::Button)
                        .aria_label(if window_gesture {
                            format!("{} {} {button_label}", self.tr("录入前缀"), action_name)
                        } else {
                            format!("{} {}", self.tr("修改"), action_name)
                        })
                        .focusable()
                        .tab_stop(self.confirmation.is_none())
                        .min_w(px(112.))
                        .h(px(30.))
                        .px_3()
                        .rounded(px(8.))
                        .border_1()
                        .border_color(rgba(p.border))
                        .bg(rgba(p.surface_alt))
                        .text_sm()
                        .text_color(rgb(p.text))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .active(move |s| {
                            if recording {
                                s
                            } else {
                                s.bg(rgba(p.accent_soft)).border_color(rgb(p.accent_ink))
                            }
                        })
                        .focus_visible(move |s| s.border_color(rgb(p.accent)).shadow(focus_ring(p)))
                        .on_hover(cx.listener(move |view, hovered, _, cx| {
                            view.set_hovered(record_hover_id.clone(), *hovered, cx);
                        }))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            if recording {
                                view.cancel_recording();
                                cx.notify();
                            } else if window_gesture {
                                view.start_window_prefix_recording(target.clone(), cx);
                            } else {
                                view.start_recording(target.clone(), cx);
                            }
                        }))
                        .on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
                            if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                if recording {
                                    view.cancel_recording();
                                } else if window_gesture {
                                    view.start_window_prefix_recording(keyboard_target.clone(), cx);
                                } else {
                                    view.start_recording(keyboard_target.clone(), cx);
                                }
                                cx.stop_propagation();
                            }
                        }))
                        .child(
                            div()
                                .relative()
                                .with_animation(
                                    recording_label_id,
                                    Animation::new(Duration::from_millis(150))
                                        .with_easing(pane_ease),
                                    |style, progress| {
                                        style.top(px(3. * (1. - progress))).opacity(progress)
                                    },
                                )
                                .child(button_label.to_owned()),
                        )
                        .with_spring(
                            recording_animation_id,
                            self.focus_spring().to(if recording {
                                1.0f32
                            } else if record_hovered {
                                0.5f32
                            } else {
                                0.0f32
                            }),
                            move |style, progress| {
                                let t = progress.clamp(0., 1.);
                                let (border, fill, ink) = if t >= 0.995 {
                                    (
                                        rgba(rgba_from_rgb(p.accent, 255)),
                                        rgba(p.accent_soft),
                                        rgba(rgba_from_rgb(p.accent_ink, 255)),
                                    )
                                } else if t <= 0.005 {
                                    (
                                        rgba(p.border),
                                        rgba(p.surface_alt),
                                        rgba(rgba_from_rgb(p.text, 255)),
                                    )
                                } else if t <= 0.5 {
                                    let k = t * 2.;
                                    (
                                        blend(p.border, rgba_from_rgb(p.accent, 255), k),
                                        blend(p.surface_alt, p.accent_soft, k),
                                        rgba(rgba_from_rgb(p.text, 255)),
                                    )
                                } else {
                                    let k = (t - 0.5) * 2.;
                                    (
                                        rgba(rgba_from_rgb(p.accent, 255)),
                                        rgba(p.accent_soft),
                                        blend(
                                            rgba_from_rgb(p.text, 255),
                                            rgba_from_rgb(p.accent_ink, 255),
                                            k,
                                        ),
                                    )
                                };
                                style.border_color(border).bg(fill).text_color(ink)
                            },
                        ),
                );
                if window_gesture {
                    if recording {
                        controls = controls.child(
                            div()
                                .id(format!("window-prefix-disable-{binding_id}"))
                                .role(Role::Button)
                                .aria_label(self.tr("停用窗口操作前缀"))
                                .focusable()
                                .tab_stop(self.confirmation.is_none())
                                .h(px(30.))
                                .px_3()
                                .rounded_md()
                                .border_1()
                                .border_color(rgba(p.border))
                                .bg(rgba(p.surface_alt))
                                .text_xs()
                                .text_color(rgb(p.muted))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_click(cx.listener(|view, _, _, cx| {
                                    match agent_request(&Request::SubmitCapture) {
                                        Ok(response) if response.ok => {}
                                        Ok(response) => view.notice = response.message,
                                        Err(_) => {
                                            view.notice = view
                                                .tr("映射后台暂不可用，请恢复连接后再录制按键")
                                                .into()
                                        }
                                    }
                                    cx.notify();
                                }))
                                .child(self.tr("停用 / 无前缀")),
                        );
                    }
                }
                if binding.enabled {
                    let action = binding.id.clone();
                    let clear_id = format!("clear-{}", binding.id);
                    let clear_hover_id: SharedString = clear_id.clone().into();
                    let clear_hovered = self.is_hovered(&clear_id);
                    controls = controls.child(
                        div()
                            .id(clear_id)
                            .role(Role::Button)
                            .aria_label(format!("{} {}", self.tr("清除快捷键"), action_name))
                            .focusable()
                            .tab_stop(self.confirmation.is_none())
                            .size(px(24.))
                            .rounded_full()
                            .text_color(rgb(p.muted))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .active(move |s| {
                                s.bg(rgba(p.accent_soft)).text_color(rgb(p.accent_ink))
                            })
                            .focus_visible(move |s| {
                                s.bg(rgba(p.accent_soft))
                                    .text_color(rgb(p.accent_ink))
                                    .shadow(focus_ring(p))
                            })
                            .on_hover(cx.listener(move |view, hovered, _, cx| {
                                view.set_hovered(clear_hover_id.clone(), *hovered, cx);
                            }))
                            .on_click(cx.listener(move |view, _, window, cx| {
                                view.focus.focus(window, cx);
                                view.clear_binding(&action, cx)
                            }))
                            .on_key_down(cx.listener({
                                let action = binding.id.clone();
                                move |view, event: &KeyDownEvent, window, cx| {
                                    if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                                        view.focus.focus(window, cx);
                                        view.clear_binding(&action, cx);
                                        cx.stop_propagation();
                                    }
                                }
                            }))
                            .with_spring(
                                format!("clear-{}-hover", binding.id),
                                self.focus_spring()
                                    .to(if clear_hovered { 1.0f32 } else { 0.0f32 }),
                                move |style, progress| {
                                    style.bg(blend(0, p.hover, progress)).text_color(blend(
                                        rgba_from_rgb(p.muted, 255),
                                        rgba_from_rgb(p.text, 255),
                                        progress,
                                    ))
                                },
                            )
                            .child(icon("\u{EA39}", 15.)),
                    );
                } else {
                    controls = controls.child(div().size(px(24.)));
                }
                binding_view = binding_view.child(controls);
                for diagnostic in diagnostics
                    .iter()
                    .filter(|d| d.sources.iter().any(|s| s.binding == binding.id))
                {
                    let others = diagnostic
                        .sources
                        .iter()
                        .filter(|s| s.binding != binding.id)
                        .map(|s| s.action.clone())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let message = match diagnostic.code.as_str() {
                        "unreachable_caps" => self.tr("Caps 触发键占用此键或修饰键").into(),
                        "duplicate" | "duplicate_binding" | "overlap" | "ambiguous_chord" => {
                            format!("{} {others}", self.tr("冲突于"))
                        }
                        "prefix" | "prefix_ambiguity" | "sequence_prefix" => {
                            format!("{} {others}", self.tr("序列前缀冲突于"))
                        }
                        "reserved" | "system_reserved" | "reserved_system" => {
                            self.tr("Windows 保留组合键").into()
                        }
                        _ if !others.is_empty() => format!("{} {others}", self.tr("冲突于")),
                        _ => i18n::diagnostic(self.language, &diagnostic.message),
                    };
                    binding_view = binding_view.child(
                        div()
                            .text_xs()
                            .text_color(rgb(p.danger))
                            .max_w(px(380.))
                            .child(message),
                    );
                }
                shortcuts = shortcuts.child(binding_view);
            }
            let row_id = format!("action-row-{}", item.id);
            let row_hover_id: SharedString = row_id.clone().into();
            let row_hovered = self.is_hovered(&row_id);
            list = list.child(
                div()
                    .id(row_id)
                    .px_4()
                    .py_3()
                    .min_h(px(54.))
                    .flex()
                    .items_center()
                    .gap_4()
                    .on_hover(cx.listener(move |view, hovered, _, cx| {
                        view.set_hovered(row_hover_id.clone(), *hovered, cx);
                    }))
                    .when(index > 0, |s| s.border_t_1().border_color(rgba(p.border)))
                    .child(
                        div()
                            .w(px(180.))
                            .flex_shrink_0()
                            .text_sm()
                            .child(action_name.clone()),
                    )
                    .child(shortcuts)
                    .with_spring(
                        format!("action-row-{}-hover", item.id),
                        self.focus_spring()
                            .to(if row_hovered { 1.0f32 } else { 0.0f32 }),
                        move |style, progress| style.bg(blend(0, p.hover, progress)),
                    ),
            );
        }
        animate_list(list.into_any_element())
    }

    fn settings(&self, wide: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette();
        let theme = self.segmented(
            "theme",
            &[("system", "跟随系统"), ("light", "亮色"), ("dark", "暗色")],
            &self.settings.theme,
            true,
            |view, value, _| {
                view.settings.theme = value.into();
                view.system_dark = system_prefers_dark();
                view.save_settings();
            },
            cx,
        );
        let material = self.segmented(
            "material",
            &[
                ("acrylic", "Acrylic"),
                ("mica", "Mica"),
                ("mica_alt", "Mica Alt"),
                ("solid", "纯色"),
            ],
            &self.settings.material,
            true,
            |view, value, _| {
                view.settings.material = value.into();
                view.material = material_from_setting(value);
                view.save_settings();
            },
            cx,
        );
        let injection_method = self.segmented(
            "injection-method",
            &[
                ("scan_code", "扫描码"),
                ("virtual_key", "虚拟键"),
                ("legacy", "传统事件"),
            ],
            self.settings.injection_method.as_str(),
            true,
            |view, value, _| {
                view.settings.injection_method = InjectionMethod::from_str(value);
                view.save_settings();
            },
            cx,
        );
        let language = self.language_picker(cx);
        let appearance = surface(p)
            .child(control_row(self.tr("主题"), theme))
            .child(line(p))
            .child(control_row(self.tr("语言"), language))
            .child(line(p))
            .child(control_row(self.tr("背景材质"), material));
        let startup = surface(p)
            .child(self.switch_row(
                "autostart",
                self.tr("开机自启"),
                self.settings.launch_on_login,
                |view, _| {
                    view.settings.launch_on_login = !view.settings.launch_on_login;
                    view.save_settings();
                },
                cx,
            ))
            .child(line(p))
            .child(self.switch_row(
                "start-hidden",
                self.tr("启动时隐藏窗口"),
                self.settings.start_hidden,
                |view, _| {
                    view.settings.start_hidden = !view.settings.start_hidden;
                    view.save_settings();
                },
                cx,
            ))
            .child(line(p))
            .child(self.switch_row(
                "close-to-tray",
                self.tr("关闭时隐藏到托盘"),
                self.settings.close_to_tray,
                |view, _| {
                    view.settings.close_to_tray = !view.settings.close_to_tray;
                    if view.settings.close_to_tray {
                        view.settings.show_tray = true;
                    }
                    view.save_settings();
                    view.update_agent(Request::SetTray {
                        visible: view.settings.show_tray || view.settings.close_to_tray,
                    });
                },
                cx,
            ))
            .child(
                div()
                    .px_4()
                    .pb_3()
                    .text_size(px(12.))
                    .text_color(rgb(p.muted))
                    .child(self.tr(
                        "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。",
                    )),
            )
            .child(line(p))
            .child(self.switch_row(
                "tray",
                self.tr("显示托盘图标"),
                self.settings.show_tray,
                |view, _| {
                    view.settings.show_tray = !view.settings.show_tray;
                    if !view.settings.show_tray {
                        view.settings.close_to_tray = false;
                    }
                    view.save_settings();
                    view.update_agent(Request::SetTray {
                        visible: view.settings.show_tray || view.settings.close_to_tray,
                    });
                },
                cx,
            ))
            .child(line(p))
            .child(self.switch_row(
                "disable-hotkeys-fullscreen",
                self.tr("全屏时停用快捷键"),
                self.settings.disable_hotkeys_fullscreen,
                |view, _| {
                    view.settings.disable_hotkeys_fullscreen =
                        !view.settings.disable_hotkeys_fullscreen;
                    view.save_settings();
                },
                cx,
            ));
        let input = surface(p)
            .child(control_row(
                self.tr("Caps 触发键"),
                self.button(
                    "record-caps",
                    chord_label(&self.displayed_profile().caps.trigger(), self.language),
                    if self.recording.as_deref() == Some("caps-key") {
                        ButtonTone::Selected
                    } else {
                        ButtonTone::Normal
                    },
                    |view, _, cx| view.start_recording("caps-key".into(), cx),
                    cx,
                ),
            ))
            .when(
                self.diagnostics
                    .iter()
                    .any(|d| d.code == "caps" || d.code == "unreachable_caps"),
                |input| {
                    input.child(
                        div()
                            .px_4()
                            .pb_3()
                            .text_xs()
                            .text_color(rgb(p.danger))
                            .child(
                                self.tr("触发键无效或与现有键位冲突，请在键位编辑中修复后保存。"),
                            ),
                    )
                },
            )
            .child(line(p))
            .child(self.switch_row(
                "swap-caps-escape",
                self.tr("交换 CapsLock 和 Esc"),
                self.settings.swap_caps_escape,
                |view, _| {
                    view.settings.swap_caps_escape = !view.settings.swap_caps_escape;
                    view.save_settings();
                },
                cx,
            ))
            .child(line(p))
            .child(control_row(self.tr("注入方式"), injection_method))
            .child(
                div()
                    .px_4()
                    .pb_3()
                    .text_size(px(12.))
                    .text_color(rgb(p.muted))
                    .child(self.tr("注入方式可能影响游戏反作弊兼容性。")),
            )
            .when(!self.settings.swap_caps_escape, |input| {
                input.child(line(p)).child(self.switch_row(
                    "suppress-modified-caps",
                    self.tr("屏蔽修饰键+CapsLock"),
                    self.settings.suppress_modified_caps,
                    |view, _| {
                        view.settings.suppress_modified_caps =
                            !view.settings.suppress_modified_caps;
                        view.save_settings();
                    },
                    cx,
                ))
            });
        let service = surface(p).child(self.switch_row(
            "elevated-agent",
            self.tr("管理员模式"),
            self.settings.elevated_agent,
            |view, _| {
                view.settings.elevated_agent = !view.settings.elevated_agent;
                view.save_settings();
            },
            cx,
        )).child(
            div()
                .px_4()
                .pb_3()
                .text_size(px(12.))
                .text_color(rgb(p.muted))
                .child(self.tr("此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。")),
        );
        let service = service.child(line(p)).child(control_row(
            self.tr("键位映射"),
            self.button(
                "restart-hook",
                self.tr(if self.restarting_input {
                    "正在重启输入服务"
                } else {
                    "重启输入服务"
                }),
                ButtonTone::Normal,
                |view, _, cx| view.restart_input(cx),
                cx,
            ),
        ));
        let service = service.when(!self.input_notice.is_empty(), |service| {
            service.child(
                div()
                    .px_4()
                    .pb_2()
                    .text_xs()
                    .text_color(rgb(p.muted))
                    .child(self.input_notice.clone()),
            )
        });
        let section = |title: &str, content: gpui::Div, order: u64| {
            let delay = order * 28;
            group(title, content, p)
                .relative()
                .when(wide, |s| s.flex_1().min_w(px(0.)))
                .with_animation(
                    format!("settings-{}-{order}", self.page_revision),
                    Animation::new(Duration::from_millis(210 + delay)),
                    move |s, progress| {
                        let elapsed = progress * (210 + delay) as f32;
                        let t = pane_ease((elapsed - delay as f32) / 210.);
                        s.top(px(12. * (1. - t))).opacity(t)
                    },
                )
        };
        let appearance = section(self.tr("外观"), appearance, 0);
        let input = section(self.tr("输入"), input, if wide { 2 } else { 1 });
        let startup = section(self.tr("启动与托盘"), startup, if wide { 3 } else { 2 });
        let service = section(self.tr("后台服务"), service, if wide { 1 } else { 3 });
        let layout = div().flex().flex_col().gap_5();
        let layout = if wide {
            let row = || div().flex().items_start().gap_5();
            layout
                .child(row().child(appearance).child(service))
                .child(row().child(input).child(startup))
        } else {
            layout
                .child(appearance)
                .child(input)
                .child(startup)
                .child(service)
        };
        layout.child(
            div()
                .self_center()
                .flex()
                .items_center()
                .px_3()
                .py_1()
                .rounded_full()
                .border_1()
                .border_color(rgba(p.border))
                .bg(rgba(p.surface_alt))
                .text_size(px(12.))
                .text_color(rgb(p.muted))
                .child(format!("Capselle {}", env!("CARGO_PKG_VERSION"))),
        )
    }
}

fn import_toml(text: &str, language: Language) -> Result<Profile> {
    let mut profile: Profile = toml::from_str(text).map_err(|error| error.to_string())?;
    if profile.kind != ProfileKind::Custom || profile.schema_version != SCHEMA_VERSION {
        return Err(tr(language, "仅接受当前版本的自定义方案").into());
    }
    migrate_profile(&mut profile);
    profile.id = new_id();
    Ok(profile)
}

fn export_toml(
    profile: &Profile,
    profiles: &[Profile],
    language: Language,
) -> Result<(String, String)> {
    let export = if profile.kind == ProfileKind::Builtin {
        profile.derive_custom(format!("{} · {}", profile.name, tr(language, "导出")))
    } else {
        profile.clone()
    };
    let name = profile_display_name(&export, profiles, language)
        .replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_");
    let text = toml::to_string_pretty(&export).map_err(|error| error.to_string())?;
    Ok((format!("{name}.toml"), text))
}

fn profile_display_name(profile: &Profile, profiles: &[Profile], language: Language) -> String {
    let index = profiles
        .iter()
        .take_while(|other| other.id != profile.id)
        .filter(|other| other.name == profile.name)
        .count();
    let name = if profile.kind == ProfileKind::Builtin {
        match profile.id.as_str() {
            "builtin.default" => tr(language, "默认"),
            "builtin.vim" => "Vim",
            _ => &profile.name,
        }
    } else {
        &profile.name
    };
    if index == 0 {
        name.to_owned()
    } else {
        format!("{name} ({})", index + 1)
    }
}

fn unique_name(base: &str, profiles: &[Profile], language: Language) -> String {
    let mut name = base.to_string();
    let mut index = 2;
    while profiles
        .iter()
        .any(|p| p.name == name || profile_display_name(p, profiles, language) == name)
    {
        name = format!("{base} ({index})");
        index += 1;
    }
    name
}

fn logo_image() -> std::sync::Arc<gpui::Image> {
    static LOGO: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();
    LOGO.get_or_init(|| {
        std::sync::Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            include_bytes!("../../../assets/capselle-logo.png").to_vec(),
        ))
    })
    .clone()
}

fn card_shadow(p: Palette) -> Vec<gpui::BoxShadow> {
    let color = if p.dark { 0x00000059 } else { 0x24243312 };
    vec![gpui::BoxShadow::new(px(0.), px(1.), rgba(color).into()).blur_radius(px(3.))]
}

fn elevated_shadow(p: Palette) -> Vec<gpui::BoxShadow> {
    let color = if p.dark { 0x00000066 } else { 0x0000001F };
    vec![gpui::BoxShadow::new(px(0.), px(1.), rgba(color).into()).blur_radius(px(2.))]
}

fn focus_ring(p: Palette) -> Vec<gpui::BoxShadow> {
    let mut shadows = elevated_shadow(p);
    shadows.push(
        gpui::BoxShadow::new(px(0.), px(0.), rgba(rgba_from_rgb(p.accent, 0x66)).into())
            .blur_radius(px(3.))
            .spread_radius(px(1.)),
    );
    shadows
}

fn surface(p: Palette) -> gpui::Div {
    div()
        .rounded(px(14.))
        .overflow_hidden()
        .border_1()
        .border_color(rgba(p.border))
        .bg(rgba(p.surface))
        .shadow(card_shadow(p))
}
fn section_title(label: &str, p: Palette) -> gpui::Div {
    div()
        .text_sm()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(rgb(p.text))
        .child(label.to_string())
}
fn line(p: Palette) -> gpui::Div {
    div().h(px(1.)).mx_4().bg(rgba(p.border))
}
fn control_row(label: &str, control: impl IntoElement) -> impl IntoElement {
    div()
        .min_h(px(52.))
        .py_2()
        .px_4()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(div().text_sm().child(label.to_string()))
        .child(div().ml_auto().flex_shrink_0().child(control))
}
fn group(title: &str, content: impl IntoElement, p: Palette) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .px_1()
                .text_size(px(14.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(p.text))
                .child(title.to_string()),
        )
        .child(content)
}
fn modifier_hint(label: &str, key: String, p: Palette) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(13.))
        .text_color(rgb(p.muted))
        .child(label.to_string())
        .child(
            div()
                .h(px(24.))
                .px_2()
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .border_1()
                .border_color(rgb(p.caps_signal_ink))
                .bg(rgb(p.keycap_face))
                .text_size(px(12.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(p.caps_signal_ink))
                .gap_1()
                .child(div().size(px(5.)).rounded_full().bg(rgb(p.caps_signal_ink)))
                .child(key),
        )
}
fn info_row(label: &str, keys: &str, p: Palette, border: bool) -> impl IntoElement {
    div()
        .px_4()
        .min_h(px(42.))
        .py_2()
        .gap_4()
        .flex()
        .items_center()
        .justify_between()
        .text_sm()
        .when(border, |s| s.border_t_1().border_color(rgba(p.border)))
        .child(label.to_string())
        .child(div().text_color(rgb(p.muted)).child(keys.to_string()))
}
fn icon(glyph: &str, size: f32) -> impl IntoElement {
    div()
        .font_family("Segoe Fluent Icons")
        .text_size(px(size))
        .child(glyph.to_string())
}
fn blend(a: u32, b: u32, progress: f32) -> gpui::Rgba {
    mix(rgba(a), rgba(b), progress)
}
fn mix(a: gpui::Rgba, b: gpui::Rgba, progress: f32) -> gpui::Rgba {
    let t = progress.clamp(0., 1.);
    gpui::Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}
fn rgba_from_rgb(color: u32, alpha: u32) -> u32 {
    ((color & 0x00FF_FFFF) << 8) | (alpha & 0xFF)
}
fn rgba_with_alpha(color: u32, alpha: u32) -> u32 {
    (color & 0xFFFF_FF00) | (alpha & 0xFF)
}
fn key_display(key: &str, language: Language) -> String {
    match key {
        "caps_lock" => tr(language, "caps_lock").into(),
        "mouse_left" => tr(language, "鼠标左键").into(),
        "mouse_right" => tr(language, "鼠标右键").into(),
        "mouse_middle" => tr(language, "鼠标中键").into(),
        "wheel_up" => tr(language, "滚轮上下").into(),
        "wheel_down" => tr(language, "滚轮向下").into(),
        "semicolon" => ";".into(),
        "left_bracket" => "[".into(),
        "right_bracket" => "]".into(),
        "slash" => "/".into(),
        "comma" => ",".into(),
        "period" => ".".into(),
        "space" => "Space".into(),
        "tab" => "Tab".into(),
        "backspace" => "Backspace".into(),
        "delete" => "Delete".into(),
        "escape" => "Esc".into(),
        "enter" => "Enter".into(),
        other => other.to_uppercase(),
    }
}
fn chord_label(chord: &Chord, language: Language) -> String {
    let mut parts = normalized_modifiers(chord)
        .iter()
        .map(|m| {
            match m {
                Modifier::Ctrl => "Ctrl",
                Modifier::Shift => "Shift",
                Modifier::Alt => "Alt",
                Modifier::Win => "Win",
                Modifier::LeftCtrl => tr(language, "left Ctrl"),
                Modifier::RightCtrl => tr(language, "right Ctrl"),
                Modifier::LeftShift => tr(language, "left Shift"),
                Modifier::RightShift => tr(language, "right Shift"),
                Modifier::LeftAlt | Modifier::RightAlt => "Alt",
                Modifier::LeftWin => tr(language, "left Win"),
                Modifier::RightWin => tr(language, "right Win"),
            }
            .to_string()
        })
        .collect::<Vec<_>>();
    parts.push(key_display(&chord.key, language));
    parts.join(" + ")
}

fn shortcut_label(binding: &Binding, language: Language) -> String {
    let parts = binding
        .trigger
        .iter()
        .map(|chord| chord_label(chord, language))
        .collect::<Vec<_>>()
        .join(" → ");
    format!("Caps + {parts}")
}
fn window_shortcut_label(binding: &Binding, caps: bool, language: Language) -> String {
    let chord = binding
        .trigger
        .first()
        .map(|chord| chord_label(chord, language))
        .unwrap_or_default();
    if caps {
        format!("Caps + {chord}")
    } else {
        chord
    }
}
fn action_key(profile: &Profile, id: &str, language: Language) -> String {
    primary_binding(profile, id)
        .and_then(|b| b.trigger.last())
        .map(|chord| chord_label(chord, language))
        .unwrap_or_else(|| "—".into())
}
fn keypad(keys: [String; 4], p: Palette, wide: bool) -> impl IntoElement {
    let key = |label: &str, arrow: &str| {
        div()
            .relative()
            .w(px(if wide { 88. } else { 78. }))
            .h(px(62.))
            .flex()
            .flex_shrink_0()
            .justify_center()
            .child(
                div()
                    .absolute()
                    .top(px(5.))
                    .left_0()
                    .right_0()
                    .h(px(57.))
                    .rounded(px(10.))
                    .bg(rgb(p.keycap_edge)),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(57.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(rgba(p.border))
                    .bg(rgb(p.keycap_face))
                    .text_color(rgb(p.text))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .line_height(px(20.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(label.to_string()),
                    )
                    .child(
                        div()
                            .line_height(px(14.))
                            .text_color(rgb(p.muted))
                            .child(icon(arrow, 13.)),
                    ),
            )
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .pt_3()
        .child(key(&keys[0], "\u{E70E}"))
        .child(
            div()
                .flex()
                .gap_1()
                .child(key(&keys[1], "\u{E76B}"))
                .child(key(&keys[2], "\u{E70D}"))
                .child(key(&keys[3], "\u{E76C}")),
        )
}
fn material_from_setting(value: &str) -> WindowBackgroundAppearance {
    match value {
        "mica" => WindowBackgroundAppearance::MicaBackdrop,
        "mica_alt" => WindowBackgroundAppearance::MicaAltBackdrop,
        "solid" => WindowBackgroundAppearance::Opaque,
        // The Windows 11 Acrylic backdrop is selected by style_settings_window.
        // Use a transparent render target without legacy accent-policy Acrylic.
        _ => {
            if cfg!(windows) {
                WindowBackgroundAppearance::MicaBackdrop
            } else {
                WindowBackgroundAppearance::Blurred
            }
        }
    }
}

#[cfg(windows)]
fn apply_native_style(window: &Window, material: &str, dark: bool) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => {
            capselle_windows::style_settings_window(handle.hwnd.get(), material, dark)
        }
        _ => false,
    }
}
#[cfg(not(windows))]
fn apply_native_style(_: &Window, _: &str, _: bool) -> bool {
    true
}
#[cfg(windows)]
use capselle_windows::system_prefers_dark;

#[cfg(not(windows))]
fn system_prefers_dark() -> bool {
    false
}

impl Render for CapselleUi {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_rename_appearance(cx);
        if capselle_windows::take_keys_request() {
            self.navigate(Page::Keys, cx);
        }
        if self.applied_material != self.material {
            window.set_background_appearance(self.material);
            self.applied_material = self.material;
        }
        let style = (self.settings.material.clone(), self.dark_theme());
        if self.applied_window_style.as_ref() != Some(&style) {
            self.backdrop_supported = apply_native_style(window, &style.0, style.1);
            self.applied_window_style = Some(style);
        }
        let p = self.palette();
        let mut root = div()
            .id("root")
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .overflow_hidden()
            .font_family(match self.language {
                Language::En => "Segoe UI Variable Text",
                Language::ZhHk | Language::ZhTw => "Microsoft JhengHei UI",
                Language::Ja => "Yu Gothic UI",
                Language::Es | Language::Fr | Language::De => "Segoe UI",
                Language::Ko => "Malgun Gothic",
                _ => "Microsoft YaHei UI",
            })
            .on_key_down(cx.listener(Self::keyboard))
            .text_color(rgb(p.text));
        if self.settings.material == "solid" || !self.backdrop_supported {
            root = root.bg(rgba(p.window));
        }
        let content_background = if !self.backdrop_supported || self.settings.material == "solid" {
            p.window
        } else {
            let opacity = match self.settings.material.as_str() {
                "mica" | "mica_alt" => 0xC0,
                _ => 0x80,
            };
            rgba_with_alpha(p.window, opacity)
        };
        let body = match self.page {
            Page::Home => self
                .home(window.viewport_size().width >= px(1000.), cx)
                .into_any_element(),
            Page::Keys => self.key_rows(cx).into_any_element(),
            Page::Settings => self
                .settings(window.viewport_size().width >= px(1024.), cx)
                .into_any_element(),
        };
        let scroll_id = format!("{}-{}", self.page.index(), self.category.as_str());
        let page_body = div()
            .relative()
            .w_full()
            .max_w(px(1040.))
            .mx_auto()
            .pb_5()
            .child(body);
        let page = self.page;
        let page_body = if page == Page::Keys {
            page_body.into_any_element()
        } else {
            page_body
                .with_animation(
                    format!("page-enter-{}", self.page_revision),
                    Animation::new(Duration::from_millis(200)).with_easing(pane_ease),
                    |s, t| s.top(px(8. * (1. - t))).opacity(t),
                )
                .into_any_element()
        };
        let content = div()
            .id(format!("page-scroll-{scroll_id}"))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .child(page_body);
        // A client-area button needs both mouse messages. Keep the native caption
        // hit target on its sibling so Windows cannot consume the button press.
        let header = div()
            .h(px(68.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .child(
                div()
                    .id("title-drag")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .window_control_area(WindowControlArea::Drag)
                    .text_size(px(24.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(
                        div()
                            .relative()
                            .with_animation(
                                format!("page-title-{}", self.page_revision),
                                Animation::new(Duration::from_millis(170)).with_easing(pane_ease),
                                |style, progress| {
                                    style.top(px(4. * (1. - progress))).opacity(progress)
                                },
                            )
                            .child(self.page.label(self.language)),
                    ),
            )
            .child(self.close_button(cx));
        let recording = self.recording.is_some();
        root.child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .px_6()
                    .bg(rgba(content_background))
                    .child(header)
                    .when(self.page == Page::Keys, |s| {
                        s.child(
                            div()
                                .w_full()
                                .max_w(px(1040.))
                                .mx_auto()
                                .flex_shrink_0()
                                .child(self.editor_toolbar(cx)),
                        )
                    })
                    .child(content)
                    .when(recording || !self.notice.is_empty(), |s| {
                        let message = if recording {
                            self.tr("录制中，按 Esc 取消").to_string()
                        } else {
                            self.notice.clone()
                        };
                        let message_id = format!("status-message-{recording}-{}", message.len());
                        let (dot, fill, border, ink) = if recording {
                            (
                                p.accent,
                                rgba(p.accent_soft),
                                rgba(rgba_from_rgb(p.accent, 0x45)),
                                p.accent_ink,
                            )
                        } else {
                            (p.muted, rgba(p.surface_alt), rgba(p.border), p.muted)
                        };
                        s.child(
                            div().flex_shrink_0().pb_2().flex().child(
                                div()
                                    .id(message_id.clone())
                                    .relative()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_3()
                                    .py_2()
                                    .rounded(px(10.))
                                    .border_1()
                                    .border_color(border)
                                    .bg(fill)
                                    .text_size(px(13.))
                                    .text_color(rgb(ink))
                                    .child(div().size(px(6.)).rounded_full().bg(rgb(dot)))
                                    .child(message)
                                    .with_animation(
                                        message_id,
                                        Animation::new(Duration::from_millis(170))
                                            .with_easing(pane_ease),
                                        |style, progress| {
                                            style.top(px(5. * (1. - progress))).opacity(progress)
                                        },
                                    ),
                            ),
                        )
                    })
                    .when(self.dirty(), |s| s.child(self.draft_bar(cx))),
            )
            .when_some(self.confirmation.clone(), |root, kind| {
                // Draw above the deferred profile picker, keeping the scroll position and page visible.
                root.child(deferred(self.confirm(kind, cx)).with_priority(3))
            })
    }
}

fn config_dir() -> PathBuf {
    capselle_model::config_dir()
}
fn read_agent_status() -> std::result::Result<Status, String> {
    let response = agent_request(&Request::Status)?;
    if !response.ok {
        return Err(response.message);
    }
    response
        .status
        .filter(|status| status.running)
        .ok_or_else(|| "Capselle 后台未返回有效状态".into())
}
pub fn run() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let hidden = args.iter().any(|arg| arg == "--hidden");
    application().run(move |cx: &mut App| {
        let settings = read_settings(&config_dir()).unwrap_or_default();
        cx.set_reduce_motion(settings.reduce_motion || !settings.animations);
        let window_dark = match settings.theme.as_str() {
            "light" => false,
            "dark" => true,
            _ => system_prefers_dark(),
        };
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1080.), px(760.)),
                cx,
            ))),
            window_background: material_from_setting(&settings.material),
            focus: !hidden,
            show: !hidden,
            is_resizable: true,
            is_minimizable: true,
            window_min_size: Some(size(px(900.), px(620.))),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Capselle".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            app_id: Some("com.capselle.settings".into()),
            ..Default::default()
        };
        let window_material = settings.material.clone();
        cx.open_window(options, move |window, cx| {
            apply_native_style(window, &window_material, window_dark);
            let view = cx.new(CapselleUi::new);
            let weak_view = view.downgrade();
            window.on_window_should_close(cx, move |_, cx| {
                weak_view
                    .update(cx, |view, cx| view.close_window(cx))
                    .unwrap_or(true)
            });
            view.read(cx).focus.clone().focus(window, cx);
            view
        })
        .detach_and_log_err(cx);
        cx.activate(!hidden);
    });
}
