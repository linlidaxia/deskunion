//! Minimal i18n: English source strings mapped to Simplified Chinese at
//! runtime. `t()` returns the translation when the active language is
//! Chinese, otherwise the English source itself — so call sites keep a
//! single static lifetime and no new dependencies are introduced.
//!
//! Language detection runs once per process: `DESKUNION_LANG` wins
//! (`zh`/`en`), then `LC_ALL`/`LC_MESSAGES`/`LANG`, and on macOS — where
//! GUI apps do not inherit LANG — the system's preferred UI languages.

use std::sync::OnceLock;

use deskunion_ipc::Position;

/// Returns the translation of `s`, or `s` itself when there is no
/// translation or the active language is English.
pub fn t(s: &'static str) -> &'static str {
    if lang_zh() {
        find_zh(s).unwrap_or(s)
    } else {
        s
    }
}

/// Expands a `{placeholder}` template through [`t`], then substitutes the
/// given `(placeholder, value)` pairs. Used where the English wording
/// interpolates values and the Chinese word order differs.
pub fn tf(template: &'static str, values: &[(&str, &str)]) -> String {
    let mut out = t(template).to_string();
    for (key, value) in values {
        out = out.replace(key, value);
    }
    out
}

/// Whether the active language is Simplified Chinese.
pub fn lang_zh() -> bool {
    static ZH: OnceLock<bool> = OnceLock::new();
    *ZH.get_or_init(detect_zh)
}

fn detect_zh() -> bool {
    if let Ok(force) = std::env::var("DESKUNION_LANG") {
        return force.trim().to_lowercase().starts_with("zh");
    }
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(key) {
            let value = value.trim();
            if !value.is_empty() {
                return value.to_lowercase().starts_with("zh");
            }
        }
    }
    // macOS GUI apps launched from Finder do not inherit LANG; ask the
    // system for the preferred UI languages instead.
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("defaults")
            .args(["read", "-g", "AppleLanguages"])
            .output()
        {
            return String::from_utf8_lossy(&output.stdout)
                .to_lowercase()
                .contains("zh");
        }
    }
    // Windows GUI apps don't inherit LANG either. Ask the OS for the user's
    // default UI language; any Chinese locale shares primary language ID
    // 0x04 (zh-CN 0x0804, zh-TW 0x0404, zh-HK 0x0c04, ...).
    #[cfg(target_os = "windows")]
    {
        // SAFETY: GetUserDefaultUILanguage takes no arguments and has no
        // preconditions; it returns a LANGID (low word is the primary ID).
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        return lang_id & 0x03ff == 0x04;
    }
    false
}

#[cfg(target_os = "windows")]
#[allow(non_snake_case)]
unsafe extern "system" {
    #[link_name = "GetUserDefaultUILanguage"]
    fn GetUserDefaultUILanguage() -> u16;
}

fn find_zh(s: &'static str) -> Option<&'static str> {
    ZH.iter().find(|(en, _)| *en == s).map(|(_, zh)| *zh)
}

/// The capitalized UI wording for a screen position. The protocol's own
/// `Display` impl prints lowercase protocol tokens ("left"), which stay
/// untranslated.
pub fn position_text(position: &Position) -> &'static str {
    match position {
        Position::Left => t("Left"),
        Position::Right => t("Right"),
        Position::Top => t("Top"),
        Position::Bottom => t("Bottom"),
    }
}

