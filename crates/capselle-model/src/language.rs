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
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "es")]
    Es,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "ko")]
    Ko,
}

impl Language {
    /// Match Windows language tags by script and region, ignoring trailing extensions.
    pub fn from_locale(locale: &str) -> Self {
        let locale = locale.trim().to_ascii_lowercase();
        let mut parts = locale.split(['-', '_']);
        let Some(primary) = parts.next() else {
            return Self::En;
        };
        if primary == "ja" {
            return Self::Ja;
        }
        if primary == "es" {
            return Self::Es;
        }
        if primary == "fr" {
            return Self::Fr;
        }
        if primary == "de" {
            return Self::De;
        }
        if primary == "ko" {
            return Self::Ko;
        }
        if primary != "zh" {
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
        self.text_localized(
            en,
            cn,
            hk,
            tw,
            translated_text(Self::Ja, en, en),
            translated_text(Self::Es, en, en),
            translated_text(Self::Fr, en, en),
            translated_text(Self::De, en, en),
            translated_text(Self::Ko, en, en),
        )
    }

    /// Select a static translation for all supported UI languages.
    /// Keeping translations static avoids allocation in hook callbacks.
    pub fn text_localized(
        self,
        en: &'static str,
        cn: &'static str,
        hk: &'static str,
        tw: &'static str,
        ja: &'static str,
        es: &'static str,
        fr: &'static str,
        de: &'static str,
        ko: &'static str,
    ) -> &'static str {
        match self.resolved() {
            Self::ZhCn => cn,
            Self::ZhHk => hk,
            Self::ZhTw => tw,
            Self::Ja => translated_text(self, ja, en),
            Self::Es => translated_text(self, es, en),
            Self::Fr => translated_text(self, fr, en),
            Self::De => translated_text(self, de, en),
            Self::Ko => translated_text(self, ko, en),
            Self::En | Self::System => en,
        }
    }
}

