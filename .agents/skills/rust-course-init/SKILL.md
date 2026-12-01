---
name: rust-course-init
description: 初始化或恢复交互式 Rust 课程学习环境：检查并引导安装 Rust 2024 工具链与链接器，初始化或无损续接学习进度，配置可选的本地真实 Rust 项目仓库（只读）与 Git 推送偏好。
---

# Rust 课程初始化（`rust-course-init`）

当用户说“初始化 Rust 课程”、“检查 Rust 环境”、“关联本地 Rust 项目”或首次进入本仓库准备学习时，严格按以下步骤执行。

## 核心原则

- **绝不覆盖已有进度**：如果 `progress/state.json` 已存在，必须保留原有进度并向用户汇报当前状态，仅补齐环境或更新 `.course-local.json`。
- **隐私与隔离**：本地关联项目路径、自动推送开关、国内镜像偏好只写入被 `.gitignore` 忽略的 `.course-local.json`，**绝对不要**写入 `progress/state.json` 或提交到 Git。
- **只读边界**：关联的外部 Rust 仓库仅用于后续源码精读，严禁对其进行任何修改。

## 执行步骤

### 1. 运行环境与仓库状态检测

先运行内置检测脚本：

```bash
bash .agents/skills/rust-course-init/scripts/check_env.sh
```

根据脚本输出，逐项检查并处理问题：

- **Rust 未安装或版本低于 `1.85.0`（不支持 Rust 2024 Edition）**：
  - 按当前操作系统给出明确安装/升级指令（Linux/macOS 使用 `rustup`）。
  - 如果用户在国内网络环境，主动提供 `rsproxy.cn` / 中科大镜像环境变量：
    ```bash
    export RUSTUP_DIST_SERVER="https://rsproxy.cn"
    export RUSTUP_UPDATE_ROOT="https://rsproxy.cn/rustup"
    curl --proto '=https' --tlsv1.2 -sSf https://rsproxy.cn/rustup-init.sh | sh
    ```
  - 已安装旧版本时引导运行 `rustup update stable`。
- **缺少 `clippy` 或 `rustfmt`**：引导执行 `rustup component add clippy rustfmt`。
- **C 链接器缺失（最小编译验证失败）**：
  - Linux (Debian/Ubuntu): `sudo apt-get install build-essential`
  - Linux (Fedora/RHEL): `sudo dnf groupinstall "Development Tools"` 或 `sudo dnf install gcc`
  - macOS: `xcode-select --install`
- **直到最小 Rust 2024 编译运行验证通过**，再进入下一步。

### 2. 询问可选配置（仅在首次初始化或用户要求修改时）

向用户简洁确认三项配置：
1. **起点课程**：默认从 **第 00 课（Rust 基础语法速通）** 开始；如果用户已熟悉 Rust 基础语法，可选择直接从 **第 01 课** 开始（`--start-lesson 01`）。
2. **是否关联本地真实 Rust 项目仓库（可选）**：如果有，请提供本地绝对路径（必须包含 `Cargo.toml` 或 `.rs` 源码；也可以留空跳过，随时可重新运行 init 绑定）。
3. **Git 自动推送偏好**：每次完成学习阶段检查点时，除了自动本地 `git commit`，是否尝试自动 `git push`？（默认开启，若无写入权限或离线会自动降级为仅本地提交，不会阻塞学习）。

> 注意：如果检测到 `git remote` 指向原始上游仓库且用户尚未 Fork，友善提醒建议先 Fork 到自己账号下并配置 `origin`，以便跨设备推送学习进度。

### 3. 初始化进度与本机配置

调用初始化脚本（幂等操作，已有进度不会被覆盖）：

```bash
bash .agents/skills/rust-course-init/scripts/init_progress.sh \
  --start-lesson 00 \
  --auto-push true \
  [--linked-repo "/path/to/local/rust-project"]
```

### 4. 提交初始化记录并给出下一步指引

- 如果是**全新初始化**：调用 checkpoint 脚本提交初始 `progress/` 与 `notes/` 文件（`<start_id>` 默认为 `00`）：
  ```bash
  bash .agents/skills/rust-course-learn/scripts/checkpoint.sh \
    --lesson "<start_id>" \
    --stage "not_started" \
    --message "初始化学习环境与进度档案"
  ```
- 如果是**恢复已有进度**：清晰展示当前已学课程、停留在哪个阶段（`reading` / `quiz_and_qa` / `exercising` / `source_study` / `summary`），以及关联项目状态。
- 最后明确告知用户：可以直接说 **“开始学习 Rust 课程”** 或 **“继续上次的 Rust 课程”** 进入 `rust-course-learn`。
