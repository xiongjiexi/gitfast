# GitFast 完整实现计划

## 产品概述

GitFast 是一款终端 TUI 交互式 Git 命令快速执行工具，类似 lazygit，核心解决手动输入分支名/远程名效率低下的问题。通过数字菜单选择操作类型，自动补全分支名和远程名，分屏展示操作区与实时执行日志，并支持多仓库状态统一管理。

## 核心功能

- **数字菜单操作选择**：主界面顶部固定菜单栏，按 1=分支、2=Pull、3=Push、4=Log、5=多仓库 切换面板
- **完整分支管理**：切换/新建/删除/合并/变基，所有操作均通过列表选择完成，无需手动输入分支名
- **分支名/远程名自动补全**：基于 nucleo 模糊匹配，输入时弹出补全建议列表，支持本地分支 + 远程分支
- **分屏实时日志输出**：上方 60% 为操作区，下方 40% 为实时日志区，显示执行的 git 命令及输出结果
- **交互式 Log 面板**：左侧 commit 列表，右侧详情展示（作者、日期、message），支持展开查看 diff 并语法高亮
- **多仓库管理**：保存常用项目路径列表，支持在多仓库管理面板中点击「切换到此仓库」切换不同目录/Git 项目，所有面板同步切换
- **记住上次操作仓库**：config.toml 保存路径列表 + 记住上次操作的仓库，启动时自动恢复
- **危险操作确认机制**：force push、删除分支等危险操作执行前弹出确认对话框，防止误操作
- **底层通过 spawn git 进程执行**：依赖系统 git，真实操作仓库，保证兼容性

## 技术栈选择

- **语言**：Rust (edition 2021)
- **TUI 框架**：ratatui 0.29 + crossterm 0.28（跨平台终端后端，Windows 使用 ConPTY，Unix 使用 ANSI）
- **Git 执行**：`std::process::Command` spawn git 进程，tokio 异步读取 stdout/stderr 流式输出
- **仓库状态读取**：git2 库（libgit2 绑定），用于高效读取分支、状态、ahead/behind 等信息，避免频繁 spawn
- **分支名补全**：nucleo 0.5（模糊匹配引擎，性能优于 fuzzy-matcher）
- **Diff 语法高亮**：syntect 5.2（禁用 default-features 减少编译体积）
- **配置管理**：config crate + serde（配置文件路径：`~/.config/gitfast/config.toml`）
- **错误处理**：anyhow（应用层） + thiserror（库层）
- **异步运行时**：tokio（用于异步执行 git 命令并流式捕获输出）
- **打包分发**：cargo-dist 0.22（支持 Homebrew/npm/Shell/PowerShell 安装器）

## 实现方案

### 系统架构

整体采用 **状态机 + 事件驱动** 架构。App 维护当前视图状态（AppView 枚举），event loop 捕获键盘事件后分发到对应处理函数，处理后更新状态并触发 UI 重绘。

```mermaid
graph TD
    A["main.rs<br/>入口 + terminal 初始化"] --> B["App 状态机<br/>(app.rs)"]
    B --> C["Event Loop<br/>(event.rs)"]
    C --> D["键盘事件处理<br/>数字键/字母键/q/Enter/Esc"]
    D --> E["状态转换<br/>AppView 切换"]
    E --> F["UI 渲染层<br/>(ui/*.rs)"]
    F --> G["分屏布局<br/>操作区 60% + 日志区 40%"]
    D --> H["Git 执行层<br/>(git/exec.rs)"]
    H --> I["spawn git 进程<br/>tokio 异步流式输出"]
    I --> J["日志缓冲区<br/>(utils/logger.rs)"]
    J --> F
    B --> K["多仓库管理<br/>(ui/multi_repo.rs)"]
    K --> L["仓库状态扫描<br/>(git/status.rs)"]
    B --> M["配置管理<br/>(config.rs)"]
    M --> N["config.toml<br/>仓库列表 + 上次仓库"]
```

### 多仓库切换详细设计

#### config.toml 配置结构

```toml
# ~/.config/gitfast/config.toml
repositories = [
    "/Users/jesse/code/myproject",
    "/Users/jesse/code/gitfast",
    "/Users/jesse/code/blog-site",
]
last_repository = "/Users/jesse/code/gitfast"
```

#### 切换流程

1. 用户在多仓库管理面板中，选中目标仓库
2. 按 Enter 或选择「切换到此仓库」按钮
3. 验证目标路径是否为有效 git 仓库（检查 `.git/` 目录）
4. 更新 App 状态中的 `current_repo_path`
5. 保存 `last_repository` 到 config.toml
6. 刷新所有面板数据（分支列表、状态等）
7. 返回主操作界面，所有面板已切换到目标仓库

#### 自动恢复逻辑

1. 读取 config.toml
2. 若存在 `last_repository` 且路径有效，自动设置为当前仓库
3. 否则使用当前工作目录（需验证是否为 git 仓库）

### 模块划分与职责

