# Interactive Rust Course（基于 Agent Skill 的交互式 Rust 实战课程）

面向**已有其他编程语言经验**（C++ / Go / Java / Python / TypeScript 等）的开发者，基于 **Rust 2024 Edition** 与通用 **Agent Skill（`SKILL.md`）** 规范构建的交互式 Rust 学习仓库。

你可以直接 **Fork** 本仓库，在支持 Agent Skills 的 AI 编程助手（Antigravity、Codex、Claude Code、Cursor 等）中打开，像跟着一位严格且耐心的工程师导师一样，循序渐进掌握 Rust 核心语言特性与并发编程。

---

## 核心特色

- **静态课程 + 动态导师分离**：`curriculum/` 为结构化的固定讲义、可运行正/反例、单元测试练习与概念题库；`.agents/skills/` 负责状态机驱动、苏格拉底式引导与自动验题。
- **不替你写作业的教学边界**：练习阶段 Skill 严格禁止直接代写答案，采用 **4 级渐进提示**（先教你看懂 `rustc` 报错，再给方向提示），AC 后自动运行 `clippy` 并支持对比地道参考实现。
- **可选关联本地真实 Rust 项目**：初始化时可绑定任意一个本地 Rust 仓库（严格只读），每节课完成后 Skill 会结合当课知识点，从真实代码中挑选片段做“黑盒降噪”源码精读。
- **精细断点续学与自动进度存档**：双层状态记录（`progress/state.json` + `progress/log.md` + `notes/` 错题本），每个子阶段自动 `git commit`（并支持容错 `git push`），随时退出下次无缝衔接。
- **Fork 零冲突设计**：静态教材区（`curriculum/`）与学习者可变区（`workspace/`、`progress/`、`notes/`）完全隔离，本机私有配置（`.course-local.json`）自动被 `.gitignore` 忽略。

---

## 快速开始（Fork 即用）

1. **Fork 并克隆本仓库**到你的本地：
   ```bash
   git clone <你的 Fork 仓库地址>
   cd interactive-rust-course
   ```
2. **用支持 Agent Skill 的 AI 工具打开项目目录**（确保工具可加载 `.agents/skills/`）。
3. **初始化学习环境**，对 Agent 说：
   > “初始化 Rust 课程”
   - Agent 会调用 `rust-course-init`：检查本地 Rust 2024 工具链（`rustc >= 1.85`、`cargo`、`clippy`、`rustfmt`、C 链接器），缺失时按系统与网络环境引导安装；可选绑定一个本地真实 Rust 项目用于源码精读；并初始化或恢复你的学习进度。
4. **开始/继续学习**，对 Agent 说：
   > “开始学习 Rust 课程” 或 “继续上次的 Rust 课程”
   - Agent 会调用 `rust-course-learn`，按 `阅读讲义 → 概念快检与答疑 → 编码练习与 AC 验证 → 真实源码精读 → 总结存档` 的完整闭环推进。
5. **查看进度或复习**，对 Agent 说：
   > “查看 Rust 学习进度” 或 “复习 Rust 错题本”
   - Agent 会调用 `rust-course-review`。

---

## 课程体系（5 阶段 · 25 课全部就绪）

> 全套 **5 阶段 25 课（00–24）** 已全部交付并通过自动化测试与严格 `clippy -D warnings` 校验（完整元数据见 [syllabus.json](curriculum/syllabus.json)）。第 00 课为独立前置 **Rust 基础语法速通**，已有 Rust 基础的开发者可在初始化时直接从第 01 课开始。

| 阶段 | 课程范围 | 核心主题 | 状态 |
| :--- | :--- | :--- | :--- |
| **阶段一** | 00 – 06 | **基础语法速通**、工具链与表达式思维、所有权与移动、借用与切片、结构体与组合、枚举与模式匹配、**实战 1：Mini-Grep** | 已就绪 |
| **阶段二** | 07 – 12 | 集合与字符串、工业级错误处理、泛型与 Trait、生命周期深潜、闭包与迭代器、测试与工程化 | 已就绪 |
| **阶段三** | 13 – 16 | 智能指针与内部可变性、多线程与 `Send`/`Sync`、锁/通道/原子操作、**实战 2：并发内存 KV 引擎** | 已就绪 |
| **阶段四** | 17 – 20 | 异步原理与 Future/Pin、Tokio 运行时编排、异步通道与网络、**实战 3：异步并发代理服务** | 已就绪 |
| **阶段五** | 21 – 24 | 声明宏、过程宏与主流生态、Unsafe 与 FFI 边界、内存布局与性能调优 | 已就绪 |

---

## 目录结构

```text
interactive-rust-course/
├── AGENTS.md                       # 通用 Agent 规则与入口说明
├── .agents/skills/                 # 通用 Agent Skills
│   ├── rust-course-init/           # 初始化环境、绑定仓库、恢复进度
│   ├── rust-course-learn/          # 交互式课程状态机与练习/源码/存档脚本
│   └── rust-course-review/         # 进度看板、错题本与间隔复习
├── curriculum/                     # 【只读】静态课程原版资料（讲义/示例/练习/参考答案/测验/源码模式）
├── workspace/                      # 【学习者】做题工作区（按课从 curriculum 拷贝）
├── progress/                       # 【学习者】state.json 状态机与 log.md 日志
├── notes/                          # 【学习者】单课复盘总结与 mistakes.md 错题本
├── scripts/verify_curriculum.sh    # 维护者全量校验脚本（编译与测试所有 examples 和 solutions）
└── .course-local.json              # 【本机私有，不提交】关联项目路径、push 开关等
```

---

## 维护者与贡献者验证

运行以下脚本，可一次性校验当前所有已就绪课程的 `examples/` 与 `solutions/` 均能通过 `cargo test` 与 `cargo clippy`：

```bash
./scripts/verify_curriculum.sh
```
