# GitFast 开发变更记录

## 目录

- [一、项目概述](#一项目概述)
- [二、Git 状态显示面板](#二git-状态显示面板)
  - [2.1 功能概述](#21-功能概述)
  - [2.2 文件变更清单](#22-文件变更清单)
  - [2.3 核心实现](#23-核心实现)
    - [2.3.1 文件状态模型增强](#231-文件状态模型增强)
    - [2.3.2 应用状态扩展](#232-应用状态扩展)
    - [2.3.3 状态面板 UI](#233-状态面板-ui)
    - [2.3.4 菜单调整](#234-菜单调整)
    - [2.3.5 按键处理](#235-按键处理)
  - [2.4 配色优化](#24-配色优化)
    - [2.4.1 问题描述与优化原则](#241-问题描述与优化原则)
    - [2.4.2 颜色映射对照表](#242-颜色映射对照表)
    - [2.4.3 颜色常量定义](#243-颜色常量定义)
- [三、增强版 Pull 面板](#三增强版-pull-面板)
  - [3.1 功能概述](#31-功能概述)
  - [3.2 文件变更清单](#32-文件变更清单)
  - [3.3 核心实现](#33-核心实现)
    - [3.3.1 双栏布局 UI](#331-双栏布局-ui)
    - [3.3.2 应用状态扩展](#332-应用状态扩展)
    - [3.3.3 按键处理](#333-按键处理)
    - [3.3.4 三面板焦点切换](#334-三面板焦点切换重大改进)
  - [3.4 操作流程](#34-操作流程)
- [四、编译结果](#四编译结果)
- [五、变更影响范围](#五变更影响范围)

---

## 一、项目概述

本文档记录 GitFast 项目的两项核心功能开发：**Git 状态显示面板** 和 **增强版 Pull 面板**，以及状态面板的界面配色优化。所有修改均已完成并通过编译验证。

---

## 二、Git 状态显示面板

### 2.1 功能概述

开发一个功能完善的 Git 状态显示面板，清晰呈现已暂存、未暂存和未跟踪文件的列表及其状态变化，支持层级显示、文件过滤和排序功能。

### 2.2 文件变更清单

| 文件 | 操作 | 说明 |
|------|------|------|
| `src/git/status.rs` | 重构 | 扩展文件状态类型，分离暂存/未暂存/未跟踪 |
| `src/app.rs` | 修改 | 新增 `AppView::StatusPanel` 及状态面板相关字段和方法 |
| `src/ui/status_panel.rs` | 新建 | 状态面板完整 UI 渲染逻辑 |
| `src/ui/mod.rs` | 修改 | 注册 `status_panel` 模块，添加绘制分发 |
| `src/ui/menus.rs` | 修改 | 菜单项编号调整，新增 Status 入口 |
| `src/event.rs` | 修改 | 新增状态面板按键处理逻辑 |

### 2.3 核心实现

#### 2.3.1 文件状态模型增强

**文件**：[`src/git/status.rs`](file:///Users/jesse/code/myTools/gitfast/src/git/status.rs)

- `FileStatus` 枚举新增 `Renamed(String)` 和 `TypeChanged(String)` 变体。
- `FileStatus` 新增辅助方法：
  - `path()` — 获取文件路径。
  - `kind_str()` — 获取状态类型名称。
  - `status_code()` — 获取状态缩写码（`A`/`M`/`D`/`?`/`R`/`T`）。
- `RepoStatus` 结构体新增三个分类字段：
  - `staged_files: Vec<FileStatus>` — 已暂存文件。
  - `unstaged_files: Vec<FileStatus>` — 未暂存文件。
  - `untracked_files: Vec<FileStatus>` — 未跟踪文件。
- 移除原有的 `renamed_files` 字段，重命名场景统一使用 `FileStatus::Renamed` 变体处理。
- 移除未使用的 `StatusShow` 枚举和 `index_status`/`wt_status` 变量。

#### 2.3.2 应用状态扩展

**文件**：[`src/app.rs`](file:///Users/jesse/code/myTools/gitfast/src/app.rs)

**新增枚举**：

```rust
pub enum AppView {
    // ... 原有变体
    StatusPanel,   // 状态面板视图
}

pub enum StatusSort { Name, Type }
pub enum StatusViewMode { All, Staged, Unstaged, Untracked }
```

**新增字段**：

| 字段 | 类型 | 用途 |
|------|------|------|
| `status_filter_text` | `String` | 文件过滤文本 |
| `status_sort_by` | `StatusSort` | 排序方式（名称 / 类型） |
| `status_show_hierarchy` | `bool` | 是否启用层级显示 |
| `status_selected_index` | `usize` | 当前选中文件索引 |
| `status_view_mode` | `StatusViewMode` | 视图模式（全部 / 已暂存 / 未暂存 / 未跟踪） |

**新增方法**：

- `get_status_files()` — 根据当前视图模式和过滤条件获取文件列表。
- `get_selected_status_file()` — 获取当前选中文件的状态信息。

#### 2.3.3 状态面板 UI

**文件**：[`src/ui/status_panel.rs`](file:///Users/jesse/code/myTools/gitfast/src/ui/status_panel.rs)（新建）

实现完整的状态面板渲染，包含以下区域：

- **顶部标题栏**：显示仓库名、暂存/未暂存/未跟踪文件计数、当前视图模式、排序方式、过滤状态。
- **文件列表区域**：
  - **平铺视图**：每行显示 `[x]` 暂存标识 + 状态码（`A`/`M`/`D`/`??`/`R`/`T`）+ 文件路径。
  - **层级视图**：按目录分组，目录标题以蓝色粗体显示，文件以缩进形式展示。
- **底部帮助栏**：显示各快捷键说明及当前过滤状态。

#### 2.3.4 菜单调整

**文件**：[`src/ui/menus.rs`](file:///Users/jesse/code/myTools/gitfast/src/ui/menus.rs)

菜单项编号变更：

| 编号 | 菜单项 | 变更说明 |
|------|--------|----------|
| `1` | Branches | 不变 |
| `2` | Pull | 不变 |
| `3` | Push | 不变 |
| `4` | Log | 不变 |
| `5` | Status | **新增** |
| `6` | Repos | 由原编号 5 后移 |

#### 2.3.5 按键处理

**文件**：[`src/event.rs`](file:///Users/jesse/code/myTools/gitfast/src/event.rs)

**全局路由变更**：

- 按键 `5` → 切换到 `StatusPanel`
- 按键 `6` → 切换到 `MultiRepo`（原为按键 `5`）

**`handle_status_panel_keys()` 按键定义**：

| 按键 | 功能 |
|------|------|
| `j` / `k` / `↑` / `↓` | 导航文件列表 |
| `Enter` | 暂存 / 取消暂存当前文件（`git add` / `git reset HEAD`） |
| `Tab` | 循环切换视图模式：全部 → 已暂存 → 未暂存 → 未跟踪 |
| `t` | 切换层级视图 / 平铺视图 |
| `s` | 切换排序方式：按名称 ↔ 按类型 |
| `/` | 弹出输入框，按名称过滤文件 |
| `Esc` | 清除过滤器；再次按则返回分支面板 |

### 2.4 配色优化

#### 2.4.1 问题描述与优化原则

**问题**：原始状态面板使用了 `Color::White`、`Color::Yellow`、`Color::Cyan`、`Color::Gray` 等颜色，在浅色 / 白色终端背景下文字难以辨认，影响阅读体验。

**优化原则**：

- 正文文字改用 `Color::Reset`，由终端根据背景色自动选择合适的文字颜色。
- 状态标记使用高对比度 RGB 颜色，确保深浅背景通用。
- 选中高亮使用灰底黑字，避免与背景混为一体。

#### 2.4.2 颜色映射对照表

| 界面元素 | 修改前 | 修改后 | 修改原因 |
|---------|--------|--------|----------|
| 文件路径名 | `White` | `Reset` | 白色在浅色背景下完全不可见 |
| 标题 "Status" | `Cyan` | `Blue` + BOLD | Cyan 在浅色背景下对比度不足 |
| 视图模式标签 | `Yellow` | `Magenta` + BOLD | 黄色在浅色背景下难以辨认 |
| 排序标签 | `DarkGray` | `Reset` + DIM | 由终端自适应 |
| Modified "M" | `Yellow` | `Rgb(200, 120, 0)` | 暗金色，深浅背景均可见 |
| 暂存复选框 `[ ]` | `DarkGray` | `Reset` + DIM | 终端自适应 |
| 已暂存复选框 `[x]` | `Green` | `Blue` + BOLD | 蓝色在浅色背景下更醒目 |
| 边框线 | `DarkGray` | `Reset` + DIM | 终端自适应 |
| 选中高亮背景 | `DarkGray` | `Rgb(180, 180, 180)` + 前景 `Black` | 灰底黑字，深浅背景均清晰 |
| 帮助栏文字 | `Gray` | `Reset` + DIM / BOLD | 终端自适应 + 粗细区分层级 |

#### 2.4.3 颜色常量定义

在 [`src/ui/status_panel.rs`](file:///Users/jesse/code/myTools/gitfast/src/ui/status_panel.rs) 顶部集中定义颜色常量，便于后续统一维护：

```rust
const ADDED_COLOR: Color = Color::Green;
const MODIFIED_COLOR: Color = Color::Rgb(200, 120, 0);
const DELETED_COLOR: Color = Color::Red;
const UNTRACKED_COLOR: Color = Color::Red;
const RENAMED_COLOR: Color = Color::Magenta;
const TYPECHANGED_COLOR: Color = Color::Blue;
const HEADER_ACCENT: Color = Color::Blue;
const MODE_ACCENT: Color = Color::Magenta;
const FILTER_ACCENT: Color = Color::Green;
```

---

## 三、增强版 Pull 面板

### 3.1 功能概述

将 Pull 面板从占位符升级为功能完整的双栏分支选择界面，支持从指定远程分支拉取到本地分支，提供实时进度反馈和操作结果展示。

### 3.2 文件变更清单

| 文件 | 操作 | 说明 |
|------|------|------|
| `src/ui/pull_panel.rs` | 重写 | 双栏分支选择 UI |
| `src/app.rs` | 修改 | 新增 Pull 面板相关状态字段和方法 |
| `src/event.rs` | 修改 | 新增 Pull 面板按键处理函数 |

### 3.3 核心实现

#### 3.3.1 双栏布局 UI

**文件**：[`src/ui/pull_panel.rs`](file:///Users/jesse/code/myTools/gitfast/src/ui/pull_panel.rs)（重写）

从原本的占位符文本完全重写为功能完整的交互面板：

- **顶部标题栏**：显示仓库名、当前分支、选中分支对信息（如 `Pull: origin/main -> local`）、加载状态标识。
- **左侧面板（40% 宽度）**：本地分支列表。
  - 当前分支以绿色 `●` 标记。
  - 活跃面板以青色边框和高亮标题标识。
  - 支持过滤文本匹配。
- **右侧面板（60% 宽度）**：
  - **上半部分**：远程仓库选择列表（固定 3 行高度）。
  - **下半部分**：选中远程对应的分支列表。
  - 活跃面板以青色边框和高亮标题标识，支持过滤文本匹配。
- **底部帮助栏**：显示当前活跃面板、各快捷键说明、过滤状态、加载状态。

#### 3.3.2 应用状态扩展

**文件**：[`src/app.rs`](file:///Users/jesse/code/myTools/gitfast/src/app.rs)

**新增枚举**：

```rust
pub enum PullActivePanel { Local, RemoteRepo, RemoteBranch }
```

**新增字段**：

| 字段 | 类型 | 用途 |
|------|------|------|
| `pull_selected_local_index` | `usize` | 本地分支选择索引 |
| `pull_selected_remote_index` | `usize` | 远程仓库选择索引 |
| `pull_selected_remote_branch_index` | `usize` | 远程分支选择索引 |
| `pull_filter_text` | `String` | 分支过滤文本 |
| `pull_active_panel` | `PullActivePanel` | 当前活跃面板（本地 / 远程） |
| `pull_remote_list` | `Vec<String>` | 远程仓库列表 |
| `pull_remote_branches` | `Vec<String>` | 当前选中远程的分支列表 |
| `pull_is_loading` | `bool` | 加载状态标识 |

**新增方法**：

- `refresh_pull_remotes()` — 刷新远程仓库列表。
- `refresh_pull_remote_branches()` — 刷新当前选中远程的分支列表。
- `get_selected_local_branch_name()` — 获取选中本地分支的名称。
- `get_selected_remote_branch_name()` — 获取选中远程分支及仓库的名称。

#### 3.3.3 按键处理

**文件**：[`src/event.rs`](file:///Users/jesse/code/myTools/gitfast/src/event.rs)

进入 `PullPanel` 时自动调用 `refresh_pull_remotes()` 加载远程信息。

**`handle_pull_panel_keys()` 按键定义**：

| 按键 | 功能 |
|------|------|
| `Tab` | 在三个面板之间循环切换焦点：Local → Remote Repo → Remote Branch → Local |
| `j` / `k` / `↑` / `↓` | 在当前活跃面板中导航列表 |
| `h` / `l` | 在 Remote Repo 或 Remote Branch 面板中快速切换远程仓库 |
| `Enter` | 执行 `git pull <remote> <branch>` |
| `f` | 执行 `git fetch --all` 并刷新分支列表 |
| `/` | 弹出输入框，按名称过滤分支 |
| `Esc` | 清除过滤器；再次按则退出 Pull 面板 |

#### 3.3.4 三面板焦点切换（重大改进）

**背景**：原始设计中 `PullActivePanel` 只有 `Local` 和 `Remote` 两个状态，右侧面板的 remote 仓库选择与 remote 分支选择共用同一状态，用户无法通过 Tab 在 remote repo 和 remote branch 之间分别切换，只能通过 `h`/`l` 键切换 remote 仓库，操作不够直观。

**解决方案**：将 `PullActivePanel` 扩展为三个状态：

| 状态 | 对应面板 | 导航操作 |
|------|----------|----------|
| `Local` | 左侧本地分支面板 | `j`/`k` 选择本地分支 |
| `RemoteRepo` | 右侧上方远程仓库面板 | `j`/`k` 选择远程仓库（切换时自动刷新分支列表） |
| `RemoteBranch` | 右侧下方远程分支面板 | `j`/`k` 选择远程分支 |

**Tab 按键循环顺序**：

```
Local → Remote Repo → Remote Branch → Local → ...
```

**相关代码变更**：

| 文件 | 变更说明 |
|------|----------|
| `src/app.rs` | `PullActivePanel` 枚举新增 `RemoteRepo`/`RemoteBranch` 变体 |
| `src/event.rs` | Tab 循环三面板、j/k 根据活跃面板区别导航 |
| `src/ui/pull_panel.rs` | Remote Repo 和 Remote Branch 独立高亮和选中样式 |

### 3.4 操作流程

> **背景说明**：原设计中 Pull 面板只有 Local 和 Remote 两个焦点状态，右侧面板的 remote 仓库和 remote 分支合并在一起操作。用户反馈无法方便地选择右侧的 remote 仓库和 branch。经过改进后，扩展为三个面板，Tab 键可在三者之间独立切换。

**Pull 操作步骤**：

1. 在主菜单按 `2` 进入 Pull 面板，自动加载远程仓库和分支信息。
2. **选择本地分支**：在默认活跃的 Local 面板（左侧）中，使用 `j`/`k`（或 `↑`/`↓`）导航选择目标本地分支。
3. **选择远程仓库**：按 `Tab` 切换到 Remote Repo 面板（右侧上方），使用 `j`/`k` 导航选择所需的远程仓库（如 `origin`）。切换远程仓库时，下方 Remote Branch 列表会自动刷新。
4. **选择远程分支**：再次按 `Tab` 切换到 Remote Branch 面板（右侧下方），使用 `j`/`k` 导航选择要拉取的远程分支。
5. **执行 Pull**：确认三个面板均已选择正确的分支后，按 `Enter` 执行 `git pull <remote> <branch>`。
6. 操作结果实时显示在底部日志区域。
7. 按 `f` 可随时执行 `git fetch --all` 刷新远程分支信息。
8. 按 `Esc` 清除过滤器或退出 Pull 面板。

**Tab 三面板循环示意图**：

```
┌─────────────────────┐    Tab    ┌──────────────────────┐
│  Local Branches     │ ───────→  │  Remote Repositories │
│  (选择本地分支)      │ ←─────── │  (选择远程仓库)       │
└─────────────────────┘    Tab    └──────────┬───────────┘
                                             │ Tab
                                  ┌──────────▼───────────┐
                                  │  Remote Branches      │
                                  │  (选择远程分支)        │
                                  └──────────────────────┘
```

**快捷操作提示**：

- 在 Remote Repo 或 Remote Branch 面板中，可使用 `h`/`l` 快速切换远程仓库，无需回到 Remote Repo 面板。
- 使用 `/` 可以按名称过滤分支列表，快速定位目标分支。

---

## 四、编译结果

所有修改已通过 `cargo build` 编译验证，无错误。仅存在 5 个预存警告（`is_local`、`current`、`all_names`、`full_hash`/`email`/`diff`、`kind_str`/`status_code` 未使用），均为项目已有警告，非本次修改引入。

---

## 五、变更影响范围

```
src/
├── app.rs              ← 新增 AppView::StatusPanel、状态/Pull 字段和方法
├── event.rs            ← 新增 StatusPanel/PullPanel 按键处理、菜单编号调整
├── git/
│   └── status.rs       ← 扩展 FileStatus 枚举、分离 staged/unstaged/untracked
└── ui/
    ├── mod.rs          ← 注册 status_panel 模块
    ├── menus.rs        ← 菜单添加 Status（编号 5）、Repos 改为 6
    ├── status_panel.rs ← [新建] 完整状态面板 UI 渲染
    └── pull_panel.rs   ← [重写] 双栏 Pull 分支选择 UI
```