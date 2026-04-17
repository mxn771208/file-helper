# 文件批量处理工具 - 系统设计方案

## 1. 技术架构

### 1.1 技术选型

| 层级 | 技术 | 说明 |
|------|------|------|
| 前端框架 | Vue 3 + TypeScript | 响应式UI组件化 |
| 构建工具 | Vite | 快速启动与热更新 |
| 后端框架 | Tauri 2 | 轻量级桌面应用框架 |
| UI库 | PrimeVue 或 Element Plus | 组件库 |
| Rust生态 | calamine, image, csv, walkdir | 文件处理 |

### 1.2 项目结构

```
file-helper/
├── src/                          # Vue前端源码
│   ├── views/                    # 页面组件
│   │   ├── RenameView.vue       # 批量重命名
│   │   ├── TextProcessView.vue # 文本/CSV处理
│   │   ├── ExcelProcessView.vue# Excel处理
│   │   ├── ImageProcessView.vue # 图片处理
│   │   ├── OrganizeView.vue     # 文件整理
│   │   └── SettingsView.vue    # 系统设置
│   ├── components/              # 公共组件
│   │   ├── FileList.vue        # 文件列表组件
│   │   ├── RuleConfig.vue      # 规则配置组件
│   │   ├── PreviewTable.vue   # 预览表格
│   │   ├── ProgressBar.vue     # 进度条
│   │   └── DropZone.vue      # 拖拽区域
│   ├── composables/            # 组合式函数
│   │   ├── useFile.ts        # 文件操作
│   │   ├── useRename.ts     # 重命名逻辑
│   │   └── useTheme.ts      # 主题管理
│   ├── stores/                 # 状态管理(Pinia)
│   │   ├── appStore.ts      # 应用状态
│   │   └── authStore.ts  # 授权状态
│   ├── styles/                # 样式文件
│   │   ├── themes/         # 主题样式
│   │   └── global.css    # 全局样式
│   ├── types/               # TypeScript类型
│   │   └── index.ts     # 类型定义
│   └── utils/              # 工具函数
│       ├── logger.ts    # 日志工具
│       └── format.ts   # 格式化工具
├── src-tauri/                    # Rust后端源码
│   ├── src/
│   │   ├── lib.rs              # 入口文件
│   │   ├── main.rs             # 主函数
│   │   ├── commands/           # Tauri命令
│   │   │   ├── mod.rs         # 命令模块
│   │   │   ├── rename.rs     # 重命名命令
│   │   │   ├── text.rs      # 文本处理命令
│   │   │   ├── excel.rs    # Excel处理命令
│   │   │   ├── image.rs   # 图片处理命令
│   │   │   ├── organize.rs # 文件整理命令
│   │   │   └── system.rs # 系统命令
│   │   └── utils/            # Rust工具
│   │       ├── mod.rs
│   │       └── hash.rs     # 哈希工具
│   └── Cargo.toml           # Rust依赖
├── doc/                        # 文档
│   ├── xuqiu.html            # 需求文档
│   └── shejifangan.md       # 本设计方案
└── package.json              # 前端依赖
```

## 2. 模块详细设计

### 2.1 批量重命名模块

#### 2.1.1 功能列表

| 功能 | 说明 | 参数 |
|------|------|------|
| 添加前缀 | 在文件名开头添加字符 | prefix: string |
| 添加后缀 | 在文件名末尾添加字符 | suffix: string |
| 替换文字 | 查找替换指定字符 | search: string, replace: string |
| 自动编号 | 按序编号001/002/003... | start: number, step: number |
| 去除字符 | 去除空格/特殊字符 | chars: string[] |
| 时间排序重命名 | 按创建/修改时间排序 | order: "asc" \| "desc" |

#### 2.1.2 数据结构

```typescript
interface RenameFile {
  id: string;
  originalName: string;    // 原文件名
  newName: string;        // 新文件名
  path: string;          // 文件路径
  size: number;          // 文件大小
  modified: string;     // 修改时间
  status: 'pending' | 'done' | 'error';
}

interface RenameRule {
  type: 'prefix' | 'suffix' | 'replace' | 'number' | 'remove' | 'time';
  params: {
    value?: string;
    search?: string;
    replace?: string;
    start?: number;
    step?: number;
    chars?: string[];
    order?: 'asc' | 'desc';
    field?: 'created' | 'modified';
  };
}
```

#### 2.1.3 UI布局

