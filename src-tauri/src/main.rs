// [INPUT]: Tauri 生成的桌面上下文
// [OUTPUT]: 启动三层修改器应用
// [POS]: 原生桌面入口，业务命令位于 lib.rs/save.rs
// [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    three_ds_stardew_editor_lib::run();
}
