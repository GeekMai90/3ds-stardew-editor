# 质量自检

## 当前结论

格式适配后的结构清楚，核心文件操作集中在 Rust，前端没有复制存档解析逻辑；3DS 与 Switch 单元测试、TypeScript 检查和 Vite 构建均通过，主要缺口是实际 Windows 烟测和 Switch/3DS 真机回归。

## SOLID / 三律检查

- SRP：`save.rs` 负责公共模型与分派；`save/sv3ds.rs`、`save/switch.rs` 各自负责一种格式；`main.ts` 负责交互状态；样式独立。
- OCP：新增格式增加适配器，不修改前端字段流程和已有格式的字节逻辑。
- DIP：前端依赖 Tauri 命令边界，不依赖具体平台路径。
- DRY：字段读写复用固定字段函数。
- KISS：只做三个字段，不引入数据库、账号或网络服务；Switch 输出新 ZIP，不模拟直接写入系统存档。

## 必须补齐

- [x] 发布包图标
- [x] macOS 原生构建验证
- [ ] Windows 打包验证
- [x] 最小化 3DS 与 Switch 格式回归夹具
- [ ] 真实 3DS 与 Switch 设备回归

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