```
┌─────────────────────────────────────────────────────────┐
│  文件列表(拖拽区)              │  规则配置区            │
│  ┌─────────────────────────┐   │  ┌─────────────────┐  │
│  │ ☑ │ 文件名 │ 状态     │   │  │ ○ 添加前缀      │  │
│  │ ☑ │ file1.txt │ ✓   │   │  │ ○ 添加后缀      │  │
│  │ ☑ │ file2.txt │ ✓   │   │  │ ○ 替换文字      │  │
│  │ ☑ │ file3.txt │ ... │   │  │ ○ 自动编号      │  │
│  └─────────────────────────┘   │  │ ○ 去除字符      │  │
│                              │  │ ○ 时间排序      │  │
│                              │  └─────────────────┘  │
│                              │  [参数输入区]         │
├─────────────────────────────────────────────────────────┤
│  预览区                                    │  操作按钮  │
│  原文件名 → 新文件名                        │          │
│  file1.txt → 合同_001.txt    [执行] [撤销]  │          │
└─────────────────────────────────────────────────────────┘
```

### 2.2 文本/CSV处理模块

#### 2.2.1 支持格式

- `.txt` 纯文本
- `.csv` 逗号分隔值
- `.json` JSON格式
- `.xml` XML格式
- `.log` 日志文件
- `.ini` 配置文件
- `.md` Markdown

#### 2.2.2 功能列表

| 功能 | 说明 | 参数 |
|------|------|------|
| 查找替换 | 批量替换内容 | search: string, replace: string |
| 删除空行 | 删除空白行 | - |
| 删除关键词行 | 删除包含关键词的行 | keywords: string[] |
| 合并文件 | 合并多个文件 | output: string |
| 编码转换 | GBK↔UTF-8互转 | from: Encoding, to: Encoding |
| 提取数据 | 提取手机/邮箱/URL | type: 'phone' \| 'email' \| 'url' |
| 流式处理 | 大文件流式处理 | chunkSize: number |

#### 2.2.3 编码支持

```rust
// 编码转换 Rust实现
use encoding_rs::*;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};

fn convert_encoding(content: &str, from: &str, to: &str) -> String {
    let (from_encoding, _) = Encoding::label_to_encoding(from);
    let (to_encoding, _) = Encoding::label_to_encoding(to);
    let (decoded, _, _) = from_encoding.decode(content.as_bytes());
    let (encoded, _, _) = to_encoding.encode(decoded.as_str());
    encoded.into_owned()
}
```

### 2.3 Excel处理模块

#### 2.3.1 支持格式

- `.xls` Excel 97-2003
- `.xlsx` Excel 2007+
- `.csv` 逗号分隔值

#### 2.3.2 功能列表

| 功能 | 说明 | 方法 |
|------|------|------|
| 批量合并 | 合并多个Excel | concat() |
| 按Sheet拆分 | 每个Sheet一个文件 | split_by_sheet() |
| 按行数拆分 | 每N行一个文件 | split_by_rows(n: number) |
| 删除重复行 | 去除重复数据 | dedup() |
| 删除空行/列 | 清理空单元格 | clean_empty() |
| 内容替换 | 批量替换 | replace() |
| 格式转换 | xls↔xlsx↔csv | convert() |

#### 2.3.3 Rust实现依赖

```toml
# Cargo.toml
[dependencies]
calamine = "0.24"  # Excel读写
csv = "1.3"       # CSV处理
```

### 2.4 图片处理模块

#### 2.4.1 支持格式

- `.jpg` / `.jpeg`
- `.png`
- `.webp`
- `.bmp`

#### 2.4.2 功能列表

| 功能 | 说明 | 参数 |
|------|------|------|
| 压缩图片 | 控制质量 | quality: 1-100 |
| 格式转换 | jpg/png/webp/bmp互转 | format: string |
| 等比缩放 | 保持比例 | scale: number |
| 自定义尺寸 | 指定宽高 | width, height |
| 文字水印 | 添加文字 | text, position, opacity |
| 旋转/翻转 | 旋转90/180/270 | angle: number |

#### 2.4.3 图片处理Rust实现

```rust
use image::{Image, ImageFormat, imageops};

fn process_image(path: &str, config: ImageConfig) -> Result<(), Error> {
    let img = Image::open(path)?;
    match config.operation {
        Operation::Resize(w, h) => {
            img.resize(w, h, imageops::FilterType::Lanczos3)
        }
        Operation::Compress(quality) => {
            img.save_with_format(path, format, quality)
        }
        Operation::Watermark(text, pos) => {
            // 绘制水印
        }
    }
}
```

### 2.5 文件整理模块

#### 2.5.1 功能列表

| 功能 | 说明 |
|------|------|
| 按后缀分类 | 图片/文档/视频/压缩包 |
| 按日期归档 | 2026-04 / 2026-04-10 |
| 删除空文件夹 | 清理空目录 |
| 查找重复文件 | 按大小+MD5哈希 |
| 批量移动/复制 | 到目标目录 |