| 模块 | 文件 | 职责 |
| --- | --- | --- |
| 应用入口 | `main.rs` / `app.rs` | 初始化 crossterm terminal，进入 alternate screen，启动主 event loop，协调各模块 |
| 事件处理 | `event.rs` | 键盘事件捕获与分发，key bindings 定义 |
| 配置管理 | `config.rs` | 加载/保存 `~/.config/gitfast/config.toml`，管理仓库列表和 last_repository |
| Git 执行 | `git/exec.rs` | spawn git 进程，tokio 异步读取 stdout/stderr，流式写入日志缓冲区 |
| Git 状态 | `git/status.rs` | 使用 git2 读取仓库状态：当前分支、clean/dirty、ahead/behind、文件变更列表 |
| 分支管理 | `git/branch.rs` | 获取本地分支列表 + 远程分支列表（用于补全和列表展示） |
| Git Log | `git/log.rs` | 解析 `git log --pretty=format:...` 输出，获取 commit 详情；调用 `git show` 获取 diff |
| 分屏布局 | `ui/layout.rs` | 计算分屏布局：顶部标题栏 + 菜单栏 + 操作区（60%）+ 日志区（40%）+ 底部状态栏 |
| 菜单栏 | `ui/menus.rs` | 顶部数字菜单栏渲染：`[1]分支 [2]Pull [3]Push [4]Log [5]多仓库` |
| 分支面板 | `ui/branch_panel.rs` | 分支列表展示（当前分支高亮）、操作菜单（切换/新建/删除/合并/变基）、补全输入框 |
| Log 面板 | `ui/log_panel.rs` | 左侧 commit 列表（持久化 ListState 支持滚动）、右侧详情（作者/日期/message）、Enter 展开 diff（syntect 高亮） |
| 多仓库面板 | `ui/multi_repo.rs` | 仓库列表（名称/分支/状态）、折叠/展开、展开后显示分支信息和快捷操作按钮、切换到此仓库功能 |
| 确认对话框 | `ui/confirm_dialog.rs` | 危险操作确认弹窗（删除分支、force push 等），聚焦"确认"/"取消"按钮 |
| 输入对话框 | `ui/input_dialog.rs` | 通用文本输入弹窗，支持动态标题和提示语，用于新建分支名输入、仓库路径输入等场景 |
| 补全弹出框 | `ui/completion.rs` | 分支名/远程名补全弹出框，基于 nucleo 模糊匹配，上下键选择，Enter 确认 |
| 跨平台适配 | `platform/mod.rs` + `unix.rs` + `windows.rs` | Unix: SIGWINCH 信号处理；Windows: ConPTY + ANSI 支持检查 |
| 日志缓冲区 | `utils/logger.rs` | Ring Buffer（限制 500 行），供日志区渲染；支持追加（实时流式写入）和清空 |

### 分屏布局设计（终端渲染效果）

```
┌────────────────────────────────────────────────────────┐
│  GitFast v0.1.0    [repo: my-project]  [branch: main] │  <- 顶部标题栏
├────────────────────────────────────────────────────────┤
│  [1]分支  [2]Pull  [3]Push  [4]Log  [5]多仓库        │  <- 菜单栏（数字键切换高亮）
├────────────────────────────────────────────────────────┤
│                                                        │
│           主操作区（动态切换，占 60% 高度）              │
│                                                        │
│   ┌─ 分支管理 ──────────────────────────┐             │
│   │ ● main (当前)                        │             │
│   │   feature/login                      │             │
│   │   feature/payment                    │             │
│   │   remotes/origin/main               │             │
│   └─────────────────────────────────────┘             │
│   操作: [c]切换 [n]新建 [d]删除 [m]合并 [r]变基        │
│                                                        │
├────────────────────────────────────────────────────────┤
│  > git checkout feature/login                          │  <- 日志区（占 40% 高度）
│  Switched to branch 'feature/login'                    │
│  > git pull origin main                                │
│  Already up to date.                                   │
│                                                        │
└────────────────────────────────────────────────────────┘
```

### 多仓库面板设计（展开状态）

```
┌─ 多仓库管理 ───────────────────────────────────────────┐
│ [+] my-project      ● main   clean   ↑0 ↓0            │  <- 折叠：仓库名、当前分支、状态
│ [-] gitfast         ● dev    dirty   ↑2 ↓1            │  <- 展开中
│     ┌─ 分支: dev ──────────────────────────────────┐   │
│     │  状态: 1 file modified, 2 files deleted       │   │
│     │  最近 commit: fix: 修复分支切换问题             │   │
│     │  [切换到此仓库] [Pull] [Push] [查看Log]        │   │
│     └────────────────────────────────────────────────┘   │
│ [+] blog-site       ● master clean   ↑0 ↓0            │
└──────────────────────────────────────────────────────────┘
```

### 分支补全交互设计

```
输入目标分支: feat
┌─ 补全建议 ─────────────────────────────────────────────┐
│ > feature/user-login                    (match: feat)  │  <- 高亮当前选中
│   feature/payment                                     │
│   feat/optimize-query                                 │
│                                                        │
│  按 Enter 确认   按 Esc 取消   上下键选择                │
└────────────────────────────────────────────────────────┘
```

### 关键数据结构（接口级）

```rust
/// 应用视图状态
enum AppView {
    BranchPanel,    // 分支管理
    PullPanel,      // Pull 操作
    PushPanel,      // Push 操作
    LogPanel,       // Log 查看
    MultiRepo,      // 多仓库管理
    ConfirmDialog,  // 确认对话框
    InputDialog,    // 输入对话框
}

/// 应用主状态
struct App {
    current_view: AppView,
    current_repo_path: PathBuf,
    config: Config,
    repo_status: Option<RepoStatus>,
    branch_list: Option<BranchList>,
    commit_list: Option<CommitList>,
    log_buffer: LogBuffer,
    should_quit: bool,
    selected_branch_index: usize,
    selected_commit_index: usize,
    selected_repo_index: usize,
    repo_statuses: Vec<RepoStatus>,
    show_remote_branches: bool,
    // 确认对话框
    confirm_dialog_message: Option<String>,
    confirm_callback: Option<Box<dyn Fn(&mut App) -> Result<()>>>,
    // 输入对话框
    input_dialog_title: Option<String>,
    input_dialog_prompt: Option<String>,
    input_dialog_content: String,
    input_dialog_callback: Option<Box<dyn Fn(&mut App, &str) -> Result<()>>>,
    previous_view: AppView,
    // 列表滚动状态（持久化保持滚动偏移）
    log_list_state: ListState,       // 日志区自动滚动到底部
    commit_list_state: ListState,    // Log 面板 commit 列表滚动状态
}

/// 仓库配置
struct RepoConfig {
    path: PathBuf,
    name: String,
}

/// 配置结构体
struct Config {
    repositories: Vec<String>,
    last_repository: Option<String>,
}

/// Git 命令执行结果（流式）
struct GitOutput {
    command: String,           // 执行的命令字符串（用于日志区显示）
    stdout_lines: Vec<String>, // 实时捕获的标准输出行
    stderr_lines: Vec<String>, // 实时捕获的标准错误行
    exit_code: Option<i32>,    // None = 执行中，Some = 完成
}

/// 仓库状态摘要
struct RepoStatus {
    name: String,
    path: PathBuf,
    current_branch: String,
    is_clean: bool,
    ahead: usize,
    behind: usize,
    changed_files: Vec<FileStatus>,
}

/// Commit 信息
struct CommitInfo {
    short_hash: String,
    full_hash: String,
    author: String,
    date: String,
    message: String,
    diff: Option<String>,  // 展开时通过 git show 加载
}

/// 补全状态
struct CompletionState {
    query: String,
    candidates: Vec<String>,
    selected_index: usize,
    visible: bool,
}
```

