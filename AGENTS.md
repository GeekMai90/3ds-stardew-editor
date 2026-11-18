# 3DS星露谷物语修改器

本项目是一个离线、跨平台的 Tauri 桌面工具，用于安全编辑 SV3DS 的人物名、农场名和喜欢的事。

<directory>
src/ - 前端界面与交互逻辑
src-tauri/ - Rust 文件扫描、存档解析与安全写回
docs/ - 产品、架构、质量与交接文档
.github/ - GitHub Actions 跨平台构建与发布流水线
</directory>

<config>
package.json - 前端开发、类型检查与 Tauri 命令
src-tauri/tauri.conf.json - 桌面应用窗口、构建与打包配置
src-tauri/Cargo.toml - Rust/Tauri 依赖
.github/workflows/release.yml - macOS 与 Windows 安装包发布流程
</config>

## 开发入口

- `npm install`：安装前端依赖
- `npm run dev`：只启动 Vite 前端
- `npm run tauri:dev`：启动桌面开发版
- `npm run typecheck`：检查 TypeScript
- `npm run build`：构建前端静态资源
- `npm run rust:test`：运行 Rust 存档解析测试

## 架构边界

- 前端只负责展示状态、收集新名称和调用 Tauri 命令。
- Rust 负责发现挂载卷、识别 `SDVS` 存档、解析固定字段、备份和写回。
- 存档写回必须先校验文件头与旧字段，再生成备份，最后保持原文件长度不变。

## 文档导航

先读 [README.md](README.md) 和 [ARCHITECTURE.md](ARCHITECTURE.md)，再按 [docs/00-index.md](docs/00-index.md) 进入具体记录。

## GEB 协议

L2 模块地图位于 `src/AGENTS.md`、`src-tauri/AGENTS.md` 与 `docs/AGENTS.md`。业务文件必须维护 L3 头部契约；代码或目录变化后，回环检查对应的 L2/L1 文档。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