#### 2.5.2 分类规则

```typescript
interface ClassifyRule {
  category: string;
  extensions: string[];
}

const defaultRules: ClassifyRule[] = [
  { category: '图片', extensions: ['jpg','jpeg','png','gif','bmp','webp'] },
  { category: '文档', extensions: ['doc','docx','pdf','txt','xls','xlsx'] },
  { category: '视频', extensions: ['mp4','avi','mkv','mov'] },
  { category: '音频', extensions: ['mp3','wav','flac','aac'] },
  { category: '压缩包', extensions: ['zip','rar','7z','tar','gz'] },
];
```

### 2.6 系统设置模块

#### 2.6.1 功能清单

| 功能 | 说明 |
|------|------|
| 输出目录 | 选择输出位置(原地/新目录) |
| 主题切换 | 亮色/暗色/跟随系统 |
| 日志开关 | 启用/禁用日志 |
| 备份开关 | 执行前自动备份 |
| 机器码显示 | 显示当前设备码 |
| 激活码输入 | 激活软件 |
| 版本信息 | 显示版本号 |
| 检查更新 | 联网检查更新 |

#### 2.6.2 设置存储

```typescript
// 使用Tauri store插件存储设置
interface AppSettings {
  outputDir: string;
  theme: 'light' | 'dark' | 'system';
  enableLog: boolean;
  autoBackup: boolean;
}
```

## 3. 授权与商业化设计

### 3.1 版本权限

| 版本 | 功能限制 | 文件数限制 | 设备数 | 价格 |
|------|----------|-------------|--------|------|
| 免费版 | 重命名+简单文本 | ≤20 | 1 | 0元 |
| 个人终身版 | 全部功能 | 无限制 | 1 | 98元 |
| 企业终身版 | 全部功能 | 无限制 | 3 | 198元 |
| 定制版 | 定制功能 | 按需 | 按需 | 300-2000元 |

### 3.2 机器码生成

#### 3.2.1 算法

```
机器码 = MD5(CPU序列号 + 硬盘序列号 + 主板序列号)
显示格式 = XXXXXXX-XXXXXX-XXXXXX (每段8位)
```

#### 3.2.2 Rust实现

```rust
use md5::{Md5, Digest};
use std::process::Command;

fn get_machine_code() -> String {
    // 获取硬件信息
    let cpu_sn = get_cpu_serial();
    let disk_sn = get_disk_serial();
    let board_sn = get_board_serial();
    
    // 拼接并计算MD5
    let mut hasher = Md5::new();
    hasher.update(cpu_sn.as_bytes());
    hasher.update(disk_sn.as_bytes());
    hasher.update(board_sn.as_bytes());
    let result = hasher.finalize();
    
    // 格式化输出
    format!("{:X}-{:X}-{:X}", 
        &result[0..4],
        &result[4..8], 
        &result[8..12]
    )
}
```

### 3.3 激活码验证

#### 3.3.1 生成算法

```
激活码 = Base64( XOREncrypt(机器码 + 版本 + 时间戳, 密钥) )
```

#### 3.3.2 验证流程

```
1. 用户输入激活码
2. Base64解码
3. XOR解密
4. 解析: 机器码 | 版本类型 | 时间戳
5. 比对机器码是否一致
6. 返回: 合法/非法/已封禁
```

### 3.4 黑名单机制

```rust
struct BlackList {
    code: String,        // 激活码
    reason: String,     // 封禁原因
    timestamp: i64,     // 封禁时间
}

// 封禁条件
// - 同一激活码在3台以上设备激活
// - 用户举报
// - 异常大面积扩散
```

## 4. UI/UX设计规范

### 4.1 整体布局

```
┌─────────────────────────────────────────────────────────┐
│  [图标] 文件批量处理工具         [─][□][×]              │
├────────────┬────────────────────────────────────────┤
│            │                                        │
│  导航菜单   │         功能操作区                    │
│            │                                        │
│  ┌──────┐  │  ┌────────────────────────────┐    │
│  │重命名│  │  │                            │    │
│  ├──────┤  │  │      拖拽/配置区域          │    │
│  │文本  │  │  │                            │    │
│  ├──────┤  │  │      预览区                │    │
│  │Excel │  │  │                            │    │
│  ├──────┤  │  │                            │    │
│  │图片  │  │  └────────────────────────────┘    │
│  ├──────┤  │                                        │
│  │整理  │  │                                        │
│  ├──────┤  │                                        │
│  │设置  │  │                                        │
│  └──────┘  │                                        │
│            │                                        │
├────────────┴────────────────────────────────────────┤
│  日志信息                      进度: ████░░ 50%     │
│  操作完成，共处理10个文件        [输出目录]          │
└─────────────────────────────────────────────────────────┘
```

