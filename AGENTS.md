# 项目注意事项

## WebKit Linux NVIDIA 问题

Tauri 2 在 Ubuntu + NVIDIA 显卡下运行时报错，解决方案：
```bash
npm run tauri dev
# 或手动加环境变量
WEBKIT_DISABLE_DMABUF_RENDERER=1 WEBKIT_DISABLE_COMPOSITING_MODE=1 tauri dev
```

## 构建命令
- 开发: `npm run tauri dev`
- 构建: `npm run build && cargo build --manifest-path src-tauri/Cargo.toml`

---

# AGENTS.md

## 项目结构

```
src/                    # Vue前端
├── views/              # 页面 (6个)
├── stores/app.ts       # Pinia状态
├── types/index.ts      # 类型定义
src-tauri/src/commands/ # Rust后端
├── rename.rs, text.rs, excel.rs, image.rs, organize.rs, system.rs
```

## 常用命令

| 操作 | 命令 |
|------|------|
| 前端调试 | `npm run dev` |
| 前端构建 | `npm run build` |
| Tauri调试 | `npm run tauri dev` |
| Rust编译 | `cargo build --manifest-path src-tauri/Cargo.toml` |

## 开发规范

**添加新页面**：
1. `src/views/` 新建 `.vue`
2. `src/router/index.ts` 注册路由
3. `src/types/index.ts` 添加类型
4. `src/App.vue` 的 `allMenuItems` 添加菜单

**添加Rust命令**：
```rust
// src-tauri/src/commands/xxx.rs
#[tauri::command]
pub fn my_command(...) -> Result<...> { ... }

// src-tauri/src/commands/mod.rs
pub mod xxx;
pub use xxx::*;
```

**前端调用Rust**：
```typescript
import { invoke } from '@tauri-apps/api/core'
const result = await invoke<ReturnType>('my_command', { param })
```

## 版本控制

| 版本 | 功能 |
|------|------|
| basic | 重命名、文本处理、文件整理 |
| premium | + Excel处理、图片处理 |

菜单灰显：`item.premium && appStore.currentVersion !== 'premium'`
