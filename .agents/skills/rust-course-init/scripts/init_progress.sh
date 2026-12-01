#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
STATE_FILE="$REPO_ROOT/progress/state.json"
LOG_FILE="$REPO_ROOT/progress/log.md"
MISTAKES_FILE="$REPO_ROOT/notes/mistakes.md"
LOCAL_CFG="$REPO_ROOT/.course-local.json"

LINKED_REPO=""
SET_LINKED_REPO=0
AUTO_PUSH=""
SET_AUTO_PUSH=0
START_LESSON="00"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --linked-repo)
      LINKED_REPO="${2:-}"
      SET_LINKED_REPO=1
      shift 2
      ;;
    --clear-linked-repo)
      LINKED_REPO=""
      SET_LINKED_REPO=1
      shift
      ;;
    --auto-push)
      AUTO_PUSH="${2:-true}"
      SET_AUTO_PUSH=1
      shift 2
      ;;
    --start-lesson)
      START_LESSON="${2:-00}"
      if [[ "$START_LESSON" =~ ^[0-9]+$ ]]; then
        START_LESSON="$(printf '%02d' "$((10#$START_LESSON))")"
      fi
      shift 2
      ;;
    *)
      echo "未知参数: $1" >&2
      echo "用法: $0 [--linked-repo /abs/path | --clear-linked-repo] [--auto-push true|false] [--start-lesson 00|01]" >&2
      exit 1
      ;;
  esac
done

mkdir -p "$REPO_ROOT/progress" "$REPO_ROOT/notes" "$REPO_ROOT/workspace"

if [[ "$SET_LINKED_REPO" -eq 1 && -n "$LINKED_REPO" ]]; then
  if [[ ! -d "$LINKED_REPO" ]]; then
    echo "[FAIL] 指定的本地 Rust 仓库目录不存在: $LINKED_REPO" >&2
    exit 1
  fi
  LINKED_REPO="$(cd "$LINKED_REPO" && pwd)"
  if [[ ! -f "$LINKED_REPO/Cargo.toml" ]] && ! find "$LINKED_REPO" -maxdepth 3 -name "*.rs" -print -quit 2>/dev/null | grep -q .; then
    echo "[WARN] 该目录未检测到 Cargo.toml 或 .rs 源码文件: $LINKED_REPO" >&2
  fi
fi

NOW_ISO="$(date -Iseconds)"

# 1. 初始化或保留 progress/state.json（幂等）
if [[ -f "$STATE_FILE" ]]; then
  echo "[KEEP] 检测到已有学习进度，完整保留: progress/state.json"
else
  cat > "$STATE_FILE" <<EOF
{
  "schema_version": 1,
  "initialized_at": "${NOW_ISO}",
  "updated_at": "${NOW_ISO}",
  "current_lesson": "${START_LESSON}",
  "current_stage": "not_started",
  "completed_lessons": [],
  "lessons": {
    "${START_LESSON}": {
      "stage": "not_started",
      "quiz_completed": false,
      "exercises_ac": false,
      "source_study_done": false,
      "summary_done": false
    }
  },
  "studied_source_refs": [],
  "weak_topics": []
}
EOF
  echo "[INIT] 已创建学习进度状态文件: progress/state.json (起点: Lesson ${START_LESSON})"
fi

# 2. 初始化 progress/log.md（若不存在）
if [[ ! -f "$LOG_FILE" ]]; then
  cat > "$LOG_FILE" <<EOF
# Rust 课程学习日志

| 时间 | 课程 | 阶段 | 记录 |
| :--- | :--- | :--- | :--- |
| ${NOW_ISO} | ${START_LESSON} | init | 初始化学习环境与进度档案 |
EOF
  echo "[INIT] 已创建学习日志: progress/log.md"
else
  echo "[KEEP] 保留已有学习日志: progress/log.md"
fi

# 3. 初始化 notes/mistakes.md（若不存在）
if [[ ! -f "$MISTAKES_FILE" ]]; then
  cat > "$MISTAKES_FILE" <<'EOF'
# Rust 错题与踩坑本

> 用于持续沉淀学习过程中遇到的编译器报错、借用检查器冲突、生命周期误区与地道写法对照，方便在 `rust-course-review` 中间隔复习。

---
EOF
  echo "[INIT] 已创建错题本: notes/mistakes.md"
else
  echo "[KEEP] 保留已有错题本: notes/mistakes.md"
fi

# 4. 写入或更新本机私有配置 .course-local.json（已 gitignore）
python3 - "$LOCAL_CFG" "$SET_LINKED_REPO" "$LINKED_REPO" "$SET_AUTO_PUSH" "$AUTO_PUSH" "$NOW_ISO" <<'PY'
import json, os, sys

cfg_path, set_repo, repo_path, set_push, push_val, now_iso = sys.argv[1:7]
data = {
    "linked_repo": {"enabled": False, "path": "", "name": ""},
    "git": {"auto_push": True},
    "updated_at": now_iso,
}
if os.path.exists(cfg_path):
    try:
        with open(cfg_path, "r", encoding="utf-8") as f:
            existing = json.load(f)
        if isinstance(existing, dict):
            data.update(existing)
    except Exception:
        pass

if set_repo == "1":
    if repo_path:
        data["linked_repo"] = {
            "enabled": True,
            "path": repo_path,
            "name": os.path.basename(repo_path.rstrip("/")),
        }
    else:
        data["linked_repo"] = {"enabled": False, "path": "", "name": ""}

if set_push == "1":
    data.setdefault("git", {})["auto_push"] = push_val.lower() in ("true", "1", "yes", "on")

data["updated_at"] = now_iso
with open(cfg_path, "w", encoding="utf-8") as f:
    json.dump(data, f, ensure_ascii=False, indent=2)
    f.write("\n")

print(f"[CFG]  已更新本机私有配置: {os.path.basename(cfg_path)}")
print(f"       linked_repo: {data['linked_repo'].get('path') or '(未关联)'}")
print(f"       auto_push:   {data['git'].get('auto_push', True)}")
PY

echo ""
echo "=== 当前学习状态摘要 ==="
python3 - "$STATE_FILE" <<'PY'
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    s = json.load(f)
print(f"当前课程: Lesson {s.get('current_lesson')} | 当前阶段: {s.get('current_stage')}")
print(f"已完成课程数: {len(s.get('completed_lessons', []))}")
PY