### 性能优化要点

1. **仓库状态扫描**：使用 git2 库直接读取 `.git/` 目录，避免 spawn git 进程的开销；多仓库扫描使用 tokio 并发
2. **分支列表懒加载**：只在进入分支面板时获取，不在每次渲染时重新读取
3. **日志缓冲区 Ring Buffer**：限制 500 行，超出时丢弃最旧行，避免内存无限增长
4. **补全候选限制**：nucleo 匹配结果限制 50 条，避免渲染大量结果导致卡顿
5. **Diff 懒加载**：Log 面板中只在用户展开某条 commit 时才调用 `git show` 获取 diff
6. **渲染限流**：ratatui 默认 60fps 渲染，事件驱动重绘，避免无效渲染

### 跨平台适配

- **Unix**（macOS/Linux）：使用 `signal_hook` 监听 SIGWINCH 信号（终端窗口 resize）
- **Windows**：crossterm 0.28 原生支持 ConPTY；启动时检查并启用 ANSI（`ENABLE_VIRTUAL_TERMINAL_PROCESSING`）
- 使用 `cfg_if::cfg_if!` 宏进行条件编译，在 `platform/mod.rs` 中统一导出 `TerminalExt` trait

### 构建配置（Cargo.toml profile.release）

```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

预期二进制体积：3-6MB（依赖 git2 的 libgit2 静态链接会略大，约 5-8MB）。

## 常用操作详细交互设计

### 操作启动方式（全局）

两种入口，效果等价：

1. **数字键**：按 `1-5` 直接切换到对应面板
2. **模糊搜索**：在任何主界面输入 `/` 进入命令搜索模式，输入关键字模糊匹配操作，Enter 确认

```
搜索: /pu
┌─ 操作搜索 ─────────────────────────────────────────────┐
│ > [2] Pull          git pull origin <branch>           │
│   [3] Push          git push origin <branch>           │
│   按 Enter 确认   按 Esc 取消   上下键选择              │
└────────────────────────────────────────────────────────┘
```

搜索候选池（所有可搜索的操作）：

- `[1] 分支管理` — 关键字：分支、branch、checkout、切换、新建、删除、合并、变基
- `[2] Pull` — 关键字：pull、拉取、更新、fetch
- `[3] Push` — 关键字：push、推送、上传
- `[4] Log` — 关键字：log、日志、历史、commit、提交
- `[5] 多仓库` — 关键字：多仓库、multi、仓库、repo

---

### [1] 分支管理 — 详细交互

**进入方式**：按 `1`，或搜索 `分支`/`branch`

**面板布局**：

```
┌─ 分支管理 ─────────────────────────────────────────────┐
│  当前仓库: my-project   当前分支: ● main               │
├────────────────────────────────────────────────────────┤
│  本地分支:                                             │
│  ● main  (当前, ↑0 ↓0)                                │
│    feature/user-login                                   │
│    feature/payment                                      │
│    dev                                                  │
│                                                         │
│  远程分支:                                             │
│    origin/main                                          │
│    origin/feature/user-login                            │
│    origin/dev                                           │
├────────────────────────────────────────────────────────┤
│  操作: [c]切换 [n]新建 [d]删除 [m]合并 [r]变基 [Enter]详情 │
│  快捷键: /搜索  q退出                                  │
└────────────────────────────────────────────────────────┘
```

**各操作详细流程**：

#### [c] 切换分支

1. 分支列表中高亮选中目标分支（上下键移动）
2. 按 `c` 或 `Enter` 执行切换
3. 若目标分支有未提交改动，弹出警告：
```
⚠ 分支 feature/login 有未提交改动，切换会导致改动丢失或被带走。
[强制切换]  [暂存后切换（stash）]  [取消]
```
4. 执行 `git checkout <branch>`，日志区实时显示输出
5. 完成后刷新分支列表，高亮新当前分支

#### [n] 新建分支

1. 按 `n` 弹出新建分支输入框：
```
新分支名: feature/
┌─ 基于 ─────────────────────────────────────────────┐
│ > 当前分支 (main)                                   │
│  指定 commit (输入 hash)                             │
│  指定远程分支                                       │
└─────────────────────────────────────────────────────┘
```
2. 分支名输入支持 nucleo 模糊补全（基于现有本地+远程分支列表）
3. 选择「基于」来源后，按 Enter 创建：

- 基于当前分支：`git checkout -b <new-branch>`
- 基于指定 commit：`git checkout -b <new-branch> <commit-hash>`
- 基于远程分支：`git checkout -b <new-branch> origin/<remote-branch>` 并自动建立 tracking

4. 新建成功后自动切换到新分支，刷新列表

#### [d] 删除分支

1. 选中目标分支，按 `d`
2. 弹出确认对话框（危险操作）：
```
⚠ 确认删除分支 "feature/old"？
未合并的改动将丢失！
[确认删除]  [取消]
```
3. 确认后执行 `git branch -d <branch>`（普通删除）或 `git branch -D <branch>`（强制删除，需二次确认）

#### [m] 合并分支

1. 选中目标分支（合并到此分支），按 `m`
2. 弹出「选择要合并的来源分支」列表（排除当前分支）：
```
将以下分支合并到 ● main：
> feature/user-login
feature/payment

[Enter]确认合并  [Esc]取消
```

3. 确认后执行 `git merge <source-branch>`
4. 若有冲突，日志区显示冲突文件列表，底部状态栏提示 `CONFLICT` 并提示手动解决

#### [r] 变基

1. 选中目标分支，按 `r`
2. 弹出「选择变基基准分支」：
```
将 feature/login 变基到：
> main
origin/main

