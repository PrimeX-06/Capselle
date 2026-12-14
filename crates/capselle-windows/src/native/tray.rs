use super::*;
use std::cell::Cell;
use windows_sys::Win32::UI::{Controls::*, Input::KeyboardAndMouse::*};

const WIDTH: i32 = 248;
const HEIGHT: i32 = 228;
const ROW_HEIGHT: i32 = 38;
const ITEMS: [(i32, u32, &str, [&str; 4]); 4] = [
    (
        58,
        TRAY_SETTINGS,
        "\u{E8A7}",
        [
            "Open Capselle",
            "打开 Capselle",
            "開啟 Capselle",
            "開啟 Capselle",
        ],
    ),
    (
        96,
        TRAY_KEYS,
        "\u{E765}",
        ["Key Editor", "键位编辑", "鍵位編輯", "按鍵編輯"],
    ),
    (
        134,
        TRAY_RESTART,
        "\u{E72C}",
        [
            "Restart Input Service",
            "重启输入服务",
            "重新啟動輸入服務",
            "重新啟動輸入服務",
        ],
    ),
    (
        182,
        TRAY_EXIT,
        "\u{E7E8}",
        [
            "Exit Capselle",
            "退出 Capselle",
            "結束 Capselle",
            "結束 Capselle",
        ],
    ),
];

// The Agent owns one popup. Its callbacks share the host's thread and never
// wait on the Agent's IPC server, including when Exit is selected.
pub(super) struct TrayMenu {
    hwnd: HWND,
    state: Box<MenuState>,
}

struct MenuState {
    dpi: i32,
    dark: bool,
    paused: bool,
    language: Cell<Language>,
    acrylic: bool,
    selected: Cell<Option<usize>>,
    pressed: Cell<Option<usize>>,
    result: Cell<Option<u32>>,
}

impl TrayMenu {
    pub(super) fn open(paused: bool, settings: &capselle_model::Settings) -> Result<Self, String> {
        let dark = match settings.theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => system_prefers_dark(),
        };
        unsafe {
            let mut cursor = POINT::default();
            if GetCursorPos(&mut cursor) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(monitor, &mut info) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let (mut dpi, mut dpi_y) = (96, 96);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
            let mut state = Box::new(MenuState {
                dpi: dpi as i32,
                dark,
                paused,
                language: Cell::new(settings.language.resolved()),
                acrylic: false,
                selected: Cell::new(None),
                pressed: Cell::new(None),
                result: Cell::new(None),
            });
            let work = info.rcWork;
            let (width, height, gap) = (state.px(WIDTH), state.px(HEIGHT), state.px(8));
            let x = if cursor.x + gap + width <= work.right {
                cursor.x + gap
            } else {
                cursor.x - width - gap
            };
            let y = if cursor.y - gap - height >= work.top {
                cursor.y - height - gap
            } else {
                cursor.y + gap
            };
            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                wide("STATIC").as_ptr(),
                wide("Capselle Tray").as_ptr(),
                WS_POPUP,
                x.min(work.right - width - gap).max(work.left + gap),
                y.min(work.bottom - height - gap).max(work.top + gap),
                width,
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                GetModuleHandleW(std::ptr::null()),
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let material = if settings.material == "solid" {
                "solid"
            } else {
                "acrylic"
            };
            state.acrylic = apply_backdrop(hwnd, material, dark) && material == "acrylic";
            let corner = DWMWCP_ROUND;
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&corner as *const i32).cast(),
                size_of::<i32>() as u32,
            );
            if SetWindowSubclass(
                hwnd,
                Some(menu_proc),
                1,
                std::ptr::from_ref(&*state) as usize,
            ) == 0
            {
                let error = std::io::Error::last_os_error();
                DestroyWindow(hwnd);
                return Err(error.to_string());
            }
            BufferedPaintInit();
            let menu = Self { hwnd, state };
            ShowWindow(hwnd, SW_SHOWNORMAL);
            menu.activate();
            UpdateWindow(hwnd);
            Ok(menu)
        }
    }

    pub(super) fn activate(&self) {
        unsafe {
            SetForegroundWindow(self.hwnd);
        }
    }

    pub(super) fn set_language(&self, language: Language) {
        self.state.language.set(language);
        unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 0) };
    }

    pub(super) fn result(&self) -> Option<u32> {
        self.state.result.get()
    }
}

