#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
MIN_RUSTC_MAJOR=1
MIN_RUSTC_MINOR=85

echo "=== Interactive Rust Course 环境检查 ==="
echo "OS: $(uname -s) ($(uname -m))"
echo "Repo: ${REPO_ROOT}"
echo ""

HAS_ERROR=0

check_cmd() {
  local name="$1"
  local required="$2"
  if command -v "$name" >/dev/null 2>&1; then
    echo "[OK]   $name: $(command -v "$name")"
    return 0
  else
    if [[ "$required" == "required" ]]; then
      echo "[MISS] $name (必需)"
      HAS_ERROR=1
    else
      echo "[WARN] $name (可选/推荐)"
    fi
    return 1
  fi
}

echo "--- 1. 基础工具 ---"
check_cmd git required || true
check_cmd rustup required || true
check_cmd rustc required || true
check_cmd cargo required || true
check_cmd rg optional || true
if command -v python3 >/dev/null 2>&1; then
  echo "[OK]   python3: $(python3 --version 2>&1)"
elif command -v jq >/dev/null 2>&1; then
  echo "[OK]   jq: $(jq --version 2>&1)"
else
  echo "[MISS] python3 或 jq（进度脚本至少需要其一）"
  HAS_ERROR=1
fi

echo ""
echo "--- 2. Rust 版本与组件 ---"
if command -v rustc >/dev/null 2>&1; then
  RUSTC_VER_FULL="$(rustc --version)"
  echo "rustc: $RUSTC_VER_FULL"
  RUSTC_VER="$(echo "$RUSTC_VER_FULL" | awk '{print $2}' | cut -d'-' -f1)"
  MAJOR="$(echo "$RUSTC_VER" | cut -d'.' -f1)"
  MINOR="$(echo "$RUSTC_VER" | cut -d'.' -f2)"
  if [[ "$MAJOR" -gt "$MIN_RUSTC_MAJOR" ]] || { [[ "$MAJOR" -eq "$MIN_RUSTC_MAJOR" ]] && [[ "$MINOR" -ge "$MIN_RUSTC_MINOR" ]]; }; then
    echo "[OK]   rustc $RUSTC_VER >= ${MIN_RUSTC_MAJOR}.${MIN_RUSTC_MINOR}.0 (支持 Rust 2024 Edition)"
  else
    echo "[FAIL] rustc $RUSTC_VER < ${MIN_RUSTC_MAJOR}.${MIN_RUSTC_MINOR}.0，需要升级以支持 Rust 2024 Edition"
    HAS_ERROR=1
  fi
fi

if command -v cargo >/dev/null 2>&1; then
  echo "cargo: $(cargo --version)"
  if cargo clippy --version >/dev/null 2>&1; then
    echo "[OK]   clippy: $(cargo clippy --version)"
  else
    echo "[WARN] clippy 未安装，建议运行: rustup component add clippy"
  fi
  if command -v rustfmt >/dev/null 2>&1; then
    echo "[OK]   rustfmt: $(rustfmt --version)"
  else
    echo "[WARN] rustfmt 未安装，建议运行: rustup component add rustfmt"
  fi
fi

echo ""
echo "--- 3. C 链接器与 Rust 2024 最小编译验证 ---"
LINKER_FOUND=0
for cc_bin in cc gcc clang; do
  if command -v "$cc_bin" >/dev/null 2>&1; then
    echo "[OK]   linker ($cc_bin): $(command -v "$cc_bin")"
    LINKER_FOUND=1
    break
  fi
done
if [[ "$LINKER_FOUND" -eq 0 ]]; then
  echo "[FAIL] 未找到 C 链接器 (cc/gcc/clang)，Rust 编译链接将失败"
  HAS_ERROR=1
fi

if command -v cargo >/dev/null 2>&1 && [[ "$HAS_ERROR" -eq 0 ]]; then
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "$TMP_DIR"' EXIT
  mkdir -p "$TMP_DIR/src"
  cat > "$TMP_DIR/Cargo.toml" <<'EOF'
[package]
name = "env_smoke_test"
version = "0.1.0"
edition = "2024"
EOF
  cat > "$TMP_DIR/src/main.rs" <<'EOF'
fn main() {
    println!("rust-2024-smoke-ok");
}
EOF
  if SMOKE_OUT="$(cargo run --quiet --manifest-path "$TMP_DIR/Cargo.toml" 2>&1)" && [[ "$SMOKE_OUT" == *"rust-2024-smoke-ok"* ]]; then
    echo "[OK]   Rust 2024 最小编译与运行验证通过"
  else
    echo "[FAIL] Rust 2024 编译或运行失败:"
    echo "$SMOKE_OUT"
    HAS_ERROR=1
  fi
fi

echo ""
echo "--- 4. Git 与进度档案状态 ---"
if git -C "$REPO_ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  BRANCH="$(git -C "$REPO_ROOT" branch --show-current 2>/dev/null || echo 'DETACHED')"
  REMOTE_URL="$(git -C "$REPO_ROOT" remote get-url origin 2>/dev/null || echo '未配置')"
  echo "Branch: $BRANCH"
  echo "Origin: $REMOTE_URL"
else
  echo "[WARN] 当前目录不是 Git 仓库"
fi

if [[ -f "$REPO_ROOT/progress/state.json" ]]; then
  echo "[INFO] 检测到已有学习进度: progress/state.json（将保留并续接）"
else
  echo "[INFO] 尚未初始化学习进度: progress/state.json 不存在（将执行全新初始化）"
fi

if [[ -f "$REPO_ROOT/.course-local.json" ]]; then
  echo "[INFO] 检测到本机私有配置: .course-local.json"
else
  echo "[INFO] 尚未配置本机私有文件: .course-local.json"
fi

echo ""
if [[ "$HAS_ERROR" -eq 0 ]]; then
  echo "=== 检查结论: 环境就绪 ==="
  exit 0
else
  echo "=== 检查结论: 存在未就绪项，请根据上述提示修复后重试 ==="
  exit 1
fi
