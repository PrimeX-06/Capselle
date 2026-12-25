//! SID-restricted, local-only pipe. Lifecycle messages are <=4096 bytes.
use crate::{
    native::{current_language, wide},
    protocol::{Request, Response, Status},
};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::*, *},
    Storage::FileSystem::*,
    System::{Pipes::*, RemoteDesktop::ProcessIdToSessionId, Threading::*},
};
pub fn user_sid() -> Result<String, String> {
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let mut len = 0;
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut len);
        let mut data = vec![0usize; (len as usize).div_ceil(size_of::<usize>())];
        if GetTokenInformation(token, TokenUser, data.as_mut_ptr().cast(), len, &mut len) == 0 {
            CloseHandle(token);
            return Err(current_language()
                .text(
                    "Could not read the user SID.",
                    "无法读取用户 SID。",
                    "無法讀取使用者 SID。",
                    "無法讀取使用者 SID。",
                )
                .into());
        }
        let user = &*(data.as_ptr() as *const TOKEN_USER);
        let mut sid = std::ptr::null_mut();
        let ok = ConvertSidToStringSidW(user.User.Sid, &mut sid);
        CloseHandle(token);
        if ok == 0 {
            return Err(current_language()
                .text(
                    "Could not convert the user SID to text.",
                    "无法将用户 SID 转换为文本。",
                    "無法將使用者 SID 轉換為文字。",
                    "無法將使用者 SID 轉換為文字。",
                )
                .into());
        }
        let mut n = 0;
        while *sid.add(n) != 0 {
            n += 1
        }
        let result = String::from_utf16_lossy(std::slice::from_raw_parts(sid, n));
        LocalFree(sid.cast());
        Ok(result)
    }
}
pub fn pipe_name() -> Result<String, String> {
    let mut session = 0;
    if unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) } == 0 {
        return Err(current_language()
            .text(
                "Could not identify the Windows session.",
                "无法识别 Windows 会话。",
                "無法識別 Windows 工作階段。",
                "無法識別 Windows 工作階段。",
            )
            .into());
    }
    let mut name = format!(r"\\.\pipe\Capselle.{}.{}", user_sid()?, session);
    let namespace = instance_namespace();
    if !namespace.is_empty() {
        name.push('.');
        name.push_str(&namespace);
    }
    Ok(name)
}
pub fn agent_mutex_name() -> Result<String, String> {
    Ok(pipe_name()?.replace(r"\\.\pipe\Capselle.", r"Local\Capselle.Agent."))
}
pub fn agent_is_running() -> Result<bool, String> {
    let name = wide(&agent_mutex_name()?);
    unsafe {
        let handle = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, name.as_ptr());
        if handle.is_null() {
            return match GetLastError() {
                ERROR_FILE_NOT_FOUND => Ok(false),
                _ => Err(std::io::Error::last_os_error().to_string()),
            };
        }
        CloseHandle(handle);
        Ok(true)
    }
}
pub fn instance_namespace() -> String {
    std::env::var("CAPSELLE_IPC_NAMESPACE")
        .ok()
        .map(|value| {
            value
                .chars()
                .filter(|character| character.is_ascii_alphanumeric() || *character == '_')
                .take(48)
                .collect()
        })
        .unwrap_or_default()
}
pub fn ensure_agent_ready() -> Result<Status, String> {
    if let Ok(response) = request(&Request::Status)
        && response.ok
        && let Some(status) = response.status
        && status.running
    {
        return Ok(status);
    }

    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut child = Command::new(executable)
        .args(["--agent", "--hidden"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            let message = current_language().text(
                "Could not start the Capselle service.",
                "无法启动 Capselle 后台。",
                "無法啟動 Capselle 背景服務。",
                "無法啟動 Capselle 背景服務。",
            );
            format!("{message} {error}")
        })?;
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut child_status = None;
    loop {
        if let Ok(response) = request(&Request::Status)
            && response.ok
            && let Some(status) = response.status
            && status.running
        {
            return Ok(status);
        }
        if child_status.is_none()
            && let Ok(Some(status)) = child.try_wait()
        {
            child_status = Some(status);
        }
        if Instant::now() >= deadline {
            break;
        }
        thread::sleep(Duration::from_millis(50));
    }
    if child_status.is_none() {
        let _ = child.kill();
        let _ = child.wait();
    }
    let mut diagnostic = String::new();
    if let Some(stderr) = child.stderr.as_mut() {
        let _ = stderr.read_to_string(&mut diagnostic);
    }
    let detail = diagnostic.trim();
    let language = current_language();
    if !detail.is_empty() {
        let message = language.text(
            "The background service failed to start.",
            "后台启动失败。",
            "背景服務啟動失敗。",
            "背景服務啟動失敗。",
        );
        return Err(format!("{message} {detail}"));
    }
    if let Some(status) = child_status {
        let message = language.text(
            "The background service exited.",
            "后台进程已退出。",
            "背景服務已結束。",
            "背景服務已結束。",
        );
        return Err(format!("{message} {status}"));
    }
    Err(language.text(
        "The background service did not report mapping status within 5 seconds and was stopped.",
        "后台在 5 秒内未报告键位映射状态，已停止未就绪进程。",
        "背景服務未能在 5 秒內回報按鍵對應狀態，已停止運作。",
        "背景服務未在 5 秒內回報按鍵對應狀態，已停止執行。",
    ).into())
}
pub fn activate_mapping() -> Result<Status, String> {
    let status = ensure_agent_ready()?;
    if !status.paused {
        return Ok(status);
    }
    set_mapping_paused(false)
}

