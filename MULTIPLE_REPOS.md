# gitfast 多仓库配置指南

本文档详细说明如何在 gitfast 中配置多个 repository。

---

## 一、当前配置系统概述

### 1.1 配置文件位置

gitfast 使用跨平台配置目录，自动管理：

| 平台 | 配置文件路径 |
|------|-------------|
| macOS | `~/Library/Application Support/gitfast/config.toml` |
| Linux | `~/.config/gitfast/config.toml` |
| Windows | `%APPDATA%\gitfast\config.toml` |

可以通过代码查看：[config.rs](file:///Users/jesse/code/myTools/gitfast/src/config.rs#L65-L70)

### 1.2 当前配置文件格式

当前版本使用简单的 TOML 格式，示例：

```toml
repositories = [
    "/path/to/repo1",
    "/path/to/repo2",
    "/path/to/repo3"
]
last_repository = "/path/to/repo1"
```

**字段说明：
- `repositories`：字符串数组，存储所有已添加仓库的绝对路径
- `last_repository`：字符串，记录最后一次使用的仓库路径

---

## 二、配置方法

### 2.1 通过 TUI 界面配置（推荐）

这是最简单和推荐的配置方式：

1. **启动 gitfast**
   ```bash
   gitfast
   ```

2. **进入多仓库管理界面**
   按 `5` 键进入仓库列表

3. **添加仓库**
   - 按 `a` 键
   - 输入仓库的**绝对路径**
   - 按 `Enter` 确认

4. **删除仓库**
   - 使用 `j/k` 或方向键选择仓库
   - 按 `d` 键删除选中的仓库
   - 确认删除操作

5. **切换仓库**
   - 选择目标仓库
   - 按 `Enter` 切换

界面操作参考：[multi_repo.rs](file:///Users/jesse/code/myTools/gitfast/src/ui/multi_repo.rs)

### 2.2 直接编辑配置文件

你也可以直接编辑配置文件：

**步骤：
1. 找到配置文件位置（见 1.1 节）
2. 使用文本编辑器打开
3. 按照 TOML 格式编辑 `repositories` 数组
3. 保存文件
4. 重启 gitfast

**注意事项：**
- 确保路径是绝对路径
- 路径格式要符合操作系统规范
- 确保路径指向有效的 Git 仓库
- JSON 格式错误会导致配置加载失败

### 2.3 配置示例

**macOS/Linux 示例：
```toml
repositories = [
    "/Users/jesse/code/myTools/gitfast",
    "/Users/jesse/code/project1",
    "/Users/jesse/code/project2"
]
last_repository = "/Users/jesse/code/myTools/gitfast"
```

**Windows 示例：**
```toml
repositories = [
    "C:\\Users\\jesse\\code\\myTools\\gitfast",
    "C:\\Users\\jesse\\code\\project1",
    "C:\\Users\\jesse\\code\\project2"
]
last_repository = "C:\\Users\\jesse\\code\\myTools\\gitfast"
```

---

## 三、配置生效条件

### 3.1 仓库有效性检查

gitfast 会对每个仓库路径进行有效性检查：

- 路径必须指向一个有效的 Git 仓库（包含 `.git` 目录
- 路径必须存在且可读
- 检查逻辑：[config.rs](file:///Users/jesse/code/myTools/gitfast/src/config.rs#L72-L75)

### 3.2 配置加载流程

1. **启动时**：
   - 加载配置文件
   - 验证所有仓库路径
   - 过滤掉无效的仓库
   - 显示有效仓库列表

2. **运行时**：
   - 添加/删除仓库时立即保存配置
   - 切换仓库时更新 `last_repository`

### 3.3 冲突解决机制

当前版本的冲突解决：

1. **重复路径**：自动去重，只保留一个
2. **无效路径**：启动时自动过滤
3. **路径格式错误**：使用默认配置（空列表）

---

## 四、验证配置

### 4.1 验证方法

1. **通过 TUI 验证：
   - 启动 gitfast
   - 按 `5` 进入仓库列表
   - 查看仓库列表是否正确显示

2. **通过配置文件验证**：
   ```bash
   # macOS/Linux
   cat ~/.config/gitfast/config.toml
   # 或
   cat ~/Library/Application\ Support/gitfast/config.toml
   ```

3. **检查仓库状态**：
   - 在仓库列表中，每个仓库会显示：
   - 仓库名称
   - 当前分支
   - 状态（Clean/Dirty）
   - 领先/落后提交数

状态显示：[status.rs](file:///Users/jesse/code/myTools/gitfast/src/git/status.rs)

### 4.2 常见问题排查

| 问题 | 可能原因 | 解决方案 |
|------|---------|----------|
| 仓库不显示 | 路径无效 | 检查路径是否正确，是否为有效 Git 仓库 |
| 配置不保存 | 权限问题 | 检查配置目录权限 |
| 切换失败 | 仓库已删除 | 重新添加仓库 |

---

## 五、支持的仓库类型和数量限制

### 5.1 支持的仓库类型

- **本地 Git 仓库**（仅支持本地仓库路径
- **不支持远程仓库 URL**（当前版本）
- **不支持裸仓库**（需要工作目录）

### 5.2 数量限制

当前版本**没有硬性数量限制，但建议：

- 推荐数量：≤ 50 个以内
- 性能考虑：
  - 启动时会扫描所有仓库
  - 仓库过多可能影响启动速度
  - 刷新时会重新加载所有仓库状态

---

## 六、未来改进建议

### 6.1 当前限制

1. **仅支持路径**，不支持：
   - 远程仓库 URL
   - 认证信息
   - 仓库别名
   - 分组/分类
   - 自动拉取/推送

2. **配置功能简单**，仅存储路径列表

### 6.2 可能的增强方向

如需增强功能，可以考虑：

```toml
# 未来可能的配置格式
[[repositories]]
path = "/path/to/repo1"
name = "My Project"
alias = "proj1"
group = "work"
auto_fetch = true

[[repositories]]
path = "/path/to/repo2"
name = "Another Project"
alias = "proj2"
group = "personal"
```

---

## 七、快速参考

### 键盘快捷键

| 按键 | 功能 |
|------|------|
| `5` | 进入多仓库管理 |
| `a` | 添加仓库 |
| `d` | 删除仓库 |
| `Enter` | 切换仓库 |
| `j/k` 或 ↑↓ | 导航 |
| `r` | 刷新 |
| `Esc` | 返回分支面板 |

### 配置文件字段

| 字段 | 类型 | 说明 |
|------|------|
| `repositories` | 数组 | 仓库路径列表 |
| `last_repository` | 字符串 | 最后使用的仓库 |

---

## 八、示例工作流

### 典型使用场景

1. **首次使用**：
   ```bash
   cd /path/to/your/repo
   gitfast
   # 程序会自动将当前目录添加到配置
   ```

2. **添加更多仓库**：
   - 按 `5` 进入仓库管理
   - 按 `a` 添加其他仓库路径

3. **在仓库间切换**：
   - 按 `5` 查看所有仓库
   - 选择并按 `Enter` 切换

4. **日常使用**：
   - 下次启动时会自动打开上次使用的仓库

---

## 九、故障排除

### 问题 1: 配置文件丢失或损坏

**症状**：启动时所有仓库消失

**解决**：
1. 检查配置文件是否存在
2. 如损坏则删除，程序会创建新的空配置
3. 重新添加仓库

### 问题 2: 仓库显示为无效

**症状**：添加的仓库不在列表中

**解决**：
- 确认路径是绝对路径
- 确认路径包含 `.git` 目录
- 检查路径权限

### 问题 3: 无法保存配置

**症状**：添加的仓库重启后消失

**解决**：
- 检查配置目录权限
- 确认磁盘空间充足
