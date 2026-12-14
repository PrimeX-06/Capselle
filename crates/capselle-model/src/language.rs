use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "zh-HK")]
    ZhHk,
    #[serde(rename = "zh-TW")]
    ZhTw,
}

impl Language {
    /// Match Windows language tags by script and region, ignoring trailing extensions.
    pub fn from_locale(locale: &str) -> Self {
        let locale = locale.trim().to_ascii_lowercase();
        let mut parts = locale.split(['-', '_']);
        if parts.next() != Some("zh") {
            return Self::En;
        }
        match (parts.next(), parts.next()) {
            (Some("hk" | "mo"), _) | (Some("hant"), Some("hk" | "mo")) => Self::ZhHk,
            (Some("tw" | "hant" | "cht"), _) => Self::ZhTw,
            (None | Some("cn" | "sg" | "hans" | "chs"), _) => Self::ZhCn,
            _ => Self::En,
        }
    }

    pub fn resolved(self) -> Self {
        match self {
            Self::System => system_language(),
            language => language,
        }
    }

    pub fn text(
        self,
        en: &'static str,
        cn: &'static str,
        hk: &'static str,
        tw: &'static str,
    ) -> &'static str {
        match self.resolved() {
            Self::ZhCn => cn,
            Self::ZhHk => hk,
            Self::ZhTw => tw,
            Self::En | Self::System => en,
        }
    }
}

#[cfg(windows)]
fn system_language() -> Language {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn LCIDToLocaleName(lcid: u32, name: *mut u16, count: i32, flags: u32) -> i32;
    }

    const LOCALE_NAME_MAX_LENGTH: usize = 85;
    let mut name = [0u16; LOCALE_NAME_MAX_LENGTH];
    // A LANGID with the default sort order is an LCID. The buffer length and
    // the returned character count both include space for the terminating NUL.
    let count = unsafe {
        let lcid = u32::from(GetUserDefaultUILanguage());
        LCIDToLocaleName(lcid, name.as_mut_ptr(), name.len() as i32, 0)
    };
    if count <= 1 {
        return Language::En;
    }
    Language::from_locale(&String::from_utf16_lossy(&name[..count as usize - 1]))
}

#[cfg(not(windows))]
fn system_language() -> Language {
    Language::En
}
