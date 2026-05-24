# GitFast 代码规范 Skill

## 触发条件

当进行以下操作时，应用本规范：
- 编写/修改 Rust TUI 应用代码
- 使用 ratatui + crossterm 进行终端 UI 开发
- 使用 tokio 进行异步编程
- 使用 git2 库进行 Git 操作
- Code Review 或代码质量检查

---

## 一、Rust 通用代码规范

### 1.1 基础规范

- **Edition**：使用 Rust 2021 edition
- **格式化**：使用 `rustfmt` 默认配置，提交前执行 `cargo fmt`
- **Lint 检查**：启用 Clippy 所有 lint，提交前执行 `cargo clippy -- -W clippy::pedantic`
- **最小支持版本**：在 `Cargo.toml` 中指定 `rust-version`

```toml
[package]
edition = "2021"
rust-version = "1.75.0"

[lints.clippy]
pedantic = { level = "warn", priority = -1 }
```

### 1.2 命名规范

| 项目 | 规范 | 示例 |
|------|------|------|
| 包名 | snake_case | `git-fast` |
| 模块名 | snake_case | `git`, `ui`, `utils` |
| 结构体/枚举 | PascalCase | `AppState`, `CommitInfo` |
| 字段/变量 | snake_case | `current_branch`, `repo_path` |
| 常量 | SCREAMING_SNAKE_CASE | `MAX_LOG_LINES`, `DEFAULT_PORT` |
| 宏 | snake_case! | `println!`, `vec!` |
| 类型别名 | PascalCase | `Result<T>`, `IoResult` |
| 生命周期 | 小写字母 | `'a`, `'static` |

### 1.3 错误处理规范

- **应用层**：使用 `anyhow::{Context, Result}` 提供上下文
- **库层**：使用 `thiserror` 定义明确错误类型
- **禁止**：`unwrap()`, `expect()` (测试代码除外)
- **推荐**：`?` 操作符 + `.context()` 链式调用

```rust
// ✅ 正确：使用 anyhow + context
fn load_config(path: &Path) -> anyhow::Result<Config> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("无法读取配置文件: {}", path.display()))?;
    toml::from_str(&content)
        .with_context(|| "配置文件格式错误")
}

// ✅ 正确：库层使用 thiserror
#[derive(Debug, thiserror::Error)]
pub enum GitError {
    #[error("仓库路径无效: {0}")]
    InvalidRepoPath(PathBuf),
    #[error("分支 '{0}' 不存在")]
    BranchNotFound(String),
}
```

### 1.4 文档规范

- 所有 `pub` 项必须有 `///` 文档注释
- 模块级文档使用 `//!`
- 示例代码必须可编译（`cargo test --doc` 通过）
- 复杂逻辑添加 `//` 行内注释

```rust
/// 执行 git 命令并流式捕获输出
///
/// # 参数
/// - `repo_path`: 仓库路径
/// - `args`: git 命令参数列表
///
/// # 返回值
/// 返回 `GitOutput` 包含命令、输出行和退出码
///
/// # 示例
/// ```no_run
/// let output = exec_git("/path/to/repo", &["status", "--porcelain"]).await?;
/// ```
pub async fn exec_git(repo_path: &Path, args: &[&str]) -> Result<GitOutput> {
    // ...
}
```

### 1.5 模块组织规范

```
src/
├── main.rs          # 二进制入口，仅包含启动逻辑
├── lib.rs           # 库入口（如有），导出公共 API
├── app.rs           # 应用主状态
├── event.rs         # 事件处理
├── config.rs        # 配置管理
├── git/             # Git 相关模块
│   ├── mod.rs
│   ├── exec.rs
│   ├── status.rs
│   └── branch.rs
├── ui/              # UI 相关模块
│   ├── mod.rs
│   ├── layout.rs
│   └── ...
└── utils/           # 工具模块
    ├── mod.rs
    └── logger.rs
```

---

## 二、Ratatui TUI 开发规范

### 2.1 布局设计规范

- **禁止硬编码坐标/尺寸**，全部使用 `Constraint` 约束
- 使用 `Layout::horizontal()` / `Layout::vertical()` 进行嵌套布局
- 预留 `Block` 边框和内边距空间

```rust
// ✅ 正确：使用 Constraint 布局
let layout = Layout::default()
    .direction(Direction::Vertical)
    .constraints([
        Constraint::Length(1),  // 标题栏
        Constraint::Length(1),  // 菜单栏
        Constraint::Percentage(60), // 操作区
        Constraint::Percentage(40), // 日志区
        Constraint::Length(1),  // 状态栏
    ])
    .split(area);

// ❌ 错误：硬编码尺寸
let operation_area = Rect::new(0, 2, area.width, 30); // 禁止！
```

### 2.2 组件使用规范

- 优先使用 Ratatui 内置组件（`List`, `Table`, `Paragraph` 等）
- 有状态组件使用 `StatefulWidget` + 状态结构体
- 自定义组件实现 `Widget` 或 `StatefulWidget` trait

```rust
// ✅ 正确：使用 StatefulWidget
let mut table_state = TableState::default();
frame.render_stateful_widget(table, area, &mut table_state);

