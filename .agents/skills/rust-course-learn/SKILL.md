---
name: rust-course-learn
description: 交互式引导学习 Rust 2024 课程。按断点状态机推进每节课的自学讲义、概念快检与答疑、编码练习与 AC/Clippy 验证、真实项目源码精读、课程总结与自动 Git 进度存档。
---

# Rust 交互式课程学习（`rust-course-learn`）

当用户说“开始学习 Rust 课程”、“继续上次的课程”、“帮我验证练习”或推进课程环节时，严格遵循本 Skill 流程与 [references/teaching-rules.md](references/teaching-rules.md)。

## 0. 启动前检查（每次进入必做）

1. 读取 `progress/state.json`、`curriculum/syllabus.json`，以及本机私有配置 `.course-local.json`（若存在）。
2. 如果 `progress/state.json` 不存在，提示用户先运行初始化（`rust-course-init`），不要跳过初始化。
3. 在 `curriculum/syllabus.json` 中定位 `current_lesson` 对应的课程目录与状态：
   - 若该课 `status` 为 `"planned"`，如实告知用户目前已完成所有已发布课程，并建议进入 `rust-course-review` 复习或等待后续 Milestone 发布。
4. 向用户简要汇报**当前断点**（第几课、标题、停留在哪个阶段），立即从断点无缝继续，不要重复已完成阶段。

---

## 1. 阶段一：`reading`（讲义与示例自学）

- 指引用户阅读本课讲义 `curriculum/<slug>/README.md`，并用 `cargo run` 体验 `curriculum/<slug>/examples/` 中的正例与反例（说明反例为什么故意编不过）。
- 给出本课预计耗时与 2~3 个核心关注点，**不要一次性把整篇讲义全文复述一遍**，把主动权交给用户自学。
- 更新阶段并存档：
  ```bash
  bash .agents/skills/rust-course-learn/scripts/checkpoint.sh \
    --lesson "<id>" --stage "reading" --message "开始自学本课讲义与示例"
  ```
- 当用户表示“看完了 / 准备好了”，进入下一阶段 `quiz_and_qa`。

---

## 2. 阶段二：`quiz_and_qa`（概念快检 + 交互式答疑）

1. **轻量概念快检（Micro-Quiz）**：
   - 读取 `curriculum/<slug>/quiz.md`（**严禁直接剧透参考解析**）。
   - 一次抛出 2~3 道辨析题，请用户给出判断和简短理由。
   - 结合用户回答逐题剖析，把暴露出的误区记录到 `notes/mistakes.md`（如有明显认知偏差）。
2. **开放式交互答疑**：
   - 邀请用户提出自学讲义与示例中的任何疑问，耐心结合跨语言类比（C++/Go/Java/Python/TS）与 Rust 编译器视角解答。
   - 若用户问题非常有价值，记入待总结要点。
3. 当用户确认“没有疑问，准备做练习”时，执行检查点存档（标记 `quiz_completed=true`）：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/checkpoint.sh \
     --lesson "<id>" --stage "quiz_and_qa" --flag "quiz_completed=true" \
     --message "完成概念快检与交互答疑"
   ```
   然后进入 `exercising`。

---

## 3. 阶段三：`exercising`（编码练习与自动化 AC 验证）

1. **准备工作区**（幂等，若已有作答不会覆盖）：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/setup_exercise.sh "<id>"
   ```
2. 告知用户练习所在路径 `workspace/<slug>/`，列出本课需要完成的任务清单与运行方式，请用户自行编辑代码。
3. **严格遵守教学边界**（详见 [references/teaching-rules.md](references/teaching-rules.md)）：
   - **禁止直接修改 `workspace/<slug>/` 中用户的解题代码**。
   - 用户遇到编译报错或测试失败时，按 **4 级渐进提示法**引导，先教读 `rustc` 报错，绝不直接贴 `solutions/`。
4. **运行自动化验证**：用户说“写好了 / 帮我验证”时运行：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/verify_exercise.sh "<id>"
   ```
   - 若测试未全通过：结合错误输出进行启发式引导，循环直到 **全部测试 AC**。
   - 若测试全部 AC：
     - 展示 `cargo clippy` 提示，引导写出更地道的 Rust。
     - 可选对比 `curriculum/<slug>/solutions/` 中的参考实现，点评设计差异。
     - 若做题过程中踩了典型的 borrow checker / 类型系统坑，补充一条精炼记录到 `notes/mistakes.md`。
5. 全部 AC 后执行检查点存档（标记 `exercises_ac=true`）：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/checkpoint.sh \
     --lesson "<id>" --stage "exercising" --flag "exercises_ac=true" \
     --message "完成本课全部练习并 AC"
   ```
   然后进入 `source_study`。

---

## 4. 阶段四：`source_study`（关联真实项目源码精读）

1. 检查 `.course-local.json` 中 `linked_repo.enabled` 与 `linked_repo.path`：
   - **已关联真实项目**：
     - 读取 `curriculum/<slug>/source_patterns.md` 中的推荐检索模式与解读要点。
     - 结合 `progress/state.json` 中的 `studied_source_refs`，**只读检索**（使用 `rg` 等只读命令，绝不修改外部仓库）1~2 段最贴合本课知识点、上下文干净且未曾解读过的真实代码。
     - 做**黑盒降噪源码解读**：给出文件路径与行号范围、核心代码片段、与本课知识点的对应关系、工程设计动机；对超出当前进度的语法显式标注“先当黑盒忽略，后续第 X 课会学”。
     - 引导用户提问并答疑，结束后将本次解读的 `repo_name:rel_path:line_range` 追加记录到 `state.json` 的 `studied_source_refs`。
     - 若关联仓库确实找不到匹配片段：诚实告知，自动降级为从本课 `source_patterns.md` 附带的“兜底开源/标准库赏析片段”进行讲解。
   - **未关联真实项目**：
     - 询问用户是想看一段 `source_patterns.md` 提供的标准库/开源真实代码赏析，还是跳过此环节直接进入课程总结。
2. 完成后存档（标记 `source_study_done=true`）：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/checkpoint.sh \
     --lesson "<id>" --stage "source_study" --flag "source_study_done=true" \
     [--studied-ref "<repo:rel/path.rs:L10-L45>"] \
     --message "完成真实源码精读与答疑"
   ```
   然后进入 `summary`。

---

## 5. 阶段五：`summary`（课程总结、复盘归档与推进下一课）

1. 在 `notes/lesson-<id>-<slug>.md` 生成（或更新）本课复盘笔记，包含：
   - 本课核心心智模型（3~5 条精炼结论）
   - 本次答疑中的关键问答沉淀
   - 练习踩坑与地道写法对照（同步关键错题至 `notes/mistakes.md`）
   - 源码精读收获（若有）
   - 推荐课后回看要点
2. 查 `curriculum/syllabus.json` 获取下一课 ID（若已是最后一课则保持当前 ID）。
3. 执行完课检查点存档：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/checkpoint.sh \
     --lesson "<id>" --stage "completed" --flag "summary_done=true" \
     --mark-completed --next-lesson "<next_id>" \
     --message "完成本课总结与复盘归档"
   ```
4. 向用户展示本课总结链接与下一课预告，询问是休息一下（进度已安全提交）还是继续下一课。
