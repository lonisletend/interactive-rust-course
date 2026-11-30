#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "用法: $0 <lesson_id> [--strict-clippy]" >&2
  exit 1
fi

LESSON_ID="$1"
STRICT_CLIPPY=0
if [[ "${2:-}" == "--strict-clippy" ]]; then
  STRICT_CLIPPY=1
fi

REPO_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
SYLLABUS="$REPO_ROOT/curriculum/syllabus.json"

SLUG="$(python3 - "$SYLLABUS" "$LESSON_ID" <<'PY'
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    data = json.load(f)
target = sys.argv[2].zfill(2) if sys.argv[2].isdigit() else sys.argv[2]
for l in data["lessons"]:
    if l["id"] == target or l["slug"] == sys.argv[2]:
        print(l["slug"])
        sys.exit(0)
sys.exit(1)
PY
)" || {
  echo "[FAIL] 未找到课程: $LESSON_ID" >&2
  exit 1
}

MANIFEST="$REPO_ROOT/workspace/$SLUG/Cargo.toml"
if [[ ! -f "$MANIFEST" ]]; then
  echo "[FAIL] 练习工作区未初始化，请先运行 setup_exercise.sh $LESSON_ID" >&2
  exit 1
fi

echo "=== 1. 运行单元测试: workspace/$SLUG ==="
if cargo test --manifest-path "$MANIFEST"; then
  echo ""
  echo "[AC]   全部单元测试通过！"
else
  echo ""
  echo "[FAIL] 单元测试未通过或编译失败，请根据上方报错继续修复。"
  exit 1
fi

echo ""
echo "=== 2. 运行 Clippy 地道写法检查 ==="
if command -v cargo >/dev/null 2>&1 && cargo clippy --version >/dev/null 2>&1; then
  if [[ "$STRICT_CLIPPY" -eq 1 ]]; then
    cargo clippy --manifest-path "$MANIFEST" --all-targets -- -D warnings
  else
    if ! cargo clippy --manifest-path "$MANIFEST" --all-targets; then
      echo "[HINT] Clippy 提出了改进建议，功能已 AC，建议按提示优化为更地道的 Rust。"
    else
      echo "[OK]   Clippy 检查无告警，代码非常地道！"
    fi
  fi
else
  echo "[SKIP] 未安装 clippy，跳过静态风格检查。"
fi