// ✅ 正确：自定义组件
pub struct BranchPanel {
    branches: Vec<BranchInfo>,
}

impl StatefulWidget for BranchPanel {
    type State = BranchPanelState;
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        // 渲染逻辑
    }
}
```

### 2.3 样式管理规范

- 使用 `Stylize` trait 链式调用设置样式
- **样式统一管理**：单独封装主题模块

```rust
// ✅ 正确：统一样式管理
// ui/theme.rs
pub mod theme {
    use ratatui::style::{Color, Style};

    pub fn highlight() -> Style {
        Style::default().bg(Color::Blue).fg(Color::White).bold()
    }
    pub fn error() -> Style {
        Style::default().fg(Color::Red).bold()
    }
}

// 使用
let style = theme::highlight();
```

### 2.4 渲染性能规范

- `terminal.draw()` 闭包中**只做渲染**，禁止阻塞 IO/大量计算
- **避免无效重绘**：只有状态变化时才触发重绘
- 不要在每次渲染时创建新组件实例，尽量复用

```rust
// ✅ 正确：后台执行耗时操作
tokio::spawn(async move {
    let result = heavy_operation().await;
    tx.send(result).unwrap();
});

// 渲染闭包中只读取状态
terminal.draw(|frame| {
    let state = app_state.lock().unwrap();
    // 仅渲染
})?;
```

### 2.5 事件处理规范

- 事件监听放到单独线程，通过通道发送事件到主线程
- 给退出事件（`Ctrl+C`, `q`）设置最高优先级
- 监听终端 resize 事件，触发布局重计算

```rust
// ✅ 正确：事件监听线程
std::thread::spawn(move || {
    loop {
        if event::poll(Duration::from_millis(100)).unwrap() {
            if let Event::Key(key) = event::read().unwrap() {
                if key.code == KeyCode::Char('q') {
                    tx.send(AppEvent::Quit).unwrap();
                    break;
                }
                tx.send(AppEvent::Key(key)).unwrap();
            }
        }
    }
});
```

### 2.6 终端恢复规范

- 使用 `crossterm::EnterAlternateScreen` / `LeaveAlternateScreen`
- 程序崩溃时也要恢复终端，使用 `Drop` trait 或 `defer` 模式

```rust
// ✅ 正确：使用 defer 确保终端恢复
fn run_app() -> anyhow::Result<()> {
    crossterm::terminal::enable_raw_mode()?;
    execute!(std::io::stdout(), EnterAlternateScreen)?;
    
    // defer 风格：确保退出时恢复
    scopeguard::defer! {
        execute!(std::io::stdout(), LeaveAlternateScreen).unwrap();
        crossterm::terminal::disable_raw_mode().unwrap();
    }

    // 主逻辑...
    Ok(())
}
```

---

## 三、Tokio 异步编程规范

### 3.1 运行时配置

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

```rust
// ✅ 正确：main 函数使用 #[tokio::main]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ...
}
```

### 3.2 异步 Git 执行规范

- 使用 `tokio::process::Command` 执行 git 命令
- 使用 `AsyncReadExt` 流式读取 stdout/stderr
- 实时追加到日志缓冲区

```rust
// ✅ 正确：流式读取 git 输出
pub async fn exec_git_stream(
    repo_path: &Path,
    args: &[&str],
    log_tx: mpsc::Sender<String>,
) -> Result<()> {
    let mut cmd = tokio::process::Command::new("git")
        .args(args)
        .current_dir(repo_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = cmd.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout).lines();

    tokio::spawn(async move {
        while let Ok(Some(line)) = reader.next_line().await {
            log_tx.send(format!("{}", line)).await.ok();
        }
    });

    let status = cmd.wait().await?;
    Ok(())
}
```

### 3.3 并发规范

- 多仓库扫描使用 `tokio::join!` 或 `futures::future::join_all`
- 使用 `tokio::sync::mpsc` 进行任务通信
- 使用 `tokio::sync::Mutex` 替代 `std::sync::Mutex`（异步上下文）

```rust
// ✅ 正确：并发扫描多个仓库
async fn scan_all_repos(repos: &[RepoConfig]) -> Vec<RepoStatus> {
    let futures = repos.iter().map(|repo| scan_repo_status(repo));
    futures::future::join_all(futures).await
}
```

---

## 四、Git2 库使用规范

### 4.1 仓库状态读取

- 使用 `git2` 读取状态，避免频繁 spawn git 进程
- 打开仓库使用 `git2::Repository::open()`

```rust
// ✅ 正确：使用 git2 读取状态
pub fn get_repo_status(repo_path: &Path) -> Result<RepoStatus> {
    let repo = git2::Repository::open(repo_path)?;
    
    let head = repo.head()?;
    let branch_name = head.shorthand().unwrap_or("unknown");
    
    let status_opts = git2::StatusOptions::new()
        .include_untracked(true);
    let statuses = repo.statuses(Some(&mut status_opts))?;
    
    Ok(RepoStatus {
        current_branch: branch_name.to_string(),
        is_clean: statuses.is_empty(),
        // ...
    })
}
```

### 4.2 分支列表获取

```rust
// ✅ 正确：获取本地分支列表
pub fn get_local_branches(repo: &git2::Repository) -> Result<Vec<String>> {
    let mut branches = Vec::new();
    for branch in repo.branches(Some(git2::BranchType::Local))? {
        let (branch, _) = branch?;
        if let Some(name) = branch.name()? {
            branches.push(name.to_string());
        }
    }
    Ok(branches)
}
```

---

## 五、性能优化规范

### 5.1 日志缓冲区

- 使用 Ring Buffer 限制 500 行
- 超出时丢弃最旧行

```rust
// ✅ 正确：Ring Buffer 实现
pub struct RingBuffer<T> {
    buf: VecDeque<T>,
    capacity: usize,
}