/// Static German and Korean translations for every fixed English source used
/// by model action names and the runtime, status, and CLI messages below.
const DE_KO_TRANSLATIONS: &[(&str, &str, &str)] = &[
    ("Move", "Bewegen", "이동"),
    ("Select", "Auswählen", "선택"),
    ("line", "Zeile", "줄"),
    ("character", "Zeichen", "글자"),
    ("word", "Wort", "단어"),
    (" to ", " bis ", "까지"),
    ("start of line", "Zeilenanfang", "줄 시작"),
    ("end of line", "Zeilenende", "줄 끝"),
    ("start of document", "Dokumentanfang", "문서 시작"),
    ("end of document", "Dokumentende", "문서 끝"),
    (
        "Select current word",
        "Aktuelles Wort auswählen",
        "현재 단어 선택",
    ),
    (
        "Select current line",
        "Aktuelle Zeile auswählen",
        "현재 줄 선택",
    ),
    (
        "Delete previous character",
        "Vorheriges Zeichen löschen",
        "이전 글자 삭제",
    ),
    (
        "Delete next character",
        "Nächstes Zeichen löschen",
        "다음 글자 삭제",
    ),
    (
        "Delete previous word",
        "Vorheriges Wort löschen",
        "이전 단어 삭제",
    ),
    (
        "Delete next word",
        "Nächstes Wort löschen",
        "다음 단어 삭제",
    ),
    (
        "Delete to start of line",
        "Bis zum Zeilenanfang löschen",
        "줄 시작까지 삭제",
    ),
    (
        "Delete to end of line",
        "Bis zum Zeilenende löschen",
        "줄 끝까지 삭제",
    ),
    (
        "Delete to start of document",
        "Bis zum Dokumentanfang löschen",
        "문서 시작까지 삭제",
    ),
    (
        "Delete to end of document",
        "Bis zum Dokumentende löschen",
        "문서 끝까지 삭제",
    ),
    (
        "Delete current line",
        "Aktuelle Zeile löschen",
        "현재 줄 삭제",
    ),
    (
        "Delete all content",
        "Gesamten Inhalt löschen",
        "전체 내용 삭제",
    ),
    ("Send Enter", "Eingabetaste senden", "Enter 키 보내기"),
    (
        "Insert line below",
        "Darunter eine neue Zeile einfügen",
        "아래에 새 줄 삽입",
    ),
    ("Toggle Caps Lock", "Caps Lock umschalten", "Caps Lock 전환"),
    (
        "Increase window opacity",
        "Fensterdeckkraft erhöhen",
        "창 불투명도 높이기",
    ),
    (
        "Decrease window opacity",
        "Fensterdeckkraft verringern",
        "창 불투명도 낮추기",
    ),
    ("Move window", "Fenster verschieben", "창 이동"),
    ("Resize window", "Fenstergröße ändern", "창 크기 조정"),
    (
        "Snap window left",
        "Fenster links andocken",
        "창을 왼쪽에 맞추기",
    ),
    (
        "Snap window right",
        "Fenster rechts andocken",
        "창을 오른쪽에 맞추기",
    ),
    (
        "Maximize / restore",
        "Maximieren / wiederherstellen",
        "최대화 / 복원",
    ),
    (
        "Move to previous monitor",
        "Auf den vorherigen Monitor verschieben",
        "이전 모니터로 이동",
    ),
    (
        "Move to next monitor",
        "Auf den nächsten Monitor verschieben",
        "다음 모니터로 이동",
    ),
    (
        "Toggle always on top",
        "Immer im Vordergrund umschalten",
        "항상 위에 표시 전환",
    ),
    (
        "Minimize current window",
        "Aktuelles Fenster minimieren",
        "현재 창 최소화",
    ),
    ("Cursor", "Cursorbewegung", "커서 이동"),
    ("Text Selection", "Textauswahl", "텍스트 선택"),
    ("Editing", "Bearbeiten", "편집"),
    ("Window", "Fenster", "창 관리"),
    ("System", "System", "시스템"),
    ("More…", "Mehr…", "더 보기…"),
    ("Send keys", "Tasten senden", "키 입력 보내기"),
    ("Open", "Öffnen", "열기"),
    ("Run program", "Programm ausführen", "프로그램 실행"),
    ("Run command", "Befehl ausführen", "명령 실행"),
    ("Action sequence", "Aktionsfolge", "동작 시퀀스"),
    ("Enter layer", "Ebene betreten", "레이어 진입"),
    ("Leave layer", "Ebene verlassen", "레이어 나가기"),
    ("Switch layer", "Ebene wechseln", "레이어 전환"),
    ("Continue", "Fortfahren", "계속"),
    ("Block", "Blockieren", "차단"),
    ("No action", "Keine Aktion", "동작 없음"),
    (
        "The active profile is invalid.",
        "Das aktive Profil ist ungültig.",
        "현재 프로필이 유효하지 않습니다.",
    ),
    (
        "Could not set tray message permissions.",
        "Die Berechtigungen für Taskleistenmeldungen konnten nicht festgelegt werden.",
        "트레이 메시지 권한을 설정하지 못했습니다.",
    ),
    (
        "Could not install the global keyboard hook.",
        "Der globale Tastatur-Hook konnte nicht installiert werden.",
        "전역 키보드 후크를 설치하지 못했습니다.",
    ),
    (
        "Could not initialize IPC.",
        "Die IPC-Kommunikation konnte nicht initialisiert werden.",
        "IPC를 초기화하지 못했습니다.",
    ),
    (
        "Caps · Esc to cancel\r\n\r\n",
        "Caps · Esc zum Abbrechen\r\n\r\n",
        "Caps · Esc로 취소\r\n\r\n",
    ),
    (
        "Capselle timed out while stopping keyboard mapping.",
        "Beim Beenden der Tastaturzuordnung ist bei Capselle eine Zeitüberschreitung aufgetreten.",
        "Capselle에서 키 매핑을 중지하는 중 시간이 초과되었습니다.",
    ),
    (
        "Capselle · Caps navigation",
        "Capselle · Caps-Navigation",
        "Capselle · Caps 내비게이션",
    ),
    (
        "Could not confirm shutdown with the settings window.",
        "Das Herunterfahren konnte über das Einstellungsfenster nicht bestätigt werden.",
        "설정 창에서 종료를 확인하지 못했습니다.",
    ),
    (
        "Could not convert the user SID to text.",
        "Die Benutzer-SID konnte nicht in Text umgewandelt werden.",
        "사용자 SID를 텍스트로 변환하지 못했습니다.",
    ),
    (
        "Could not identify the Windows session.",
        "Die Windows-Sitzung konnte nicht ermittelt werden.",
        "Windows 세션을 확인하지 못했습니다.",
    ),
    (
        "Could not load settings.",
        "Die Einstellungen konnten nicht geladen werden.",
        "설정을 불러오지 못했습니다.",
    ),
    (
        "Could not load the profile.",
        "Das Profil konnte nicht geladen werden.",
        "프로필을 불러오지 못했습니다.",
    ),
    (
        "Could not open the startup registry key",
        "Der Autostart-Registrierungsschlüssel konnte nicht geöffnet werden",
        "시작 프로그램 레지스트리 키를 열지 못했습니다",
    ),
    (
        "Could not read the user SID.",
        "Die Benutzer-SID konnte nicht gelesen werden.",
        "사용자 SID를 읽지 못했습니다.",
    ),
    (
        "Could not change keyboard mapping state.",
        "Der Status der Tastaturzuordnung konnte nicht geändert werden.",
        "키 매핑 상태를 변경하지 못했습니다.",
    ),
    (
        "Could not start keyboard mapping.",
        "Die Tastaturzuordnung konnte nicht gestartet werden.",
        "키 매핑을 시작하지 못했습니다.",
    ),
    (
        "Could not start the Capselle service.",
        "Der Capselle-Dienst konnte nicht gestartet werden.",
        "Capselle 서비스를 시작하지 못했습니다.",
    ),
    (
        "Could not update startup settings.",
        "Die Autostarteinstellungen konnten nicht aktualisiert werden.",
        "시작 설정을 업데이트하지 못했습니다.",
    ),
    (
        "Could not update the startup registry key",
        "Der Autostart-Registrierungsschlüssel konnte nicht aktualisiert werden",
        "시작 프로그램 레지스트리 키를 업데이트하지 못했습니다",
    ),
    (
        "Could not verify the client’s identity.",
        "Die Identität des Clients konnte nicht überprüft werden.",
        "클라이언트의 신원을 확인하지 못했습니다.",
    ),
    ("English", "Englisch", "영어"),
    ("English (System)", "Englisch (System)", "영어 (시스템)"),
    (
        "File Explorer is unavailable.",
        "Der Datei-Explorer ist nicht verfügbar.",
        "파일 탐색기를 사용할 수 없습니다.",
    ),
    (
        "Input service restarted.",
        "Der Eingabedienst wurde neu gestartet.",
        "입력 서비스를 다시 시작했습니다.",
    ),
    (
        "Invalid profile. The previous profile is still active.",
        "Ungültiges Profil. Das vorherige Profil bleibt aktiv.",
        "프로필이 유효하지 않습니다. 이전 프로필을 계속 사용합니다.",
    ),
    (
        "Invalid request size.",
        "Ungültige Anforderungsgröße.",
        "요청 크기가 올바르지 않습니다.",
    ),
    (
        "Invalid request.",
        "Ungültige Anfrage.",
        "요청이 올바르지 않습니다.",
    ),
    (
        "Open settings and enable keyboard mapping",
        "Öffnen Sie die Einstellungen und aktivieren Sie die Tastaturzuordnung",
        "설정을 열고 키 매핑을 켜세요",
    ),
    (
        "Open the key editor and enable mapping",
        "Öffnen Sie den Tasten-Editor und aktivieren Sie die Zuordnung",
        "키 편집기를 열고 매핑을 켜세요",
    ),
    (
        "Opening targets is disabled in administrator mode.",
        "Das Öffnen von Zielen ist im Administratormodus deaktiviert.",
        "관리자 모드에서는 대상 열기가 비활성화됩니다.",
    ),
    (
        "Pass to Windows",
        "An Windows weitergeben",
        "Windows에 전달",
    ),
    ("Print version", "Version anzeigen", "버전 표시"),
    (
        "Running programs is disabled in administrator mode.",
        "Das Ausführen von Programmen ist im Administratormodus deaktiviert.",
        "관리자 모드에서는 프로그램 실행이 비활성화됩니다.",
    ),
    (
        "Select a valid binding in Capselle settings to record a key.",
        "Wählen Sie in den Capselle-Einstellungen eine gültige Zuordnung aus, um eine Taste aufzuzeichnen.",
        "Capselle 설정에서 유효한 매핑을 선택한 뒤 키를 기록하세요.",
    ),
    (
        "Settings could not open. Please reopen Capselle.",
        "Die Einstellungen konnten nicht geöffnet werden. Bitte starten Sie Capselle erneut.",
        "설정을 열지 못했습니다. Capselle을 다시 실행하세요.",
    ),
    (
        "Start tray and keyboard mapping only",
        "Nur Taskleiste und Tastaturzuordnung starten",
        "트레이와 키 매핑만 시작",
    ),
    (
        "The background service did not apply the mapping state change.",
        "Der Hintergrunddienst hat die Änderung des Zuordnungsstatus nicht übernommen.",
        "백그라운드 서비스가 키 매핑 상태 변경을 적용하지 않았습니다.",
    ),
    (
        "The background service exited.",
        "Der Hintergrunddienst wurde beendet.",
        "백그라운드 서비스가 종료되었습니다.",
    ),
    (
        "The background service failed to start.",
        "Der Hintergrunddienst konnte nicht gestartet werden.",
        "백그라운드 서비스를 시작하지 못했습니다.",
    ),
    (
        "The input service did not confirm the restart.",
        "Der Eingabedienst hat den Neustart nicht bestätigt.",
        "입력 서비스가 재시작을 확인하지 않았습니다.",
    ),
    (
        "The profile does not explicitly authorize this command.",
        "Das Profil autorisiert diesen Befehl nicht ausdrücklich.",
        "프로필에서 이 명령을 명시적으로 허용하지 않았습니다.",
    ),
    (
        "Too many keystrokes in one batch.",
        "Zu viele Tastenanschläge in einem Stapel.",
        "한 번에 너무 많은 키 입력이 있습니다.",
    ),
    (
        "Tray action failed.",
        "Die Taskleistenaktion ist fehlgeschlagen.",
        "트레이 작업에 실패했습니다.",
    ),
    (
        "Unlock Windows before restarting the input service.",
        "Entsperren Sie Windows, bevor Sie den Eingabedienst neu starten.",
        "입력 서비스를 다시 시작하기 전에 Windows 잠금을 해제하세요.",
    ),
    ("Usage:", "Verwendung:", "사용법:"),
    (
        "Windows could not open settings.",
        "Windows konnte die Einstellungen nicht öffnen.",
        "Windows에서 설정을 열지 못했습니다.",
    ),
    (
        "Windows could not open the target",
        "Windows konnte das Ziel nicht öffnen",
        "Windows에서 대상을 열지 못했습니다",
    ),
    (
        "Windows may have blocked input due to UIPI or desktop isolation.",
        "Windows hat die Eingabe möglicherweise aufgrund von UIPI oder Desktopisolation blockiert.",
        "UIPI 또는 데스크톱 격리로 인해 Windows가 입력을 차단했을 수 있습니다.",
    ),
    (
        "Segoe UI Variable Text",
        "Segoe UI Variable Text",
        "Segoe UI Variable Text",
    ),
    (
        "The background service did not report mapping status within 5 seconds and was stopped.",
        "Der Hintergrunddienst hat den Zuordnungsstatus nicht innerhalb von 5 Sekunden gemeldet und wurde beendet.",
        "백그라운드 서비스가 5초 안에 매핑 상태를 보고하지 않아 중지되었습니다.",
    ),
    (
        "Windows blocked simulated input; mapping is paused. Restart the input service to restore it.",
        "Windows hat die simulierte Eingabe blockiert; die Zuordnung ist pausiert. Starten Sie den Eingabedienst neu, um sie wiederherzustellen.",
        "Windows에서 입력 시뮬레이션을 차단해 매핑이 일시 중지되었습니다. 입력 서비스를 다시 시작해 복구하세요.",
    ),
];

