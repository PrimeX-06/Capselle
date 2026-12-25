use super::{Palette, focus_ring, rgba_from_rgb};
use capselle_model::Language;
use gpui::{
    Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, FocusHandle,
    KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Role, ShapedLine,
    UTF16Selection, Window, canvas, div, fill, point, prelude::*, px, rgb, rgba,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

/// Single-line GPUI field. Indices are UTF-8 bytes internally and UTF-16 units for Windows IME.
pub(super) struct NameInput {
    pub focus: FocusHandle,
    pub text: String,
    pub error: String,
    palette: Palette,
    language: Language,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
    layout: Option<(ShapedLine, Pixels)>,
    scroll: Pixels,
    dragging: bool,
}

impl NameInput {
    pub fn new(name: &str, palette: Palette, language: Language, cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle().tab_stop(true),
            text: name.to_owned(),
            error: String::new(),
            palette,
            language,
            anchor: 0,
            cursor: name.len(),
            marked: None,
            layout: None,
            scroll: px(0.),
            dragging: false,
        }
    }

    pub fn composing(&self) -> bool {
        self.marked.is_some()
    }

    pub fn sync_appearance(
        &mut self,
        palette: Palette,
        language: Language,
        cx: &mut Context<Self>,
    ) {
        if self.palette != palette || self.language != language {
            for source in [
                "请输入方案名称",
                "已有同名方案，请换一个名称",
                "磁盘上的方案已更改，请重新载入后再编辑",
            ] {
                if self.error == super::tr(self.language, source) {
                    self.error = super::tr(language, source).into();
                    break;
                }
            }
            self.palette = palette;
            self.language = language;
            self.layout = None;
            cx.notify();
        }
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    fn utf16(&self, range: Range<usize>) -> Range<usize> {
        self.text[..range.start].encode_utf16().count()
            ..self.text[..range.end].encode_utf16().count()
    }

    fn bytes(text: &str, range: Range<usize>) -> Range<usize> {
        let index = |offset| {
            let mut units = 0;
            for (i, ch) in text.char_indices() {
                if units >= offset {
                    return i;
                }
                units += ch.len_utf16();
            }
            text.len()
        };
        index(range.start)..index(range.end.max(range.start))
    }

    fn replace(&mut self, range: Option<Range<usize>>, value: &str) -> Range<usize> {
        let range = range
            .map(|r| Self::bytes(&self.text, r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        let start = range.start;
        let value = value.replace(['\r', '\n', '\t'], " ");
        self.text.replace_range(range, &value);
        self.marked = None;
        self.cursor = start + value.len();
        self.anchor = self.cursor;
        self.error.clear();
        self.layout = None;
        start..self.cursor
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.composing() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;
        let selection = self.selection();
        let previous = || {
            self.text[..self.cursor]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i)
        };
        let next = || {
            self.cursor
                + self.text[self.cursor..]
                    .graphemes(true)
                    .next()
                    .map_or(0, str::len)
        };
        match key {
            "a" if mods.control => {
                self.anchor = 0;
                self.cursor = self.text.len();
            }
            "c" | "x" if mods.control && !selection.is_empty() => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.text[selection].to_owned()));
                if key == "x" {
                    self.replace(None, "");
                }
            }
            "v" if mods.control => {
                if let Some(item) = cx.read_from_clipboard() {
                    self.paste(item, window, cx);
                }
            }
            "backspace" | "delete" => {
                if selection.is_empty() {
                    self.anchor = if key == "backspace" {
                        previous()
                    } else {
                        next()
                    };
                }
                self.replace(None, "");
            }
            "left" | "right" | "home" | "end" => {
                let collapse = !mods.shift && !selection.is_empty();
                self.cursor = match key {
                    "home" => 0,
                    "end" => self.text.len(),
                    "left" if collapse => selection.start,
                    "right" if collapse => selection.end,
                    "left" => previous(),
                    _ => next(),
                };
                if !mods.shift {
                    self.anchor = self.cursor;
                }
            }
            _ => return,
        }
        window.notify_text_input_changed(&self.focus);
        window.prevent_default();
        cx.stop_propagation();
        cx.notify();
    }

    fn paint_text(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let p = self.palette;
        let style = window.text_style();
        let line = window.text_system().shape_line(
            self.text.clone().into(),
            style.font_size.to_pixels(window.rem_size()),
            &[style.to_run(self.text.len())],
            None,
        );
        let caret = line.x_for_index(self.cursor);
        let width = bounds.size.width - px(2.);
        self.scroll = self
            .scroll
            .min(caret)
            .min(line.width - width)
            .max(caret - width)
            .max(px(0.));
        let x = bounds.left() - self.scroll;
        let rect = |range: Range<usize>, top| {
            Bounds::from_corners(
                point(x + line.x_for_index(range.start), top),
                point(x + line.x_for_index(range.end) + px(1.), bounds.bottom()),
            )
        };
        if self.focus.is_focused(window) {
            let selection = self.selection();
            let color = if selection.is_empty() {
                rgb(p.accent_ink)
            } else {
                rgba(rgba_from_rgb(p.accent, 0x46))
            };
            window.paint_quad(fill(rect(selection, bounds.top()), color));
        }
        if let Some(marked) = &self.marked {
            window.paint_quad(fill(
                rect(marked.clone(), bounds.bottom() - px(1.)),
                rgb(p.accent_ink),
            ));
        }
        let _ = line.paint(
            point(x, bounds.top()),
            bounds.size.height,
            gpui::TextAlign::Left,
            None,
            window,
            cx,
        );
        self.layout = Some((line, x));
    }

    fn index_at(&self, x: Pixels) -> Option<usize> {
        let (line, left) = self.layout.as_ref()?;
        Some(line.closest_index_for_x(x - *left))
    }
}

