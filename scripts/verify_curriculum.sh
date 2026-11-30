#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
SYLLABUS="$REPO_ROOT/curriculum/syllabus.json"

echo "=== Interactive Rust Course 全量教材校验 ==="
echo "rustc: $(rustc --version)"
echo "cargo: $(cargo --version)"
echo ""

READY_SLUGS="$(python3 - "$SYLLABUS" <<'PY'
import json, sys
with open(sys.argv[1], "r", encoding="utf-8") as f:
    data = json.load(f)
for l in data["lessons"]:
    if l.get("status") == "ready":
        print(l["slug"])
PY
)"

TMP_BASE="$(mktemp -d)"
trap 'rm -rf "$TMP_BASE"' EXIT

TOTAL=0
FAILED=0

for SLUG in $READY_SLUGS; do
  TOTAL=$((TOTAL + 1))
  LESSON_DIR="$REPO_ROOT/curriculum/$SLUG"
  echo "------------------------------------------------------------"
  echo "[LESSON] 校验 $SLUG"

  # 1. 结构完整性检查
  for req in "README.md" "quiz.md" "source_patterns.md" "examples" "exercises" "solutions"; do
    if [[ ! -e "$LESSON_DIR/$req" ]]; then
      echo "  [FAIL] 缺少必需文件或目录: $req"
      FAILED=$((FAILED + 1))
      continue 2
    fi
  done
  echo "  [OK]   目录与文档结构完整"

  # 2. 校验 examples/
  EX_DIR="$LESSON_DIR/examples"
  if [[ -f "$EX_DIR/Cargo.toml" ]]; then
    # 拷贝到临时目录以保持 curriculum/ 干净无 target/
    TMP_EX="$TMP_BASE/${SLUG}_examples"
    cp -R "$EX_DIR" "$TMP_EX"
    rm -rf "$TMP_EX/target"
    if cargo test --quiet --manifest-path "$TMP_EX/Cargo.toml" \
      && cargo clippy --quiet --manifest-path "$TMP_EX/Cargo.toml" --all-targets -- -D warnings; then
      # 如果有 src/bin/*.rs 或默认 main.rs，运行可执行文件检查
      if [[ -f "$TMP_EX/src/main.rs" ]]; then
        cargo run --quiet --manifest-path "$TMP_EX/Cargo.toml" >/dev/null
      fi
      echo "  [OK]   examples 编译、运行与 clippy 校验通过"
    else
      echo "  [FAIL] examples 校验失败"
      FAILED=$((FAILED + 1))
    fi
  else
    echo "  [FAIL] examples/Cargo.toml 不存在"
    FAILED=$((FAILED + 1))
  fi

  # 3. 校验 exercises/ 原始模板未提前 AC
  TMP_RAW="$TMP_BASE/${SLUG}_raw"
  cp -R "$LESSON_DIR/exercises" "$TMP_RAW"
  rm -rf "$TMP_RAW/target"
  if cargo test --quiet --manifest-path "$TMP_RAW/Cargo.toml" >/dev/null 2>&1; then
    echo "  [FAIL] exercises 原始模板不应直接通过全部测试（疑似提前剧透答案）"
    FAILED=$((FAILED + 1))
  else
    echo "  [OK]   exercises 原始模板确认待完成（不会误 AC）"
  fi

  # 4. 叠加 solutions/ 校验全部测试与严格 clippy
  TMP_SOL="$TMP_BASE/${SLUG}_sol"
  cp -R "$LESSON_DIR/exercises" "$TMP_SOL"
  rm -rf "$TMP_SOL/target"
  cp -R "$LESSON_DIR/solutions/." "$TMP_SOL/src/"
  if cargo test --quiet --manifest-path "$TMP_SOL/Cargo.toml" \
    && cargo clippy --quiet --manifest-path "$TMP_SOL/Cargo.toml" --all-targets -- -D warnings; then
    echo "  [OK]   solutions 全部单元测试 + 严格 clippy 通过"
  else
    echo "  [FAIL] solutions 测试或 clippy 失败"
    FAILED=$((FAILED + 1))
  fi
done

echo ""
echo "============================================================"
echo "校验完成: 共校验 ${TOTAL} 课，失败 ${FAILED} 项"
if [[ "$FAILED" -gt 0 ]]; then
  exit 1
fi
echo "全部已就绪课程校验通过！"