fn translated_de_ko(language: Language, en: &'static str) -> Option<&'static str> {
    DE_KO_TRANSLATIONS.iter().find_map(|(source, de, ko)| {
        (*source == en).then_some(match language {
            Language::De => *de,
            Language::Ko => *ko,
            _ => return None,
        })
    })
}

/// Count of fixed model/runtime sources translated to German and Korean.
pub const DE_KO_TRANSLATION_SOURCE_COUNT: usize = DE_KO_TRANSLATIONS.len();

fn translated_text(language: Language, requested: &'static str, en: &'static str) -> &'static str {
    if requested != en {
        return requested;
    }
    let ja = match en {
        "Move" => "移動",
        "Select" => "選択",
        "line" => "行",
        "character" => "文字",
        "word" => "単語",
        " to " => "から",
        "start of line" => "行頭",
        "end of line" => "行末",
        "start of document" => "文書の先頭",
        "end of document" => "文書の末尾",
        "Select current word" => "現在の単語を選択",
        "Select current line" => "現在の行を選択",
        "Delete previous character" => "前の文字を削除",
        "Delete next character" => "次の文字を削除",
        "Delete previous word" => "前の単語を削除",
        "Delete next word" => "次の単語を削除",
        "Delete to start of line" => "行頭まで削除",
        "Delete to end of line" => "行末まで削除",
        "Delete to start of document" => "文書の先頭まで削除",
        "Delete to end of document" => "文書の末尾まで削除",
        "Delete current line" => "現在の行を削除",
        "Delete all content" => "すべての内容を削除",
        "Send Enter" => "Enterを送信",
        "Insert line below" => "下に新しい行を挿入",
        "Toggle Caps Lock" => "Caps Lockを切り替え",
        "Increase window opacity" => "ウィンドウの不透明度を上げる",
        "Decrease window opacity" => "ウィンドウの不透明度を下げる",
        "Move window" => "ウィンドウを移動",
        "Resize window" => "ウィンドウサイズを変更",
        "Snap window left" => "ウィンドウを左に配置",
        "Snap window right" => "ウィンドウを右に配置",
        "Maximize / restore" => "最大化／元に戻す",
        "Move to previous monitor" => "前のモニターに移動",
        "Move to next monitor" => "次のモニターに移動",
        "Toggle always on top" => "最前面表示を切り替え",
        "Minimize current window" => "現在のウィンドウを最小化",
        "Cursor" => "カーソル移動",
        "Text Selection" => "テキスト選択",
        "Editing" => "編集",
        "More…" => "その他…",
        "Send keys" => "キーを送信",
        "Open" => "開く",
        "Run program" => "プログラムを実行",
        "Run command" => "コマンドを実行",
        "Action sequence" => "アクションシーケンス",
        "Enter layer" => "レイヤーに入る",
        "Leave layer" => "レイヤーを終了",
        "Switch layer" => "レイヤーを切り替え",
        "Continue" => "続行",
        "Block" => "ブロック",
        "No action" => "操作なし",
        "The active profile is invalid." => "現在のプロファイルが無効です。",
        "Could not set tray message permissions." => "トレイ通知の権限を設定できませんでした。",
        "Could not install the global keyboard hook." => {
            "グローバルキーボードフックを設定できませんでした。"
        }
        "Could not initialize IPC." => "プロセス間通信を初期化できませんでした。",
        _ => return translated_runtime(language, en),
    };
    if language == Language::Ja {
        ja
    } else {
        translated_es_fr(language, en)
    }
}

