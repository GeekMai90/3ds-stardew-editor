# Bootstrap MVP 执行计划

## 目标

建立一个可以在 macOS 上开发、未来交叉编译 Windows 的 Tauri MVP，完成 SV3DS 存档扫描、中文字段编辑和备份写回。

## 阶段

- [x] 创建前端与 Rust 双层目录
- [x] 建立 GEB L1/L2/L3 文档地图
- [x] 实现跨平台标准挂载点扫描
- [x] 实现 `SDVS` 文件头和三个固定字段解析
- [x] 实现备份、写回和回读验证
- [x] 实现自动扫描、手动选择目录、编辑表单
- [x] 本机完成 Tauri 原生构建烟测
- [x] 增加应用图标和发布打包配置
- [ ] 在真实 Windows 电脑上验证盘符扫描

## 当前风险

SV3DS 未来若改变存档字段布局，旧偏移不能静默复用。后续需要把存档格式版本从文件头中抽象出来，并为新版本增加测试夹具。

当前验证：TypeScript typecheck、Vite build、Rust 3 项单元测试、cargo fmt、macOS ARM Tauri `--no-bundle` 原生构建均通过；生产依赖的 `npm audit --omit=dev` 无漏洞。完整 npm 开发依赖树仍有工具链审计提示，暂不强制升级，以免破坏 Tauri 版本契约。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