[Enter]确认变基  [Esc]取消
```

3. 确认后执行 `git rebase <base-branch>`
4. 若有冲突，日志区显示冲突详情

---

### [2] Pull — 详细交互

**进入方式**：按 `2`，或搜索 `pull`/`拉取`

**面板布局**：

```
┌─ Pull ─────────────────────────────────────────────────┐
│  当前仓库: my-project   当前分支: ● main               │
├────────────────────────────────────────────────────────┤
│  远程: origin                                          │
│  远程分支:                                              │
│  > origin/main  (tracking)                             │
│    origin/feature/login                                │
│    origin/dev                                          │
├────────────────────────────────────────────────────────┤
│  选项:                                                 │
│  [ ] --rebase  (用 rebase 替代 merge)                  │
│  [ ] --autostash  (自动 stash 未提交改动)              │
│                                                         │
│  [Enter]执行 Pull   [/]选择远程分支   [f]Fetch 仅获取   │
└────────────────────────────────────────────────────────┘
```

**执行流程**：

1. 选择远程（默认 `origin`，支持补全输入其他 remote）
2. 选择远程分支（默认当前 tracking 分支，支持补全）
3. 可选勾选 `--rebase` / `--autostash`
4. 按 Enter 执行 `git pull [options] <remote> <branch>`
5. 日志区实时显示拉取进度
6. 完成后显示摘要：`Updated 3 paths, 2 files deleted`

**Fetch 仅获取**（按 `f`）：

- 执行 `git fetch <remote>`（不 merge）
- 日志区显示 `From https://...` 的 fetch 结果
- 完成后显示各分支的 ahead/behind 变化

---

### [3] Push — 详细交互

**进入方式**：按 `3`，或搜索 `push`/`推送`

**面板布局**：

```
┌─ Push ─────────────────────────────────────────────────┐
│  当前仓库: my-project   当前分支: ● feature/login       │
├────────────────────────────────────────────────────────┤
│  推送目标:                                             │
│  远程: origin       分支: feature/login                 │
│  (o) 推送到已有远程跟踪分支                             │
│  ( ) 推送到新分支并建立 tracking  (--set-upstream)      │
│  ( ) 推送到指定远程分支                                 │
├────────────────────────────────────────────────────────┤
│  选项:                                                 │
│  [ ] --force-with-lease  (安全强制推送)                 │
│  [ ] --delete  (删除远程分支)                           │
│                                                         │
│  [Enter]执行 Push   [/]选择目标分支   [d]删除远程分支   │
└────────────────────────────────────────────────────────┘
```

**执行流程**：

1. 选择推送目标（远程 + 分支）
2. 若是新分支，自动添加 `--set-upstream` 选项
3. 若勾选 `--force-with-lease`（比 `--force` 安全），弹出二次确认
4. 若勾选 `--delete`（删除远程分支），弹出危险操作确认
5. 执行 `git push [options] <remote> <branch>`
6. 日志区实时显示推送结果

**危险操作确认（force push / 删除远程分支）**：

```
⚠ 即将 FORCE PUSH 到 origin/feature/login
这可能导致远程commit丢失！

输入分支名 "feature/login" 以确认:
> feature/login

[确认强制推送]  [取消]
```

---

### [4] Log — 详细交互

**进入方式**：按 `4`，或搜索 `log`/`日志`/`历史`

**面板布局（左右分栏）**：

```
┌─ Git Log ──────────────────────────────────────────────┐
│  当前仓库: my-project   当前分支: ● main               │
├──────────────────────────┬─────────────────────────────┤
│  Commit 列表 (左)        │  Commit 详情 (右)           │
│                          │                             │
│  *a3f2e1 Bate auth...  │  Commit: a3f2e1c            │
│  *7b9d4c fix: 修复...   │  Author: Bate              │
│  *c8e5a0 feat: 添加...  │  Date: 2024-01-15 10:23   │
│  *d2f1b6 chore: 更新... │                             │
│                          │  fix: 修复登录超时问题        │
│                          │                             │
│                          │  changed files:              │
│                          │    M  src/auth.rs           │
│                          │    D  src/old_login.rs      │
│                          │                             │
│                          │  [Enter]查看 Diff            │
├──────────────────────────┴─────────────────────────────┤
│  Diff 查看区 (按 Enter 展开)                           │
│  ┌─────────────────────────────────────────────────┐   │
│  │ @@ -12,6 +12,10 @@ fn login() {               │   │
│  │ +    let token = refresh_token();                │   │
│  │ +    if token.is_expired() {                    │   │
│  │ +        return Err(AuthError::Expired);        │   │
│  │ +    }                                          │   │
│  │     let user = db.query(...);                   │   │
│  └─────────────────────────────────────────────────┘   │
├────────────────────────────────────────────────────────┤
│  [/]搜索commit  [Enter]查看Diff  [b]切换分支筛选  [q]退出│
└────────────────────────────────────────────────────────┘
```

**交互细节**：

1. **左侧 commit 列表**：

- 显示格式：`short_hash  message（前50字）  author  date`
- 支持上下滚动，当前选中项高亮
- 支持 `/` 搜索 commit message（实时过滤）
- 支持按 `b` 切换筛选：显示所有分支 / 仅当前分支

2. **右侧 commit 详情**：

- 显示完整 hash、作者、日期、完整 message
- 显示变更文件列表（M=修改 D=删除 A=新增）
- 按 `Enter` 展开/折叠 diff 区

3. **Diff 语法高亮**：

- 使用 syntect 对 diff 内容进行语法高亮
- 新增行绿色背景，删除行红色背景
- 支持滚动查看大 diff

4. **日志数量**：默认加载最近 100 条，滚动到底部自动加载更多（增量加载）

---

### [5] 多仓库管理 — 详细交互

**进入方式**：按 `5`，或搜索 `多仓库`/`repo`

**面板布局**：