impl<T> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            buf: VecDeque::with_capacity(capacity),
            capacity,
        }
    }
    
    pub fn push(&mut self, item: T) {
        if self.buf.len() >= self.capacity {
            self.buf.pop_front();
        }
        self.buf.push_back(item);
    }
}
```

### 5.2 分支列表懒加载

- 只在进入分支面板时获取，不在每次渲染时重新读取

```rust
// ✅ 正确：懒加载
pub struct BranchPanelState {
    branches: Option<Vec<BranchInfo>>, // None = 未加载
}

impl BranchPanelState {
    pub fn ensure_loaded(&mut self, repo: &Repository) -> Result<()> {
        if self.branches.is_none() {
            self.branches = Some(load_branches(repo)?);
        }
        Ok(())
    }
}
```

### 5.3 Diff 懒加载

- 只在用户展开 commit 时才调用 `git show` 获取 diff

```rust
// ✅ 正确：Diff 懒加载
pub struct CommitInfo {
    pub short_hash: String,
    pub message: String,
    pub diff: OnceCell<String>, // 懒加载
}

impl CommitInfo {
    pub async fn get_diff(&self, repo_path: &Path) -> Result<&str> {
        self.diff
            .get_or_try_init(|| async {
                exec_git_capture(repo_path, &["show", &self.full_hash]).await
            })
            .await
    }
}
```

---

## 六、测试规范

### 6.1 单元测试

- 每个模块包含 `mod tests` 单元测试
- 使用 `tempfile` 创建临时仓库进行测试

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_get_repo_status() -> Result<()> {
        let temp_dir = TempDir::new()?;
        std::process::Command::new("git")
            .args(&["init"])
            .current_dir(temp_dir.path())
            .output()?;

        let status = get_repo_status(temp_dir.path())?;
        assert_eq!(status.current_branch, "main");
        Ok(())
    }
}
```

### 6.2 集成测试

- 在 `tests/` 目录下编写集成测试
- 使用 `assert_cmd` 测试 CLI 行为

---

## 七、Cargo.toml 配置规范

```toml
[package]
name = "gitfast"
version = "0.1.0"
edition = "2021"
rust-version = "1.75.0"
authors = ["Your Name <your@email.com>"]
license = "MIT OR Apache-2.0"
readme = "README.md"
repository = "https://github.com/yourusername/gitfast"

[dependencies]
ratatui = "0.29.0"
crossterm = "0.28.0"
git2 = "0.19.0"
tokio = { version = "1", features = ["full"] }
nucleo = "0.5.0"
syntect = { version = "5.2.0", default-features = false }
config = "0.13.0"
serde = { version = "1.0", features = ["derive"] }
anyhow = "1.0"
thiserror = "1.0"
tokio-stream = "0.1"
futures = "0.3"
scopeguard = "1.2"

[dev-dependencies]
tempfile = "3.10"
assert_cmd = "2.0"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

---

## 八、Git 提交规范

使用 Conventional Commits 规范：

```
<type>(<scope>): <subject>

<body>

<footer>
```

**类型**：
- `feat`: 新功能
- `fix`: 修复 bug
- `refactor`: 重构
- `perf`: 性能优化
- `docs`: 文档更新
- `test`: 测试相关
- `chore`: 构建/工具相关

**示例**：
```
feat(branch): 实现分支切换功能

- 添加分支列表展示
- 实现切换分支交互
- 添加未提交改动警告

Closes #123
```

---

## 检查清单

提交代码前，确认：

- [ ] `cargo fmt` 已执行
- [ ] `cargo clippy -- -W clippy::pedantic` 无警告
- [ ] `cargo test` 全部通过
- [ ] 所有 `pub` 项有文档注释
- [ ] 没有 `unwrap()` / `expect()` (除测试)
- [ ] 布局使用 `Constraint`，无硬编码
- [ ] 样式统一使用 `theme` 模块
- [ ] 异步代码使用 `tokio::sync::Mutex`
- [ ] Commit 信息符合 Conventional Commits

---

## 参考资源

- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Ratatui Documentation](https://docs.rs/ratatui/latest/ratatui/)
- [Tokio Tutorial](https://tokio.rs/tokio/tutorial)
- [Clippy Lints](https://doc.rust-lang.org/stable/clippy/lints.html)
- [Git2 Documentation](https://docs.rs/git2/latest/git2/)