impl Drop for TrayMenu {
    fn drop(&mut self) {
        unsafe {
            RemoveWindowSubclass(self.hwnd, Some(menu_proc), 1);
            DestroyWindow(self.hwnd);
            BufferedPaintUnInit();
        }
    }
}

impl MenuState {
    fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }

    fn hit(&self, pos: LPARAM) -> Option<usize> {
        let x = pos as i16 as i32;
        let y = (pos >> 16) as i16 as i32;
        if !(self.px(5)..self.px(WIDTH - 5)).contains(&x) {
            return None;
        }
        ITEMS
            .iter()
            .position(|&(top, ..)| (self.px(top)..self.px(top + ROW_HEIGHT)).contains(&y))
    }

    fn finish(&self, index: Option<usize>) {
        if self.result.get().is_none() {
            let command = index.map_or(0, |i| ITEMS[i].1);
            self.result.set(Some(command));
            // Wake the host after the callback returns. The command belongs to
            // this popup so a delayed notification cannot dismiss a new one.
            post_native(MENU_RESULT, 0);
        }
    }

    fn paint(&self, hwnd: HWND) {
        unsafe {
            let mut paint = PAINTSTRUCT::default();
            let target = BeginPaint(hwnd, &mut paint);
            let mut bounds = RECT::default();
            GetClientRect(hwnd, &mut bounds);
            let mut dc = std::ptr::null_mut();
            let buffer =
                BeginBufferedPaint(target, &bounds, BPBF_TOPDOWNDIB, std::ptr::null(), &mut dc);
            if buffer == 0 {
                dc = target;
            }
            let saved = SaveDC(dc);
            let color = |light: u32, dark: u32| {
                crate::accent_color_from_registry(if self.dark { dark } else { light })
            };
            let text = color(0x1b1b1b, 0xf3f3f3);
            let secondary = color(0x5d5d5d, 0xc5c5c5);
            let brush = GetStockObject(DC_BRUSH);
            SelectObject(dc, brush);
            SelectObject(dc, GetStockObject(NULL_PEN));
            SetBkMode(dc, TRANSPARENT as i32);
            // Buffered paint uses premultiplied BGRA. Only the surface lets the
            // system backdrop through. Text and hover states stay opaque.
            let surface = color(0xf6f6f6, 0x2c2c2c);
            SetDCBrushColor(dc, surface);
            FillRect(dc, &bounds, brush);
            let px = |n| self.px(n);
            let label = |x, top, height, face: &str, size, weight, tint, value: &str| {
                let font = CreateFontW(
                    -px(size),
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    0,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    0,
                    wide(face).as_ptr(),
                );
                let old = SelectObject(dc, font);
                SetTextColor(dc, tint);
                let mut rect = RECT {
                    left: px(x),
                    top: px(top),
                    right: px(WIDTH - 10),
                    bottom: px(top + height),
                };
                DrawTextW(
                    dc,
                    wide(value).as_ptr(),
                    -1,
                    &mut rect,
                    DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
                );
                SelectObject(dc, old);
                DeleteObject(font);
            };
            DrawIconEx(
                dc,
                px(14),
                px(14),
                brand_icon(px(24)),
                px(24),
                px(24),
                0,
                std::ptr::null_mut(),
                DI_NORMAL,
            );
            label(
                47,
                0,
                52,
                "Segoe UI Variable Text",
                15,
                600,
                text,
                "Capselle",
            );
            SetDCBrushColor(
                dc,
                if self.paused {
                    color(0x995900, 0xffc96a)
                } else {
                    color(0x107c41, 0x6ccb5f)
                },
            );
            let language = self.language.get();
            let face = language.text(
                "Segoe UI Variable Text",
                "Microsoft YaHei UI",
                "Microsoft JhengHei UI",
                "Microsoft JhengHei UI",
            );
            let status_x = if language == Language::En { 182 } else { 196 };
            Ellipse(dc, px(status_x - 13), px(23), px(status_x - 6), px(30));
            label(
                status_x,
                0,
                52,
                face,
                12,
                400,
                secondary,
                if self.paused {
                    language.text("Paused", "已暂停", "已暫停", "已暫停")
                } else {
                    language.text("Running", "运行中", "運作中", "執行中")
                },
            );
            SetDCBrushColor(dc, color(0xe2e2e2, 0x414141));
            for y in [52, 177] {
                FillRect(
                    dc,
                    &RECT {
                        left: px(12),
                        top: px(y),
                        right: px(WIDTH - 12),
                        bottom: px(y) + 1,
                    },
                    brush,
                );
            }
            for (index, &(top, _, glyph, [en, cn, hk, tw])) in ITEMS.iter().enumerate() {
                if self.selected.get() == Some(index) {
                    let pressed = self.pressed.get() == Some(index);
                    SetDCBrushColor(
                        dc,
                        if pressed {
                            color(0xe0e0e0, 0x474747)
                        } else {
                            color(0xeaeaea, 0x393939)
                        },
                    );
                    RoundRect(
                        dc,
                        px(5),
                        px(top + 1),
                        px(WIDTH - 5),
                        px(top + ROW_HEIGHT - 1),
                        px(10),
                        px(10),
                    );
                }
                label(
                    18,
                    top,
                    ROW_HEIGHT,
                    "Segoe Fluent Icons",
                    16,
                    400,
                    text,
                    glyph,
                );
                label(
                    47,
                    top,
                    ROW_HEIGHT,
                    face,
                    14,
                    400,
                    text,
                    language.text(en, cn, hk, tw),
                );
            }
            RestoreDC(dc, saved);
            if buffer != 0 {
                BufferedPaintSetAlpha(buffer, &bounds, 255);
                let mut pixels = std::ptr::null_mut();
                let mut stride = 0;
                if self.acrylic
                    && GetBufferedPaintBits(buffer, &mut pixels, &mut stride) == 0
                    && !pixels.is_null()
                    && stride >= bounds.right
                {
                    GdiFlush();
                    for y in 0..bounds.bottom {
                        let row = std::slice::from_raw_parts_mut(
                            pixels.add((y * stride) as usize),
                            bounds.right as usize,
                        );
                        for pixel in row {
                            if pixel.rgbRed == surface as u8
                                && pixel.rgbRed == pixel.rgbGreen
                                && pixel.rgbRed == pixel.rgbBlue
                            {
                                let tint = if self.dark { 31 } else { 174 };
                                pixel.rgbRed = tint;
                                pixel.rgbGreen = tint;
                                pixel.rgbBlue = tint;
                                pixel.rgbReserved = 180;
                            }
                        }
                    }
                }
                EndBufferedPaint(buffer, 1);
            }
            EndPaint(hwnd, &paint);
        }
    }
}