```
┌─ 多仓库管理 ───────────────────────────────────────────┐
│  [a]添加仓库  [r]刷新全部  [/]搜索仓库  [Enter]进入仓库 │
├────────────────────────────────────────────────────────┤
│ [-] my-project       ● main    clean    ↑0 ↓0         │
│     ┌─ 详情 ──────────────────────────────────────┐    │
│     │  路径: /Users/bate/code/my-project             │    │
│     │  状态: 无未提交改动                            │    │
│     │  最近 commit: fix: 修复分支切换 (2小时前)      │    │
│     │                                             │    │
│     │  [切换到此仓库]  [Pull]  [Push]  [查看Log]   │    │
│     └─────────────────────────────────────────────┘    │
│ [+] gitfast          ● dev     dirty    ↑2 ↓1         │
│ [+] blog-site        ● master  clean    ↑0 ↓0         │
│ [+] api-server       ● main    clean    ↑1 ↓3         │
├────────────────────────────────────────────────────────┤
│  共 4 个仓库 | 1 个有未提交改动 | 3 个需要 pull      │
└────────────────────────────────────────────────────────┘
```

**交互细节**：

1. **添加仓库**（按 `a`）：

- 弹出路径输入框，支持输入路径或选择目录
- 输入时实时验证是否为有效 git 仓库
- 验证通过后添加到 `config.toml` 的仓库列表
- 立即扫描该仓库状态并显示

2. **折叠/展开**（按 `Enter` 或左右键）：

- `[+]` 表示折叠状态，按 Enter 展开显示详情
- `[-]` 表示展开状态，按 Enter 折叠
- 展开后显示：路径、状态描述、最近 commit、快捷操作按钮

3. **快捷操作**（展开后可用）：

- `[切换到此仓库]`：将 gitfast 的当前工作仓库切换到此仓库，其他面板也同步切换
- `[Pull]` / `[Push]`：直接对此仓库执行 pull/push，无需切换
- `[查看Log]`：打开此仓库的 Log 面板

4. **刷新全部**（按 `r`）：

- 并发扫描所有仓库状态（tokio 异步）
- 扫描时每个仓库行显示 `⏳ 扫描中...`
- 扫描完成后更新所有状态

5. **搜索仓库**（按 `/`）：

- 输入关键字过滤仓库名/路径

---

### 确认对话框 — 组件设计

确认对话框用于危险操作执行前的二次确认，防止用户误操作。

**数据结构**（App 中的相关字段）：

```rust
confirm_dialog_message: Option<String>,                    // 对话框提示消息
confirm_callback: Option<Box<dyn Fn(&mut App) -> Result<()>>>,  // 确认后的回调
```

**核心方法**：

- `show_confirm(message, callback)` — 显示确认对话框，设置消息和确认回调
- `confirm()` — 执行确认回调，然后关闭对话框并返回主面板
- `cancel_confirm()` — 取消操作，清理状态并返回主面板

**键盘绑定**：

| 快捷键 | 功能 |
| --- | --- |
| `Enter` | 确认执行操作 |
| `Esc` | 取消并关闭对话框 |

**使用场景**：

- 删除本地分支时：`"Are you sure you want to delete branch 'xxx'?"`
- 删除仓库时：`"Are you sure you want to remove 'xxx' from the list?"`

---

### 输入对话框 — 组件设计

输入对话框是一个通用的文本输入组件，通过动态标题和提示语适配不同操作场景。

**数据结构**（App 中的相关字段）：

```rust
input_dialog_title: Option<String>,                         // 对话框标题（显示在边框上）
input_dialog_prompt: Option<String>,                        // 提示文本（显示在输入框上方）
input_dialog_content: String,                               // 用户输入的文本内容
input_dialog_callback: Option<Box<dyn Fn(&mut App, &str) -> Result<()>>>,  // 提交回调
previous_view: AppView,                                     // 打开对话框前的视图，用于取消时恢复
```

**核心方法**：

- `show_input_dialog(title, prompt, callback)` — 显示输入对话框，同时设置标题、提示语和提交回调
- `submit_input()` — 执行提交回调，然后关闭对话框并恢复之前视图
- `cancel_input()` — 取消输入，清理所有状态并恢复之前视图
- `push_input_char(c)` / `pop_input_char()` — 字符输入和删除

**UI 渲染**（`input_dialog.rs`）：

```
┌─ 标题（input_dialog_title）──────────────────────────────┐
│                                                          │
│  提示语（input_dialog_prompt）                           │
│                                                          │
│  用户输入内容_                                           │
│                                                          │
│  [Enter] Confirm    [Esc] Cancel                         │
└──────────────────────────────────────────────────────────┘
```

**键盘绑定**：

| 快捷键 | 功能 |
| --- | --- |
| `Enter` | 提交输入，执行回调 |
| `Esc` | 取消并关闭对话框 |
| `Backspace` | 删除最后一个字符 |
| 可打印字符 | 追加到输入内容 |

**动态提示语配置**（不同场景传入不同的 prompt）：

| 触发快捷键 | 标题 | 提示语 |
| --- | --- | --- |
| 分支面板 `n` | "New Branch Name" | "Please enter new branch name:" |
| 多仓库面板 `a` | "Add Repository" | "Enter repository path:" |

> **重要**：`input_dialog_prompt` 字段确保提示语根据操作场景动态显示，而非硬编码固定文本。此前曾存在一个 bug——输入对话框的提示语被硬编码为 `"Enter repository path:"`，导致在按 `n` 创建新分支时也错误地显示此提示。修复方式为新增 `input_dialog_prompt` 字段，并在各调用点传入对应的提示语。

---

### 全局键盘绑定（汇总）

| 快捷键 | 作用域 | 功能 |
| --- | --- | --- |
| `1-5` | 全局 | 切换到对应面板 |
| `/` | 全局 | 打开操作搜索 / 当前面板内搜索 |
| `q` | 全局 | 返回上一级 / 退出 |
| `Esc` | 弹窗/输入 | 关闭弹窗 / 取消输入 |
| `Enter` | 列表 | 确认选择 / 执行操作 |
| `↑` `↓` | 列表 | 上下移动选择 |
| `j` `k` | 列表 | vim 风格上下移动 |
| `Tab` | 输入框 | 补全确认 |
| `Space` | 选项 | 勾选/取消勾选 |
| `c` | 分支面板 | 切换分支 |
| `n` | 分支面板 | 新建分支 |
| `d` | 分支面板 | 删除分支 |
| `m` | 分支面板 | 合并分支 |
| `r` | 分支面板 | 变基 |
| `f` | Pull 面板 | Fetch 仅获取 |
| `b` | Log 面板 | 切换分支筛选 |
| `a` | 多仓库面板 | 添加仓库 |
| `r` | 多仓库面板 | 刷新全部仓库状态 |

