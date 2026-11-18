# 3DS 星露谷物语修改器

一个离线运行的 SV3DS 存档编辑工具，帮助你在电脑上编辑人物名、农场名和喜欢的事，再把存档安全写回 3DS 内存卡。

## 下载客户端

前往 [Releases 资源下载](https://github.com/GeekMai90/3ds-stardew-editor/releases/latest)，选择对应系统的安装包：

| 系统 | 下载文件 |
| --- | --- |
| macOS Apple Silicon（M1/M2/M3/M4） | `aarch64.dmg` |
| macOS Intel | `x64.dmg` |
| Windows 64 位 | `x64-setup.exe` 或 `.msi` |

目前安装包没有购买开发者签名证书，首次运行时 macOS 可能需要在“系统设置 → 隐私与安全性”中允许打开，Windows 可能显示 SmartScreen 提示。安装包由 GitHub Actions 从公开源码自动构建。

## 使用方法

1. 退出 3DS 上的 SV3DS，并将内存卡插入电脑。
2. 打开修改器。程序会自动扫描可移动磁盘中的 `3ds/sdv3ds/save*.bin`。
3. 如果没有自动找到内存卡，点击“选择内存卡目录”，选择内存卡根目录。
4. 在左侧选择存档，编辑人物名、农场名和喜欢的事。
5. 点击“保存到内存卡”。程序会先在同一目录生成一个带时间戳的 `.bak-*` 原始备份，再写回存档。
6. 安全弹出内存卡，放回 3DS 后启动游戏检查结果。

### 重要提醒

- 修改前请保留原始存档备份，不要在存档写回过程中拔出内存卡。
- 程序只处理 `save1.bin`、`save2.bin`、`save3.bin` 等 SV3DS 存档，不处理 `Nintendo 3DS` 加密数据。
- 如果游戏无法读取修改后的存档，先用同目录的 `.bak-*` 文件恢复原文件。
- 程序所有存档解析和写回都在本地完成，不会上传存档，也不依赖网络。

## 项目开发

技术栈：Tauri 2 + Rust + TypeScript + Vite。

```bash
npm install
npm run tauri:dev
```

常用验证：

```bash
npm run typecheck
npm run build
npm run rust:test
```

构建当前系统安装包：

```bash
npm run tauri:build
```

发布流程通过 `.github/workflows/release.yml` 完成。推送 `v*` 格式的 Git tag 后，GitHub Actions 会自动构建 macOS Apple Silicon、macOS Intel 和 Windows x64 安装包，并上传到 GitHub Release。

## 许可证

本项目使用 MIT License，详见 [LICENSE](LICENSE)。