/// English source string -> Simplified Chinese.
static ZH: &[(&str, &str)] = &[
    // window chrome and menus (lib.rs, app/mod.rs)
    ("General", "常规"),
    ("Keyboard Shortcuts", "键盘快捷键"),
    ("Quit", "退出"),
    ("Return Control to This Computer", "将控制权交还给这台电脑"),
    ("Navigation", "导航"),
    ("Connections Page", "连接页"),
    ("Audio Page", "音频页"),
    ("Logs Page", "日志页"),
    ("Settings Page", "设置页"),
    ("_File", "文件"),
    ("Main menu", "主菜单"),
    ("_Keyboard Shortcuts", "键盘快捷键"),
    ("_About DeskUnion", "关于 DeskUnion"),
    ("_Quit", "退出"),
    ("Audio error", "音频错误"),
    ("Client paired", "客户端已配对"),
    // page titles (navigation.rs)
    ("Connections", "连接"),
    ("Audio", "音频"),
    ("Logs", "日志"),
    ("Settings", "设置"),
    // shared copy (copy.rs)
    ("No authorized devices", "暂无已授权设备"),
    ("No devices connected", "暂无设备连接"),
    ("No active streams", "暂无活动音频流"),
    (
        "Device paired on the {pos}",
        "设备已配对到{pos}",
    ),
    (
        "{addr} is waiting: every screen edge is taken",
        "{addr} 正在等待：每个屏幕边缘都已被占用",
    ),
    ("Connected to server {addr}", "已连接到服务器 {addr}"),
    ("Server certificate changed", "服务器证书已变更"),
    (
        "DeskUnion does not connect until you trust the new certificate",
        "在你信任新证书之前，DeskUnion 不会进行连接",
    ),
    (
        "The server shows a different certificate than the one it showed before. \
         Trust it only if you reinstalled DeskUnion on the server or replaced its \
         certificate; otherwise another computer may be answering in its place.\n\n\
         Previous SHA-256 fingerprint:\n{expected}\n\nNew SHA-256 fingerprint:\n{got}",
        "服务器出示的证书与之前不同。仅当你确实在服务器上重装过 DeskUnion 或更换过其证书时才信任它；\
         否则可能有另一台电脑在冒充服务器。\n\n\
         之前的 SHA-256 指纹：\n{expected}\n\n新的 SHA-256 指纹：\n{got}",
    ),
    // connections page
    ("Shrink arrangement", "缩小布局"),
    ("Enlarge arrangement", "放大布局"),
    ("Input emulation is disabled", "输入模拟已禁用"),
    ("Relaunch DeskUnion to start capturing input", "重启 DeskUnion 以开始捕获输入"),
    ("Input capture is disabled", "输入捕获已禁用"),
    ("Re-enable", "重新启用"),
    ("Relaunch", "重启"),
    ("Grant", "授权"),
    ("Waiting for the server to allow this computer", "等待服务器允许这台电脑"),
    ("Can't reach the server", "无法连接服务器"),
    ("Reconnect", "重新连接"),
    ("_Keep blocked", "保持阻止"),
    ("_Trust new certificate", "信任新证书"),
    ("Share a keyboard and mouse", "共享键盘和鼠标"),
    ("Choose what this computer does", "选择这台电脑的角色"),
    ("Share this keyboard and mouse", "共享这台电脑的键盘和鼠标"),
    ("Use another computer's keyboard", "使用另一台电脑的键盘"),
    ("Screen arrangement", "屏幕布局"),
    ("Add client", "添加客户端"),
    ("This computer", "这台电脑"),
    ("Connect a client", "连接客户端"),
    (
        "On the other computer, choose Client and enter this address",
        "在另一台电脑上选择“客户端”并输入此地址",
    ),
    ("Port {port}", "端口 {port}"),
    ("Waiting for a position", "等待分配位置"),
    ("Server", "服务器"),
    ("Hostname or IP address", "主机名或 IP 地址"),
    ("Port", "端口"),
    ("Connection failed", "连接失败"),
    ("Review…", "查看…"),
    ("Server certificate", "服务器证书"),
    ("Checking…", "正在检查…"),
    ("Connect", "连接"),
    ("Controlling this computer", "正在控制这台电脑"),
    ("Enter the server's address", "请输入服务器地址"),
    ("Device paired", "设备已配对"),
    ("Stop", "停止"),
    ("Start", "开始"),
    // settings page
    ("Role", "角色"),
    ("Client", "客户端"),
    ("Hostname", "主机名"),
    ("Copy hostname", "复制主机名"),
    ("Listening port", "监听端口"),
    ("Certificate fingerprint", "证书指纹"),
    ("Copy fingerprint", "复制指纹"),
    ("Authorized devices", "已授权设备"),
    ("Revoke authorization", "撤销授权"),
    ("Authorize…", "授权…"),
    ("Share clipboard text", "共享剪贴板文本"),
    (
        "Restart DeskUnion on both computers to apply",
        "需在两台电脑上重启 DeskUnion 才能生效",
    ),
    ("Copied", "已复制"),
    ("Enter a port between 1 and 65535", "请输入 1–65535 之间的端口"),
    // audio page
    ("System audio needs macOS 14.6", "系统音频需要 macOS 14.6"),
    ("Receiving", "接收"),
    ("Play audio from clients", "播放客户端音频"),
    ("Output device", "输出设备"),
    ("Sending", "发送"),
    ("Send this computer's audio", "发送这台电脑的音频"),
    ("Capture source", "采集来源"),
    ("Bitrate", "比特率"),
    ("Jitter buffer", "抖动缓冲"),
    ("Milliseconds", "毫秒"),
    ("Active streams", "活动音频流"),
    ("System default", "系统默认"),
    ("Unavailable device ({id})", "不可用设备（{id}）"),
    ("system audio", "系统音频"),
    // logs page
    ("All events", "全部事件"),
    ("Errors", "错误"),
    ("Filter events", "筛选事件"),
    ("Clear", "清空"),
    ("Copy", "复制"),
    ("No events", "暂无事件"),
    // dialogs
    ("Add a client", "添加客户端"),
    (
        "Enter the fingerprint shown in the client's settings.",
        "输入客户端设置中显示的指纹。",
    ),
    ("_Cancel", "取消"),
    ("_Add", "添加"),
    ("Name (optional)", "名称（可选）"),
    ("Screen position", "屏幕位置"),
    ("32 hex bytes, such as aa:bb:…", "32 个十六进制字节，例如 aa:bb:…"),
    ("Add authorized device", "添加授权设备"),
    (
        "Enter the fingerprint shown on the other computer.",
        "输入另一台电脑上显示的指纹。",
    ),
    ("C_onfirm", "确认"),
    ("Description", "描述"),
    ("SHA-256 fingerprint", "SHA-256 指纹"),
    ("Allow this device to connect?", "允许此设备连接？"),
    (
        "Allow it only if this fingerprint matches the one shown on that computer.",
        "仅当此指纹与那台电脑上显示的指纹一致时才允许。",
    ),
    ("_Allow", "允许"),
    // client rows
    ("No hostname", "无主机名"),
    ("Enter a port from 1 to 65535", "请输入 1–65535 范围内的端口"),
    ("Offline", "离线"),
    ("audio buffer {ms} ms", "音频缓冲 {ms} ms"),
    ("TLS active", "TLS 已加密"),
    ("sending audio", "正在发送音频"),
    ("Screen number", "屏幕编号"),
    ("Connected", "已连接"),
    ("Connection is encrypted (TLS)", "连接已加密（TLS）"),
    ("Connection is encrypted", "连接已加密"),
    ("Enabled", "启用"),
    ("Connected from", "连接来源"),
    ("Position", "位置"),
    ("Delete client", "删除客户端"),
    ("Delete this client?", "删除此客户端？"),
    ("The device will need to be paired again.", "该设备之后需要重新配对。"),
    ("_Delete", "删除"),
    (
        "Round trip to this computer: {ms} ms",
        "到这台电脑的往返延迟：{ms} ms",
    ),
    (
        "Measuring the round trip to this computer",
        "正在测量到这台电脑的往返延迟",
    ),
    // parked / incoming device rows
    ("Assign", "分配"),
    (
        "Assign {addr} to the selected screen position",
        "将 {addr} 分配到所选屏幕位置",
    ),
    ("Screen position for this device", "此设备的屏幕位置"),
    ("Screen position for {addr}", "{addr} 的屏幕位置"),
    ("Connected · {position} · {fp}", "已连接 · {position} · {fp}"),
    ("Connected · {fp}", "已连接 · {fp}"),
    // audio stream rows
    ("Buffered {ms} ms · {lost} packets lost", "已缓冲 {ms} ms · 丢包 {lost} 个"),
    ("Incoming audio level from {addr}", "传入音频电平（{addr}）"),
    // screen arrangement
    (
        "Page Up/Down or Home/End choose a device; arrow keys move it; Escape cancels a drag.",
        "Page Up/Down 或 Home/End 选择设备；方向键移动设备；Escape 取消拖动。",
    ),
    ("Drag a device to choose its screen edge.", "拖动设备以选择其屏幕边缘。"),
    ("Device arrangement", "设备布局"),
    ("Drop here", "放到这里"),
    ("This device", "这台设备"),
    ("Add a client to arrange it here", "添加客户端后可在此排列"),
    ("Unnamed device", "未命名设备"),
    ("Paired · offline", "已配对 · 离线"),
    ("Paused", "已暂停"),
    ("screen {n}, {name}, {status}, on the {pos} edge", "屏幕 {n}，{name}，{status}，位于{pos}"),
    ("{host} with {devices}.", "{host}，包含：{devices}。"),
    (" Selected: screen {n}, {name}.", " 已选中：屏幕 {n}，{name}。"),
    ("{host}. No devices to arrange.", "{host}。暂无可排列的设备。"),
    ("Left", "左侧"),
    ("Right", "右侧"),
    ("Top", "顶部"),
    ("Bottom", "底部"),
    // tray
    ("Hide window", "隐藏窗口"),
    ("Show window", "显示窗口"),
    ("Unnamed computer", "未命名电脑"),
    ("Stop sharing", "停止共享"),
    ("Start sharing", "开始共享"),
    ("Computers", "电脑"),
    ("Disconnect", "断开连接"),
    ("Reconnect now", "立即重连"),
    ("Sharing keyboard and mouse", "正在共享键盘和鼠标"),
    // status lines (session.rs, server_link.rs)
    ("Not configured", "未配置"),
    ("stopped", "已停止"),
    ("connected", "已连接"),
    ("connecting…", "正在连接…"),
    ("running", "运行中"),
    ("restarting input emulation…", "正在重启输入模拟…"),
    ("Server · {n} client connected", "服务器 · 已连接 {n} 台客户端"),
    ("Server · {n} clients connected", "服务器 · 已连接 {n} 台客户端"),
    ("waiting for authorization", "等待授权"),
    ("reconnecting…", "正在重连…"),
    ("retrying in {d}", "将于 {d} 后重试"),
    // macOS status item
    ("Open Deskunion", "打开 DeskUnion"),
    ("Quit Deskunion", "退出 DeskUnion"),
];
