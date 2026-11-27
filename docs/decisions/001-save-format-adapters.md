# ADR 001：用格式适配器统一 3DS 与 Switch 存档编辑

## 状态

已接受。

## 背景

3DS SV3DS 与 Nintendo Switch JKSV 存档都需要编辑人物名、农场名和喜欢的事，但底层格式完全不同：

- 3DS 是带 SDVS 文件头的固定布局二进制 saveN.bin；
- Switch 是 JKSV ZIP，主存档是 zlib 压缩 XML，另有 SaveGameInfo 摘要 XML；一个 ZIP 可以包含多个内部存档，JKSV 目录还会保留多次历史备份。

如果把 Switch 条件直接加入原有 save.rs，格式知识会和扫描、Tauri 命令、3DS 固定偏移纠缠。

## 决策

前端使用统一的 SaveRecord、WriteSaveRequest 和 WriteResult。Rust 使用公共分派层与两个格式适配器：

- save/sv3ds.rs：解析和原地写回 3DS；
- save/switch.rs：解析所有 JKSV ZIP 内的多个存档、同步选中存档的两个 XML，并生成新的 patched ZIP。

3DS 继续使用原文件备份和原地写回；Switch 永不覆盖原 ZIP，只输出新恢复包。Switch ZIP 内部目录名和主文件名保持原样，写入时只替换用户选中的内部存档，其他存档保持不变，避免中文路径兼容问题。

## 结果

界面可以保持同一套三个字段和存档列表，格式差异只体现在来源标签、保存按钮文案和结果提示。新增格式只需增加适配器，不需要把格式判断扩散到前端。

代价是 Rust 增加 ZIP、zlib 和 XML 校验依赖；两种格式必须分别维护测试夹具和真机回归。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