impl EntityInputHandler for NameInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let bytes = Self::bytes(&self.text, range);
        *actual = Some(self.utf16(bytes.clone()));
        Some(self.text[bytes].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.utf16(self.selection()),
            reversed: self.cursor < self.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|range| self.utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace(range, text);
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let inserted = self.replace(range, text);
        if let Some(selection) = selection {
            let relative = Self::bytes(&self.text[inserted.clone()], selection);
            self.anchor = inserted.start + relative.start;
            self.cursor = inserted.start + relative.end;
        }
        self.marked = (!inserted.is_empty()).then_some(inserted);
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let (line, x) = self.layout.as_ref()?;
        let range = Self::bytes(&self.text, range);
        Some(Bounds::from_corners(
            point(*x + line.x_for_index(range.start), bounds.top()),
            point(*x + line.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let index = self.index_at(position.x)?;
        Some(self.text[..index].encode_utf16().count())
    }
}

impl Render for NameInput {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = self.palette;
        let field = cx.entity();
        let input = div()
            .id("profile-name")
            .role(Role::TextInput)
            .aria_label(super::tr(self.language, "方案名称"))
            .aria_value(self.text.clone())
            .track_focus(&self.focus)
            .cursor_text()
            .rounded_lg()
            .border_1()
            .border_color(rgba(p.border))
            .focus(move |s| s.border_color(rgb(p.accent)).shadow(focus_ring(p)))
            .bg(rgba(p.window))
            .text_color(rgb(p.text))
            .text_sm()
            .px_3()
            .py_2()
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|field, event: &MouseDownEvent, window, cx| {
                    field.focus.focus(window, cx);
                    if event.click_count >= 2 {
                        field.anchor = 0;
                        field.cursor = field.text.len();
                    } else if let Some(index) = field.index_at(event.position.x) {
                        field.cursor = index;
                        if !event.modifiers.shift {
                            field.anchor = index;
                        }
                        field.dragging = true;
                    }
                    window.notify_text_selection_changed(&field.focus);
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|field, event: &MouseMoveEvent, window, cx| {
                if field.dragging
                    && let Some(index) = field.index_at(event.position.x)
                {
                    field.cursor = index;
                    window.notify_text_selection_changed(&field.focus);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|field, _, _, _| field.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|field, _, _, _| field.dragging = false),
            )
            .child(
                div().overflow_hidden().child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, _, window, cx| {
                            window.handle_input(
                                &field.read(cx).focus,
                                ElementInputHandler::new(bounds, field.clone()),
                                cx,
                            );
                            field.update(cx, |input, cx| {
                                input.paint_text(bounds, window, cx);
                            });
                        },
                    )
                    .w_full()
                    .h(px(22.)),
                ),
            );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(input)
            .when(!self.error.is_empty(), |s| {
                s.child(
                    div()
                        .text_sm()
                        .text_color(rgb(p.danger))
                        .child(self.error.clone()),
                )
            })
    }
}
