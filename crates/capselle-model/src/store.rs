use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn config_dir() -> PathBuf {
    std::env::var_os("CAPSELLE_CONFIG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Capselle")
        })
}
pub fn read_settings(root: &Path) -> Result<Settings> {
    let path = root.join("settings.toml");
    if !path.try_exists().map_err(|e| e.to_string())?
        && !backup_path(&path).try_exists().map_err(|e| e.to_string())?
    {
        return Ok(Settings::default());
    }
    let mut s = read_validated_fallback(&path, validate_settings)?;
    if s.active_profile == "builtin.mirror" {
        s.active_profile = "builtin.default".into();
    }
    Ok(s)
}
pub fn read_profile(root: &Path, id: &str) -> Result<Profile> {
    if id.starts_with("builtin.") {
        return preset(id);
    }
    if !valid_id(id) {
        return Err("Invalid profile id".into());
    }
    let path = root.join("profiles").join(format!("{id}.toml"));
    let mut p = read_validated_fallback(&path, |p| validate_profile(p, id))?;
    migrate_profile(&mut p);
    Ok(p)
}
fn validate_profile(profile: &Profile, id: &str) -> Result<()> {
    if profile.schema_version != SCHEMA_VERSION {
        return Err("Unsupported profile schema".into());
    }
    if profile.id != id || profile.kind != ProfileKind::Custom {
        return Err("Profile identity mismatch".into());
    }
    Ok(())
}
pub fn valid_id(id: &str) -> bool {
    let basic = !id.is_empty()
        && id.len() <= 100
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
        && !id.starts_with('.')
        && !id.contains("..")
        && !id.ends_with('.');
    if !basic {
        return false;
    }
    #[cfg(windows)]
    {
        let stem = id.split('.').next().unwrap_or_default();
        let upper = stem.to_ascii_uppercase();
        if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                upper
                    .strip_prefix(prefix)
                    .is_some_and(|n| n.len() == 1 && matches!(n.as_bytes()[0], b'1'..=b'9'))
            })
        {
            return false;
        }
    }
    true
}
pub fn read_toml_fallback<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    read_validated_fallback(path, |_| Ok(()))
}
fn validate_settings(s: &Settings) -> Result<()> {
    if s.schema_version != SCHEMA_VERSION {
        return Err("Unsupported settings schema".into());
    }
    if !["system", "dark", "light"].contains(&s.theme.as_str())
        || !["acrylic", "mica", "mica_alt", "solid"].contains(&s.material.as_str())
    {
        return Err("Invalid appearance setting".into());
    }
    Ok(())
}
fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("toml.bak")
}
fn read_validated_fallback<T: serde::de::DeserializeOwned>(
    path: &Path,
    validate: impl Fn(&T) -> Result<()>,
) -> Result<T> {
    let read = |candidate: &Path| {
        let bytes = fs::read(candidate).map_err(|e| e.to_string())?;
        decode_validated(&bytes, &validate)
    };
    read(path).or_else(|primary_error| read(&backup_path(path)).map_err(|_| primary_error))
}
pub fn save_settings(root: &Path, s: &Settings) -> Result<()> {
    validate_settings(s)?;
    atomic_write_validated(
        &root.join("settings.toml"),
        toml::to_string_pretty(s)
            .map_err(|e| e.to_string())?
            .as_bytes(),
        |bytes| decode_validated(bytes, validate_settings).is_ok(),
    )
}
fn profile_file_id(filename: &str) -> Option<&str> {
    for suffix in [".toml.bak", ".toml"] {
        if let Some((id, extension)) =
            filename.split_at_checked(filename.len().saturating_sub(suffix.len()))
            && (extension == suffix || cfg!(windows) && extension.eq_ignore_ascii_case(suffix))
        {
            return Some(id);
        }
    }
    None
}
pub fn save_profile(root: &Path, p: &Profile) -> Result<()> {
    if !valid_id(&p.id) || p.id.starts_with("builtin.") {
        return Err("Only custom profiles can be written".into());
    }
    validate_profile(p, &p.id)?;
    let profiles = root.join("profiles");
    #[cfg(windows)]
    if profiles.try_exists().map_err(|e| e.to_string())? {
        for entry in fs::read_dir(&profiles).map_err(|e| e.to_string())? {
            let name = entry.map_err(|e| e.to_string())?.file_name();
            let existing = name.to_str().and_then(profile_file_id);
            if existing.is_some_and(|id| id.eq_ignore_ascii_case(&p.id) && id != p.id) {
                return Err("Profile id aliases an existing profile on Windows".into());
            }
        }
    }
    atomic_write_validated(
        &profiles.join(format!("{}.toml", p.id)),
        toml::to_string_pretty(p)
            .map_err(|e| e.to_string())?
            .as_bytes(),
        |bytes| decode_validated(bytes, |stored| validate_profile(stored, &p.id)).is_ok(),
    )
}
/// Remove only a verified custom profile, after switching away from it.
pub fn delete_profile(root: &Path, id: &str) -> Result<()> {
    if read_profile(root, id)?.kind != ProfileKind::Custom
        || read_settings(root)?.active_profile == id
    {
        return Err("只能删除未启用的自定义方案".into());
    }
    let path = root.join("profiles").join(format!("{id}.toml"));
    let backup = backup_path(&path);
    let has_backup = backup.try_exists().map_err(|e| e.to_string())?;
    // Delete the primary first: a sharing violation or readonly file must
    // leave the recovery copy untouched. Keep exact bytes for rollback if
    // deleting the backup subsequently fails.
    let original = read_existing(&path).map_err(|e| e.to_string())?;
    if original.is_some() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    if has_backup && let Err(error) = fs::remove_file(&backup) {
        if let Some(bytes) = original
            && let Err(rollback) = write_new(&path, &bytes)
        {
            return Err(format!(
                "{error}; primary rollback failed: {rollback}; backup preserved at {}",
                backup.display()
            ));
        }
        return Err(error.to_string());
    }
    Ok(())
}

