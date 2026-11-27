# save/
> L2 | 父级: /Users/geekmai/Documents/Code/3ds-stardew-editor/src-tauri/src/AGENTS.md
> 成员清单
> sv3ds.rs: SV3DS saveN.bin 的 SDVS 文件头、固定字段、备份与原地写回适配器
> switch.rs: Switch JKSV ZIP 多内部存档、zlib 主存档、XML 双文件同步与修改包输出适配器
> 法则: 适配器只处理自身格式，通过父级 save.rs 的公共模型与写回结果协作
> [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
