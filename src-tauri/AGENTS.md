# src-tauri/
> L2 | 父级: /Users/geekmai/Documents/Code/3ds-stardew-editor/AGENTS.md
> 成员清单
> Cargo.toml: Tauri 2、序列化、ZIP、zlib 与 XML 校验依赖
> tauri.conf.json: 960×680 固定桌面窗口、前端构建和应用身份配置
> capabilities/default.json: Tauri 默认窗口权限
> src/: Rust 命令层与存档格式适配实现
> 法则: 公共分派集中在 src/save.rs，格式字节操作分别位于 save/sv3ds.rs 与 save/switch.rs，禁止前端自行拼接路径或改字节
> [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
