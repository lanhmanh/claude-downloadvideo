#!/usr/bin/env bash
# Claude Code SessionStart hook (CLAUDE.md rules 11a, 13, 18): runs on startup, resume, clear and compact.
# 1) Rebuild docs/context/CONTEXT.md and print a one-line summary + reminder to read it first.
# 2) Keep the Graphify code graph fresh at HEAD (graphify-session.sh).
# Output on stdout is added to Claude's context. Never blocks or fails the session.

cd "${CLAUDE_PROJECT_DIR:-$PWD}" 2>/dev/null || exit 0
H="$(cd "$(dirname "$0")" && pwd)"

if [ -d docs/context ] && [ -f "$H/context.sh" ]; then
  bash "$H/context.sh" build > /dev/null 2>&1
  bash "$H/context.sh" status 2>/dev/null
  echo "[context] Đọc docs/context/CONTEXT.md trước mọi việc (vừa build lại; CLAUDE.md đã import file này). Cuối mỗi bước cập nhật docs/context/STATE.md; PR chạm tính năng thì sửa thẻ docs/context/features/F-xx-*.md."
else
  echo "[context] Project chưa có docs/context/. Skill app-builder bước 0 tạo PROJECT.md, STATE.md, thẻ tính năng rồi chạy context.sh build."
fi

[ -f "$H/graphify-session.sh" ] && bash "$H/graphify-session.sh"
exit 0
