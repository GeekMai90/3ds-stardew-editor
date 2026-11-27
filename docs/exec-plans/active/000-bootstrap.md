# Bootstrap MVP 执行计划

## 目标

建立一个可以在 macOS 上开发、未来交叉编译 Windows 的 Tauri MVP，完成 SV3DS 与 Switch JKSV 存档扫描、中文字段编辑和安全输出。

## 阶段

- [x] 创建前端与 Rust 双层目录
- [x] 建立 GEB L1/L2/L3 文档地图
- [x] 实现跨平台标准挂载点扫描
- [x] 实现 `SDVS` 文件头和三个固定字段解析
- [x] 实现备份、写回和回读验证
- [x] 实现自动扫描、手动选择目录、编辑表单
- [x] 建立公共 SaveRecord 与格式分派层
- [x] 增加 Switch JKSV ZIP、zlib XML 解析与新 ZIP 输出
- [x] 接入统一前端字段编辑和格式化保存反馈
- [x] 增加 3DS 与 Switch 最小化回归测试
- [x] 本机完成 Tauri 原生构建烟测
- [x] 增加应用图标和发布打包配置
- [ ] 在真实 Windows 电脑上验证盘符扫描

## 当前风险

SV3DS 未来若改变存档字段布局，旧偏移不能静默复用。Switch 未来若改变 ZIP 内部目录或 XML 字段结构，适配器必须拒绝写回而不是猜测。真实 Windows、3DS 和 Switch 设备回归仍待完成。

当前验证：TypeScript typecheck、Vite build、Rust 8 项单元测试、cargo fmt 均通过；测试覆盖 3DS 固定字段和 Switch JKSV ZIP 的发现、多备份、多内部存档、目标存档定点修改、双 XML 同步、新包输出、原包不变和回读校验。真实 Windows、3DS 和 Switch 设备回归仍待完成。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