---

## 实现注意事项

1. **日志区实时性**：使用 tokio::process::Command 的 `stdout`/`stderr` 的 `AsyncRead` 接口，逐行读取并追加到日志缓冲区，确保用户能看到实时执行进度
2. **crossterm alternate screen**：进入时保存原终端内容，退出时恢复，避免 TUI 结束后终端内容混乱
3. **配置文件的创建**：首次运行时若 `~/.config/gitfast/config.toml` 不存在，自动创建默认配置（包含空仓库列表）
4. **仓库路径验证**：添加仓库路径时，验证该路径是否为有效的 git 仓库（检查 `.git/` 目录存在）
5. **错误展示**：git 命令执行失败时，stderr 内容高亮显示在日志区（可用红色）；同时底部状态栏显示错误摘要
6. **操作搜索实时性**：输入 `/` 后即时响应，每输入一个字符立即更新补全候选列表（debounce 50ms 避免过于频繁）
7. **分支名补全数据源**：进入分支相关面板时预加载所有本地+远程分支名，后续输入时直接从内存匹配，无需重新读取
8. **日志区自动滚动**：使用 ratatui `ListState` 持久化保存在 `App` 中，通过 `state.select(Some(last_index))` 让 List widget 自动将最新日志条目滚动到可见区域。若 `ListState` 每帧重新创建（`ListState::default()`），则滚动偏移会重置为 0，导致新日志无法显示
9. **Commit Log 列表滚动**：同理，Log 面板的 commit 列表使用持久化的 `commit_list_state` 保持滚动偏移，确保上下键导航时高亮项始终在可见区域内

## 目录结构

```
gitfast/
├── Cargo.toml
├── src/
│   ├── main.rs                  # [NEW] 入口，terminal 初始化
│   ├── app.rs                   # [NEW] App 状态机，协调各模块
│   ├── event.rs                 # [NEW] 键盘事件捕获与分发
│   ├── config.rs                # [NEW] 配置管理，加载/保存 config.toml
│   ├── git/
│   │   ├── mod.rs              # [NEW] git 模块声明
│   │   ├── exec.rs              # [NEW] spawn git 进程，流式输出
│   │   ├── status.rs            # [NEW] 使用 git2 读取仓库状态
│   │   ├── branch.rs            # [NEW] 分支列表获取
│   │   └── log.rs               # [NEW] commit 历史解析
│   ├── ui/
│   │   ├── mod.rs              # [NEW] ui 模块声明
│   │   ├── layout.rs            # [NEW] 分屏布局计算
│   │   ├── menus.rs             # [NEW] 顶部数字菜单栏
│   │   ├── branch_panel.rs      # [NEW] 分支管理面板
│   │   ├── pull_panel.rs        # [NEW] Pull 面板
│   │   ├── push_panel.rs        # [NEW] Push 面板
│   │   ├── log_panel.rs         # [NEW] Log 面板
│   │   ├── multi_repo.rs        # [NEW] 多仓库管理面板（含切换功能）
│   │   ├── confirm_dialog.rs    # [NEW] 危险操作确认弹窗
│   │   ├── input_dialog.rs       # [NEW] 通用文本输入弹窗
│   │   └── completion.rs        # [NEW] 补全弹出框
│   └── utils/
│       ├── mod.rs              # [NEW] utils 模块声明
│       └── logger.rs            # [NEW] Ring Buffer 日志缓冲区
└── ~/.config/gitfast/config.toml  # [NEW] 配置文件，运行时生成
```

## 实施步骤（Todo List）

1. **初始化项目**：使用 cargo init 初始化 Rust 项目，配置 Cargo.toml 依赖（ratatui、crossterm、git2、tokio、nucleo、syntect、config、serde、anyhow、thiserror）
2. **实现配置管理**：实现 config.rs，加载/保存 ~/.config/gitfast/config.toml，管理仓库路径列表和 last_repository 字段
3. **实现应用状态**：实现 app.rs，定义 AppView 枚举、App 主状态结构体，管理 current_repo_path 和多仓库切换逻辑
4. **实现 Git 状态读取**：实现 git/status.rs，使用 git2 读取仓库状态（当前分支、clean/dirty、ahead/behind）
5. **实现 Git 执行层**：实现 git/exec.rs，spawn git 进程，tokio 异步流式读取 stdout/stderr，写入日志缓冲区
6. **实现分支管理**：实现 git/branch.rs，获取本地分支列表 + 远程分支列表，供补全和面板展示使用
7. **实现 Git Log**：实现 git/log.rs，解析 git log 输出获取 commit 列表，调用 git show 获取 diff
8. **实现日志缓冲区**：实现 utils/logger.rs，Ring Buffer 日志缓冲区，限制 500 行，支持追加和清空
9. **实现 UI 布局**：实现 ui/layout.rs 和 ui/menus.rs，分屏布局（操作区 60% + 日志区 40%）和顶部数字菜单栏
10. **实现分支面板**：实现 ui/branch_panel.rs，分支列表展示、切换/新建/删除/合并/变基操作菜单
11. **实现 Pull/Push 面板**：实现 ui/pull_panel.rs 和 ui/push_panel.rs，Pull/Push 操作面板，含选项勾选和危险操作确认
12. **实现 Log 面板**：实现 ui/log_panel.rs，左右分栏 Log 面板，左侧 commit 列表（持久化 ListState 支持上下键滚动），右侧详情，支持 syntect 语法高亮
13. **实现多仓库面板**：实现 ui/multi_repo.rs，多仓库管理面板，支持添加仓库、折叠/展开、切换到此仓库功能
14. **实现补全和确认对话框**：实现 ui/completion.rs 和 ui/confirm_dialog.rs，nucleo 模糊补全弹出框和危险操作确认对话框
15. **实现事件循环**：实现 event.rs，键盘事件捕获与分发，全局键盘绑定，集成所有面板的交互逻辑
16. **实现主入口**：实现 main.rs，初始化 crossterm terminal，进入 alternate screen，启动主 event loop，处理程序退出清理
17. **测试和打磨**：整体测试所有功能，修复 bug，优化渲染性能，调整 UI 细节

