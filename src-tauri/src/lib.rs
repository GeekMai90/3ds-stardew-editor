// [INPUT]: Tauri runtime、dialog plugin、save 模块的 3DS/Switch 命令实现
// [OUTPUT]: 暴露统一扫描、读取和格式分派写回命令，并启动桌面窗口
// [POS]: 原生应用编排层，隔离 Tauri 生命周期与存档格式适配逻辑
// [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md

mod save;

#[tauri::command]
fn scan_saves() -> Result<Vec<save::SaveRecord>, String> {
    save::scan_saves()
}

#[tauri::command]
fn scan_saves_in_root(root: String) -> Result<Vec<save::SaveRecord>, String> {
    save::scan_saves_in_root(&root)
}

#[tauri::command]
fn write_save(request: save::WriteSaveRequest) -> Result<save::WriteResult, String> {
    save::write_save(request)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_saves,
            scan_saves_in_root,
            write_save
        ])
        .run(tauri::generate_context!())
        .expect("启动 Tauri 应用失败");
}
