# src-tauri/src/
> L2 | 父级: /Users/geekmai/Documents/Code/3ds-stardew-editor/src-tauri/AGENTS.md
> 成员清单
> main.rs: 桌面程序入口，委托库层启动 Tauri
> lib.rs: Tauri command 注册和应用构建入口
> save.rs: 统一存档模型、挂载卷扫描、格式分派与 Tauri 写回结果
> save/sv3ds.rs: SV3DS saveN.bin 文件头、固定字段布局、备份与原地写回；包含 3DS 格式测试
> save/switch.rs: Switch JKSV ZIP 多内部存档、zlib 主存档、XML 双文件同步与新恢复包输出；包含 Switch 格式测试
> 法则: 平台路径只在扫描边界处理，具体存档格式知识留在对应适配器
> [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