---

## Bug 修复记录

### 修复 001：输入新分支名 / 删除分支时 tokio runtime 嵌套 panic

#### 问题描述

当用户在分支面板按下 `n`（新建分支）或 `d`（删除分支）时，TUI 会弹出输入对话框或确认对话框。用户在输入框中输入分支名后按回车提交，程序立即发生 panic 崩溃，错误信息如下：

```
thread 'main' panicked at src/event.rs:181:24:
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks.
```

影响的操作：
- 新建分支（输入分支名后按回车）
- 删除分支（确认对话框中按回车）
- 状态面板中暂存/取消暂存文件（后续已用相同方式修复）

#### 根因分析

问题的根源在于 **tokio 运行时的嵌套使用**。整个调用链如下：

1. `main.rs` 中使用 `#[tokio::main]` 宏创建了一个 tokio 异步运行时，整个应用的生命周期都在该运行时内执行：

```rust
// src/main.rs
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut terminal = ratatui::init();
    let mut app = App::new()?;
    let res = run_app(&mut terminal, &mut app).await; // ← 在 tokio runtime 中
    // ...
}

async fn run_app(...) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|f| draw_ui(f, app))?;
        if event::handle_events(app).await? {  // ← 在 tokio runtime 中
            break;
        }
    }
    Ok(())
}
```

2. 事件处理函数 `handle_events` 是 `async` 的，通过 `.await` 在运行时内执行。当用户处于 `InputDialog` 视图时，按键事件被路由到同步函数 `handle_input_dialog_keys`：

```rust
// src/event.rs
async fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<bool> {
    match app.current_view {
        // ...
        AppView::InputDialog => {
            return handle_input_dialog_keys(app, key); // ← 同步函数
        }
        // ...
    }
}

fn handle_input_dialog_keys(app: &mut App, key: KeyEvent) -> Result<bool> {
    match (key.code, key.modifiers) {
        (KeyCode::Enter, KeyModifiers::NONE) => {
            app.submit_input()?; // ← 同步执行回调
        }
        // ...
    }
    Ok(false)
}
```

3. `submit_input()` 会取出之前注册的同步回调并立即执行：

```rust
// src/app.rs
pub fn submit_input(&mut self) -> Result<()> {
    let content = self.input_dialog_content.clone();
    if let Some(callback) = self.input_dialog_callback.take() {
        callback(self, &content)?; // ← 同步执行回调
    }
    // ...
}
```

4. 回调内部试图通过 `tokio::runtime::Handle::current().block_on()` 来执行异步的 git 操作。但此时调用栈仍在 tokio 运行时所在的线程上（因为是从 `run_app` 的 `.await` 调用链下来的），tokio 不允许在运行时内部再次调用 `block_on`，因此直接 panic。

```rust
// 修复前 — 有问题的代码
let rt = tokio::runtime::Handle::current();
rt.block_on(async {           // ← PANIC! 在 tokio runtime 线程上调用 block_on
    match exec::execute_git_command(...).await { ... }
});
```

**为什么分支切换（checkout）不受影响？** 因为分支切换的逻辑直接写在 async 函数 `handle_branch_panel_keys` 中，使用 `.await` 调用异步 git 执行函数，而不是通过同步回调间接调用。这种方式是 tokio 运行时支持的合法用法。

#### 调用链总结

```
#[tokio::main]                        ← tokio runtime 创建
  └── run_app().await                 ← 在 runtime 线程上
       └── handle_events().await      ← 在 runtime 线程上
            └── handle_key_event().await  ← 在 runtime 线程上
                 └── handle_input_dialog_keys()  ← 同步函数，但在 runtime 线程上
                      └── app.submit_input()     ← 同步函数
                           └── callback()        ← 同步回调
                                └── Handle::current().block_on()  ← 💥 PANIC!
```

#### 修复方案

使用 `tokio::task::block_in_place` 包裹 `block_on` 调用。`block_in_place` 的作用是通知 tokio 运行时："当前任务即将执行阻塞操作"，运行时会将该任务所在的线程从工作线程池中临时移出，从而允许内部安全地调用 `block_on` 来驱动新的异步任务。

修复后的代码模式：

```rust
tokio::task::block_in_place(|| {
    tokio::runtime::Handle::current().block_on(async {
        match exec::execute_git_command(...).await { ... }
    });
});
```

#### 修改文件与位置

