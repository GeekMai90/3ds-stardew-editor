# ADR 000：选择 Tauri

## 状态

已接受。

## 背景

工具需要 Windows/macOS 双平台、离线运行、访问本地文件，并尽可能小巧。

## 决策

使用 Tauri 2：前端采用 TypeScript + Vite，文件系统和存档解析采用 Rust。

## 结果

业务核心不依赖浏览器沙箱，发行体积比 Electron 路线更适合此类单功能工具；代价是开发环境需要 Rust 工具链。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
