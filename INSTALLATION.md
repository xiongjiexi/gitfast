# gitfast 安装与配置指南

本文档详细说明如何配置 gitfast，使其可以在系统任何目录下通过命令行直接执行，并且确保在 Windows 操作系统环境中能够正常运行。

---

## 一、macOS/Linux 配置步骤

### 1.1 编译程序

确保已经编译好 release 版本：

```bash
cargo build --release
```

编译完成后，可执行文件位于 `target/release/gitfast`。

### 1.2 安装到系统路径

#### 方法一：使用 cargo install（推荐）

```bash
cargo install --path .
```

这会将 gitfast 安装到 `~/.cargo/bin/gitfast`。

#### 方法二：手动复制到系统目录

```bash
# 复制到 /usr/local/bin
sudo cp target/release/gitfast /usr/local/bin/
sudo chmod +x /usr/local/bin/gitfast
```

#### 方法三：添加项目路径到 PATH

将以下内容添加到你的 shell 配置文件（~/.zshrc 或 ~/.bashrc）：

```bash
export PATH="$PATH:/Users/jesse/code/myTools/gitfast/target/release"
```

然后重新加载配置：

```bash
source ~/.zshrc  # 或 source ~/.bashrc
```

### 1.3 验证安装

在任意目录下运行：

```bash
gitfast --help
# 或者直接运行
gitfast
```

---

## 二、Windows 配置步骤

### 2.1 编译程序

在 Windows 上使用 Rust 编译：

```powershell
cargo build --release
```

编译完成后，可执行文件位于 `target\release\gitfast.exe`。

### 2.2 安装到系统路径

#### 方法一：使用 cargo install（推荐）

```powershell
cargo install --path .
```

这会将 gitfast 安装到 `%USERPROFILE%\.cargo\bin\gitfast.exe`。

#### 方法二：手动设置环境变量

1. 创建一个目录，例如 `C:\Program Files\gitfast`
2. 将 `target\release\gitfast.exe` 复制到该目录
3. 添加到系统 PATH：

   **通过系统设置：**
   - 右键点击"此电脑" → "属性" → "高级系统设置"
   - 点击"环境变量"
   - 在"系统变量"中找到 `Path`，点击"编辑"
   - 点击"新建"，添加 `C:\Program Files\gitfast`
   - 点击"确定"保存

   **通过 PowerShell（临时）：**
   ```powershell
   $env:Path += ";C:\Program Files\gitfast"
   ```

   **通过 PowerShell（永久，当前用户）：**
   ```powershell
   [Environment]::SetEnvironmentVariable("Path", $env:Path + ";C:\Program Files\gitfast", "User")
   ```

### 2.3 验证安装

打开新的 PowerShell 或 CMD 窗口，在任意目录下运行：

```powershell
gitfast
```

---

## 三、跨平台兼容性处理

### 3.1 当前代码的跨平台支持

该项目已具备良好的跨平台基础：

1. **路径处理**：使用 `std::path::Path` 和 `PathBuf` 自动处理不同操作系统的路径分隔符
2. **配置目录**：使用 `dirs` 库自动获取各平台的配置目录
3. **终端库**：`crossterm` 和 `ratatui` 均支持 Windows、macOS 和 Linux

### 3.2 Windows 特定注意事项

#### 终端编码问题

在 Windows 上，建议使用 UTF-8 编码：

```powershell
# 设置控制台代码页为 UTF-8
chcp 65001
```

可以在 PowerShell 配置文件（`$PROFILE`）中添加：

```powershell
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
```

#### Git 安装

确保 Windows 上已安装 Git 并添加到 PATH：

- 下载地址：https://git-scm.com/download/win
- 安装时选择 "Git from the command line and also from 3rd-party software"

### 3.3 程序运行说明

gitfast 的工作逻辑：
1. 启动时首先检查配置文件中的最后使用仓库
2. 如果无效，则使用当前工作目录
3. 如果当前目录不是 Git 仓库，可以通过界面（按 5）添加其他仓库

---

## 四、使用示例

### 在任意 Git 仓库中使用

```bash
cd /path/to/your/repo
gitfast
```

### 管理多个仓库

1. 启动 gitfast
2. 按 `5` 进入多仓库管理界面
3. 按 `a` 添加新的 Git 仓库路径
4. 使用方向键或 `j/k` 选择仓库，按 `Enter` 切换

---

## 五、卸载

### macOS/Linux

```bash
# 如果使用 cargo install
cargo uninstall gitfast

# 如果手动安装
sudo rm /usr/local/bin/gitfast
```

### Windows

```powershell
# 如果使用 cargo install
cargo uninstall gitfast

# 如果手动安装，删除程序文件并从 PATH 中移除对应目录
```

---

## 六、故障排除

### 问题：命令找不到

**解决方案**：确认可执行文件所在目录已添加到 PATH 环境变量，重新打开终端窗口。

### 问题：Windows 上终端显示乱码

**解决方案**：设置控制台编码为 UTF-8（见 3.2 节）。

### 问题：Git 命令执行失败

**解决方案**：确保 Git 已正确安装并添加到系统 PATH。

---

## 七、快速开始（TL;DR）

### macOS/Linux

```bash
cd /path/to/gitfast
cargo build --release
cargo install --path .
# 然后在任意目录运行
gitfast
```

### Windows

```powershell
cd \path\to\gitfast
cargo build --release
cargo install --path .
# 然后在任意目录运行
gitfast
```