pub fn set_mapping_paused(paused: bool) -> Result<Status, String> {
    let command = if paused {
        Request::Pause
    } else {
        Request::Resume
    };
    let response = request(&command)?;
    if !response.ok {
        let message = current_language().text(
            "Could not change keyboard mapping state.",
            "无法切换键位映射状态。",
            "無法切換按鍵對應狀態。",
            "無法切換按鍵對應狀態。",
        );
        return Err(format!("{message} {}", response.message));
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Ok(response) = request(&Request::Status)
            && response.ok
            && let Some(status) = response.status
            && status.running
            && status.paused == paused
        {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            return Err(current_language()
                .text(
                    "The background service did not apply the mapping state change.",
                    "后台未能切换键位映射状态。",
                    "背景服務未能切換按鍵對應狀態。",
                    "背景服務未能切換按鍵對應狀態。",
                )
                .into());
        }
        thread::sleep(Duration::from_millis(25));
    }
}
pub fn client_rejected_message() -> &'static str {
    current_language().text(
        "Could not verify the client’s identity.",
        "无法验证客户端身份。",
        "無法驗證用戶端身分。",
        "無法驗證用戶端身分。",
    )
}
pub struct PipeServer {
    handle: HANDLE,
}
impl PipeServer {
    pub fn bind() -> Result<Self, String> {
        unsafe {
            let sid = user_sid()?;
            let name = wide(&pipe_name()?);
            let sddl = wide(&format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)S:(ML;;NW;;;ME)"));
            let mut sd = std::ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                1,
                &mut sd,
                std::ptr::null_mut(),
            ) == 0
            {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let sa = SECURITY_ATTRIBUTES {
                nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: sd,
                bInheritHandle: 0,
            };
            let handle = CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_MESSAGE | PIPE_READMODE_MESSAGE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                4096,
                4096,
                1000,
                &sa,
            );
            LocalFree(sd);
            if handle == INVALID_HANDLE_VALUE {
                return Err(std::io::Error::last_os_error().to_string());
            }
            Ok(Self { handle })
        }
    }
    pub fn serve(self, mut handler: impl FnMut(Request, u32) -> Response) -> bool {
        unsafe {
            let mut shutdown_acknowledged = false;
            loop {
                if ConnectNamedPipe(self.handle, std::ptr::null_mut()) == 0 {
                    match GetLastError() {
                        ERROR_PIPE_CONNECTED => {}
                        // A client may open and leave between Disconnect and Connect.
                        // Reset this instance instead of taking the IPC service down.
                        ERROR_NO_DATA | ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED => {
                            DisconnectNamedPipe(self.handle);
                            continue;
                        }
                        _ => break,
                    }
                }
                let mut pid = 0;
                let authenticated = GetNamedPipeClientProcessId(self.handle, &mut pid) != 0
                    && same_user(pid).unwrap_or(false);
                let mut shutdown = false;
                let response = if authenticated {
                    let mut bytes = [0u8; 4096];
                    let mut len = 0;
                    if ReadFile(
                        self.handle,
                        bytes.as_mut_ptr(),
                        4096,
                        &mut len,
                        std::ptr::null_mut(),
                    ) != 0
                        && len > 0
                    {
                        match serde_json::from_slice::<Request>(&bytes[..len as usize]) {
                            Ok(request) => {
                                shutdown = matches!(request, Request::Shutdown);
                                handler(request, pid)
                            }
                            Err(e) => Response {
                                ok: false,
                                message: format!(
                                    "{} {e}",
                                    current_language().text(
                                        "Invalid request.",
                                        "请求无效。",
                                        "要求無效。",
                                        "要求無效。",
                                    )
                                ),
                                status: None,
                            },
                        }
                    } else {
                        Response {
                            ok: false,
                            message: current_language()
                                .text(
                                    "Invalid request size.",
                                    "请求大小无效。",
                                    "要求大小無效。",
                                    "要求大小無效。",
                                )
                                .into(),
                            status: None,
                        }
                    }
                } else {
                    Response {
                        ok: false,
                        message: client_rejected_message().into(),
                        status: None,
                    }
                };
                let mut response_delivered = false;
                if let Ok(data) = serde_json::to_vec(&response) {
                    let mut written = 0;
                    response_delivered = WriteFile(
                        self.handle,
                        data.as_ptr(),
                        data.len().min(4096) as u32,
                        &mut written,
                        std::ptr::null_mut(),
                    ) != 0
                        && written as usize == data.len()
                        && FlushFileBuffers(self.handle) != 0;
                }
                DisconnectNamedPipe(self.handle);
                if shutdown && response.ok && response_delivered {
                    shutdown_acknowledged = true;
                    break;
                }
            }
            shutdown_acknowledged
        }
    }
}
unsafe impl Send for PipeServer {}
impl Drop for PipeServer {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.handle);
        }
    }
}
fn same_user(pid: u32) -> Result<bool, String> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return Ok(false);
        }
        let mut client = std::ptr::null_mut();
        let mut ours = std::ptr::null_mut();
        let ok = OpenProcessToken(process, TOKEN_QUERY, &mut client) != 0
            && OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut ours) != 0;
        CloseHandle(process);
        if !ok {
            if !client.is_null() {
                CloseHandle(client);
            }
            return Ok(false);
        }
        let mut a = [0usize; 128];
        let mut b = [0usize; 128];
        let mut len = 0;
        let valid = GetTokenInformation(client, TokenUser, a.as_mut_ptr().cast(), 1024, &mut len)
            != 0
            && GetTokenInformation(ours, TokenUser, b.as_mut_ptr().cast(), 1024, &mut len) != 0;
        let result = valid
            && EqualSid(
                (*(a.as_ptr() as *const TOKEN_USER)).User.Sid,
                (*(b.as_ptr() as *const TOKEN_USER)).User.Sid,
            ) != 0;
        CloseHandle(client);
        CloseHandle(ours);
        Ok(result)
    }
}
pub fn request(request: &Request) -> Result<Response, String> {
    use std::os::windows::fs::OpenOptionsExt;
    let name = pipe_name()?;
    let deadline = Instant::now() + Duration::from_millis(500);
    let mut file = loop {
        match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION)
            .open(&name)
        {
            Ok(file) => break file,
            Err(error)
                if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32)
                    && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) => return Err(error.to_string()),
        }
    };
    let bytes = serde_json::to_vec(request).map_err(|e| e.to_string())?;
    file.write_all(&bytes).map_err(|e| e.to_string())?;
    let mut response = [0u8; 4096];
    let len = file.read(&mut response).map_err(|e| e.to_string())?;
    serde_json::from_slice(&response[..len]).map_err(|e| e.to_string())
}
