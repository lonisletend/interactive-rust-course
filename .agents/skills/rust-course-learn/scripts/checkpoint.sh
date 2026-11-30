#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
STATE_FILE="$REPO_ROOT/progress/state.json"
LOG_FILE="$REPO_ROOT/progress/log.md"
LOCAL_CFG="$REPO_ROOT/.course-local.json"

LESSON=""
STAGE=""
MESSAGE=""
NEXT_LESSON=""
MARK_COMPLETED=0
NO_PUSH=0
FLAGS=()
STUDIED_REFS=()
WEAK_TOPICS=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --lesson)
      LESSON="${2:-}"
      shift 2
      ;;
    --stage)
      STAGE="${2:-}"
      shift 2
      ;;
    --message)
      MESSAGE="${2:-}"
      shift 2
      ;;
    --next-lesson)
      NEXT_LESSON="${2:-}"
      shift 2
      ;;
    --mark-completed)
      MARK_COMPLETED=1
      shift
      ;;
    --flag)
      FLAGS+=("${2:-}")
      shift 2
      ;;
    --studied-ref)
      STUDIED_REFS+=("${2:-}")
      shift 2
      ;;
    --weak-topic)
      WEAK_TOPICS+=("${2:-}")
      shift 2
      ;;
    --no-push)
      NO_PUSH=1
      shift
      ;;
    *)
      echo "未知参数: $1" >&2
      exit 1
      ;;
  esac
done

if [[ -z "$LESSON" || -z "$STAGE" || -z "$MESSAGE" ]]; then
  echo "用法: $0 --lesson <id> --stage <stage> --message <msg> [--flag k=true] [--studied-ref ref] [--weak-topic topic] [--mark-completed] [--next-lesson <id>] [--no-push]" >&2
  exit 1
fi

if [[ ! -f "$STATE_FILE" ]]; then
  echo "[FAIL] progress/state.json 不存在，请先执行 rust-course-init。" >&2
  exit 1
fi

NOW_ISO="$(date -Iseconds)"
FLAGS_JOINED="$(printf '%s\n' "${FLAGS[@]:-}")"
REFS_JOINED="$(printf '%s\n' "${STUDIED_REFS[@]:-}")"
WEAKS_JOINED="$(printf '%s\n' "${WEAK_TOPICS[@]:-}")"

# 1. 更新 progress/state.json
python3 - "$STATE_FILE" "$LESSON" "$STAGE" "$NEXT_LESSON" "$MARK_COMPLETED" "$NOW_ISO" "$FLAGS_JOINED" "$REFS_JOINED" "$WEAKS_JOINED" <<'PY'
import json, sys

state_path, lesson, stage, next_lesson, mark_completed, now_iso, flags_raw, refs_raw, weaks_raw = sys.argv[1:10]
lesson = lesson.zfill(2) if lesson.isdigit() else lesson

with open(state_path, "r", encoding="utf-8") as f:
    state = json.load(f)

lessons_map = state.setdefault("lessons", {})
entry = lessons_map.setdefault(lesson, {
    "stage": "not_started",
    "quiz_completed": False,
    "exercises_ac": False,
    "source_study_done": False,
    "summary_done": False,
})
entry["stage"] = stage
entry["updated_at"] = now_iso

for line in flags_raw.splitlines():
    if "=" in line:
        k, v = line.split("=", 1)
        k = k.strip()
        v_str = v.strip().lower()
        if v_str in ("true", "1", "yes"):
            entry[k] = True
        elif v_str in ("false", "0", "no"):
            entry[k] = False
        else:
            entry[k] = v.strip()

completed = state.setdefault("completed_lessons", [])
if mark_completed == "1":
    if lesson not in completed:
        completed.append(lesson)
    entry["completed_at"] = now_iso

if next_lesson:
    next_id = next_lesson.zfill(2) if next_lesson.isdigit() else next_lesson
    state["current_lesson"] = next_id
    state["current_stage"] = lessons_map.get(next_id, {}).get("stage", "not_started")
    lessons_map.setdefault(next_id, {
        "stage": "not_started",
        "quiz_completed": False,
        "exercises_ac": False,
        "source_study_done": False,
        "summary_done": False,
    })
else:
    state["current_lesson"] = lesson
    state["current_stage"] = stage

refs = state.setdefault("studied_source_refs", [])
for r in refs_raw.splitlines():
    r = r.strip()
    if r and r not in refs:
        refs.append(r)

weaks = state.setdefault("weak_topics", [])
for w in weaks_raw.splitlines():
    w = w.strip()
    if w and w not in weaks:
        weaks.append(w)

state["updated_at"] = now_iso

with open(state_path, "w", encoding="utf-8") as f:
    json.dump(state, f, ensure_ascii=False, indent=2)
    f.write("\n")

print(f"[STATE] 已更新 progress/state.json -> Lesson {state['current_lesson']} ({state['current_stage']})")
PY

# 2. 追加学习日志 progress/log.md
SAFE_MSG="${MESSAGE//|//}"
echo "| ${NOW_ISO} | ${LESSON} | ${STAGE} | ${SAFE_MSG} |" >> "$LOG_FILE"
echo "[LOG]   已追加学习日志: progress/log.md"

# 3. Git 仅暂存学习者目录（绝不触碰 curriculum/）并提交
if git -C "$REPO_ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git -C "$REPO_ROOT" add progress/ notes/ workspace/ 2>/dev/null || true
  if git -C "$REPO_ROOT" diff --cached --quiet; then
    echo "[GIT]   学习者目录无新增改动，跳过 commit。"
  else
    COMMIT_MSG="chore(progress): lesson-${LESSON} ${STAGE} - ${MESSAGE}"
    if git -C "$REPO_ROOT" commit -m "$COMMIT_MSG" >/dev/null 2>&1; then
      echo "[GIT]   已提交本地检查点: $COMMIT_MSG"
    else
      echo "[WARN]  git commit 失败（请检查 git user.name / user.email 配置），进度文件已保存在本地。"
      exit 0
    fi
  fi

  # 4. 容错推送（遵循 .course-local.json 的 auto_push 配置）
  AUTO_PUSH="true"
  if [[ "$NO_PUSH" -eq 1 ]]; then
    AUTO_PUSH="false"
  elif [[ -f "$LOCAL_CFG" ]]; then
    AUTO_PUSH="$(python3 - "$LOCAL_CFG" <<'PY'
import json, sys
try:
    with open(sys.argv[1], "r", encoding="utf-8") as f:
        cfg = json.load(f)
    print("true" if cfg.get("git", {}).get("auto_push", True) else "false")
except Exception:
    print("true")
PY
)"
  fi

  if [[ "$AUTO_PUSH" == "true" ]]; then
    if git -C "$REPO_ROOT" remote get-url origin >/dev/null 2>&1; then
      if git -C "$REPO_ROOT" push >/dev/null 2>&1; then
        echo "[PUSH]  已自动推送进度至远端仓库。"
      else
        echo "[WARN]  自动 git push 未成功（可能离线、尚未设置上游分支或无写权限）。本地提交已安全保存，稍后可手动 git push。"
      fi
    else
      echo "[INFO]  未配置 origin 远端，仅保留本地提交。"
    fi
  else
    echo "[INFO]  auto_push 已关闭，仅保留本地提交。"
  fi
fi
