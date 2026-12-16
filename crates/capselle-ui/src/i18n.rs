use capselle_model::Language;

pub(super) fn text(language: Language, source: &'static str) -> &'static str {
    if let Some(value) = translated(language, source) {
        return value;
    }
    let (en, cn, hk, tw) = match source {
        "主页" => ("Home", "主页", "主頁", "首頁"),
        "键位编辑" => ("Key Editor", "键位编辑", "鍵位編輯", "按鍵編輯"),
        "设置" => ("Settings", "设置", "設定", "設定"),
        "光标移动" => ("Cursor", "光标移动", "游標移動", "游標移動"),
        "文字选区" => ("Text Selection", "文字选区", "文字選取", "文字選取"),
        "删除与编辑" => ("Editing", "删除与编辑", "刪除與編輯", "刪除與編輯"),
        "自定义映射" => ("Custom Mappings", "自定义映射", "自訂對應", "自訂對應"),
        "保存设置失败" => (
            "Could not save settings",
            "保存设置失败",
            "無法儲存設定",
            "無法儲存設定",
        ),
        "方案存在冲突，请先修复标红的按键" => (
            "Resolve the highlighted key conflicts first",
            "方案存在冲突，请先修复标红的按键",
            "方案有衝突，請先修正標示的按鍵",
            "方案有衝突，請先修正標示的按鍵",
        ),
        "方案已保存" => ("Profile saved", "方案已保存", "方案已儲存", "方案已儲存"),
        "保存失败" => ("Could not save", "保存失败", "無法儲存", "無法儲存"),
        "磁盘上的方案已更改，请重新载入后再编辑" => (
            "This profile changed on disk. Reload it before editing.",
            "磁盘上的方案已更改，请重新载入后再编辑",
            "磁碟上的方案已變更，請重新載入後再編輯",
            "磁碟上的方案已變更，請重新載入後再編輯",
        ),
        "请先保存或放弃当前修改" => (
            "Save or discard your current changes first",
            "请先保存或放弃当前修改",
            "請先儲存或放棄目前的修改",
            "請先儲存或放棄目前的修改",
        ),
        "切换方案失败" => (
            "Could not switch profile",
            "切换方案失败",
            "無法切換方案",
            "無法切換方案",
        ),
        "请输入方案名称" => (
            "Enter a profile name",
            "请输入方案名称",
            "請輸入方案名稱",
            "請輸入方案名稱",
        ),
        "已有同名方案，请换一个名称" => (
            "A profile with that name already exists",
            "已有同名方案，请换一个名称",
            "已有同名方案，請選擇其他名稱",
            "已有同名方案，請選擇其他名稱",
        ),
        "切换至预设失败" => (
            "Could not switch to the preset",
            "切换至预设失败",
            "無法切換至預設方案",
            "無法切換至預設方案",
        ),
        "删除失败" => ("Could not delete", "删除失败", "無法刪除", "無法刪除"),
        "已删除自定义方案" => (
            "Custom profile deleted",
            "已删除自定义方案",
            "已刪除自訂方案",
            "已刪除自訂方案",
        ),
        "后台未连接" => (
            "Service is unavailable",
            "后台未连接",
            "背景服務未連線",
            "背景服務未連線",
        ),
        "正在恢复键位映射" => (
            "Restoring keyboard mapping",
            "正在恢复键位映射",
            "正在還原按鍵對應",
            "正在還原按鍵對應",
        ),
        "键位映射恢复失败" => (
            "Could not restore keyboard mapping",
            "键位映射恢复失败",
            "無法還原按鍵對應",
            "無法還原按鍵對應",
        ),
        "映射后台暂不可用，请恢复连接后再录制按键" => (
            "The service is unavailable. Reconnect before recording a key.",
            "映射后台暂不可用，请恢复连接后再录制按键",
            "背景服務暫時無法使用，請重新連線後再錄製按鍵",
            "背景服務暫時無法使用，請重新連線後再錄製按鍵",
        ),
        "导入 Capselle 方案" => (
            "Import Capselle Profile",
            "导入 Capselle 方案",
            "匯入 Capselle 方案",
            "匯入 Capselle 方案",
        ),
        "导入失败" => ("Could not import", "导入失败", "無法匯入", "無法匯入"),
        "导出失败" => ("Could not export", "导出失败", "無法匯出", "無法匯出"),
        "方案已导出" => ("Profile exported", "方案已导出", "方案已匯出", "方案已匯出"),
        "关闭窗口" => ("Close window", "关闭窗口", "關閉視窗", "關閉視窗"),
        "映射已暂停" => (
            "Mapping paused",
            "映射已暂停",
            "按鍵對應已暫停",
            "按鍵對應已暫停",
        ),
        "映射运行中" => (
            "Mapping is running",
            "映射运行中",
            "按鍵對應運作中",
            "按鍵對應運作中",
        ),
        "键位映射已暂停" => (
            "Keyboard mapping is paused",
            "键位映射已暂停",
            "按鍵對應已暫停",
            "按鍵對應已暫停",
        ),
        "无法连接键位映射服务" => (
            "Could not connect to the mapping service",
            "无法连接键位映射服务",
            "無法連線至按鍵對應服務",
            "無法連線至按鍵對應服務",
        ),
        "恢复映射" => ("Resume Mapping", "恢复映射", "還原對應", "還原對應"),
        "重新连接" => ("Reconnect", "重新连接", "重新連線", "重新連線"),
        "当前方案" => ("Current Profile", "当前方案", "目前方案", "目前方案"),
        "编辑键位" => ("Edit Keys", "编辑键位", "編輯按鍵", "編輯按鍵"),
        "移动光标" => ("Move Cursor", "移动光标", "移動游標", "移動游標"),
        "选择文字" => ("Select Text", "选择文字", "選取文字", "選取文字"),
        "行首" => ("Start of Line", "行首", "行首", "行首"),
        "行尾" => ("End of Line", "行尾", "行尾", "行尾"),
        "选择当前行" => ("Select Line", "选择当前行", "選取目前行", "選取目前行"),
        "换行" => ("New Line", "换行", "換行", "換行"),
        "在下方插入新行" => (
            "Insert Line Below",
            "在下方插入新行",
            "在下方插入新行",
            "在下方插入新行",
        ),
        "未设置" => ("Unassigned", "未设置", "未設定", "未設定"),
        "常用操作" => ("Common Actions", "常用操作", "常用操作", "常用操作"),
        "方案列表" => ("Profiles", "方案列表", "方案清單", "方案清單"),
        "键位方案" => ("Keyboard Profile", "键位方案", "按鍵方案", "按鍵方案"),
        "新增映射" => ("Add Mapping", "新增映射", "新增對應", "新增對應"),
        "撤销" => ("Undo", "撤销", "復原", "復原"),
        "重做" => ("Redo", "重做", "重做", "重做"),
        "导入" => ("Import", "导入", "匯入", "匯入"),
        "导出" => ("Export", "导出", "匯出", "匯出"),
        "重命名" => ("Rename", "重命名", "重新命名", "重新命名"),
        "切回预设" => (
            "Switch to Preset",
            "切回预设",
            "切換至預設方案",
            "切換至預設方案",
        ),
        "删除方案" => ("Delete Profile", "删除方案", "刪除方案", "刪除方案"),
        "将另存为自定义方案" => (
            "Will be saved as a custom profile",
            "将另存为自定义方案",
            "將另存為自訂方案",
            "將另存為自訂方案",
        ),
        "键位修改尚未保存" => (
            "Keyboard changes are not saved",
            "键位修改尚未保存",
            "按鍵修改尚未儲存",
            "按鍵修改尚未儲存",
        ),
        "放弃修改" => ("Discard Changes", "放弃修改", "放棄修改", "放棄修改"),
        "保存" => ("Save", "保存", "儲存", "儲存"),
        "重命名方案" => (
            "Rename Profile",
            "重命名方案",
            "重新命名方案",
            "重新命名方案",
        ),
        "删除后将切回内置预设。" => (
            "The built-in preset will be restored.",
            "删除后将切回内置预设。",
            "刪除後將切換至內建預設方案。",
            "刪除後將切換至內建預設方案。",
        ),
        "保存键位修改？" => (
            "Save keyboard changes?",
            "保存键位修改？",
            "要儲存按鍵修改嗎？",
            "要儲存按鍵修改嗎？",
        ),
        "关闭前可以保存修改，也可以放弃本次编辑。" => (
            "Save your changes or discard this edit before closing.",
            "关闭前可以保存修改，也可以放弃本次编辑。",
            "關閉前可以儲存修改，或放棄這次編輯。",
            "關閉前可以儲存修改，或放棄這次編輯。",
        ),
        "取消" => ("Cancel", "取消", "取消", "取消"),
        "确认删除" => ("Delete Profile", "确认删除", "確認刪除", "確認刪除"),
        "放弃并关闭" => (
            "Discard and Close",
            "放弃并关闭",
            "放棄並關閉",
            "放棄並關閉",
        ),
        "保存并关闭" => ("Save and Close", "保存并关闭", "儲存並關閉", "儲存並關閉"),
        "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。" => {
            (
                "No custom mappings yet. Add one, then record a Caps trigger and an output chord.",
                "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。",
                "目前沒有自訂對應。新增一項後，分別錄製 Caps 觸發鍵及輸出組合鍵。",
                "目前沒有自訂對應。新增一項後，分別錄製 Caps 觸發鍵及輸出組合鍵。",
            )
        }
        "触发键与现有绑定冲突" => (
            "Trigger conflicts with an existing binding",
            "触发键与现有绑定冲突",
            "觸發鍵與現有綁定衝突",
            "觸發鍵與現有綁定衝突",
        ),
        "触发键与序列前缀冲突" => (
            "Trigger conflicts with a sequence prefix",
            "触发键与序列前缀冲突",
            "觸發鍵與序列前綴衝突",
            "觸發鍵與序列前綴衝突",
        ),
        "Windows 保留组合键" => (
            "Windows reserved shortcut",
            "Windows 保留组合键",
            "Windows 保留組合鍵",
            "Windows 保留組合鍵",
        ),
        "输出" => ("Output", "输出", "輸出", "輸出"),
        "鼠标左键" => ("Left Mouse Button", "鼠标左键", "滑鼠左鍵", "滑鼠左鍵"),
        "调整窗口不透明度" => (
            "Adjust window opacity",
            "调整窗口不透明度",
            "調整視窗不透明度",
            "調整視窗不透明度",
        ),
        "滚轮上下" => ("Mouse wheel", "滚轮上下", "滾輪上下", "滾輪上下"),
        "滚轮向下" => ("Wheel down", "滚轮向下", "滾輪向下", "滾輪向下"),
        "鼠标右键" => ("Right Mouse Button", "鼠标右键", "滑鼠右鍵", "滑鼠右鍵"),
        "鼠标中键" => ("Middle Mouse Button", "鼠标中键", "滑鼠中鍵", "滑鼠中鍵"),
        "录制映射输出组合键" => (
            "Record mapping output chord",
            "录制映射输出组合键",
            "錄製對應輸出組合鍵",
            "錄製對應輸出組合鍵",
        ),
        "录制 Caps 触发组合键" => (
            "Record Caps trigger chord",
            "录制 Caps 触发组合键",
            "錄製 Caps 觸發組合鍵",
            "錄製 Caps 觸發組合鍵",
        ),
        "按下组合键 · Esc 取消" => (
            "Press a key chord · Esc to cancel",
            "按下组合键 · Esc 取消",
            "按下組合鍵 · Esc 取消",
            "按下組合鍵 · Esc 取消",
        ),
        "录入前缀" => ("Record prefix", "录入前缀", "錄入前綴", "錄入前綴"),
        "录入前缀中 · 松开修饰键提交" => (
            "Recording prefix · release modifiers to submit",
            "录入前缀中 · 松开修饰键提交",
            "正在錄入前綴 · 放開修飾鍵以提交",
            "正在錄入前綴 · 放開修飾鍵以提交",
        ),
        "停用 / 无前缀" => (
            "Disable / no prefix",
            "停用 / 无前缀",
            "停用 / 無前綴",
            "停用 / 無前綴",
        ),
        "停用窗口操作前缀" => (
            "Disable window operation prefix",
            "停用窗口操作前缀",
            "停用視窗操作前綴",
            "停用視窗操作前綴",
        ),
        "窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps" => (
            "Window prefixes accept only Ctrl, Shift, Alt, Win, and Caps",
            "窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps",
            "視窗前綴只接受 Ctrl、Shift、Alt、Win 和 Caps",
            "視窗前綴只接受 Ctrl、Shift、Alt、Win 和 Caps",
        ),
        "删除自定义映射" => (
            "Delete custom mapping",
            "删除自定义映射",
            "刪除自訂對應",
            "刪除自訂對應",
        ),
        "设置已更改" => ("Settings changed", "设置已更改", "設定已變更", "設定已變更"),
        "跟随系统" => ("System", "跟随系统", "跟隨系統", "跟隨系統"),
        "亮色" => ("Light", "亮色", "淺色", "淺色"),
        "暗色" => ("Dark", "暗色", "深色", "深色"),
        "主题" => ("Theme", "主题", "主題", "主題"),
        "语言" => ("Language", "语言", "語言", "語言"),
        "透明效果" => ("Transparency", "透明效果", "透明效果", "透明效果"),
        "背景材质" => ("Backdrop", "背景材质", "背景材質", "背景材質"),
        "开机自启" => ("Start with Windows", "开机自启", "開機時啟動", "開機時啟動"),
        "启动时隐藏窗口" => (
            "Start with window hidden",
            "启动时隐藏窗口",
            "啟動時隱藏視窗",
            "啟動時隱藏視窗",
        ),
        "关闭时隐藏到托盘" => (
            "Keep mapping in tray on close",
            "关闭时隐藏到托盘",
            "關閉時縮至通知區並保留對應",
            "關閉時縮至通知區並保留對應",
        ),
        "显示托盘图标" => (
            "Show tray icon",
            "显示托盘图标",
            "顯示通知區圖示",
            "顯示通知區圖示",
        ),
        "Caps 触发键" => ("Caps trigger", "Caps 触发键", "Caps 觸發鍵", "Caps 觸發鍵"),
        "切换 Caps 前缀" => (
            "Toggle the Caps prefix",
            "切换 Caps 前缀",
            "切換 Caps 前綴",
            "切換 Caps 前綴",
        ),
        "触发键无效或与现有键位冲突，请在键位编辑中修复后保存。" => (
            "The trigger is invalid or conflicts with a mapping. Resolve it in Key Editor before saving.",
            "触发键无效或与现有键位冲突，请在键位编辑中修复后保存。",
            "觸發鍵無效或與現有鍵位衝突，請在按鍵編輯中修正後儲存。",
            "觸發鍵無效或與現有按鍵衝突，請在按鍵編輯中修正後儲存。",
        ),
        "Caps 触发键占用此键或修饰键" => (
            "The Caps trigger reserves this key or modifier",
            "Caps 触发键占用此键或修饰键",
            "Caps 觸發鍵佔用此鍵或修飾鍵",
            "Caps 觸發鍵占用此鍵或修飾鍵",
        ),
        "交换 CapsLock 和 Esc" => (
            "Swap Caps Lock and Esc",
            "交换 CapsLock 和 Esc",
            "交換 Caps Lock 和 Esc",
            "交換 Caps Lock 和 Esc",
        ),
        "屏蔽修饰键+CapsLock" => (
            "Suppress modifier + Caps Lock",
            "屏蔽修饰键+CapsLock",
            "封鎖修飾鍵+Caps Lock",
            "封鎖修飾鍵+Caps Lock",
        ),
        "管理员模式" => (
            "Administrator mode",
            "管理员模式",
            "管理員模式",
            "系統管理員模式",
        ),
        "键位映射" => ("Keyboard Mapping", "键位映射", "按鍵對應", "按鍵對應"),
        "重启输入服务" => (
            "Restart Input Service",
            "重启输入服务",
            "重新啟動輸入服務",
            "重新啟動輸入服務",
        ),
        "正在重启输入服务" => (
            "Restarting input service…",
            "正在重启输入服务",
            "正在重新啟動輸入服務",
            "正在重新啟動輸入服務",
        ),
        "输入服务已重启，键位映射已恢复" => (
            "Input service restarted. Keyboard mapping is active.",
            "输入服务已重启，键位映射已恢复",
            "輸入服務已重新啟動，按鍵對應已恢復",
            "輸入服務已重新啟動，按鍵對應已恢復",
        ),
        "输入服务未确认恢复，请退出并重新打开 Capselle" => (
            "The input service did not confirm recovery. Quit and reopen Capselle.",
            "输入服务未确认恢复，请退出并重新打开 Capselle",
            "輸入服務未確認恢復，請結束並重新開啟 Capselle",
            "輸入服務未確認恢復，請結束並重新開啟 Capselle",
        ),
        "重启输入服务失败" => (
            "Could not restart input service",
            "重启输入服务失败",
            "無法重新啟動輸入服務",
            "無法重新啟動輸入服務",
        ),
        "外观" => ("Appearance", "外观", "外觀", "外觀"),
        "输入" => ("Input", "输入", "輸入", "輸入"),
        "启动与托盘" => (
            "Startup and Tray",
            "启动与托盘",
            "啟動與通知區",
            "啟動與通知區",
        ),
        "后台服务" => ("Background Service", "后台服务", "背景服務", "背景服務"),
        "显示当前系统语言" => {
            ("Follow system language", "跟随系统", "跟隨系統", "跟隨系統")
        }
        "Capselle 后台未返回有效状态" => (
            "Capselle did not return a valid service status",
            "Capselle 后台未返回有效状态",
            "Capselle 背景服務未傳回有效狀態",
            "Capselle 背景服務未傳回有效狀態",
        ),
        "仅接受当前版本的自定义方案" => (
            "Only custom profiles from this version are accepted",
            "仅接受当前版本的自定义方案",
            "只接受此版本的自訂方案",
            "只接受此版本的自訂方案",
        ),
        "录制中，按 Esc 取消" => (
            "Recording · press Esc to cancel",
            "录制中，按 Esc 取消",
            "錄製中，按 Esc 取消",
            "錄製中，按 Esc 取消",
        ),
        "默认" => ("Default", "默认", "預設", "預設"),
        "Vim" => ("Vim", "Vim", "Vim", "Vim"),
        "caps_lock" => ("Caps Lock", "Caps Lock", "Caps Lock", "Caps Lock"),
        "left Ctrl" => ("Left Ctrl", "左 Ctrl", "左 Ctrl", "左 Ctrl"),
        "right Ctrl" => ("Right Ctrl", "右 Ctrl", "右 Ctrl", "右 Ctrl"),
        "left Shift" => ("Left Shift", "左 Shift", "左 Shift", "左 Shift"),
        "right Shift" => ("Right Shift", "右 Shift", "右 Shift", "右 Shift"),
        "left Win" => ("Left Win", "左 Win", "左 Win", "左 Win"),
        "right Win" => ("Right Win", "右 Win", "右 Win", "右 Win"),
        "按住" => ("Hold", "按住", "按住", "按住"),
        "映射" => ("Mapping", "映射", "對應", "對應"),
        "修改" => ("Change", "修改", "修改", "修改"),
        "清除快捷键" => (
            "Clear shortcut for",
            "清除快捷键",
            "清除快捷鍵",
            "清除快速鍵",
        ),
        "冲突于" => ("Conflicts with", "冲突于", "衝突於", "衝突於"),
        "序列前缀冲突于" => (
            "Sequence prefix conflicts with",
            "序列前缀冲突于",
            "序列前綴衝突於",
            "序列前綴衝突於",
        ),
        "删除「{}」？" => (
            "Delete ‘{}’?",
            "删除「{}」？",
            "刪除「{}」？",
            "刪除「{}」？",
        ),
        "方案名称" => ("Profile name", "方案名称", "方案名稱", "方案名稱"),
        _ => return source,
    };
    language.text(en, cn, hk, tw)
}

fn translated(language: Language, source: &'static str) -> Option<&'static str> {
    let language = language.resolved();
    let value = match (language, source) {
        (Language::Ja, "主页") => "ホーム",
        (Language::Es, "主页") => "Inicio",
        (Language::Fr, "主页") => "Accueil",
        (Language::Ja, "键位编辑") => "キー編集",
        (Language::Es, "键位编辑") => "Editor de teclas",
        (Language::Fr, "键位编辑") => "Éditeur de touches",
        (Language::Ja, "设置") => "設定",
        (Language::Es, "设置") => "Ajustes",
        (Language::Fr, "设置") => "Paramètres",
        (Language::Ja, "光标移动") => "カーソル移動",
        (Language::Es, "光标移动") => "Movimiento del cursor",
        (Language::Fr, "光标移动") => "Déplacement du curseur",
        (Language::Ja, "文字选区") => "テキスト選択",
        (Language::Es, "文字选区") => "Selección de texto",
        (Language::Fr, "文字选区") => "Sélection de texte",
        (Language::Ja, "删除与编辑") => "削除と編集",
        (Language::Es, "删除与编辑") => "Borrado y edición",
        (Language::Fr, "删除与编辑") => "Suppression et édition",
        (Language::Ja, "自定义映射") => "カスタム割り当て",
        (Language::Es, "自定义映射") => "Asignaciones personalizadas",
        (Language::Fr, "自定义映射") => "Mappages personnalisés",
        (Language::Ja, "方案列表") => "プロファイル",
        (Language::Es, "方案列表") => "Perfiles",
        (Language::Fr, "方案列表") => "Profils",
        (Language::Ja, "窗口操作") => "ウィンドウ操作",
        (Language::Es, "窗口操作") => "Acciones de ventana",
        (Language::Fr, "窗口操作") => "Actions sur les fenêtres",
        (Language::Ja, "键位方案") => "キー設定",
        (Language::Es, "键位方案") => "Perfil de teclado",
        (Language::Fr, "键位方案") => "Profil clavier",
        (Language::Ja, "新增映射") => "割り当てを追加",
        (Language::Es, "新增映射") => "Añadir asignación",
        (Language::Fr, "新增映射") => "Ajouter un mappage",
        (Language::Ja, "常用操作") => "よく使う操作",
        (Language::Es, "常用操作") => "Acciones frecuentes",
        (Language::Fr, "常用操作") => "Actions courantes",
        (Language::Ja, "保存") => "保存",
        (Language::Es, "保存") => "Guardar",
        (Language::Fr, "保存") => "Enregistrer",
        (Language::Ja, "撤销") => "元に戻す",
        (Language::Es, "撤销") => "Deshacer",
        (Language::Fr, "撤销") => "Annuler la modification",
        (Language::Ja, "方案已保存") => "プロファイルを保存しました",
        (Language::Es, "方案已保存") => "Perfil guardado",
        (Language::Fr, "方案已保存") => "Profil enregistré",
        (Language::Ja, "保存设置失败") => "設定を保存できませんでした",
        (Language::Es, "保存设置失败") => "No se pudo guardar la configuración",
        (Language::Fr, "保存设置失败") => "Impossible d’enregistrer les paramètres",
        (Language::Ja, "保存失败") => "保存できませんでした",
        (Language::Es, "保存失败") => "No se pudo guardar",
        (Language::Fr, "保存失败") => "Enregistrement impossible",
        (Language::Ja, "取消") => "キャンセル",
        (Language::Es, "取消") => "Cancelar",
        (Language::Fr, "取消") => "Annuler",
        (Language::Ja, "导入") => "インポート",
        (Language::Es, "导入") => "Importar",
        (Language::Fr, "导入") => "Importer",
        (Language::Ja, "导出") => "エクスポート",
        (Language::Es, "导出") => "Exportar",
        (Language::Fr, "导出") => "Exporter",
        (Language::Ja, "重命名") => "名前を変更",
        (Language::Es, "重命名") => "Renombrar",
        (Language::Fr, "重命名") => "Renommer",
        (Language::Ja, "删除方案") => "プロファイルを削除",
        (Language::Es, "删除方案") => "Eliminar perfil",
        (Language::Fr, "删除方案") => "Supprimer le profil",
        (Language::Ja, "外观") => "外観",
        (Language::Es, "外观") => "Apariencia",
        (Language::Fr, "外观") => "Apparence",
        (Language::Ja, "输入") => "入力",
        (Language::Es, "输入") => "Entrada",
        (Language::Fr, "输入") => "Saisie",
        (Language::Ja, "启动与托盘") => "起動と通知領域",
        (Language::Es, "启动与托盘") => "Inicio y bandeja del sistema",
        (Language::Fr, "启动与托盘") => "Démarrage et zone de notification",
        (Language::Ja, "主题") => "テーマ",
        (Language::Es, "主题") => "Tema",
        (Language::Fr, "主题") => "Thème",
        (Language::Ja, "语言") => "言語",
        (Language::Es, "语言") => "Idioma",
        (Language::Fr, "语言") => "Langue",
        (Language::Ja, "亮色") => "ライト",
        (Language::Es, "亮色") => "Claro",
        (Language::Fr, "亮色") => "Clair",
        (Language::Ja, "暗色") => "ダーク",
        (Language::Es, "暗色") => "Oscuro",
        (Language::Fr, "暗色") => "Sombre",
        (Language::Ja, "跟随系统") => "システムに従う",
        (Language::Es, "跟随系统") => "Seguir el sistema",
        (Language::Fr, "跟随系统") => "Suivre le système",
        (Language::Ja, "透明效果") => "透明効果",
        (Language::Es, "透明效果") => "Transparencia",
        (Language::Fr, "透明效果") => "Transparence",
        (Language::Ja, "背景材质") => "背景の素材",
        (Language::Es, "背景材质") => "Material de fondo",
        (Language::Fr, "背景材质") => "Matériau d’arrière-plan",
        (Language::Ja, "开机自启") => "Windows起動時に開始",
        (Language::Es, "开机自启") => "Iniciar con Windows",
        (Language::Fr, "开机自启") => "Démarrer avec Windows",
        (Language::Ja, "关闭时隐藏到托盘") => "閉じると通知領域に最小化",
        (Language::Es, "关闭时隐藏到托盘") => "Minimizar a la bandeja al cerrar",
        (Language::Fr, "关闭时隐藏到托盘") => {
            "Réduire dans la zone de notification à la fermeture"
        }
        (Language::Ja, "显示托盘图标") => "通知領域アイコンを表示",
        (Language::Es, "显示托盘图标") => "Mostrar icono en la bandeja",
        (Language::Fr, "显示托盘图标") => "Afficher l’icône dans la zone de notification",
        (Language::Ja, "默认") => "標準",
        (Language::Es, "默认") => "Predeterminado",
        (Language::Fr, "默认") => "Par défaut",
        (Language::Ja, "Vim") => "Vim",
        (Language::Es, "Vim") => "Vim",
        (Language::Fr, "Vim") => "Vim",
        _ => return extra_translated(language, source),
    };
    Some(value)
}

fn extra_translated(language: Language, source: &'static str) -> Option<&'static str> {
    let value = match (language, source) {
        (Language::Ja, "方案存在冲突，请先修复标红的按键") => {
            "赤く表示されたキーの競合を先に解消してください"
        }
        (Language::Es, "方案存在冲突，请先修复标红的按键") => {
            "Resuelve primero los conflictos marcados en rojo"
        }
        (Language::Fr, "方案存在冲突，请先修复标红的按键") => {
            "Résolvez d’abord les conflits signalés en rouge"
        }
        (Language::Ja, "磁盘上的方案已更改，请重新载入后再编辑") => {
            "このプロファイルはディスク上で変更されました。再読み込みしてから編集してください。"
        }
        (Language::Es, "磁盘上的方案已更改，请重新载入后再编辑") => {
            "Este perfil cambió en el disco. Vuelve a cargarlo antes de editarlo."
        }
        (Language::Fr, "磁盘上的方案已更改，请重新载入后再编辑") => {
            "Ce profil a changé sur le disque. Rechargez-le avant de le modifier."
        }
        (Language::Ja, "请先保存或放弃当前修改") => {
            "現在の変更を保存するか、破棄してください"
        }
        (Language::Es, "请先保存或放弃当前修改") => {
            "Guarda o descarta los cambios actuales primero"
        }
        (Language::Fr, "请先保存或放弃当前修改") => {
            "Enregistrez ou abandonnez d’abord vos modifications"
        }
        (Language::Ja, "切换方案失败") => "プロファイルを切り替えられませんでした",
        (Language::Es, "切换方案失败") => "No se pudo cambiar de perfil",
        (Language::Fr, "切换方案失败") => "Impossible de changer de profil",
        (Language::Ja, "请输入方案名称") => "プロファイル名を入力してください",
        (Language::Es, "请输入方案名称") => "Introduce un nombre para el perfil",
        (Language::Fr, "请输入方案名称") => "Saisissez un nom de profil",
        (Language::Ja, "已有同名方案，请换一个名称") => {
            "同じ名前のプロファイルがあります。別の名前を入力してください"
        }
        (Language::Es, "已有同名方案，请换一个名称") => {
            "Ya existe un perfil con ese nombre. Elige otro."
        }
        (Language::Fr, "已有同名方案，请换一个名称") => {
            "Un profil porte déjà ce nom. Choisissez-en un autre."
        }
        (Language::Ja, "切换至预设失败") => "プリセットに切り替えられませんでした",
        (Language::Es, "切换至预设失败") => "No se pudo cambiar al preajuste",
        (Language::Fr, "切换至预设失败") => "Impossible de passer au préréglage",
        (Language::Ja, "删除失败") => "削除できませんでした",
        (Language::Es, "删除失败") => "No se pudo eliminar",
        (Language::Fr, "删除失败") => "La suppression a échoué",
        (Language::Ja, "已删除自定义方案") => "カスタムプロファイルを削除しました",
        (Language::Es, "已删除自定义方案") => "Se eliminó el perfil personalizado",
        (Language::Fr, "已删除自定义方案") => "Le profil personnalisé a été supprimé",
        (Language::Ja, "后台未连接") => "サービスに接続できません",
        (Language::Es, "后台未连接") => "El servicio no está disponible",
        (Language::Fr, "后台未连接") => "Le service est indisponible",
        (Language::Ja, "正在恢复键位映射") => "キーマッピングを復元しています",
        (Language::Es, "正在恢复键位映射") => "Restaurando las asignaciones del teclado",
        (Language::Fr, "正在恢复键位映射") => "Restauration des raccourcis clavier",
        (Language::Ja, "键位映射恢复失败") => "キーマッピングを復元できませんでした",
        (Language::Es, "键位映射恢复失败") => "No se pudieron restaurar las asignaciones",
        (Language::Fr, "键位映射恢复失败") => {
            "Impossible de restaurer les raccourcis clavier"
        }
        (Language::Ja, "映射后台暂不可用，请恢复连接后再录制按键") => {
            "サービスに接続できません。再接続してからキーを記録してください。"
        }
        (Language::Es, "映射后台暂不可用，请恢复连接后再录制按键") => {
            "El servicio no está disponible. Reconéctalo antes de grabar una tecla."
        }
        (Language::Fr, "映射后台暂不可用，请恢复连接后再录制按键") => {
            "Le service est indisponible. Reconnectez-le avant d’enregistrer une touche."
        }
        (Language::Ja, "导入 Capselle 方案") => "Capselleプロファイルをインポート",
        (Language::Es, "导入 Capselle 方案") => "Importar un perfil de Capselle",
        (Language::Fr, "导入 Capselle 方案") => "Importer un profil Capselle",
        (Language::Ja, "导入失败") => "インポートできませんでした",
        (Language::Es, "导入失败") => "No se pudo importar",
        (Language::Fr, "导入失败") => "L’importation a échoué",
        (Language::Ja, "导出失败") => "エクスポートできませんでした",
        (Language::Es, "导出失败") => "No se pudo exportar",
        (Language::Fr, "导出失败") => "L’exportation a échoué",
        (Language::Ja, "方案已导出") => "プロファイルをエクスポートしました",
        (Language::Es, "方案已导出") => "Se exportó el perfil",
        (Language::Fr, "方案已导出") => "Le profil a été exporté",
        (Language::Ja, "关闭窗口") => "ウィンドウを閉じる",
        (Language::Es, "关闭窗口") => "Cerrar ventana",
        (Language::Fr, "关闭窗口") => "Fermer la fenêtre",
        (Language::Ja, "映射已暂停") => "マッピングは一時停止中です",
        (Language::Es, "映射已暂停") => "Las asignaciones están en pausa",
        (Language::Fr, "映射已暂停") => "Les raccourcis sont en pause",
        (Language::Ja, "映射运行中") => "マッピングは実行中です",
        (Language::Es, "映射运行中") => "Las asignaciones están activas",
        (Language::Fr, "映射运行中") => "Les raccourcis sont actifs",
        (Language::Ja, "键位映射已暂停") => "キーマッピングは一時停止中です",
        (Language::Es, "键位映射已暂停") => "Las asignaciones del teclado están en pausa",
        (Language::Fr, "键位映射已暂停") => "Les raccourcis clavier sont en pause",
        (Language::Ja, "无法连接键位映射服务") => {
            "キーマッピングサービスに接続できませんでした"
        }
        (Language::Es, "无法连接键位映射服务") => {
            "No se pudo conectar con el servicio de asignaciones"
        }
        (Language::Fr, "无法连接键位映射服务") => {
            "Impossible de se connecter au service de raccourcis"
        }
        (Language::Ja, "恢复映射") => "マッピングを再開",
        (Language::Es, "恢复映射") => "Reanudar asignaciones",
        (Language::Fr, "恢复映射") => "Reprendre les raccourcis",
        (Language::Ja, "重新连接") => "再接続",
        (Language::Es, "重新连接") => "Reconectar",
        (Language::Fr, "重新连接") => "Reconnecter",
        (Language::Ja, "当前方案") => "現在のプロファイル",
        (Language::Es, "当前方案") => "Perfil actual",
        (Language::Fr, "当前方案") => "Profil actuel",
        (Language::Ja, "编辑键位") => "キーを編集",
        (Language::Es, "编辑键位") => "Editar teclas",
        (Language::Fr, "编辑键位") => "Modifier les touches",
        (Language::Ja, "移动光标") => "カーソルを移動",
        (Language::Es, "移动光标") => "Mover el cursor",
        (Language::Fr, "移动光标") => "Déplacer le curseur",
        (Language::Ja, "选择文字") => "テキストを選択",
        (Language::Es, "选择文字") => "Seleccionar texto",
        (Language::Fr, "选择文字") => "Sélectionner du texte",
        (Language::Ja, "行首") => "行頭",
        (Language::Es, "行首") => "Inicio de línea",
        (Language::Fr, "行首") => "Début de ligne",
        (Language::Ja, "行尾") => "行末",
        (Language::Es, "行尾") => "Fin de línea",
        (Language::Fr, "行尾") => "Fin de ligne",
        (Language::Ja, "选择当前行") => "現在の行を選択",
        (Language::Es, "选择当前行") => "Seleccionar la línea actual",
        (Language::Fr, "选择当前行") => "Sélectionner la ligne actuelle",
        (Language::Ja, "换行") => "改行",
        (Language::Es, "换行") => "Nueva línea",
        (Language::Fr, "换行") => "Nouvelle ligne",
        (Language::Ja, "在下方插入新行") => "下に新しい行を挿入",
        (Language::Es, "在下方插入新行") => "Insertar una línea debajo",
        (Language::Fr, "在下方插入新行") => "Insérer une ligne en dessous",
        (Language::Ja, "未设置") => "未割り当て",
        (Language::Es, "未设置") => "Sin asignar",
        (Language::Fr, "未设置") => "Non attribué",
        (Language::Ja, "重做") => "やり直す",
        (Language::Es, "重做") => "Rehacer",
        (Language::Fr, "重做") => "Rétablir",
        (Language::Ja, "切回预设") => "プリセットに戻す",
        (Language::Es, "切回预设") => "Volver al preajuste",
        (Language::Fr, "切回预设") => "Revenir au préréglage",
        (Language::Ja, "将另存为自定义方案") => "カスタムプロファイルとして保存されます",
        (Language::Es, "将另存为自定义方案") => "Se guardará como un perfil personalizado",
        (Language::Fr, "将另存为自定义方案") => {
            "Le profil sera enregistré comme profil personnalisé"
        }
        (Language::Ja, "键位修改尚未保存") => "キーの変更は保存されていません",
        (Language::Es, "键位修改尚未保存") => "Los cambios de teclas no se han guardado",
        (Language::Fr, "键位修改尚未保存") => {
            "Les modifications des touches ne sont pas enregistrées"
        }
        (Language::Ja, "放弃修改") => "変更を破棄",
        (Language::Es, "放弃修改") => "Descartar cambios",
        (Language::Fr, "放弃修改") => "Abandonner les modifications",
        (Language::Ja, "重命名方案") => "プロファイル名を変更",
        (Language::Es, "重命名方案") => "Cambiar nombre del perfil",
        (Language::Fr, "重命名方案") => "Renommer le profil",
        (Language::Ja, "删除后将切回内置预设。") => {
            "削除すると、内蔵プリセットに戻ります。"
        }
        (Language::Es, "删除后将切回内置预设。") => {
            "Al eliminarlo, volverás al preajuste integrado."
        }
        (Language::Fr, "删除后将切回内置预设。") => {
            "La suppression rétablit le préréglage intégré."
        }
        (Language::Ja, "保存键位修改？") => "キーの変更を保存しますか？",
        (Language::Es, "保存键位修改？") => "¿Guardar los cambios de teclas?",
        (Language::Fr, "保存键位修改？") => "Enregistrer les modifications des touches ?",
        (Language::Ja, "关闭前可以保存修改，也可以放弃本次编辑。") => {
            "閉じる前に変更を保存するか、今回の編集を破棄できます。"
        }
        (Language::Es, "关闭前可以保存修改，也可以放弃本次编辑。") => {
            "Antes de cerrar, puedes guardar los cambios o descartar esta edición."
        }
        (Language::Fr, "关闭前可以保存修改，也可以放弃本次编辑。") => {
            "Avant de fermer, vous pouvez enregistrer les modifications ou abandonner cette édition."
        }
        (Language::Ja, "确认删除") => "削除を確認",
        (Language::Es, "确认删除") => "Confirmar eliminación",
        (Language::Fr, "确认删除") => "Confirmer la suppression",
        (Language::Ja, "放弃并关闭") => "破棄して閉じる",
        (Language::Es, "放弃并关闭") => "Descartar y cerrar",
        (Language::Fr, "放弃并关闭") => "Abandonner et fermer",
        (Language::Ja, "保存并关闭") => "保存して閉じる",
        (Language::Es, "保存并关闭") => "Guardar y cerrar",
        (Language::Fr, "保存并关闭") => "Enregistrer et fermer",
        (Language::Ja, "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。") => {
            "カスタム割り当てはまだありません。追加してから、Capsトリガーと出力キーの組み合わせを記録してください。"
        }
        (Language::Es, "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。") => {
            "Aún no hay asignaciones personalizadas. Añade una y graba el activador Caps y la combinación de salida."
        }
        (Language::Fr, "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。") => {
            "Aucun mappage personnalisé. Ajoutez-en un, puis enregistrez le déclencheur Caps et la combinaison de sortie."
        }
        (Language::Ja, "触发键与现有绑定冲突") => {
            "トリガーが既存の割り当てと競合しています"
        }
        (Language::Es, "触发键与现有绑定冲突") => {
            "El activador entra en conflicto con una asignación existente"
        }
        (Language::Fr, "触发键与现有绑定冲突") => {
            "Le déclencheur entre en conflit avec un raccourci existant"
        }
        (Language::Ja, "触发键与序列前缀冲突") => {
            "トリガーがキー列の先頭と競合しています"
        }
        (Language::Es, "触发键与序列前缀冲突") => {
            "El activador entra en conflicto con el prefijo de una secuencia"
        }
        (Language::Fr, "触发键与序列前缀冲突") => {
            "Le déclencheur entre en conflit avec le préfixe d’une séquence"
        }
        (Language::Ja, "Windows 保留组合键") => "Windows予約ショートカット",
        (Language::Es, "Windows 保留组合键") => "Atajo reservado por Windows",
        (Language::Fr, "Windows 保留组合键") => "Raccourci réservé par Windows",
        (Language::Ja, "输出") => "出力",
        (Language::Es, "输出") => "Salida",
        (Language::Fr, "输出") => "Sortie",
        (Language::Ja, "鼠标左键") => "マウスの左ボタン",
        (Language::Es, "鼠标左键") => "Botón izquierdo del ratón",
        (Language::Fr, "鼠标左键") => "Bouton gauche de la souris",
        (Language::Ja, "鼠标中键") => "マウスの中ボタン",
        (Language::Es, "鼠标中键") => "Botón central del ratón",
        (Language::Fr, "鼠标中键") => "Bouton central de la souris",
        (Language::Ja, "调整窗口不透明度") => "ウィンドウの不透明度を調整",
        (Language::Es, "调整窗口不透明度") => "Ajustar la opacidad de la ventana",
        (Language::Fr, "调整窗口不透明度") => "Régler l’opacité de la fenêtre",
        (Language::Ja, "滚轮上下") => "マウスホイール",
        (Language::Es, "滚轮上下") => "Rueda del ratón",
        (Language::Fr, "滚轮上下") => "Molette",
        (Language::Ja, "滚轮向下") => "ホイール下",
        (Language::Es, "滚轮向下") => "Rueda abajo",
        (Language::Fr, "滚轮向下") => "Molette vers le bas",
        (Language::Ja, "鼠标右键") => "マウスの右ボタン",
        (Language::Es, "鼠标右键") => "Botón derecho del ratón",
        (Language::Fr, "鼠标右键") => "Bouton droit de la souris",
        (Language::Ja, "录制映射输出组合键") => "割り当ての出力キーを記録",
        (Language::Es, "录制映射输出组合键") => "Grabar la combinación de salida",
        (Language::Fr, "录制映射输出组合键") => "Enregistrer la combinaison de sortie",
        (Language::Ja, "录制 Caps 触发组合键") => "Capsトリガーのキー組み合わせを記録",
        (Language::Es, "录制 Caps 触发组合键") => "Grabar la combinación activadora de Caps",
        (Language::Fr, "录制 Caps 触发组合键") => {
            "Enregistrer la combinaison déclencheuse de Caps"
        }
        (Language::Ja, "按下组合键 · Esc 取消") => {
            "キーの組み合わせを押す · Escでキャンセル"
        }
        (Language::Es, "按下组合键 · Esc 取消") => {
            "Pulsa una combinación · Esc para cancelar"
        }
        (Language::Fr, "按下组合键 · Esc 取消") => {
            "Appuyez sur une combinaison · Échap pour annuler"
        }
        (Language::Ja, "录入前缀") => "プレフィックスを記録",
        (Language::Es, "录入前缀") => "Grabar prefijo",
        (Language::Fr, "录入前缀") => "Enregistrer le préfixe",
        (Language::Ja, "录入前缀中 · 松开修饰键提交") => {
            "記録中 · 修飾キーを離して確定"
        }
        (Language::Es, "录入前缀中 · 松开修饰键提交") => {
            "Grabando prefijo · suelta los modificadores para guardar"
        }
        (Language::Fr, "录入前缀中 · 松开修饰键提交") => {
            "Enregistrement · relâchez les modificateurs pour valider"
        }
        (Language::Ja, "停用 / 无前缀") => "無効 / プレフィックスなし",
        (Language::Es, "停用 / 无前缀") => "Desactivar / sin prefijo",
        (Language::Fr, "停用 / 无前缀") => "Désactiver / sans préfixe",
        (Language::Ja, "停用窗口操作前缀") => "ウィンドウ操作のプレフィックスを無効化",
        (Language::Es, "停用窗口操作前缀") => "Desactivar el prefijo de ventana",
        (Language::Fr, "停用窗口操作前缀") => "Désactiver le préfixe de fenêtre",
        (Language::Ja, "窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps") => {
            "ウィンドウプレフィックスは Ctrl、Shift、Alt、Win、Caps のみ対応します"
        }
        (Language::Es, "窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps") => {
            "Los prefijos de ventana solo aceptan Ctrl, Shift, Alt, Win y Caps"
        }
        (Language::Fr, "窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps") => {
            "Les préfixes de fenêtre acceptent uniquement Ctrl, Maj, Alt, Win et Caps"
        }
        (Language::Ja, "删除自定义映射") => "カスタム割り当てを削除",
        (Language::Es, "删除自定义映射") => "Eliminar asignación personalizada",
        (Language::Fr, "删除自定义映射") => "Supprimer le mappage personnalisé",
        (Language::Ja, "设置已更改") => "設定が変更されました",
        (Language::Es, "设置已更改") => "Se cambiaron los ajustes",
        (Language::Fr, "设置已更改") => "Les paramètres ont changé",
        (Language::Ja, "启动时隐藏窗口") => "起動時にウィンドウを非表示にする",
        (Language::Es, "启动时隐藏窗口") => "Ocultar la ventana al iniciar",
        (Language::Fr, "启动时隐藏窗口") => "Masquer la fenêtre au démarrage",
        (Language::Ja, "Caps 触发键") => "Capsトリガーキー",
        (Language::Es, "Caps 触发键") => "Tecla activadora de Caps",
        (Language::Fr, "Caps 触发键") => "Touche déclencheuse de Caps",
        (Language::Ja, "切换 Caps 前缀") => "Capsプレフィックスを切り替え",
        (Language::Es, "切换 Caps 前缀") => "Alternar el prefijo Caps",
        (Language::Fr, "切换 Caps 前缀") => "Basculer le préfixe Caps",
        (Language::Ja, "触发键无效或与现有键位冲突，请在键位编辑中修复后保存。") => {
            "トリガーが無効か既存の割り当てと競合しています。キー編集で修正してから保存してください。"
        }
        (Language::Es, "触发键无效或与现有键位冲突，请在键位编辑中修复后保存。") => {
            "El activador no es válido o entra en conflicto con una asignación. Corrígelo en el editor de teclas antes de guardar."
        }
        (Language::Fr, "触发键无效或与现有键位冲突，请在键位编辑中修复后保存。") => {
            "Le déclencheur est invalide ou en conflit avec un raccourci. Corrigez-le dans l’éditeur avant d’enregistrer."
        }
        (Language::Ja, "Caps 触发键占用此键或修饰键") => {
            "Capsトリガーがこのキーまたは修飾キーを使用しています"
        }
        (Language::Es, "Caps 触发键占用此键或修饰键") => {
            "El activador Caps utiliza esta tecla o modificador"
        }
        (Language::Fr, "Caps 触发键占用此键或修饰键") => {
            "Le déclencheur Caps utilise cette touche ou ce modificateur"
        }
        (Language::Ja, "交换 CapsLock 和 Esc") => "Caps LockとEscを入れ替える",
        (Language::Es, "交换 CapsLock 和 Esc") => "Intercambiar Bloq Mayús y Esc",
        (Language::Fr, "交换 CapsLock 和 Esc") => "Permuter Verr. Maj. et Échap",
        (Language::Ja, "屏蔽修饰键+CapsLock") => "修飾キー+Caps Lockを抑制",
        (Language::Es, "屏蔽修饰键+CapsLock") => "Suprimir modificador + Bloq Mayús",
        (Language::Fr, "屏蔽修饰键+CapsLock") => "Bloquer modificateur + Verr. Maj.",
        (Language::Ja, "管理员模式") => "管理者モード",
        (Language::Es, "管理员模式") => "Modo administrador",
        (Language::Fr, "管理员模式") => "Mode administrateur",
        (Language::Ja, "键位映射") => "キーマッピング",
        (Language::Es, "键位映射") => "Asignaciones del teclado",
        (Language::Fr, "键位映射") => "Raccourcis clavier",
        (Language::Ja, "重启输入服务") => "入力サービスを再起動",
        (Language::Es, "重启输入服务") => "Reiniciar el servicio de entrada",
        (Language::Fr, "重启输入服务") => "Redémarrer le service de saisie",
        (Language::Ja, "正在重启输入服务") => "入力サービスを再起動しています…",
        (Language::Es, "正在重启输入服务") => "Reiniciando el servicio de entrada…",
        (Language::Fr, "正在重启输入服务") => "Redémarrage du service de saisie…",
        (Language::Ja, "输入服务已重启，键位映射已恢复") => {
            "入力サービスを再起動し、キーマッピングを復元しました。"
        }
        (Language::Es, "输入服务已重启，键位映射已恢复") => {
            "Se reinició el servicio y se restauraron las asignaciones."
        }
        (Language::Fr, "输入服务已重启，键位映射已恢复") => {
            "Le service a redémarré et les raccourcis ont été restaurés."
        }
        (Language::Ja, "输入服务未确认恢复，请退出并重新打开 Capselle") => {
            "入力サービスから復元確認がありません。Capselleを終了して再起動してください。"
        }
        (Language::Es, "输入服务未确认恢复，请退出并重新打开 Capselle") => {
            "El servicio no confirmó la recuperación. Cierra y vuelve a abrir Capselle."
        }
        (Language::Fr, "输入服务未确认恢复，请退出并重新打开 Capselle") => {
            "Le service n’a pas confirmé la restauration. Fermez puis relancez Capselle."
        }
        (Language::Ja, "重启输入服务失败") => "入力サービスを再起動できませんでした",
        (Language::Es, "重启输入服务失败") => "No se pudo reiniciar el servicio de entrada",
        (Language::Fr, "重启输入服务失败") => {
            "Impossible de redémarrer le service de saisie"
        }
        (Language::Ja, "后台服务") => "バックグラウンドサービス",
        (Language::Es, "后台服务") => "Servicio en segundo plano",
        (Language::Fr, "后台服务") => "Service en arrière-plan",
        (Language::Ja, "显示当前系统语言") => "現在のシステム言語に従う",
        (Language::Es, "显示当前系统语言") => "Usar el idioma actual del sistema",
        (Language::Fr, "显示当前系统语言") => "Utiliser la langue actuelle du système",
        (Language::Ja, "Capselle 后台未返回有效状态") => {
            "Capselleサービスから有効な状態が返されませんでした"
        }
        (Language::Es, "Capselle 后台未返回有效状态") => {
            "Capselle no devolvió un estado válido del servicio"
        }
        (Language::Fr, "Capselle 后台未返回有效状态") => {
            "Capselle n’a pas renvoyé d’état de service valide"
        }
        (Language::Ja, "仅接受当前版本的自定义方案") => {
            "このバージョンのカスタムプロファイルのみ使用できます"
        }
        (Language::Es, "仅接受当前版本的自定义方案") => {
            "Solo se aceptan perfiles personalizados de esta versión"
        }
        (Language::Fr, "仅接受当前版本的自定义方案") => {
            "Seuls les profils personnalisés de cette version sont acceptés"
        }
        (Language::Ja, "录制中，按 Esc 取消") => "記録中 · Escでキャンセル",
        (Language::Es, "录制中，按 Esc 取消") => "Grabando · Esc para cancelar",
        (Language::Fr, "录制中，按 Esc 取消") => "Enregistrement · Échap pour annuler",
        (Language::Ja, "caps_lock") => "Caps Lock",
        (Language::Es, "caps_lock") => "Bloq Mayús",
        (Language::Fr, "caps_lock") => "Verr. Maj.",
        (Language::Ja, "left Ctrl") => "左Ctrl",
        (Language::Es, "left Ctrl") => "Ctrl izquierdo",
        (Language::Fr, "left Ctrl") => "Ctrl gauche",
        (Language::Ja, "right Ctrl") => "右Ctrl",
        (Language::Es, "right Ctrl") => "Ctrl derecho",
        (Language::Fr, "right Ctrl") => "Ctrl droit",
        (Language::Ja, "left Shift") => "左Shift",
        (Language::Es, "left Shift") => "Mayús izquierda",
        (Language::Fr, "left Shift") => "Maj gauche",
        (Language::Ja, "right Shift") => "右Shift",
        (Language::Es, "right Shift") => "Mayús derecha",
        (Language::Fr, "right Shift") => "Maj droit",
        (Language::Ja, "left Win") => "左Win",
        (Language::Es, "left Win") => "Win izquierda",
        (Language::Fr, "left Win") => "Win gauche",
        (Language::Ja, "right Win") => "右Win",
        (Language::Es, "right Win") => "Win derecha",
        (Language::Fr, "right Win") => "Win droit",
        (Language::Ja, "按住") => "長押し",
        (Language::Es, "按住") => "Mantener pulsado",
        (Language::Fr, "按住") => "Maintenir",
        (Language::Ja, "映射") => "割り当て",
        (Language::Es, "映射") => "Asignación",
        (Language::Fr, "映射") => "Mappage",
        (Language::Ja, "修改") => "変更",
        (Language::Es, "修改") => "Cambiar",
        (Language::Fr, "修改") => "Modifier",
        (Language::Ja, "清除快捷键") => "ショートカットをクリア",
        (Language::Es, "清除快捷键") => "Borrar atajo",
        (Language::Fr, "清除快捷键") => "Effacer le raccourci",
        (Language::Ja, "冲突于") => "競合先:",
        (Language::Es, "冲突于") => "En conflicto con:",
        (Language::Fr, "冲突于") => "En conflit avec :",
        (Language::Ja, "序列前缀冲突于") => "シーケンスの先頭が競合:",
        (Language::Es, "序列前缀冲突于") => {
            "El prefijo de secuencia entra en conflicto con:"
        }
        (Language::Fr, "序列前缀冲突于") => "Le préfixe de séquence entre en conflit avec :",
        (Language::Ja, "删除「{}」？") => "「{}」を削除しますか？",
        (Language::Es, "删除「{}」？") => "¿Eliminar «{}»?",
        (Language::Fr, "删除「{}」？") => "Supprimer « {} » ?",
        (Language::Ja, "方案名称") => "プロファイル名",
        (Language::Es, "方案名称") => "Nombre del perfil",
        (Language::Fr, "方案名称") => "Nom du profil",
        _ => return None,
    };
    Some(value)
}

pub(super) fn diagnostic(language: Language, source: &str) -> String {
    let language = language.resolved();
    let translation = match source {
        "Unsupported configuration schema" => Some((
            "サポートされていない設定スキーマです",
            "El esquema de configuración no es compatible",
            "Le schéma de configuration n’est pas pris en charge",
        )),
        "Invalid Caps physical key or timeout" => Some((
            "Capsの物理キーまたはタイムアウトが無効です",
            "La tecla física o el tiempo de espera de Caps no es válido",
            "La touche physique ou le délai de Caps est invalide",
        )),
        "Caps trigger requires one physical key and optional non-duplicate modifiers" => Some((
            "Capsトリガーには物理キー1つと重複しない修飾キーを指定してください",
            "El activador Caps requiere una tecla física y modificadores opcionales sin duplicados",
            "Le déclencheur Caps requiert une touche physique et des modificateurs sans doublon",
        )),
        "The trigger shortcut is reserved; short taps run Caps tap, not the original shortcut" => {
            Some((
                "このショートカットはCapsトリガーに予約されています。短く押すと元のショートカットではなくCapsのタップ動作を実行します",
                "El atajo queda reservado para Caps; un toque breve ejecuta la acción de Caps, no el atajo original",
                "Le raccourci est réservé au déclencheur Caps ; une pression brève exécute l’action Caps, pas le raccourci d’origine",
            ))
        }
        "At most 32 layers are supported" => Some((
            "レイヤーは最大32個まで使用できます",
            "Se admiten como máximo 32 capas",
            "32 calques au maximum sont pris en charge",
        )),
        "Duplicate layer id" => Some((
            "レイヤーIDが重複しています",
            "El ID de la capa está duplicado",
            "L’identifiant du calque est en double",
        )),
        "Duplicate binding id in layer" => Some((
            "レイヤー内の割り当てIDが重複しています",
            "El ID de asignación está duplicado en la capa",
            "L’identifiant de raccourci est en double dans le calque",
        )),
        "An auto_app layer needs an application condition" => Some((
            "auto_appレイヤーにはアプリ条件が必要です",
            "Una capa auto_app necesita una condición de aplicación",
            "Un calque auto_app nécessite une condition d’application",
        )),
        "Trigger length must be between 1 and 8" => Some((
            "トリガーの長さは1～8キーにしてください",
            "El activador debe tener entre 1 y 8 teclas",
            "Le déclencheur doit contenir de 1 à 8 touches",
        )),
        "Mouse triggers are reserved for single-button window actions" => Some((
            "マウストリガーは単一ボタンのウィンドウ操作専用です",
            "Los activadores del ratón se reservan para acciones de ventana con un solo botón",
            "Les déclencheurs souris sont réservés aux actions de fenêtre à un seul bouton",
        )),
        "Too many modifiers" => Some((
            "修飾キーが多すぎます",
            "Hay demasiados modificadores",
            "Il y a trop de modificateurs",
        )),
        "Known Windows shortcut; system interception may take priority" => Some((
            "Windowsの予約ショートカットです。システム側が優先する場合があります",
            "Atajo conocido de Windows; el sistema puede interceptarlo primero",
            "Raccourci Windows connu ; le système peut le traiter en priorité",
        )),
        "Caps trigger cannot also be a key inside its own layer" => Some((
            "Capsトリガーのキーは同じレイヤー内のキーとして使えません",
            "La tecla activadora de Caps no puede usarse también dentro de su propia capa",
            "La touche déclencheuse de Caps ne peut pas aussi être utilisée dans son propre calque",
        )),
        "Two bindings match the same trigger" => Some((
            "同じトリガーに複数の割り当てが一致しています",
            "Varias asignaciones coinciden con el mismo activador",
            "Plusieurs raccourcis correspondent au même déclencheur",
        )),
        "A sequence endpoint is also a prefix" => Some((
            "シーケンスの終端が別のシーケンスの先頭にもなっています",
            "El final de una secuencia también es el prefijo de otra",
            "La fin d’une séquence sert aussi de préfixe à une autre",
        )),
        "At most 2048 bindings are supported" => Some((
            "割り当ては最大2048個まで使用できます",
            "Se admiten como máximo 2048 asignaciones",
            "2048 raccourcis au maximum sont pris en charge",
        )),
        "Equal-priority application layers can overlap" => Some((
            "同じ優先度のアプリレイヤーが重なる可能性があります",
            "Las capas de aplicaciones con la misma prioridad pueden solaparse",
            "Des calques d’application de même priorité peuvent se chevaucher",
        )),
        "Action nesting exceeds 8" => Some((
            "アクションの入れ子は8階層までです",
            "Las acciones no pueden anidarse más de 8 niveles",
            "Les actions ne peuvent pas dépasser 8 niveaux d’imbrication",
        )),
        "Move and resize require a direct Caps + left/right mouse button; this binding is unsupported and will be skipped" => {
            Some((
                "ウィンドウの移動とサイズ変更にはCapsとマウスの左／右ボタンの直接割り当てが必要です。この割り当ては未対応のため無視されます",
                "Mover o cambiar el tamaño requiere asignar directamente Caps y el botón izquierdo o derecho del ratón; esta asignación no es compatible y se omitirá",
                "Le déplacement et le redimensionnement nécessitent une association directe de Caps avec le bouton gauche ou droit de la souris ; cette association n’est pas prise en charge et sera ignorée",
            ))
        }
        "Window opacity requires wheel_up or wheel_down with Caps or at least one Ctrl/Shift/Alt/Win modifier; empty and unsupported prefixes are skipped" => {
            Some((
                "不透明度にはホイールと Caps、Ctrl、Shift、Alt、Win のいずれかを組み合わせてください",
                "Para cambiar la opacidad, combina la rueda con Caps, Ctrl, Mayús, Alt o Win",
                "Pour modifier l’opacité, combinez la molette avec Caps, Ctrl, Maj, Alt ou Win",
            ))
        }
        "Window move uses the left button and resize uses the right button; enable Caps or choose at least one modifier. Empty or unsupported bindings are skipped" => {
            Some((
                "ウィンドウ移動は左ボタン、サイズ変更は右ボタンを使います。Capsを有効にするか、修飾キーを1つ以上選んでください。修飾キーがない場合や未対応の割り当ては無視されます",
                "Mover una ventana usa el botón izquierdo y cambiar su tamaño usa el derecho. Activa Caps o elige al menos un modificador. Las asignaciones vacías o no compatibles se omiten",
                "Le déplacement utilise le bouton gauche et le redimensionnement le bouton droit. Activez Caps ou choisissez au moins un modificateur. Les associations vides ou non prises en charge sont ignorées",
            ))
        }
        "Window actions require one direct Caps trigger; move and resize use a mouse button" => {
            Some((
                "ウィンドウ操作にはCapsレイヤーの直接キー割り当てが必要です。移動とサイズ変更にはマウスボタンを使います",
                "Las acciones de ventana requieren una tecla directa en la capa Caps; mover y redimensionar usan un botón del ratón",
                "Les actions de fenêtre nécessitent une touche directe dans le calque Caps ; le déplacement et le redimensionnement utilisent un bouton de la souris",
            ))
        }
        "Only direct Caps + left/right mouse move/resize bindings are supported" => Some((
            "Capsとマウス左／右ボタンを直接組み合わせた移動／サイズ変更のみ対応しています",
            "Solo se admiten asignaciones directas de Caps con el botón izquierdo o derecho para mover o cambiar el tamaño",
            "Seules les associations directes de Caps avec le bouton gauche ou droit pour déplacer ou redimensionner sont prises en charge",
        )),
        "Invalid send_keys size or repetition" => Some((
            "send_keysのサイズまたは繰り返し回数が無効です",
            "El tamaño o la repetición de send_keys no es válido",
            "La taille ou la répétition de send_keys est invalide",
        )),
        "Action sequence must contain 1–16 actions" => Some((
            "アクションシーケンスは1～16個の操作を含めてください",
            "La secuencia debe contener entre 1 y 16 acciones",
            "La séquence doit contenir de 1 à 16 actions",
        )),
        "Shell action requires explicit authorization in its profile" => Some((
            "Shellアクションはプロファイルで明示的に許可する必要があります",
            "El perfil debe autorizar explícitamente la acción Shell",
            "Le profil doit autoriser explicitement l’action Shell",
        )),
        "Invalid program action" => Some((
            "プログラムアクションが無効です",
            "La acción de programa no es válida",
            "L’action de programme est invalide",
        )),
        "Invalid open target" => Some((
            "開く対象が無効です",
            "El destino que se va a abrir no es válido",
            "La cible à ouvrir est invalide",
        )),
        _ => None,
    };
    let (ja, es, fr) = if let Some(translation) = translation {
        translation
    } else if let Some(value) = source.strip_prefix("Unknown physical key ") {
        match language {
            Language::Ja => return format!("不明な物理キー: {value}"),
            Language::Es => return format!("Tecla física desconocida: {value}"),
            Language::Fr => return format!("Touche physique inconnue : {value}"),
            _ => return source.to_owned(),
        }
    } else if let Some(value) = source.strip_prefix("Unknown output key ") {
        match language {
            Language::Ja => return format!("不明な出力キー: {value}"),
            Language::Es => return format!("Tecla de salida desconocida: {value}"),
            Language::Fr => return format!("Touche de sortie inconnue : {value}"),
            _ => return source.to_owned(),
        }
    } else if let Some(value) = source.strip_prefix("Unknown action ") {
        match language {
            Language::Ja => return format!("不明なアクション: {value}"),
            Language::Es => return format!("Acción desconocida: {value}"),
            Language::Fr => return format!("Action inconnue : {value}"),
            _ => return source.to_owned(),
        }
    } else if let Some(value) = source.strip_prefix("Unknown layer ") {
        match language {
            Language::Ja => return format!("不明なレイヤー: {value}"),
            Language::Es => return format!("Capa desconocida: {value}"),
            Language::Fr => return format!("Calque inconnu : {value}"),
            _ => return source.to_owned(),
        }
    } else if let Some(value) = source.strip_prefix("Manual layer ") {
        if let Some(layer) = value.strip_suffix(" has no entry action") {
            match language {
                Language::Ja => return format!("手動レイヤー{layer}に入るアクションがありません"),
                Language::Es => {
                    return format!("La capa manual {layer} no tiene una acción de entrada");
                }
                Language::Fr => {
                    return format!("Le calque manuel {layer} n’a pas d’action d’entrée");
                }
                _ => return source.to_owned(),
            }
        }
        return source.to_owned();
    } else if let Some(value) = source.strip_prefix("Duplicate binding id in layer ") {
        match language {
            Language::Ja => return format!("レイヤー内の割り当てIDが重複しています: {value}"),
            Language::Es => return format!("ID de asignación duplicado en la capa: {value}"),
            Language::Fr => {
                return format!("Identifiant de raccourci en double dans le calque : {value}");
            }
            _ => return source.to_owned(),
        }
    } else if let Some(value) = source.strip_prefix("Layer ") {
        if let Some((layer, blocked)) = value.split_once(" can block lower layer ") {
            match language {
                Language::Ja => {
                    return format!(
                        "レイヤー{layer}が下位レイヤー{blocked}をブロックする可能性があります"
                    );
                }
                Language::Es => {
                    return format!("La capa {layer} puede bloquear la capa inferior {blocked}");
                }
                Language::Fr => {
                    return format!("Le calque {layer} peut bloquer le calque inférieur {blocked}");
                }
                _ => return source.to_owned(),
            }
        }
        return source.to_owned();
    } else {
        return source.to_owned();
    };
    match language {
        Language::Ja => ja.to_owned(),
        Language::Es => es.to_owned(),
        Language::Fr => fr.to_owned(),
        _ => source.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::text;
    use capselle_model::Language;

    #[test]
    fn reviewed_common_feedback_has_ja_es_fr_translations() {
        for source in ["撤销", "方案已保存", "保存设置失败", "保存失败"] {
            let values =
                [Language::Ja, Language::Es, Language::Fr].map(|language| text(language, source));
            assert!(values.iter().all(|value| *value != source), "{source}");
            assert!(values.iter().all(|value| !value.is_empty()), "{source}");
        }
    }
}
