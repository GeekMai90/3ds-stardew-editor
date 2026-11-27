# 安全边界

本工具只处理用户主动选择或标准可移动磁盘路径中的两类文件：文件名匹配 `saveN.bin` 且文件头为 `SDVS` 的 3DS 存档，以及结构包含一个或多个 `SaveGameInfo` 和对应同名主文件的 Switch JKSV ZIP。

- 不联网，不发送存档内容。
- 不访问 Nintendo 3DS 的 `movable.sed`、标题密钥或加密数据库。
- 不递归扫描用户整个主目录。
- 手动目录选择只用于寻找 `3DS/sdv3ds`、`3ds/sdv3ds`、`JKSV/Stardew Valley` 或目录本身的存档。
- 3DS 写回前保留备份；Switch 不覆盖原 ZIP，只生成新的修改包。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
