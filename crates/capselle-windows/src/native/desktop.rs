use windows::{
    Win32::{
        System::{Com::*, Variant::VARIANT},
        UI::Shell::*,
    },
    core::{BSTR, Interface},
};

/// Ask the interactive desktop to open this installation's settings with the
/// desktop user's privileges. Only the two built-in destinations are allowed.
pub fn launch_desktop_settings(keys: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let file = BSTR::from(exe.to_string_lossy().as_ref());
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|error| error.to_string())?;
        let result = open_from_explorer(&file, keys);
        CoUninitialize();
        result.map_err(|error| {
            let message = super::current_language().text(
                "Windows could not open settings.",
                "Windows 桌面无法打开设置。",
                "Windows 桌面無法開啟設定。",
                "Windows 桌面無法開啟設定。",
            );
            format!("{message} {error}")
        })
    }
}

fn open_from_explorer(file: &BSTR, keys: bool) -> windows::core::Result<()> {
    let args = if keys { "--ui --cheatsheet" } else { "--ui" };
    unsafe {
        let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        let empty = VARIANT::default();
        let mut hwnd = 0;
        let desktop =
            windows.FindWindowSW(&empty, &empty, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
        let services: IServiceProvider = desktop.cast()?;
        let browser: IShellBrowser = services.QueryService(&SID_STopLevelBrowser)?;
        let view = browser.QueryActiveShellView()?;
        let background: IDispatch = view.GetItemObject(SVGIO_BACKGROUND)?;
        let folder: IShellFolderViewDual = background.cast()?;
        let shell: IShellDispatch2 = folder.Application()?.cast()?;
        let _ = CoAllowSetForegroundWindow(&shell, None);
        shell.ShellExecute(file, &args.into(), &empty, &"open".into(), &1i32.into())
    }
}