unsafe extern "system" fn menu_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    data: usize,
) -> LRESULT {
    // TrayMenu removes the subclass on this same thread before freeing the box.
    let state = unsafe { &*(data as *const MenuState) };
    match msg {
        // The default STATIC hit test passes clicks through to the window below.
        WM_NCHITTEST => return HTCLIENT as LRESULT,
        WM_ERASEBKGND => return 1,
        WM_PAINT => state.paint(hwnd),
        WM_CLOSE | WM_CANCELMODE => state.finish(None),
        WM_ACTIVATE if w as u16 == WA_INACTIVE as u16 => state.finish(None),
        WM_MOUSEMOVE => unsafe {
            let hit = state.hit(l);
            if state.selected.replace(hit) != hit {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        },
        WM_MOUSELEAVE => unsafe {
            state.selected.set(None);
            InvalidateRect(hwnd, std::ptr::null(), 0);
        },
        WM_LBUTTONDOWN => unsafe {
            state.pressed.set(state.hit(l));
            SetCapture(hwnd);
            InvalidateRect(hwnd, std::ptr::null(), 0);
        },
        WM_LBUTTONUP => unsafe {
            let pressed = state.pressed.take();
            ReleaseCapture();
            if pressed.is_some() && pressed == state.hit(l) {
                state.finish(pressed);
            }
            InvalidateRect(hwnd, std::ptr::null(), 0);
        },
        WM_KEYDOWN => {
            let count = ITEMS.len();
            let current = state.selected.get();
            match w as u16 {
                VK_ESCAPE => state.finish(None),
                VK_HOME => state.selected.set(Some(0)),
                VK_END => state.selected.set(Some(count - 1)),
                VK_DOWN => state
                    .selected
                    .set(Some(current.map_or(0, |i| (i + 1) % count))),
                VK_UP => state
                    .selected
                    .set(Some((current.unwrap_or(0) + count - 1) % count)),
                VK_RETURN | VK_SPACE => state.finish(current.or(Some(0))),
                _ => return unsafe { DefSubclassProc(hwnd, msg, w, l) },
            }
            unsafe {
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
        _ => return unsafe { DefSubclassProc(hwnd, msg, w, l) },
    }
    0
}