pub fn list_profiles(root: &Path) -> Vec<Profile> {
    let mut p = ["default", "vim"]
        .into_iter()
        .filter_map(|id| preset(id).ok())
        .collect::<Vec<_>>();
    let builtins = p.len();
    let mut seen = std::collections::HashSet::new();
    if let Ok(entries) = fs::read_dir(root.join("profiles")) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if let Some(id) = name.to_str().and_then(profile_file_id)
                && seen.insert(id.to_owned())
                && let Ok(profile) = read_profile(root, id)
                && profile.kind == ProfileKind::Custom
            {
                p.push(profile);
            }
        }
    }
    p[builtins..].sort_by(|a, b| b.id.cmp(&a.id));
    p
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    atomic_write_validated(path, bytes, |_| true)
}
fn decode_validated<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
    validate: impl Fn(&T) -> Result<()>,
) -> Result<T> {
    let value = toml::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    validate(&value)?;
    Ok(value)
}
fn read_existing(path: &Path) -> std::io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = fs::File::create_new(path)?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}
fn replace_bytes(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("tmp-{}", new_id()));
    write_new(&tmp, bytes)?;
    replace_file(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}
fn atomic_write_validated(path: &Path, bytes: &[u8], valid: impl Fn(&[u8]) -> bool) -> Result<()> {
    if let Some(p) = path.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?
    }
    let result = (|| {
        let backup = backup_path(path);
        let previous = read_existing(path)?.filter(|b| valid(b));
        let original_backup = read_existing(&backup)?;
        // Keep a valid recovery copy if the primary is missing or damaged.
        if previous.is_none() && original_backup.as_deref().is_some_and(valid) {
            return replace_bytes(path, bytes);
        }
        let recovery = previous.as_deref().unwrap_or(bytes);
        if original_backup.as_deref() == Some(recovery) {
            return replace_bytes(path, bytes);
        }
        replace_bytes(&backup, recovery)?;
        if let Err(error) = replace_bytes(path, bytes) {
            let rollback = match original_backup {
                Some(original) => replace_bytes(&backup, &original),
                None => fs::remove_file(&backup),
            };
            if let Err(rollback) = rollback {
                return Err(std::io::Error::other(format!(
                    "{error}; backup rollback failed: {rollback}"
                )));
            }
            return Err(error);
        }
        Ok::<_, std::io::Error>(())
    })();
    result.map_err(|e| e.to_string())
}
#[cfg(windows)]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(a: *const u16, b: *const u16, flags: u32) -> i32;
    }
    let a = from
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect::<Vec<_>>();
    let b = to.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    if unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), 0x1 | 0x8) } == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}
#[cfg(not(windows))]
fn replace_file(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::rename(from, to)
}

#[derive(Clone, Debug)]
pub struct EditHistory {
    pub current: Profile,
    undo: Vec<Profile>,
    redo: Vec<Profile>,
}
impl EditHistory {
    pub fn new(p: Profile) -> Self {
        Self {
            current: p,
            undo: vec![],
            redo: vec![],
        }
    }
    pub fn apply(&mut self, edit: impl FnOnce(&mut Profile)) -> bool {
        let next = self.current.edit(edit);
        self.stage(next)
    }
    /// Drafts keep their source identity through undo, redo and conflict resolution.
    pub fn stage(&mut self, next: Profile) -> bool {
        if next == self.current {
            return false;
        }
        self.undo.push(self.current.clone());
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.current = next;
        true
    }
    pub fn undo(&mut self) -> bool {
        if let Some(p) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.current, p));
            true
        } else {
            false
        }
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn redo(&mut self) -> bool {
        if let Some(p) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.current, p));
            true
        } else {
            false
        }
    }
}