fn translated_es_fr(language: Language, en: &'static str) -> &'static str {
    match (language, en) {
        (Language::Es, "Move") => "Mover",
        (Language::Es, "Select") => "Seleccionar",
        (Language::Es, "line") => "línea",
        (Language::Es, "character") => "carácter",
        (Language::Es, "word") => "palabra",
        (Language::Es, " to ") => " hasta ",
        (Language::Es, "start of line") => "inicio de línea",
        (Language::Es, "end of line") => "fin de línea",
        (Language::Es, "start of document") => "inicio del documento",
        (Language::Es, "end of document") => "final del documento",
        (Language::Es, "Select current word") => "Seleccionar la palabra actual",
        (Language::Es, "Select current line") => "Seleccionar la línea actual",
        (Language::Es, "Delete previous character") => "Eliminar el carácter anterior",
        (Language::Es, "Delete next character") => "Eliminar el carácter siguiente",
        (Language::Es, "Delete previous word") => "Eliminar la palabra anterior",
        (Language::Es, "Delete next word") => "Eliminar la palabra siguiente",
        (Language::Es, "Delete to start of line") => "Eliminar hasta el inicio de la línea",
        (Language::Es, "Delete to end of line") => "Eliminar hasta el final de la línea",
        (Language::Es, "Delete to start of document") => "Eliminar hasta el inicio del documento",
        (Language::Es, "Delete to end of document") => "Eliminar hasta el final del documento",
        (Language::Es, "Delete current line") => "Eliminar la línea actual",
        (Language::Es, "Delete all content") => "Eliminar todo el contenido",
        (Language::Es, "Send Enter") => "Enviar Enter",
        (Language::Es, "Insert line below") => "Insertar una línea debajo",
        (Language::Es, "Toggle Caps Lock") => "Alternar Bloq Mayús",
        (Language::Es, "Increase window opacity") => "Aumentar la opacidad de la ventana",
        (Language::Es, "Decrease window opacity") => "Reducir la opacidad de la ventana",
        (Language::Es, "Move window") => "Mover ventana",
        (Language::Es, "Resize window") => "Cambiar tamaño de ventana",
        (Language::Es, "Snap window left") => "Ajustar ventana a la izquierda",
        (Language::Es, "Snap window right") => "Ajustar ventana a la derecha",
        (Language::Es, "Maximize / restore") => "Maximizar / restaurar",
        (Language::Es, "Move to previous monitor") => "Mover al monitor anterior",
        (Language::Es, "Move to next monitor") => "Mover al monitor siguiente",
        (Language::Es, "Toggle always on top") => "Alternar siempre en primer plano",
        (Language::Es, "Minimize current window") => "Minimizar la ventana actual",
        (Language::Es, "Cursor") => "Cursor",
        (Language::Es, "Text Selection") => "Selección de texto",
        (Language::Es, "Editing") => "Edición",
        (Language::Es, "More…") => "Más…",
        (Language::Es, "Send keys") => "Enviar teclas",
        (Language::Es, "Open") => "Abrir",
        (Language::Es, "Run program") => "Ejecutar programa",
        (Language::Es, "Run command") => "Ejecutar comando",
        (Language::Es, "Action sequence") => "Secuencia de acciones",
        (Language::Es, "Enter layer") => "Entrar en capa",
        (Language::Es, "Leave layer") => "Salir de capa",
        (Language::Es, "Switch layer") => "Cambiar de capa",
        (Language::Es, "Continue") => "Continuar",
        (Language::Es, "Block") => "Bloquear",
        (Language::Es, "No action") => "Sin acción",
        (Language::Es, "The active profile is invalid.") => "El perfil activo no es válido.",
        (Language::Es, "Could not set tray message permissions.") => {
            "No se pudieron configurar los permisos de notificación de la bandeja."
        }
        (Language::Es, "Could not install the global keyboard hook.") => {
            "No se pudo instalar el hook global del teclado."
        }
        (Language::Es, "Could not initialize IPC.") => {
            "No se pudo iniciar la comunicación entre procesos."
        }
        (Language::Fr, "Move") => "Déplacer",
        (Language::Fr, "Select") => "Sélectionner",
        (Language::Fr, "line") => "ligne",
        (Language::Fr, "character") => "caractère",
        (Language::Fr, "word") => "mot",
        (Language::Fr, " to ") => " jusqu’à ",
        (Language::Fr, "start of line") => "début de ligne",
        (Language::Fr, "end of line") => "fin de ligne",
        (Language::Fr, "start of document") => "début du document",
        (Language::Fr, "end of document") => "fin du document",
        (Language::Fr, "Select current word") => "Sélectionner le mot actuel",
        (Language::Fr, "Select current line") => "Sélectionner la ligne actuelle",
        (Language::Fr, "Delete previous character") => "Supprimer le caractère précédent",
        (Language::Fr, "Delete next character") => "Supprimer le caractère suivant",
        (Language::Fr, "Delete previous word") => "Supprimer le mot précédent",
        (Language::Fr, "Delete next word") => "Supprimer le mot suivant",
        (Language::Fr, "Delete to start of line") => "Supprimer jusqu’au début de ligne",
        (Language::Fr, "Delete to end of line") => "Supprimer jusqu’à la fin de ligne",
        (Language::Fr, "Delete to start of document") => "Supprimer jusqu’au début du document",
        (Language::Fr, "Delete to end of document") => "Supprimer jusqu’à la fin du document",
        (Language::Fr, "Delete current line") => "Supprimer la ligne actuelle",
        (Language::Fr, "Delete all content") => "Tout supprimer",
        (Language::Fr, "Send Enter") => "Envoyer Entrée",
        (Language::Fr, "Insert line below") => "Insérer une ligne en dessous",
        (Language::Fr, "Toggle Caps Lock") => "Basculer Verr. Maj.",
        (Language::Fr, "Increase window opacity") => "Augmenter l’opacité de la fenêtre",
        (Language::Fr, "Decrease window opacity") => "Réduire l’opacité de la fenêtre",
        (Language::Fr, "Move window") => "Déplacer la fenêtre",
        (Language::Fr, "Resize window") => "Redimensionner la fenêtre",
        (Language::Fr, "Snap window left") => "Ancrer la fenêtre à gauche",
        (Language::Fr, "Snap window right") => "Ancrer la fenêtre à droite",
        (Language::Fr, "Maximize / restore") => "Agrandir / restaurer",
        (Language::Fr, "Move to previous monitor") => "Déplacer vers l’écran précédent",
        (Language::Fr, "Move to next monitor") => "Déplacer vers l’écran suivant",
        (Language::Fr, "Toggle always on top") => "Basculer toujours au premier plan",
        (Language::Fr, "Minimize current window") => "Réduire la fenêtre actuelle",
        (Language::Fr, "Cursor") => "Curseur",
        (Language::Fr, "Text Selection") => "Sélection de texte",
        (Language::Fr, "Editing") => "Édition",
        (Language::Fr, "More…") => "Plus…",
        (Language::Fr, "Send keys") => "Envoyer des touches",
        (Language::Fr, "Open") => "Ouvrir",
        (Language::Fr, "Run program") => "Exécuter un programme",
        (Language::Fr, "Run command") => "Exécuter une commande",
        (Language::Fr, "Action sequence") => "Séquence d’actions",
        (Language::Fr, "Enter layer") => "Activer le calque",
        (Language::Fr, "Leave layer") => "Quitter le calque",
        (Language::Fr, "Switch layer") => "Changer de calque",
        (Language::Fr, "Continue") => "Continuer",
        (Language::Fr, "Block") => "Bloquer",
        (Language::Fr, "No action") => "Aucune action",
        (Language::Fr, "The active profile is invalid.") => "Le profil actif n’est pas valide.",
        (Language::Fr, "Could not set tray message permissions.") => {
            "Impossible de configurer les autorisations des notifications."
        }
        (Language::Fr, "Could not install the global keyboard hook.") => {
            "Impossible d’installer le hook clavier global."
        }
        (Language::Fr, "Could not initialize IPC.") => {
            "Impossible d’initialiser la communication interprocessus."
        }
        _ => return translated_runtime(language, en),
    }
}

fn translated_runtime(language: Language, en: &'static str) -> &'static str {
    if matches!(language, Language::De | Language::Ko) {
        return translated_de_ko(language, en).unwrap_or(en);
    }
    match (language, en) {
        (Language::Ja, "Caps · Esc to cancel\r\n\r\n") => "Caps · Escでキャンセル\r\n\r\n",
        (Language::Es, "Caps · Esc to cancel\r\n\r\n") => "Caps · Esc para cancelar\r\n\r\n",
        (Language::Fr, "Caps · Esc to cancel\r\n\r\n") => "Caps · Échap pour annuler\r\n\r\n",
        (Language::Ja, "Capselle timed out while stopping keyboard mapping.") => {
            "Capselleはキーマッピングの停止中にタイムアウトしました。"
        }
        (Language::Es, "Capselle timed out while stopping keyboard mapping.") => {
            "Capselle agotó el tiempo de espera al detener las asignaciones del teclado."
        }
        (Language::Fr, "Capselle timed out while stopping keyboard mapping.") => {
            "Le délai d’attente de Capselle a expiré pendant l’arrêt des raccourcis clavier."
        }
        (Language::Ja, "Capselle · Caps navigation") => "Capselle · Capsナビゲーション",
        (Language::Es, "Capselle · Caps navigation") => "Capselle · Navegación con Caps",
        (Language::Fr, "Capselle · Caps navigation") => "Capselle · Navigation avec Caps",
        (Language::Ja, "Could not confirm shutdown with the settings window.") => {
            "設定ウィンドウで終了を確認できませんでした。"
        }
        (Language::Es, "Could not confirm shutdown with the settings window.") => {
            "No se pudo confirmar el cierre con la ventana de ajustes."
        }
        (Language::Fr, "Could not confirm shutdown with the settings window.") => {
            "Impossible de confirmer l’arrêt depuis la fenêtre des paramètres."
        }
        (Language::Ja, "Could not convert the user SID to text.") => {
            "ユーザーSIDを文字列に変換できませんでした。"
        }
        (Language::Es, "Could not convert the user SID to text.") => {
            "No se pudo convertir el SID del usuario a texto."
        }
        (Language::Fr, "Could not convert the user SID to text.") => {
            "Impossible de convertir le SID de l’utilisateur en texte."
        }
        (Language::Ja, "Could not identify the Windows session.") => {
            "Windowsセッションを特定できませんでした。"
        }
        (Language::Es, "Could not identify the Windows session.") => {
            "No se pudo identificar la sesión de Windows."
        }
        (Language::Fr, "Could not identify the Windows session.") => {
            "Impossible d’identifier la session Windows."
        }
        (Language::Ja, "Could not load settings.") => "設定を読み込めませんでした。",
        (Language::Es, "Could not load settings.") => "No se pudieron cargar los ajustes.",
        (Language::Fr, "Could not load settings.") => "Impossible de charger les paramètres.",
        (Language::Ja, "Could not load the profile.") => "プロファイルを読み込めませんでした。",
        (Language::Es, "Could not load the profile.") => "No se pudo cargar el perfil.",
        (Language::Fr, "Could not load the profile.") => "Impossible de charger le profil.",
        (Language::Ja, "Could not open the startup registry key") => {
            "スタートアップのレジストリキーを開けませんでした"
        }
        (Language::Es, "Could not open the startup registry key") => {
            "No se pudo abrir la clave de inicio del registro"
        }
        (Language::Fr, "Could not open the startup registry key") => {
            "Impossible d’ouvrir la clé de démarrage du registre"
        }
        (Language::Ja, "Could not read the user SID.") => "ユーザーSIDを読み取れませんでした。",
        (Language::Es, "Could not read the user SID.") => "No se pudo leer el SID del usuario.",
        (Language::Fr, "Could not read the user SID.") => {
            "Impossible de lire le SID de l’utilisateur."
        }
        (Language::Ja, "Could not change keyboard mapping state.") => {
            "キーマッピングの状態を変更できませんでした。"
        }
        (Language::Es, "Could not change keyboard mapping state.") => {
            "No se pudo cambiar el estado de las asignaciones del teclado."
        }
        (Language::Fr, "Could not change keyboard mapping state.") => {
            "Impossible de modifier l’état des raccourcis clavier."
        }
        (Language::Ja, "Could not start keyboard mapping.") => {
            "キーマッピングを開始できませんでした。"
        }
        (Language::Es, "Could not start keyboard mapping.") => {
            "No se pudieron iniciar las asignaciones del teclado."
        }
        (Language::Fr, "Could not start keyboard mapping.") => {
            "Impossible de démarrer les raccourcis clavier."
        }
        (Language::Ja, "Could not start the Capselle service.") => {
            "Capselleサービスを開始できませんでした。"
        }
        (Language::Es, "Could not start the Capselle service.") => {
            "No se pudo iniciar el servicio de Capselle."
        }
        (Language::Fr, "Could not start the Capselle service.") => {
            "Impossible de démarrer le service Capselle."
        }
        (Language::Ja, "Could not update startup settings.") => {
            "スタートアップ設定を更新できませんでした。"
        }
        (Language::Es, "Could not update startup settings.") => {
            "No se pudieron actualizar los ajustes de inicio."
        }
        (Language::Fr, "Could not update startup settings.") => {
            "Impossible de mettre à jour les paramètres de démarrage."
        }
        (Language::Ja, "Could not update the startup registry key") => {
            "スタートアップのレジストリキーを更新できませんでした"
        }
        (Language::Es, "Could not update the startup registry key") => {
            "No se pudo actualizar la clave de inicio del registro"
        }
        (Language::Fr, "Could not update the startup registry key") => {
            "Impossible de mettre à jour la clé de démarrage du registre"
        }
        (Language::Ja, "Could not verify the client’s identity.") => {
            "クライアントの識別情報を確認できませんでした。"
        }
        (Language::Es, "Could not verify the client’s identity.") => {
            "No se pudo verificar la identidad del cliente."
        }
        (Language::Fr, "Could not verify the client’s identity.") => {
            "Impossible de vérifier l’identité du client."
        }
        (Language::Ja, "English") => "英語",
        (Language::Es, "English") => "Inglés",
        (Language::Fr, "English") => "Anglais",
        (Language::Ja, "English (System)") => "英語（システム）",
        (Language::Es, "English (System)") => "Inglés (sistema)",
        (Language::Fr, "English (System)") => "Anglais (système)",
        (Language::Ja, "File Explorer is unavailable.") => "エクスプローラーを利用できません。",
        (Language::Es, "File Explorer is unavailable.") => {
            "El Explorador de archivos no está disponible."
        }
        (Language::Fr, "File Explorer is unavailable.") => {
            "L’Explorateur de fichiers est indisponible."
        }
        (Language::Ja, "Input service restarted.") => "入力サービスを再起動しました。",
        (Language::Es, "Input service restarted.") => "Se reinició el servicio de entrada.",
        (Language::Fr, "Input service restarted.") => "Le service de saisie a redémarré.",
        (Language::Ja, "Invalid profile. The previous profile is still active.") => {
            "プロファイルが無効です。以前のプロファイルを引き続き使用しています。"
        }
        (Language::Es, "Invalid profile. The previous profile is still active.") => {
            "El perfil no es válido. El perfil anterior sigue activo."
        }
        (Language::Fr, "Invalid profile. The previous profile is still active.") => {
            "Le profil est invalide. Le profil précédent reste actif."
        }
        (Language::Ja, "Invalid request size.") => "リクエストのサイズが無効です。",
        (Language::Es, "Invalid request size.") => "El tamaño de la solicitud no es válido.",
        (Language::Fr, "Invalid request size.") => "La taille de la requête est invalide.",
        (Language::Ja, "Invalid request.") => "リクエストが無効です。",
        (Language::Es, "Invalid request.") => "La solicitud no es válida.",
        (Language::Fr, "Invalid request.") => "La requête est invalide.",
        (Language::Ja, "Open settings and enable keyboard mapping") => {
            "設定を開き、キーマッピングを有効にしてください"
        }
        (Language::Es, "Open settings and enable keyboard mapping") => {
            "Abre los ajustes y activa las asignaciones del teclado"
        }
        (Language::Fr, "Open settings and enable keyboard mapping") => {
            "Ouvrez les paramètres et activez les raccourcis clavier"
        }
        (Language::Ja, "Open the key editor and enable mapping") => {
            "キー編集を開き、マッピングを有効にしてください"
        }
        (Language::Es, "Open the key editor and enable mapping") => {
            "Abre el editor de teclas y activa las asignaciones"
        }
        (Language::Fr, "Open the key editor and enable mapping") => {
            "Ouvrez l’éditeur de touches et activez les raccourcis"
        }
        (Language::Ja, "Opening targets is disabled in administrator mode.") => {
            "管理者モードでは対象を開く操作は無効です。"
        }
        (Language::Es, "Opening targets is disabled in administrator mode.") => {
            "El modo administrador desactiva la apertura de destinos."
        }
        (Language::Fr, "Opening targets is disabled in administrator mode.") => {
            "L’ouverture de cibles est désactivée en mode administrateur."
        }
        (Language::Ja, "Pass to Windows") => "Windowsに渡す",
        (Language::Es, "Pass to Windows") => "Pasar a Windows",
        (Language::Fr, "Pass to Windows") => "Transmettre à Windows",
        (Language::Ja, "Print version") => "バージョンを表示",
        (Language::Es, "Print version") => "Mostrar versión",
        (Language::Fr, "Print version") => "Afficher la version",
        (Language::Ja, "Running programs is disabled in administrator mode.") => {
            "管理者モードではプログラムの実行は無効です。"
        }
        (Language::Es, "Running programs is disabled in administrator mode.") => {
            "El modo administrador desactiva la ejecución de programas."
        }
        (Language::Fr, "Running programs is disabled in administrator mode.") => {
            "L’exécution de programmes est désactivée en mode administrateur."
        }
        (Language::Ja, "Select a valid binding in Capselle settings to record a key.") => {
            "Capselleの設定で有効な割り当てを選択してから、キーを記録してください。"
        }
        (Language::Es, "Select a valid binding in Capselle settings to record a key.") => {
            "Selecciona una asignación válida en los ajustes de Capselle para grabar una tecla."
        }
        (Language::Fr, "Select a valid binding in Capselle settings to record a key.") => {
            "Sélectionnez un raccourci valide dans les paramètres de Capselle pour enregistrer une touche."
        }
        (Language::Ja, "Settings could not open. Please reopen Capselle.") => {
            "設定を開けませんでした。Capselleを再起動してください。"
        }
        (Language::Es, "Settings could not open. Please reopen Capselle.") => {
            "No se pudieron abrir los ajustes. Vuelve a abrir Capselle."
        }
        (Language::Fr, "Settings could not open. Please reopen Capselle.") => {
            "Impossible d’ouvrir les paramètres. Relancez Capselle."
        }
        (Language::Ja, "Start tray and keyboard mapping only") => {
            "トレイとキーマッピングのみを開始"
        }
        (Language::Es, "Start tray and keyboard mapping only") => {
            "Iniciar solo la bandeja y las asignaciones del teclado"
        }
        (Language::Fr, "Start tray and keyboard mapping only") => {
            "Démarrer uniquement la zone de notification et les raccourcis clavier"
        }
        (Language::Ja, "The background service did not apply the mapping state change.") => {
            "バックグラウンドサービスはマッピング状態の変更を適用しませんでした。"
        }
        (Language::Es, "The background service did not apply the mapping state change.") => {
            "El servicio en segundo plano no aplicó el cambio de estado de las asignaciones."
        }
        (Language::Fr, "The background service did not apply the mapping state change.") => {
            "Le service d’arrière-plan n’a pas appliqué le changement d’état des raccourcis."
        }
        (
            Language::Ja,
            "The background service did not report mapping status within 5 seconds and was stopped.",
        ) => "バックグラウンドサービスは5秒以内に状態を返さなかったため、停止しました。",
        (
            Language::Es,
            "The background service did not report mapping status within 5 seconds and was stopped.",
        ) => "El servicio no informó del estado en 5 segundos y se detuvo.",
        (
            Language::Fr,
            "The background service did not report mapping status within 5 seconds and was stopped.",
        ) => "Le service n’a pas communiqué son état en 5 secondes et a été arrêté.",
        (Language::Ja, "The background service exited.") => {
            "バックグラウンドサービスが終了しました。"
        }
        (Language::Es, "The background service exited.") => {
            "El servicio en segundo plano se cerró."
        }
        (Language::Fr, "The background service exited.") => {
            "Le service en arrière-plan s’est arrêté."
        }
        (Language::Ja, "The background service failed to start.") => {
            "バックグラウンドサービスを開始できませんでした。"
        }
        (Language::Es, "The background service failed to start.") => {
            "No se pudo iniciar el servicio en segundo plano."
        }
        (Language::Fr, "The background service failed to start.") => {
            "Impossible de démarrer le service en arrière-plan."
        }
        (Language::Ja, "The input service did not confirm the restart.") => {
            "入力サービスから再起動の確認がありませんでした。"
        }
        (Language::Es, "The input service did not confirm the restart.") => {
            "El servicio de entrada no confirmó el reinicio."
        }
        (Language::Fr, "The input service did not confirm the restart.") => {
            "Le service de saisie n’a pas confirmé le redémarrage."
        }
        (Language::Ja, "The profile does not explicitly authorize this command.") => {
            "このプロファイルではコマンドの実行が明示的に許可されていません。"
        }
        (Language::Es, "The profile does not explicitly authorize this command.") => {
            "El perfil no autoriza explícitamente este comando."
        }
        (Language::Fr, "The profile does not explicitly authorize this command.") => {
            "Le profil n’autorise pas explicitement cette commande."
        }
        (Language::Ja, "Too many keystrokes in one batch.") => "1回の入力数が上限を超えています。",
        (Language::Es, "Too many keystrokes in one batch.") => {
            "Hay demasiadas pulsaciones en un solo lote."
        }
        (Language::Fr, "Too many keystrokes in one batch.") => "Le lot contient trop de frappes.",
        (Language::Ja, "Tray action failed.") => "トレイ操作に失敗しました。",
        (Language::Es, "Tray action failed.") => "Falló la acción de la bandeja.",
        (Language::Fr, "Tray action failed.") => "L’action de la zone de notification a échoué.",
        (Language::Ja, "Unlock Windows before restarting the input service.") => {
            "入力サービスを再起動する前にWindowsのロックを解除してください。"
        }
        (Language::Es, "Unlock Windows before restarting the input service.") => {
            "Desbloquea Windows antes de reiniciar el servicio de entrada."
        }
        (Language::Fr, "Unlock Windows before restarting the input service.") => {
            "Déverrouillez Windows avant de redémarrer le service de saisie."
        }
        (Language::Ja, "Usage:") => "使い方:",
        (Language::Es, "Usage:") => "Uso:",
        (Language::Fr, "Usage:") => "Utilisation :",
        (
            Language::Ja,
            "Windows blocked simulated input; mapping is paused. Restart the input service to restore it.",
        ) => {
            "Windowsが入力のシミュレーションをブロックしたため、マッピングを一時停止しました。入力サービスを再起動して復元してください。"
        }
        (
            Language::Es,
            "Windows blocked simulated input; mapping is paused. Restart the input service to restore it.",
        ) => {
            "Windows bloqueó la entrada simulada y se pausaron las asignaciones. Reinicia el servicio de entrada para restaurarlas."
        }
        (
            Language::Fr,
            "Windows blocked simulated input; mapping is paused. Restart the input service to restore it.",
        ) => {
            "Windows a bloqué la simulation de saisie ; les raccourcis sont en pause. Redémarrez le service de saisie pour les rétablir."
        }
        (Language::Ja, "Windows could not open settings.") => "Windowsで設定を開けませんでした。",
        (Language::Es, "Windows could not open settings.") => "Windows no pudo abrir los ajustes.",
        (Language::Fr, "Windows could not open settings.") => {
            "Windows n’a pas pu ouvrir les paramètres."
        }
        (Language::Ja, "Windows could not open the target") => "Windowsで対象を開けませんでした",
        (Language::Es, "Windows could not open the target") => "Windows no pudo abrir el destino",
        (Language::Fr, "Windows could not open the target") => "Windows n’a pas pu ouvrir la cible",
        (Language::Ja, "Windows may have blocked input due to UIPI or desktop isolation.") => {
            "UIPIまたはデスクトップ分離により、Windowsが入力をブロックした可能性があります。"
        }
        (Language::Es, "Windows may have blocked input due to UIPI or desktop isolation.") => {
            "Windows pudo bloquear la entrada debido a UIPI o al aislamiento del escritorio."
        }
        (Language::Fr, "Windows may have blocked input due to UIPI or desktop isolation.") => {
            "Windows a peut-être bloqué la saisie en raison de l’UIPI ou de l’isolation du bureau."
        }
        (Language::Ja, "Segoe UI Variable Text") => "Segoe UI Variable Text",
        (Language::Es, "Segoe UI Variable Text") => "Segoe UI Variable Text",
        (Language::Fr, "Segoe UI Variable Text") => "Segoe UI Variable Text",
        _ => return en,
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
