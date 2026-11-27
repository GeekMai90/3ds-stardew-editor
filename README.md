# 星露谷物语存档修改器

一个离线运行的跨平台 Tauri 桌面工具，支持编辑 3DS 非官方移植版与 Nintendo Switch JKSV 备份中的人物名、农场名和喜欢的事。

## 支持格式

| 格式 | 输入 | 保存方式 |
| --- | --- | --- |
| SV3DS | 3DS 内存卡中的 3DS/sdv3ds/saveN.bin | 原地写回，写回前生成 .bak-* 备份 |
| Switch JKSV | 内存卡中的 JKSV/Stardew Valley/*.zip | 保留原 ZIP，生成新的 *_patched.zip 恢复包 |

两种格式共用同一套界面，但底层解析器完全分开。3DS 使用 SDVS 固定布局二进制；Switch 使用 JKSV ZIP、zlib 主存档和 SaveGameInfo XML。程序会显示 SD 卡中所有有效 JKSV ZIP，并枚举每个 ZIP 内的多个内部存档。

## 使用方法

### 3DS

1. 退出 3DS 上的 SV3DS，并将内存卡插入电脑。
2. 打开修改器。程序会扫描可移动磁盘中的 3DS/sdv3ds/saveN.bin。
3. 选择存档，编辑人物名、农场名和喜欢的事。
4. 点击保存到内存卡。程序会先生成带时间戳的原文件备份，再保持文件长度写回。
5. 安全弹出内存卡，放回 3DS 后启动游戏检查结果。

### Switch

1. 退出游戏，用 JKSV 备份《星露谷物语》。
2. 将 Switch 内存卡插入电脑，或直接选择包含 JKSV/Stardew Valley 的目录。
3. 在修改器左侧先选择 ZIP；如果 ZIP 内有多个存档，点击右侧箭头展开后再选择具体存档并编辑三个字段。
4. 点击生成 JKSV 修改包。原 ZIP 不会被覆盖，程序会在同一目录生成新的 patched ZIP。
5. 将修改包放回内存卡的 JKSV/Stardew Valley 目录。
6. 在 Switch 的 JKSV 中选择用户和《星露谷物语》，选中修改包并恢复。

Switch 修改包会保留存档内部原有的目录名和主文件名。实机验证表明，中文字段可以正常加载，但中文内部路径可能导致 Switch 闪退，因此工具不主动重命名内部存档路径。

## 安全边界

- 修改前请保留原始存档备份，不要在存档写回过程中拔出内存卡。
- 3DS 只处理带 SDVS 文件头的 saveN.bin，不处理 Nintendo 3DS 加密标题存档。
- Switch 只处理包含一个或多个 `SaveGameInfo` 与同名主存档的 JKSV ZIP；不同备份和不同内部存档会分别显示。
- 不修改金钱、物品、技能、进度或唯一存档 ID。
- 程序所有解析和写回都在本地完成，不上传存档、不依赖网络。

## 开发

技术栈：Tauri 2 + Rust + TypeScript + Vite。

    npm install
    npm run tauri:dev

常用验证：

    npm run typecheck
    npm run build
    npm run rust:test

构建当前系统安装包：

    npm run tauri:build

发布流程通过 .github/workflows/release.yml 完成。推送 v* 格式的 Git tag 后，GitHub Actions 会构建 macOS Apple Silicon、macOS Intel 和 Windows x64 安装包。

## 许可证

本项目使用 MIT License，详见 LICENSE。
