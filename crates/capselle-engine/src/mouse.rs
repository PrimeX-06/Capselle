//! Fixed-capacity physical mouse/release ownership, independent of Windows.
#[derive(Default)]
pub struct MouseState {
    down: [bool; 2],
    owned: [bool; 2],
    active: Option<usize>,
}
impl MouseState {
    /// True only for a fresh physical down. A button held before Caps cannot begin.
    pub fn down(&mut self, button: usize) -> bool {
        if button >= 2 || self.down[button] {
            return false;
        }
        self.down[button] = true;
        true
    }
    pub fn own(&mut self, button: usize) {
        self.owned[button] = true;
        self.active = Some(button);
    }
    pub fn owned(&self, button: usize) -> bool {
        self.owned[button]
    }
    /// Return (consume release, end current drag).
    pub fn up(&mut self, button: usize) -> (bool, bool) {
        if button >= 2 {
            return (false, false);
        }
        self.down[button] = false;
        let consume = std::mem::take(&mut self.owned[button]);
        let end = self.active == Some(button);
        if end {
            self.active = None;
        }
        (consume, end)
    }
    /// Cancellation must NOT discard owned ups, even across pause/profile changes.
    pub fn cancel(&mut self) {
        self.active = None;
    }
    pub fn active(&self) -> bool {
        self.active.is_some()
    }
    /// Keep swallowing pointer motion until an owned physical button is released,
    /// even when its Caps/modifier prefix already ended the window operation.
    pub fn owns_held_button(&self) -> bool {
        (0..self.down.len()).any(|button| self.down[button] && self.owned[button])
    }
    pub fn quiescent(&self) -> bool {
        !self.down.iter().any(|v| *v) && !self.owned.iter().any(|v| *v)
    }
    pub fn any_down(&self) -> bool {
        self.down.iter().any(|v| *v)
    }
}
