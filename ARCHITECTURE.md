# 架构说明

## 数据流

    挂载的 SD 卡或用户选择的目录
                ↓
       Rust 识别存档来源与格式
          ↙                 ↘
    SV3DS 适配器          Switch JKSV 适配器
    saveN.bin             *.zip
          ↘                 ↙
             统一 SaveRecord
                    ↓
             前端编辑三个字段
                    ↓
              格式适配器写回

前端只依赖统一的 SaveRecord、WriteSaveRequest 和 WriteResult，不读取具体文件字节。格式差异全部留在 Rust 适配器中。

## 模块边界

- src/main.ts：扫描结果展示、字段表单、格式相关的保存反馈。
- src-tauri/src/save.rs：公共模型、挂载卷扫描、格式分派和统一结果。
- src-tauri/src/save/sv3ds.rs：SV3DS 文件头、固定偏移、尾标记、原地写回。
- src-tauri/src/save/switch.rs：JKSV ZIP、zlib 主存档、XML 字段同步、新 ZIP 输出。

新增格式时增加适配器，不把格式判断和字节操作扩散到前端或 Tauri 命令层。

## SV3DS 存档格式

SV3DS 存档是自定义二进制格式，必须满足 SDVS 文件头。当前已校准的字段布局：

| 字段 | 定位 | 固定容量 | 含义 |
| --- | ---: | ---: | --- |
| Farmer name | 94 | 32 bytes | 人物名 |
| Farm name | 尾标记 - 36 bytes | 16 bytes | 农场名 |
| Favorite thing | 尾标记 - 20 bytes | 16 bytes | 喜欢的事 |

名称字段尾标记为：

    01 00 04 39 30 05 4A 4C 3E 4B 48 02 00 00 00

每个字段使用 NUL 结尾，写入时清零剩余空间。3DS 写回流程是：

    校验文件头与布局
    → 读取旧字段
    → 生成原文件 .bak-* 备份
    → 保持原长度写回
    → 回读并校验三个字段

## Switch JKSV 存档格式

Switch 输入是 JKSV 生成的 ZIP。一个 ZIP 可以包含多个有效存档目录，每个目录包含：

    <folder>/
      SaveGameInfo
      <folder>

主文件通常以 zlib 压缩的 UTF-8 XML 保存，根节点为 SaveGame；摘要文件是 Farmer XML。两个文件必须同步修改：

    主存档 /SaveGame/player/name
    主存档 /SaveGame/player/farmName
    主存档 /SaveGame/player/favoriteThing
    摘要文件 /Farmer/name
    摘要文件 /Farmer/farmName
    摘要文件 /Farmer/favoriteThing

Switch 写回不覆盖原 ZIP，流程是：

    读取并校验 ZIP 结构，枚举所有内部存档
    → 为每个 ZIP 内部存档生成一条可选记录
    → 界面先展示 ZIP，再展开并选择一个内部目录作为写回目标
    → 解压主存档 zlib
    → 校验 XML 与双文件字段一致
    → 定点修改 player 与 Farmer 字段
    → 重新压缩主存档
    → 生成 *_patched.zip，只替换目标内部目录
    → 回读新 ZIP 并校验目标字段，同时保留其他内部存档

内部目录名和主文件名保持原样。中文存档内容经过 Switch 实机验证可以加载，但中文内部路径存在兼容风险，工具不主动重命名它们。

## 依赖方向

- src/main.ts → Tauri invoke / dialog plugin
- src-tauri/src/lib.rs → save 模块
- save.rs → sv3ds / switch 适配器
- sv3ds → 标准库文件系统
- switch → zip、flate2、quick-xml 与标准库文件系统

## 可靠性原则

- 原始 3DS 文件永不在备份前写入。
- 原始 Switch ZIP 永不覆盖，输出包使用临时文件完成后再移动。
- 所有写回都必须经过格式校验和回读验证。
- 真实用户存档不作为仓库测试夹具；格式测试使用最小化匿名 ZIP 或二进制样本。

[PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
