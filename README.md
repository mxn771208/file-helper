# File Helper
一个轻量、高效、本地运行的文件批量处理工具。
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-blue)](https://github.com)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Version](https://img.shields.io/badge/version-1.0.0-blue)
## 特性
- ⚡ **轻量高效** - 绿色软件，无需安装，双击即用
- 🔒 **本地处理** - 文件不上传，保护隐私
- 🎨 **主题支持** - 浅色/深色/跟随系统
- 📦 **跨平台** - Windows / Linux / macOS
## 功能
### 基础版
| 功能 | 描述 |
|------|------|
| 批量重命名 | 添加前缀/后缀、替换文字、自动编号、去除字符 |
| 文本处理 | 批量替换、删除空行、删除关键词行、编码转换 |
| 文件整理 | 按后缀分类、按日期归档、删除空文件夹、查找重复文件 |
### 高级版
| 功能 | 描述 |
|------|------|
| 图片处理 | 压缩、缩放、格式转换、加水印、旋转 |
| Excel处理 | 合并、拆分、去重、格式转换 |
## 适用人群
- 文员/行政 - 文件整理、批量重命名
- 财务/会计 - Excel合并拆分、数据处理
- 电商运营 - 图片处理、素材整理
- 教师 - 教学资料整理
- 自媒体/设计师 - 图片批量处理
- 小企业管理员 - 日常办公
## 技术栈
- **前端**: Vue 3 + TypeScript + Element Plus
- **后端**: Tauri 2 + Rust
- **构建**: Vite
## 快速开始
### 前置要求
- Node.js 18+
- Rust 1.70+
- pnpm (推荐)
### 开发
```bash
# 安装依赖
pnpm install
# 启动开发
pnpm tauri dev
```
### 构建
```bash
# 构建桌面应用
pnpm tauri build
```
## 项目结构
```
file-helper/
├── src/                      # Vue前端
│   ├── views/               # 页面组件
│   ├── stores/             # 状态管理
│   └── types/             # 类型定义
├── src-tauri/               # Rust后端
│   └── src/commands/     # Tauri命令
├── crates/                # 内部crate
└── doc/                  # 文档
```
## 许可证
MIT License - 详见 [LICENSE](LICENSE)
## 捐赠
如果这个工具对你有帮助，欢迎 star ⭐
---
<p align="center">Made with ❤️</p>