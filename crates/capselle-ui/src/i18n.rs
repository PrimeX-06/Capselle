use capselle_model::Language;

pub(super) fn text(language: Language, source: &'static str) -> &'static str {
    let language = language.resolved();
    if let Some(value) = german_korean(language, source) {
        return value;
    }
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
        "窗口操作" => ("Windows", "窗口操作", "視窗操作", "視窗操作"),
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
        "暂停映射" => ("Pause Mapping", "暂停映射", "暫停對應", "暫停對應"),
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
        "注入方式" => ("Injection method", "注入方式", "注入方式", "注入方式"),
        "扫描码" => ("Scan code", "扫描码", "掃描碼", "掃描碼"),
        "虚拟键" => ("Virtual key", "虚拟键", "虛擬鍵", "虛擬鍵"),
        "传统事件" => ("Legacy event", "传统事件", "傳統事件", "傳統事件"),
        "注入方式可能影响游戏反作弊兼容性。" => (
            "The injection method may affect game anti-cheat compatibility.",
            "注入方式可能影响游戏反作弊兼容性。",
            "注入方式可能影響遊戲反作弊相容性。",
            "注入方式可能影響遊戲反作弊相容性。",
        ),
        "纯色" => ("Solid color", "纯色", "純色", "純色"),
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
        "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。" => {
            (
                "With this on, mapping keeps running when the window closes. Use the tray to reopen Capselle or exit.",
                "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。",
                "開啟後，關閉視窗時會繼續執行按鍵對應；可從通知區重新開啟視窗或結束 Capselle。",
                "開啟後，關閉視窗時會繼續執行按鍵對應；可從通知區重新開啟視窗或結束 Capselle。",
            )
        }
        "显示托盘图标" => (
            "Show tray icon",
            "显示托盘图标",
            "顯示通知區圖示",
            "顯示通知區圖示",
        ),
        "全屏时停用快捷键" => (
            "Disable shortcuts in full screen",
            "全屏时停用快捷键",
            "全螢幕時停用快速鍵",
            "全螢幕時停用快捷鍵",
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
        "此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。" => {
            (
                "Controls input service permissions. Windows may request UAC approval and restart the service when this changes.",
                "此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。",
                "此選項會調整背景輸入服務的權限；Windows 可能會要求 UAC 授權，並在切換後重新啟動服務。",
                "此選項會調整背景輸入服務的權限；Windows 可能會要求 UAC 授權，並在切換後重新啟動服務。",
            )
        }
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

fn german_korean(language: Language, source: &'static str) -> Option<&'static str> {
    if !matches!(language, Language::De | Language::Ko) {
        return None;
    }
    let (de, ko) = match source {
        "主页" => ("Startseite", "홈"),
        "键位编辑" => ("Tastenbelegung", "키 편집기"),
        "设置" => ("Einstellungen", "설정"),
        "光标移动" => ("Cursor bewegen", "커서 이동"),
        "文字选区" => ("Textauswahl", "텍스트 선택"),
        "删除与编辑" => ("Löschen und Bearbeiten", "삭제 및 편집"),
        "自定义映射" => ("Benutzerdefinierte Zuordnungen", "사용자 지정 매핑"),
        "保存设置失败" => (
            "Einstellungen konnten nicht gespeichert werden",
            "설정을 저장하지 못했습니다",
        ),
        "方案存在冲突，请先修复标红的按键" => (
            "Behebe zuerst die rot markierten Tastenkonflikte.",
            "빨간색으로 표시된 키 충돌을 먼저 해결하세요.",
        ),
        "方案已保存" => ("Profil gespeichert", "프로필을 저장했습니다"),
        "保存失败" => ("Speichern fehlgeschlagen", "저장하지 못했습니다"),
        "磁盘上的方案已更改，请重新载入后再编辑" => (
            "Dieses Profil wurde auf dem Datenträger geändert. Lade es vor der Bearbeitung neu.",
            "디스크에서 프로필이 변경되었습니다. 다시 불러온 후 편집하세요.",
        ),
        "请先保存或放弃当前修改" => (
            "Speichere oder verwerfe zuerst deine aktuellen Änderungen.",
            "현재 변경 사항을 먼저 저장하거나 취소하세요.",
        ),
        "切换方案失败" => (
            "Profil konnte nicht gewechselt werden",
            "프로필을 전환하지 못했습니다",
        ),
        "请输入方案名称" => ("Gib einen Profilnamen ein", "프로필 이름을 입력하세요"),
        "已有同名方案，请换一个名称" => (
            "Ein Profil mit diesem Namen ist bereits vorhanden. Wähle einen anderen Namen.",
            "같은 이름의 프로필이 있습니다. 다른 이름을 사용하세요.",
        ),
        "切换至预设失败" => (
            "Wechsel zur Voreinstellung fehlgeschlagen",
            "기본 프로필로 전환하지 못했습니다",
        ),
        "删除失败" => ("Löschen fehlgeschlagen", "삭제하지 못했습니다"),
        "已删除自定义方案" => (
            "Benutzerdefiniertes Profil gelöscht",
            "사용자 지정 프로필을 삭제했습니다",
        ),
        "后台未连接" => ("Dienst nicht verbunden", "서비스에 연결되지 않았습니다"),
        "正在恢复键位映射" => (
            "Tastenzuordnung wird wiederhergestellt",
            "키 매핑을 복구하고 있습니다",
        ),
        "键位映射恢复失败" => (
            "Tastenzuordnung konnte nicht wiederhergestellt werden",
            "키 매핑을 복구하지 못했습니다",
        ),
        "映射后台暂不可用，请恢复连接后再录制按键" => (
            "Der Dienst ist nicht verfügbar. Stelle die Verbindung wieder her, bevor du eine Taste aufzeichnest.",
            "매핑 서비스를 사용할 수 없습니다. 키를 기록하기 전에 다시 연결하세요.",
        ),
        "导入 Capselle 方案" => ("Capselle-Profil importieren", "Capselle 프로필 가져오기"),
        "导入失败" => ("Import fehlgeschlagen", "가져오지 못했습니다"),
        "导出失败" => ("Export fehlgeschlagen", "내보내지 못했습니다"),
        "方案已导出" => ("Profil exportiert", "프로필을 내보냈습니다"),
        "关闭窗口" => ("Fenster schließen", "창 닫기"),
        "映射已暂停" => ("Tastenzuordnung pausiert", "키 매핑이 일시 중지되었습니다"),
        "映射运行中" => ("Tastenzuordnung aktiv", "키 매핑이 실행 중입니다"),
        "键位映射已暂停" => (
            "Tastenzuordnung ist pausiert",
            "키 매핑이 일시 중지되었습니다",
        ),
        "无法连接键位映射服务" => (
            "Verbindung zum Tastenzuordnungsdienst fehlgeschlagen",
            "키 매핑 서비스에 연결하지 못했습니다",
        ),
        "恢复映射" => ("Zuordnung fortsetzen", "매핑 다시 시작"),
        "暂停映射" => ("Zuordnung pausieren", "매핑 일시 중지"),
        "重新连接" => ("Erneut verbinden", "다시 연결"),
        "当前方案" => ("Aktuelles Profil", "현재 프로필"),
        "编辑键位" => ("Tasten bearbeiten", "키 편집"),
        "移动光标" => ("Cursor bewegen", "커서 이동"),
        "选择文字" => ("Text auswählen", "텍스트 선택"),
        "行首" => ("Zeilenanfang", "줄 시작"),
        "行尾" => ("Zeilenende", "줄 끝"),
        "选择当前行" => ("Aktuelle Zeile auswählen", "현재 줄 선택"),
        "换行" => ("Neue Zeile", "줄 바꿈"),
        "在下方插入新行" => ("Neue Zeile darunter einfügen", "아래에 새 줄 삽입"),
        "未设置" => ("Nicht zugewiesen", "할당되지 않음"),
        "常用操作" => ("Häufige Aktionen", "자주 사용하는 작업"),
        "方案列表" => ("Profile", "프로필 목록"),
        "窗口操作" => ("Fensteraktionen", "창 작업"),
        "键位方案" => ("Tastenprofil", "키 프로필"),
        "新增映射" => ("Zuordnung hinzufügen", "매핑 추가"),
        "撤销" => ("Rückgängig", "실행 취소"),
        "重做" => ("Wiederholen", "다시 실행"),
        "导入" => ("Importieren", "가져오기"),
        "导出" => ("Exportieren", "내보내기"),
        "重命名" => ("Umbenennen", "이름 바꾸기"),
        "切回预设" => ("Zur Voreinstellung wechseln", "기본 프로필로 전환"),
        "删除方案" => ("Profil löschen", "프로필 삭제"),
        "将另存为自定义方案" => (
            "Wird als benutzerdefiniertes Profil gespeichert",
            "사용자 지정 프로필로 저장됩니다",
        ),
        "键位修改尚未保存" => (
            "Tastenänderungen sind noch nicht gespeichert",
            "키 변경 사항이 저장되지 않았습니다",
        ),
        "放弃修改" => ("Änderungen verwerfen", "변경 사항 취소"),
        "保存" => ("Speichern", "저장"),
        "重命名方案" => ("Profil umbenennen", "프로필 이름 바꾸기"),
        "删除后将切回内置预设。" => (
            "Nach dem Löschen wird das integrierte Profil wiederhergestellt.",
            "삭제하면 기본 제공 프로필로 전환됩니다.",
        ),
        "保存键位修改？" => ("Tastenänderungen speichern?", "키 변경 사항을 저장할까요?"),
        "关闭前可以保存修改，也可以放弃本次编辑。" => (
            "Speichere deine Änderungen vor dem Schließen oder verwirf diese Bearbeitung.",
            "닫기 전에 변경 사항을 저장하거나 이번 편집을 취소할 수 있습니다.",
        ),
        "取消" => ("Abbrechen", "취소"),
        "确认删除" => ("Löschen bestätigen", "삭제 확인"),
        "放弃并关闭" => ("Verwerfen und schließen", "취소하고 닫기"),
        "保存并关闭" => ("Speichern und schließen", "저장하고 닫기"),
        "还没有自定义映射。新增一条后，分别录制 Caps 触发键和输出组合键。" => {
            (
                "Noch keine benutzerdefinierten Zuordnungen. Füge eine hinzu und zeichne dann den Caps-Auslöser sowie die auszugebende Tastenkombination auf.",
                "사용자 지정 매핑이 없습니다. 매핑을 추가한 다음 Caps 트리거와 출력 키 조합을 각각 기록하세요.",
            )
        }
        "触发键与现有绑定冲突" => (
            "Auslöser steht in Konflikt mit einer vorhandenen Belegung",
            "트리거가 기존 바인딩과 충돌합니다",
        ),
        "触发键与序列前缀冲突" => (
            "Auslöser steht in Konflikt mit einem Sequenzpräfix",
            "트리거가 시퀀스 접두 키와 충돌합니다",
        ),
        "Windows 保留组合键" => (
            "Von Windows reservierte Tastenkombination",
            "Windows 예약 키 조합",
        ),
        "输出" => ("Ausgabe", "출력"),
        "鼠标左键" => ("Linke Maustaste", "마우스 왼쪽 버튼"),
        "调整窗口不透明度" => ("Fensterdeckkraft anpassen", "창 불투명도 조정"),
        "滚轮上下" => ("Mausrad", "마우스 휠"),
        "滚轮向下" => ("Mausrad nach unten", "휠 아래로"),
        "鼠标右键" => ("Rechte Maustaste", "마우스 오른쪽 버튼"),
        "鼠标中键" => ("Mittlere Maustaste", "마우스 가운데 버튼"),
        "录制映射输出组合键" => (
            "Auszugebende Tastenkombination aufzeichnen",
            "매핑 출력 키 조합 기록",
        ),
        "录制 Caps 触发组合键" => (
            "Caps-Auslöserkombination aufzeichnen",
            "Caps 트리거 키 조합 기록",
        ),
        "按下组合键 · Esc 取消" => (
            "Tastenkombination drücken · Esc zum Abbrechen",
            "키 조합을 누르세요 · Esc를 눌러 취소",
        ),
        "录入前缀" => ("Präfix aufzeichnen", "접두 키 기록"),
        "录入前缀中 · 松开修饰键提交" => (
            "Präfix wird aufgezeichnet · zum Übernehmen Modifikatortasten loslassen",
            "접두 키 기록 중 · 적용하려면 보조 키를 놓으세요",
        ),
        "停用 / 无前缀" => ("Deaktivieren / kein Präfix", "사용 안 함 / 접두 키 없음"),
        "停用窗口操作前缀" => (
            "Fensteraktionspräfix deaktivieren",
            "창 작업 접두 키 사용 안 함",
        ),
        "窗口前缀只接受 Ctrl、Shift、Alt、Win 和 Caps" => (
            "Fensterpräfixe unterstützen nur Ctrl, Shift, Alt, Win und Caps.",
            "창 접두 키에는 Ctrl, Shift, Alt, Win, Caps만 사용할 수 있습니다.",
        ),
        "删除自定义映射" => (
            "Benutzerdefinierte Zuordnung löschen",
            "사용자 지정 매핑 삭제",
        ),
        "设置已更改" => ("Einstellungen geändert", "설정이 변경되었습니다"),
        "跟随系统" => ("Systemstandard", "시스템 설정 따르기"),
        "亮色" => ("Hell", "밝게"),
        "暗色" => ("Dunkel", "어둡게"),
        "主题" => ("Design", "테마"),
        "语言" => ("Sprache", "언어"),
        "透明效果" => ("Transparenzeffekt", "투명 효과"),
        "背景材质" => ("Hintergrundmaterial", "배경 재질"),
        "注入方式" => ("Eingabemethode", "입력 방식"),
        "扫描码" => ("Scan-Code", "스캔 코드"),
        "虚拟键" => ("Virtuelle Taste", "가상 키"),
        "传统事件" => ("Legacy-Ereignis", "레거시 이벤트"),
        "注入方式可能影响游戏反作弊兼容性。" => (
            "Die Eingabemethode kann die Kompatibilität mit Anti-Cheat-Systemen beeinflussen.",
            "입력 방식은 게임 안티치트 호환성에 영향을 줄 수 있습니다.",
        ),
        "纯色" => ("Einfarbig", "단색"),
        "开机自启" => ("Mit Windows starten", "Windows 시작 시 실행"),
        "启动时隐藏窗口" => ("Fenster beim Start ausblenden", "시작할 때 창 숨기기"),
        "关闭时隐藏到托盘" => (
            "Beim Schließen im Infobereich minimieren",
            "닫을 때 알림 영역으로 최소화",
        ),
        "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。" => {
            (
                "Wenn diese Option aktiviert ist, läuft die Tastenzuordnung beim Schließen des Fensters weiter. Öffne Capselle über den Infobereich erneut oder beende es dort.",
                "이 옵션을 켜면 창을 닫아도 키 매핑이 계속 실행됩니다. 알림 영역에서 창을 다시 열거나 Capselle을 종료할 수 있습니다.",
            )
        }
        "显示托盘图标" => ("Symbol im Infobereich anzeigen", "알림 영역 아이콘 표시"),
        "全屏时停用快捷键" => (
            "Tastenkürzel im Vollbild deaktivieren",
            "전체 화면에서 단축키 비활성화",
        ),
        "Caps 触发键" => ("Caps-Auslöser", "Caps 트리거 키"),
        "切换 Caps 前缀" => ("Caps-Präfix umschalten", "Caps 접두 키 전환"),
        "触发键无效或与现有键位冲突，请在键位编辑中修复后保存。" => (
            "Der Auslöser ist ungültig oder steht in Konflikt mit einer vorhandenen Belegung. Behebe das Problem im Tasteneditor und speichere erneut.",
            "트리거가 유효하지 않거나 기존 키 설정과 충돌합니다. 키 편집기에서 수정한 후 저장하세요.",
        ),
        "Caps 触发键占用此键或修饰键" => (
            "Der Caps-Auslöser belegt diese Taste oder Modifikatortaste",
            "Caps 트리거가 이 키 또는 보조 키를 사용합니다",
        ),
        "交换 CapsLock 和 Esc" => ("Caps Lock und Esc tauschen", "Caps Lock과 Esc 바꾸기"),
        "屏蔽修饰键+CapsLock" => (
            "Modifikatortaste + Caps Lock unterdrücken",
            "보조 키 + Caps Lock 차단",
        ),
        "管理员模式" => ("Administratormodus", "관리자 모드"),
        "此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。" => {
            (
                "Diese Option ändert die Berechtigungen des Eingabedienstes. Windows kann eine UAC-Bestätigung anfordern und den Dienst nach der Änderung neu starten.",
                "이 옵션은 입력 서비스 권한을 변경합니다. Windows에서 UAC 승인을 요청할 수 있으며, 설정을 바꾸면 서비스가 다시 시작됩니다.",
            )
        }
        "键位映射" => ("Tastenzuordnung", "키 매핑"),
        "重启输入服务" => ("Eingabedienst neu starten", "입력 서비스 다시 시작"),
        "正在重启输入服务" => (
            "Eingabedienst wird neu gestartet …",
            "입력 서비스를 다시 시작하는 중…",
        ),
        "输入服务已重启，键位映射已恢复" => (
            "Eingabedienst neu gestartet. Tastenzuordnung ist wieder aktiv.",
            "입력 서비스를 다시 시작했고 키 매핑을 복구했습니다.",
        ),
        "输入服务未确认恢复，请退出并重新打开 Capselle" => (
            "Der Eingabedienst hat die Wiederherstellung nicht bestätigt. Beende Capselle und starte es erneut.",
            "입력 서비스에서 복구가 확인되지 않았습니다. Capselle을 종료한 후 다시 실행하세요.",
        ),
        "重启输入服务失败" => (
            "Eingabedienst konnte nicht neu gestartet werden",
            "입력 서비스를 다시 시작하지 못했습니다",
        ),
        "外观" => ("Darstellung", "모양"),
        "输入" => ("Eingabe", "입력"),
        "启动与托盘" => ("Start und Infobereich", "시작 및 알림 영역"),
        "后台服务" => ("Hintergrunddienst", "백그라운드 서비스"),
        "显示当前系统语言" => ("Aktuelle Systemsprache verwenden", "현재 시스템 언어 사용"),
        "Capselle 后台未返回有效状态" => (
            "Der Capselle-Dienst hat keinen gültigen Status zurückgegeben",
            "Capselle 서비스가 유효한 상태를 반환하지 않았습니다",
        ),
        "仅接受当前版本的自定义方案" => (
            "Nur benutzerdefinierte Profile dieser Version werden unterstützt",
            "현재 버전의 사용자 지정 프로필만 사용할 수 있습니다",
        ),
        "录制中，按 Esc 取消" => (
            "Aufzeichnung läuft · Esc zum Abbrechen",
            "기록 중 · Esc를 눌러 취소",
        ),
        "默认" => ("Standard", "기본값"),
        "Vim" => ("Vim", "Vim"),
        "caps_lock" => ("Feststelltaste", "Caps Lock"),
        "left Ctrl" => ("Linke Ctrl-Taste", "왼쪽 Ctrl"),
        "right Ctrl" => ("Rechte Ctrl-Taste", "오른쪽 Ctrl"),
        "left Shift" => ("Linke Umschalttaste", "왼쪽 Shift"),
        "right Shift" => ("Rechte Umschalttaste", "오른쪽 Shift"),
        "left Win" => ("Linke Windows-Taste", "왼쪽 Win"),
        "right Win" => ("Rechte Windows-Taste", "오른쪽 Win"),
        "按住" => ("Gedrückt halten", "길게 누르기"),
        "映射" => ("Zuordnung", "매핑"),
        "修改" => ("Ändern", "변경"),
        "清除快捷键" => ("Tastenkürzel löschen für", "바로 가기 키 지우기:"),
        "冲突于" => ("Konflikt mit:", "충돌 항목:"),
        "序列前缀冲突于" => (
            "Sequenzpräfix in Konflikt mit:",
            "시퀀스 접두 키 충돌 항목:",
        ),
        "删除「{}」？" => ("„{}“ löschen?", "‘{}’을(를) 삭제할까요?"),
        "方案名称" => ("Profilname", "프로필 이름"),
        _ => return None,
    };
    match language {
        Language::De => Some(de),
        Language::Ko => Some(ko),
        _ => None,
    }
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
        (Language::Ja, "注入方式") => "入力方式",
        (Language::Es, "注入方式") => "Método de inyección",
        (Language::Fr, "注入方式") => "Méthode d’injection",
        (Language::Ja, "扫描码") => "スキャンコード",
        (Language::Es, "扫描码") => "Código de escaneo",
        (Language::Fr, "扫描码") => "Code de balayage",
        (Language::Ja, "虚拟键") => "仮想キー",
        (Language::Es, "虚拟键") => "Tecla virtual",
        (Language::Fr, "虚拟键") => "Touche virtuelle",
        (Language::Ja, "传统事件") => "従来イベント",
        (Language::Es, "传统事件") => "Evento heredado",
        (Language::Fr, "传统事件") => "Événement hérité",
        (Language::Ja, "注入方式可能影响游戏反作弊兼容性。") => {
            "入力方式はゲームのアンチチート互換性に影響する可能性があります。"
        }
        (Language::Es, "注入方式可能影响游戏反作弊兼容性。") => {
            "El método de inyección puede afectar la compatibilidad con el antitrampas del juego."
        }
        (Language::Fr, "注入方式可能影响游戏反作弊兼容性。") => {
            "La méthode d’injection peut affecter la compatibilité avec l’anti-triche."
        }
        (Language::Ja, "背景材质") => "背景の素材",
        (Language::Es, "背景材质") => "Material de fondo",
        (Language::Fr, "背景材质") => "Matériau d’arrière-plan",
        (Language::Ja, "纯色") => "単色",
        (Language::Es, "纯色") => "Color sólido",
        (Language::Fr, "纯色") => "Uni",
        (Language::Ja, "开机自启") => "Windows起動時に開始",
        (Language::Es, "开机自启") => "Iniciar con Windows",
        (Language::Fr, "开机自启") => "Démarrer avec Windows",
        (Language::Ja, "关闭时隐藏到托盘") => "閉じると通知領域に最小化",
        (Language::Es, "关闭时隐藏到托盘") => "Minimizar a la bandeja al cerrar",
        (Language::Fr, "关闭时隐藏到托盘") => {
            "Réduire dans la zone de notification à la fermeture"
        }
        (Language::Ja, "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。") => {
            "有効にすると、ウィンドウを閉じてもマッピングを続行します。通知領域から再度開くか、Capselleを終了できます。"
        }
        (Language::Es, "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。") => {
            "Al activarlo, el mapeo sigue activo al cerrar la ventana. Puedes abrir Capselle de nuevo o salir desde la bandeja."
        }
        (Language::Fr, "开启后，关闭窗口时映射继续运行；从托盘可重新打开窗口或退出 Capselle。") => {
            "Activée, cette option maintient le mappage à la fermeture. Rouvrez Capselle ou quittez-le depuis la zone de notification."
        }
        (Language::Ja, "显示托盘图标") => "通知領域アイコンを表示",
        (Language::Es, "显示托盘图标") => "Mostrar icono en la bandeja",
        (Language::Fr, "显示托盘图标") => "Afficher l’icône dans la zone de notification",
        (Language::Ja, "全屏时停用快捷键") => "全画面表示中はショートカットを無効にする",
        (Language::Es, "全屏时停用快捷键") => "Desactivar atajos en pantalla completa",
        (Language::Fr, "全屏时停用快捷键") => "Désactiver les raccourcis en plein écran",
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
        (Language::Ja, "暂停映射") => "マッピングを一時停止",
        (Language::Es, "暂停映射") => "Pausar asignaciones",
        (Language::Fr, "暂停映射") => "Mettre en pause les raccourcis",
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
        (
            Language::Ja,
            "此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。",
        ) => {
            "入力サービスの権限を設定します。WindowsがUACの許可を求め、切り替え後にサービスを再起動する場合があります。"
        }
        (
            Language::Es,
            "此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。",
        ) => {
            "Configura los permisos del servicio de entrada. Windows puede solicitar autorización UAC y reiniciar el servicio al cambiar esta opción."
        }
        (
            Language::Fr,
            "此选项调整后台输入服务权限；Windows 可能会显示 UAC 授权，并在切换后重启服务。",
        ) => {
            "Définit les autorisations du service de saisie. Windows peut demander une autorisation UAC et redémarrer le service après modification."
        }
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
    if matches!(language, Language::De | Language::Ko) {
        return diagnostic_de_ko(language, source);
    }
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

fn diagnostic_de_ko(language: Language, source: &str) -> String {
    let fixed = match source {
        "Unsupported configuration schema" => (
            "Nicht unterstütztes Konfigurationsschema",
            "지원하지 않는 설정 스키마입니다",
        ),
        "Invalid Caps physical key or timeout" => (
            "Ungültige physische Caps-Taste oder Zeitüberschreitung",
            "Caps 물리 키 또는 시간 제한이 잘못되었습니다",
        ),
        "Caps trigger requires one physical key and optional non-duplicate modifiers" => (
            "Der Caps-Auslöser benötigt eine physische Taste und optionale, eindeutige Modifikatortasten",
            "Caps 트리거에는 물리 키 하나와 중복되지 않는 선택적 보조 키가 필요합니다",
        ),
        "The trigger shortcut is reserved; short taps run Caps tap, not the original shortcut" => (
            "Die Tastenkombination ist für Caps reserviert. Ein kurzes Tippen führt die Caps-Tippaktion aus.",
            "이 바로 가기는 Caps 전용입니다. 짧게 누르면 원래 바로 가기 대신 Caps 탭 동작을 실행합니다",
        ),
        "At most 32 layers are supported" => (
            "Es werden höchstens 32 Ebenen unterstützt",
            "레이어는 최대 32개까지 지원됩니다",
        ),
        "Duplicate layer id" => ("Doppelte Ebenen-ID", "레이어 ID가 중복되었습니다"),
        "Duplicate binding id in layer" => (
            "Doppelte Zuordnungs-ID in der Ebene",
            "레이어에서 매핑 ID가 중복되었습니다",
        ),
        "An auto_app layer needs an application condition" => (
            "Für eine auto_app-Ebene ist eine Anwendungsbedingung erforderlich",
            "auto_app 레이어에는 앱 조건이 필요합니다",
        ),
        "Trigger length must be between 1 and 8" => (
            "Der Auslöser muss 1 bis 8 Tasten enthalten",
            "트리거 길이는 1~8개 키여야 합니다",
        ),
        "Mouse triggers are reserved for single-button window actions" => (
            "Mausauslöser sind einzelnen Fensteraktionen vorbehalten",
            "마우스 트리거는 단일 버튼 창 동작 전용입니다",
        ),
        "Too many modifiers" => ("Zu viele Modifikatortasten", "보조 키가 너무 많습니다"),
        "Known Windows shortcut; system interception may take priority" => (
            "Bekannte Windows-Tastenkombination; Windows kann Vorrang haben",
            "Windows 예약 바로 가기입니다. 시스템이 먼저 처리할 수 있습니다",
        ),
        "Caps trigger cannot also be a key inside its own layer" => (
            "Die Caps-Auslösertaste kann nicht zugleich in ihrer Ebene verwendet werden",
            "Caps 트리거 키는 해당 레이어 안에서 다시 사용할 수 없습니다",
        ),
        "Two bindings match the same trigger" => (
            "Mehrere Zuordnungen verwenden denselben Auslöser",
            "여러 매핑이 같은 트리거와 일치합니다",
        ),
        "A sequence endpoint is also a prefix" => (
            "Das Ende einer Sequenz ist zugleich Präfix einer anderen",
            "시퀀스 끝 키가 다른 시퀀스의 접두 키이기도 합니다",
        ),
        "At most 2048 bindings are supported" => (
            "Es werden höchstens 2048 Zuordnungen unterstützt",
            "매핑은 최대 2048개까지 지원됩니다",
        ),
        "Equal-priority application layers can overlap" => (
            "Anwendungsebenen gleicher Priorität können sich überschneiden",
            "우선순위가 같은 앱 레이어가 겹칠 수 있습니다",
        ),
        "Action nesting exceeds 8" => (
            "Aktionen dürfen höchstens 8 Ebenen tief verschachtelt sein",
            "동작 중첩은 8단계를 초과할 수 없습니다",
        ),
        "Move and resize require a direct Caps + left/right mouse button; this binding is unsupported and will be skipped" => {
            (
                "Verschieben und Größenänderung benötigen Caps direkt mit der linken oder rechten Maustaste. Diese Zuordnung wird übersprungen.",
                "이동과 크기 조정은 Caps와 마우스 왼쪽/오른쪽 버튼을 직접 조합해야 합니다. 이 매핑은 건너뜁니다",
            )
        }
        "Window opacity requires wheel_up or wheel_down with Caps or at least one Ctrl/Shift/Alt/Win modifier; empty and unsupported prefixes are skipped" => {
            (
                "Für die Fensterdeckkraft muss das Mausrad mit Caps oder mindestens einer Modifikatortaste kombiniert werden.",
                "창 투명도 조절은 Caps 또는 Ctrl/Shift/Alt/Win 보조 키와 휠을 함께 사용해야 합니다",
            )
        }
        "Window move uses the left button and resize uses the right button; enable Caps or choose at least one modifier. Empty or unsupported bindings are skipped" => {
            (
                "Zum Verschieben wird die linke, zum Ändern der Größe die rechte Maustaste verwendet. Aktiviere Caps oder wähle mindestens eine Modifikatortaste.",
                "창 이동에는 왼쪽 버튼, 크기 조정에는 오른쪽 버튼을 사용합니다. Caps 또는 보조 키를 하나 이상 지정하세요",
            )
        }
        "Window actions require one direct Caps trigger; move and resize use a mouse button" => (
            "Fensteraktionen benötigen einen direkten Auslöser auf der Caps-Ebene. Verschieben und Größenänderung verwenden Maustasten.",
            "창 동작은 Caps 레이어의 직접 트리거가 필요합니다. 이동과 크기 조정에는 마우스 버튼을 사용합니다",
        ),
        "Only direct Caps + left/right mouse move/resize bindings are supported" => (
            "Nur direkte Caps-Zuordnungen mit linker/rechter Maustaste zum Verschieben oder Ändern der Größe werden unterstützt",
            "Caps와 왼쪽/오른쪽 마우스 버튼을 직접 조합한 이동/크기 조정만 지원됩니다",
        ),
        "Invalid send_keys size or repetition" => (
            "Ungültige Größe oder Wiederholungszahl für send_keys",
            "send_keys 크기 또는 반복 횟수가 잘못되었습니다",
        ),
        "Action sequence must contain 1–16 actions" => (
            "Eine Aktionsfolge muss 1 bis 16 Aktionen enthalten",
            "동작 시퀀스에는 1~16개 동작이 필요합니다",
        ),
        "Shell action requires explicit authorization in its profile" => (
            "Die Shell-Aktion muss im Profil ausdrücklich erlaubt sein",
            "프로필에서 Shell 동작을 명시적으로 허용해야 합니다",
        ),
        "Invalid program action" => ("Ungültige Programmaktion", "프로그램 동작이 잘못되었습니다"),
        "Invalid open target" => ("Ungültiges Öffnungsziel", "열기 대상이 잘못되었습니다"),
        _ => return diagnostic_de_ko_dynamic(language, source),
    };
    match language {
        Language::De => fixed.0.to_owned(),
        Language::Ko => fixed.1.to_owned(),
        _ => source.to_owned(),
    }
}

fn diagnostic_de_ko_dynamic(language: Language, source: &str) -> String {
    let (prefix, dynamic) = if let Some(value) = source.strip_prefix("Unknown physical key ") {
        ("physical", value)
    } else if let Some(value) = source.strip_prefix("Unknown output key ") {
        ("output", value)
    } else if let Some(value) = source.strip_prefix("Unknown action ") {
        ("action", value)
    } else if let Some(value) = source.strip_prefix("Unknown layer ") {
        ("layer", value)
    } else if let Some(value) = source.strip_prefix("Manual layer ") {
        let Some(value) = value.strip_suffix(" has no entry action") else {
            return source.to_owned();
        };
        return match language {
            Language::De => format!("Der manuellen Ebene {value} fehlt eine Eintrittsaktion"),
            Language::Ko => format!("수동 레이어 {value}에 진입 동작이 없습니다"),
            _ => source.to_owned(),
        };
    } else if let Some(value) = source.strip_prefix("Duplicate binding id in layer ") {
        return match language {
            Language::De => format!("Doppelte Zuordnungs-ID in Ebene {value}"),
            Language::Ko => format!("레이어에서 매핑 ID가 중복되었습니다: {value}"),
            _ => source.to_owned(),
        };
    } else if let Some(value) = source.strip_prefix("Layer ") {
        if let Some((layer, blocked)) = value.split_once(" can block lower layer ") {
            return match language {
                Language::De => {
                    format!("Ebene {layer} kann die darunterliegende Ebene {blocked} blockieren")
                }
                Language::Ko => {
                    format!("레이어 {layer}가 하위 레이어 {blocked}를 차단할 수 있습니다")
                }
                _ => source.to_owned(),
            };
        }
        return source.to_owned();
    } else {
        return source.to_owned();
    };
    let label = match (language, prefix) {
        (Language::De, "physical") => "Unbekannte physische Taste",
        (Language::Ko, "physical") => "알 수 없는 물리 키",
        (Language::De, "output") => "Unbekannte Ausgabetaste",
        (Language::Ko, "output") => "알 수 없는 출력 키",
        (Language::De, "action") => "Unbekannte Aktion",
        (Language::Ko, "action") => "알 수 없는 동작",
        (Language::De, "layer") => "Unbekannte Ebene",
        (Language::Ko, "layer") => "알 수 없는 레이어",
        _ => return source.to_owned(),
    };
    format!("{label}: {dynamic}")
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