**文件**：[`src/event.rs`](file:///Users/jesse/code/myTools/gitfast/src/event.rs)

共修改 4 处，均将 `let rt = tokio::runtime::Handle::current(); rt.block_on(async { ... });` 替换为 `tokio::task::block_in_place(|| { tokio::runtime::Handle::current().block_on(async { ... }) });`：

| 位置 | 行号范围 | 操作 | 说明 |
| --- | --- | --- | --- |
| 分支新建回调 | 第 192–227 行 | `n` 键 → 输入新分支名 | 用户输入分支名后执行 `git branch` |
| 分支删除回调 | 第 252–287 行 | `d` 键 → 确认删除 | 用户确认后执行 `git branch -d` |
| 状态面板 - 暂存文件 | 第 437–460 行 | Enter 键暂存文件 | 执行 `git add` |
| 状态面板 - 取消暂存 | 第 407–433 行 | Enter 键取消暂存 | 执行 `git reset HEAD` |

**注意**：Pull 面板（`handle_pull_panel_keys`）中的 git 操作（fetch、pull）以及分支切换操作（checkout）均已在 async 函数中直接使用 `.await`，不受此问题影响，无需修改。

#### 验证结果

修复后执行 `cargo build` 编译成功，无任何错误。运行 `cargo run` 后测试新建分支和删除分支功能，不再出现 panic，git 命令正常执行。

### 修复 002：下方日志窗口和 Commit Log 面板不滚动显示

#### 问题描述

下方的"Log"日志区域（位于屏幕底部约 40% 高度处）不会自动滚动。当 git 命令输出较多行时，新增的日志条目在可见区域之外，用户无法看到最新的执行结果。同样，[4] Log 面板中的 Commit 列表在上下键导航时，高亮选中项也可能滚出可视区域。

#### 根因分析

有两个独立的根因：

**1. 日志区（draw_log_area）**

在 [`src/ui/mod.rs`](file:///Users/jesse/code/myTools/gitfast/src/ui/mod.rs) 的 `draw_log_area` 函数中，日志条目被渲染为 `List` widget，但调用的是 `f.render_widget(list, area)` 而非 `f.render_stateful_widget()`。没有 `ListState` 意味着 List widget 无法跟踪滚动偏移量，始终从第一个条目开始渲染。当日志条目超过可视区域高度时，超出的条目被截断，用户无法看到最新输出。

**2. Log 面板 Commit 列表（log_panel.rs）**

在 [`src/ui/log_panel.rs`](file:///Users/jesse/code/myTools/gitfast/src/ui/log_panel.rs) 的 `draw` 函数中，虽然使用了 `render_stateful_widget`，但 `ListState` 是每帧重新创建的局部变量：

```rust
let mut state = ListState::default(); // ← 每帧重建，offset 重置为 0
```

ratatui 的 `ListState` 在渲染时会根据 `selected` 索引自动调整内部的 `offset` 字段，确保选中项可见。但由于 `state` 是函数局部变量，渲染结束后即被丢弃。下一帧重新调用 `ListState::default()` 时，`offset` 又回到 0，导致滚动偏移无法跨帧保持。

#### 修复方案

**在 `App` 结构体中添加两个持久化的 `ListState` 字段：**

```rust
// src/app.rs — App struct 新增字段
pub log_list_state: ListState,       // 日志区自动滚动到底部
pub commit_list_state: ListState,    // Log 面板 commit 列表滚动状态
```

**日志区自动滚动**：`draw_log_area` 改为使用 `render_stateful_widget`，并在每帧渲染前通过 `state.select(Some(last_index))` 选中最后一条日志，使 ratatui 自动将 offset 调整到可见范围：

```rust
// src/ui/mod.rs — draw_log_area
if !log_lines.is_empty() {
    app.log_list_state.select(Some(log_lines.len().saturating_sub(1)));
}
let list = List::new(log_lines).block(block);
f.render_stateful_widget(list, area, &mut app.log_list_state);
```

**Commit 列表**：`log_panel::draw` 直接使用 `app.commit_list_state` 替代局部创建的 `ListState`，使滚动偏移在帧之间保持：

```rust
// src/ui/log_panel.rs
app.commit_list_state.select(Some(app.selected_commit_index));
// ...
f.render_stateful_widget(list, list_area, &mut app.commit_list_state);
```

#### 修改文件与位置

| 文件 | 修改内容 |
| --- | --- |
| `src/app.rs` | 新增 `log_list_state: ListState` 和 `commit_list_state: ListState` 字段，在 `new()` 中初始化为 `ListState::default()` |
| `src/ui/mod.rs` | `draw_ui` 签名改为 `&mut App`，`draw_log_area` 使用 `render_stateful_widget` + 自动选中最后一条日志 |
| `src/ui/log_panel.rs` | `draw` 签名改为 `&mut App`，使用 `app.commit_list_state` 替代局部 `ListState` |

#### 验证结果

修复后执行 `cargo build` 编译成功，无错误。日志区自动滚动到最新条目，Commit Log 面板的上下导航也能正确保持滚动位置。

## 更新日志

### 2026-05-26 — 日志面板 Info 消息字体颜色优化

#### 问题描述

日志面板（Log Area）中，Info 级别日志的消息文本颜色在白色终端背景下显示效果不佳。

具体表现为：

- **消息文本**：Info 级别的消息文本原使用 `Color::White` 作为前景色。在黑色终端背景下显示正常，但在白色终端背景下完全不可见。
- **时间戳文本**：时间戳使用 `Color::DarkGray`，在白色背景下呈现灰色，视觉效果偏暗。

两者叠加导致整体信息行在白色背景下难以辨认。

#### 各日志级别颜色现状分析

| 日志级别 | 标签样式 | 消息文本颜色 | 白底可见 | 黑底可见 |
| --- | --- | --- | --- | --- |
| Error | 黑字 + 红底 | Red | ✅ | ✅ |
| Command | 黑字 + 绿底 | Green | ✅ | ✅ |
| Info | 黑字 + 青底 | White（改前）→ Blue（改后） | ❌ → ✅ | ✅ → ✅ |

日志级别标签（ERR / CMD / INFO）采用"黑色前景 + 彩色背景"的设计方案，在白色和黑色背景下均可清晰辨识，无需调整。

消息文本颜色方面，Error（红色）和 Command（绿色）在两种背景下均能保持良好可见性，仅 Info 级别的 `Color::White` 存在白底不可见的问题。

#### 修改方案

将 Info 级别日志的消息文本颜色从 `Color::White` 更换为 `Color::Blue`。

**选择蓝色的理由：**

1. **双背景兼容**：蓝色在白色和黑色背景下均具有足够的对比度，确保文字清晰可读。
2. **语义区分**：蓝色与 Error 的红色、Command 的绿色形成明确区分，用户可快速通过颜色识别日志类型。
3. **行业惯例**：蓝色在终端应用中常被用于表示信息性消息，符合用户直觉。

#### 涉及文件

| 文件 | 修改内容 |
| --- | --- |
| `src/ui/mod.rs` 第 105 行 | `LogLevel::Info => Style::default().fg(Color::White)` → `Style::default().fg(Color::Blue)` |

#### 代码变更

```diff
// src/ui/mod.rs — draw_log_area 函数内

     let msg_style = match entry.level {
         LogLevel::Error => Style::default().fg(Color::Red),
         LogLevel::Command => Style::default().fg(Color::Green),
-        LogLevel::Info => Style::default().fg(Color::White),
+        LogLevel::Info => Style::default().fg(Color::Blue),
     };
```

#### 影响范围

- **向后兼容**：仅修改颜色值，不影响任何数据结构或交互逻辑。
- **编译验证**：已通过 `cargo check` 编译检查，无新增错误或警告。
- **运行时效果**：日志面板中所有 Info 级别消息将以蓝色文字渲染，在白色和黑色终端主题下均可清晰阅读。
