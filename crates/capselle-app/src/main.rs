#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use capselle_windows::{
    activate_mapping, current_language, protocol::Request, request, show_startup_error,
};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--caps-trace") {
        #[cfg(debug_assertions)]
        {
            let enabled = match args.get(1).map(String::as_str) {
                Some("on") => Some(true),
                Some("off") => Some(false),
                Some("status") | None => None,
                _ => {
                    eprintln!("Usage: capselle --caps-trace [on|off|status]");
                    std::process::exit(2);
                }
            };
            match request(&Request::CapsTrace { enabled }) {
                Ok(reply) if reply.ok => {
                    println!("{}", reply.message);
                    return;
                }
                Ok(reply) => eprintln!("{}", reply.message),
                Err(error) => eprintln!("Start the debug Agent first. {error}"),
            }
        }
        std::process::exit(1);
    }
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        let language = current_language();
        let settings = language.text(
            "Open settings and enable keyboard mapping",
            "打开设置并启用键位映射",
            "開啟設定並啟用按鍵對應",
            "開啟設定並啟用按鍵對應",
        );
        println!(
            "Capselle\n\n{}",
            language.text("Usage:", "用法：", "用法：", "用法：")
        );
        for (command, description) in [
            ("capselle.exe", settings),
            (
                "capselle.exe --agent --hidden",
                language.text(
                    "Start tray and keyboard mapping only",
                    "仅启动托盘和键位映射",
                    "只啟動通知區圖示及按鍵對應",
                    "只啟動通知區圖示與按鍵對應",
                ),
            ),
            ("capselle.exe --ui", settings),
            (
                "capselle.exe --cheatsheet",
                language.text(
                    "Open the key editor and enable mapping",
                    "打开键位编辑并启用映射",
                    "開啟鍵位編輯並啟用對應",
                    "開啟按鍵編輯並啟用對應",
                ),
            ),
            (
                "capselle.exe --version",
                language.text("Print version", "显示版本", "顯示版本", "顯示版本"),
            ),
        ] {
            println!("  {command:<30}{description}");
        }
        #[cfg(debug_assertions)]
        println!("  capselle --caps-trace [on|off|status]");
        return;
    }
    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("Capselle {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args
        .iter()
        .any(|arg| arg == "--shutdown-agent" || arg == "--end-capture")
    {
        if args.iter().any(|arg| arg == "--end-capture") {
            let _ = request(&Request::EndCapture);
        }
        if args.iter().any(|arg| arg == "--shutdown-agent") {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
            loop {
                match request(&Request::Shutdown) {
                    Ok(response) if response.ok => break,
                    Ok(_) if matches!(capselle_windows::agent_is_running(), Ok(false)) => break,
                    Err(_) if matches!(capselle_windows::agent_is_running(), Ok(false)) => break,
                    Err(_) if std::time::Instant::now() >= deadline => break,
                    _ => std::thread::sleep(std::time::Duration::from_millis(50)),
                }
            }
        }
        return;
    }
    if args.iter().any(|arg| arg == "--agent") {
        if let Err(error) = capselle_agent::run() {
            eprintln!("Capselle: {error}");
        }
        return;
    }

    if let Err(error) = activate_mapping() {
        let message = current_language().text(
            "Could not start keyboard mapping.",
            "无法启动键位映射。",
            "無法啟動按鍵對應。",
            "無法啟動按鍵對應。",
        );
        show_startup_error(&format!("{message}\n\n{error}"));
        return;
    }
    if !args.iter().any(|arg| arg == "--hidden")
        && capselle_windows::activate_settings_window(args.iter().any(|arg| arg == "--cheatsheet"))
    {
        return;
    }
    capselle_ui::run();
}
