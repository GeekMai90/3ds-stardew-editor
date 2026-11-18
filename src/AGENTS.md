# src/
> L2 | 父级: /Users/geekmai/Documents/Code/3ds-stardew-editor/AGENTS.md
> 成员清单
> main.ts: 前端应用状态、扫描动作、字段编辑与保存反馈；只通过 Tauri 命令访问存档
> styles.css: 960×680 固定窗口的农场主题界面样式；首屏无滚动，不承载业务状态
> assets/farm-header.png: 像素农场横幅视觉资产；由样式层作为顶部场景背景使用
> 法则: 前端只管理交互与展示，存档格式知识留在 Rust save 模块
> [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
