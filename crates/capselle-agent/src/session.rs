use std::time::{Duration, Instant};

/// Retry recovery after Windows has returned to the input desktop. The input
/// thread owns the user's pause choice and restores it in the same command.
#[derive(Default)]
pub struct SessionRecovery {
    locked: bool,
    retry_at: Option<Instant>,
}

impl SessionRecovery {
    pub fn lock(&mut self) -> bool {
        if self.locked {
            return false;
        }
        self.locked = true;
        self.retry_at = None;
        true
    }

    pub fn unlock(&mut self, now: Instant) {
        if self.locked {
            self.locked = false;
            self.retry_at = Some(now);
        }
    }

    pub fn recover(
        &mut self,
        now: Instant,
        desktop_active: impl FnOnce() -> bool,
        restart: impl FnOnce() -> Result<(), String>,
    ) -> Option<Result<(), String>> {
        if self.locked || self.retry_at.is_none_or(|retry| retry > now) || !desktop_active() {
            return None;
        }
        self.retry_at = Some(now + Duration::from_secs(1));
        let result = restart();
        if result.is_ok() {
            self.retry_at = None;
        }
        Some(result)
    }
}
