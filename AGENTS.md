# AGENTS.md — Interactive Rust Course

本仓库是一个基于通用 Agent Skill 规范的交互式 Rust（2024 Edition）课程项目。

## Skills 入口

项目内提供 3 个位于 `.agents/skills/` 下的标准 Skill，请根据学习者意图加载并严格遵循对应 `SKILL.md`：

1. **`rust-course-init`** (`.agents/skills/rust-course-init/SKILL.md`)
   - 触发：初始化学习环境、检查/安装 Rust 工具链、关联或更换本地参考 Rust 仓库、检测或恢复已有进度。
2. **`rust-course-learn`** (`.agents/skills/rust-course-learn/SKILL.md`)
   - 触发：开始/继续课程学习、提问答疑、验证练习 AC、进入真实项目源码学习、生成本课总结并提交进度。
3. **`rust-course-review`** (`.agents/skills/rust-course-review/SKILL.md`)
   - 触发：查看学习进度看板、复习过往章节、回顾 `notes/mistakes.md` 错题本、重置某课练习。

## 全局不变量（严禁违反）

1. **`curriculum/` 严格只读**：在学习辅导过程中，绝对不要修改 `curriculum/` 下的任何讲义、练习模板、测试或参考答案；所有学习者作答必须发生在 `workspace/` 下。
2. **关联的本地 Rust 仓库严格只读**：`.course-local.json` 中 `linked_repo.path` 指向外部真实项目时，只能读取与检索代码，严禁做任何写入、格式化或 git 操作。
3. **教学边界（防代写/防剧透）**：练习阶段严禁直接修改 `workspace/` 下学习者的解题代码或主动粘贴 `solutions/` 中的参考答案（除非学习者已完成 AC 请求对比，或明确声明放弃并请求查看参考答案）。
4. **私有配置不入库**：本机绝对路径与个人推送配置必须放在 `.course-local.json`（已被 `.gitignore` 忽略），切勿写入 `progress/state.json` 或提交到 Git。
5. **进度可随时续接**：每完成一个学习阶段，务必更新 `progress/state.json` 并调用 `.agents/skills/rust-course-learn/scripts/checkpoint.sh` 记录日志与提交。
