# src-tauri/src/
> L2 | 父级: /Users/geekmai/Documents/Code/3ds-stardew-editor/src-tauri/AGENTS.md
> 成员清单
> main.rs: 桌面程序入口，委托库层启动 Tauri
> lib.rs: Tauri command 注册和应用构建入口
> save.rs: SV3DS 存档扫描、固定字段解析、备份与写回；包含格式单元测试
> 法则: 平台路径只在扫描边界处理，存档格式知识只存在 save.rs
> [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
