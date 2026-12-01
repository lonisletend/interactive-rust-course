---
name: rust-course-review
description: 查看交互式 Rust 课程进度看板、按错题本与薄弱点发起间隔复习测验，或安全重置某节课的练习重新刷题。
---

# Rust 课程进度看板与复习（`rust-course-review`）

当用户说“查看 Rust 学习进度”、“复习错题本”、“抽查我之前学过的内容”或“重做第 X 课练习”时，使用本 Skill。

## 能力一：学习进度看板

1. 读取 `progress/state.json`、`curriculum/syllabus.json` 与 `.course-local.json`（若存在）。
2. 以清晰的 Markdown 表格展示：
   - 总体完成率（`已完成 / 已发布` 与 `已完成 / 总课数`，总课数以 `curriculum/syllabus.json` 为准，当前共 25 课：00–24）
   - 当前所在课程与阶段断点
   - 各阶段状态（已完成 / 进行中 / 未开始 / 规划中）
   - 关联本地参考仓库状态与累计源码精读片段数
   - 当前标记的薄弱知识点（`weak_topics`）

## 能力二：错题本与间隔复习

1. 读取 `notes/mistakes.md` 与已完成课程的 `curriculum/<slug>/quiz.md`、`notes/lesson-*.md`。
2. 根据 `weak_topics` 与错题本中“待复习”的条目，出 **3 道针对性变形辨析题**（不要照搬原题），引导用户口述原理与修复方式。
3. 复习完成后，更新 `notes/mistakes.md` 中已掌握条目的状态（如改为“已掌握”），并通过 `checkpoint.sh` 记录复习日志与提交。

## 能力三：重置某课练习重刷

1. 若用户明确要求重做第 X 课练习，先确认会清空 `workspace/<slug>/` 中该课现有作答（不影响 `notes/` 和已完成的课程记录）。
2. 确认后运行：
   ```bash
   bash .agents/skills/rust-course-learn/scripts/setup_exercise.sh "<id>" --force
   ```
3. 告知用户已恢复干净模板，可重新编码并用 `verify_exercise.sh` 验证。