### 4.2 主题规范

```css
/* 亮色主题 */
:root {
  --bg-primary: #FFFFFF;
  --bg-secondary: #F5F5F5;
  --text-primary: #333333;
  --text-secondary: #666666;
  --accent: #409EFF;
  --border: #E4E4E4;
  --success: #67C23A;
  --warning: #E6A23C;
  --error: #F56C6C;
}

/* 暗色主题 */
[data-theme="dark"] {
  --bg-primary: #1E1E1E;
  --bg-secondary: #2D2D2D;
  --text-primary: #E4E4E4;
  --text-secondary: #A0A0A0;
  --accent: #409EFF;
  --border: #404040;
}
```

### 4.3 响应式断点

| 屏幕宽度 | 布局 |
|----------|------|
| < 768px | ��列��导航折叠 |
| 768-1024px | 双列，正常 |
| > 1024px | 三列，完整布局 |

### 4.4 字体规范

```css
--font-family: 'Microsoft YaHei', 'PingFang SC', sans-serif;
--font-size-xs: 12px;
--font-size-sm: 14px;
--font-size-base: 16px;
--font-size-lg: 18px;
--font-size-xl: 20px;
```

## 5. 数据流设计

### 5.1 前端到后端通信

```typescript
// 使用Tauri invoke调用Rust命令
import { invoke } from '@tauri-apps/api';

// 重命名示例
async function renameFiles(files: RenameFile[], rule: RenameRule) {
  const result = await invoke<RenameResult[]>('rename_files', {
    files, rule
  });
  return result;
}
```

### 5.2 后端命令定义

```rust
// src-tauri/src/commands/rename.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct RenameFile {
    pub id: String,
    pub path: String,
    pub original_name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RenameRule {
    pub rule_type: String,
    pub params: HashMap<String, String>,
}

#[tauri::command]
pub fn rename_files(files: Vec<RenameFile>, rule: RenameRule) -> Result<Vec<RenameResult>, String> {
    // 实现重命名逻辑
}
```

## 6. 非功能性需求

### 6.1 性能指标

| 指标 | 要求 |
|------|------|
| 启动时间 | < 1秒 |
| 打包体积 | < 15MB |
| 内存占用 | < 200MB |
| 支持文件数 | 1000+ |
| 响应时间 | < 100ms(单文件) |

### 6.2 兼容性

| 平台 | 要求 |
|------|------|
| Windows | 10/11 (打包exe) |
| Ubuntu | 24.04 可编译运行 |
| macOS | 兼容支持 |

### 6.3 异常处理

```
场景 → 处理方式
─────────────────
文件被占用 → 提示用户关闭后重试
权限不足 → 提示以管理员运行
文件不存在 → 跳过并记录日志
编码错误 → 尝试自动检测或提示选择编码
磁盘空间不足 → 提示清理空间
```

## 7. 验收标准

### 7.1 功能验收

- [ ] 批量重命名6种规则全部实现
- [ ] 文本/CSV处理6种功能全部实现
- [ ] Excel处理7种功能全部实现
- [ ] 图片处理6种功能全部实现
- [ ] 文件整理5种功能全部实现
- [ ] 系统设置8种功能全部实现

### 7.2 商业化验收

- [ ] 机器码正确生成
- [ ] 激活码验证正确
- [ ] 版本权限正常控制
- [ ] 黑名单机制生效

### 7.3 平台验收

- [ ] Windows打包exe可运行
- [ ] Ubuntu可编译运行
- [ ] macOS可编译运行

### 7.4 UI验收

- [ ] 界面与设计规范一致
- [ ] 主题切换正常
- [ ] 响应式布局适配
- [ ] 交互符合预期
- [ ] 无重大视觉bug

## 8. 开发里程碑

### Phase 1: 基础框架 (1周)
- [x] Tauri项目初始化
- [ ] 项目结构搭建
- [ ] 路由配置
- [ ] UI组件库引入

### Phase 2: 核心功能 (2周)
- [ ] 批量重命名模块
- [ ] 文本/CSV处理模块
- [ ] 基础设置模块

### Phase 3: 扩展功能 (2周)
- [ ] Excel处理模块
- [ ] 图片处理模块
- [ ] 文件整理模块

### Phase 4: 商业化 (1周)
- [ ] 机器码生成
- [ ] 激活码验证
- [ ] 版本控制

### Phase 5: 测试与优化 (1周)
- [ ] 性能优化
- [ ] 异常处理完善
- [ ] 测试与修复
- [ ] 打包发布

---

**文档版本**: 1.0.0  
**创建日期**: 2026-04-11  
**技术栈**: Tauri 2 + Vue 3 + TypeScript + Rust