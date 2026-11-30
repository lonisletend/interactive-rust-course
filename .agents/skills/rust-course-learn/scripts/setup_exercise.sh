#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "用法: $0 <lesson_id> [--force]" >&2
  exit 1
fi

LESSON_ID="$1"
FORCE=0
if [[ "${2:-}" == "--force" ]]; then
  FORCE=1
fi

REPO_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
SYLLABUS="$REPO_ROOT/curriculum/syllabus.json"

LESSON_INFO="$(python3 - "$SYLLABUS" "$LESSON_ID" <<'PY'
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    data = json.load(f)
target = sys.argv[2].zfill(2) if sys.argv[2].isdigit() else sys.argv[2]
for l in data["lessons"]:
    if l["id"] == target or l["slug"] == sys.argv[2]:
        print(f"{l['slug']}|{l['status']}")
        sys.exit(0)
sys.exit(1)
PY
)" || {
  echo "[FAIL] 在 curriculum/syllabus.json 中未找到课程: $LESSON_ID" >&2
  exit 1
}

SLUG="${LESSON_INFO%|*}"
STATUS="${LESSON_INFO#*|}"

if [[ "$STATUS" != "ready" ]]; then
  echo "[FAIL] 课程 $SLUG 当前状态为 '$STATUS'，尚未发布练习内容。" >&2
  exit 1
fi

SRC_DIR="$REPO_ROOT/curriculum/$SLUG/exercises"
DST_DIR="$REPO_ROOT/workspace/$SLUG"

if [[ ! -d "$SRC_DIR" ]]; then
  echo "[FAIL] 课程练习模板不存在: $SRC_DIR" >&2
  exit 1
fi

if [[ -d "$DST_DIR" ]]; then
  if [[ "$FORCE" -eq 1 ]]; then
    echo "[RESET] --force 已指定，重置工作区: workspace/$SLUG"
    rm -rf "$DST_DIR"
  else
    echo "[KEEP] 工作区已存在，保留当前作答: workspace/$SLUG"
    exit 0
  fi
fi

mkdir -p "$REPO_ROOT/workspace"
cp -R "$SRC_DIR" "$DST_DIR"
rm -rf "$DST_DIR/target"
echo "[OK]   已初始化练习工作区: workspace/$SLUG"
