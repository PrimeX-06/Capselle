//! Platform services. GPUI is deliberately absent from this dependency graph.
#[cfg(all(windows, debug_assertions))]
pub mod caps_trace;
#[cfg(windows)]
mod hook;
#[cfg(windows)]
mod ipc;
#[cfg(windows)]
mod native;
pub mod protocol;
pub mod window_ops;
#[cfg(windows)]
pub use {hook::*, ipc::*, native::*};
#[cfg(not(windows))]
pub fn system_accent_color() -> u32 {
    0x5874C9
}
pub const INJECTED_TAG: usize = 0x4341_5053_454c_4c45;

/// Explorer stores AccentColorMenu as ABGR; GPUI and COLORREF helpers use RGB.
pub fn accent_color_from_registry(value: u32) -> u32 {
    ((value & 0x0000_00FF) << 16) | (value & 0x0000_FF00) | ((value >> 16) & 0x0000_00FF)
}
