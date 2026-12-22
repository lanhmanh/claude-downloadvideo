#!/usr/bin/env bash
# Claude Code SessionStart hook (CLAUDE.md rules 11a, 13): keep the Graphify code graph fresh
# so impact analysis (`graphify affected`) always runs on the current HEAD.
# Code-only rebuild (`graphify update .` = tree-sitter AST, no LLM). Never blocks or fails the session.
# Output on stdout is added to Claude's context at session start.

cd "${CLAUDE_PROJECT_DIR:-$PWD}" 2>/dev/null || exit 0
git rev-parse --git-dir >/dev/null 2>&1 || exit 0
[ "${GRAPHIFY_SKIP_HOOK:-}" = "1" ] && exit 0
PATH="$PATH:$HOME/.local/bin"   # uv tool / pipx install dir may be missing in hook shells

if ! command -v graphify >/dev/null 2>&1; then
  echo "[graphify] Chưa cài Graphify trên máy này. Quy tắc 11a bắt buộc dùng Graphify để đánh giá ảnh hưởng: hỏi người dùng cài 'uv tool install graphifyy' (hoặc 'pipx install graphifyy'), rồi chạy lại 'bash <thư mục skill>/hooks/install-session-hooks.sh'."
  exit 0
fi

head=$(git rev-parse HEAD 2>/dev/null || echo none)
stamp="graphify-out/.built-at-head"
# v1.13.0: Graphify ghi commit đã dựng vào graph.json (`built_at_commit`), kể cả khi git hook của nó dựng lại ở nền;
# file stamp riêng chỉ còn là dự phòng cho bản Graphify cũ.
built=$(grep -o '"built_at_commit": *"[0-9a-f]*"' graphify-out/graph.json 2>/dev/null | head -1 | grep -o '[0-9a-f]\{40\}')
[ -z "$built" ] && built=$(cat "$stamp" 2>/dev/null)
if [ -f graphify-out/graph.json ] && [ "$built" = "$head" ]; then
  echo "[graphify] Code graph khớp HEAD ${head:0:7}. Đánh giá ảnh hưởng: bash <thư mục skill>/tools/impact.sh --id <mã> (--unit <symbol> trước Gate 1; theo git diff trước PR, chạy lại sau mỗi lần sửa code)."
  exit 0
fi

mkdir -p graphify-out
# Background rebuild so the session is not delayed; the stamp is written only when the build succeeds.
( graphify update . > graphify-out/session-update.log 2>&1 && echo "$head" > "$stamp" ) < /dev/null > /dev/null 2>&1 &
disown 2>/dev/null || true
echo "[graphify] Đang dựng lại code graph ở nền cho HEAD ${head:0:7} (graphify update ., không gọi LLM; log: graphify-out/session-update.log). Đánh giá ảnh hưởng bằng 'bash <thư mục skill>/tools/impact.sh --id <mã>' — lệnh này tự đợi/dựng lại graph cho khớp HEAD."
exit 0
