#!/usr/bin/env bash
# Project context for new sessions (CLAUDE.md rule 18, SKILL section 11). Local, bash + git only.
#   bash context.sh build                 # docs/context/{PROJECT,STATE}.md + features/*.md -> docs/context/CONTEXT.md
#   bash context.sh check [--base main]   # FAIL: feature card not updated although its files changed (since the merge-base with --base);
#                                         #       card still points to a deleted/renamed file; CONTEXT.md not rebuilt;
#                                         #       code changed after the last impact.sh run (no IMPACT-*.affected.md with a matching impact-stamp)
#                                         # WARN: no test-only commit before the first commit that changes code (rule 11b)
#   bash context.sh status                # one-line summary (used by the SessionStart hook)
# Feature card status line: "- Trạng thái: <...>". Status starting with Done/Xong/Ổn định/Stable/Deprecated -> 1 line in CONTEXT.md, others -> full card.
# Paths in a card = backticked tokens that are existing files (optionally :line), e.g. `src/hooks/useCart.ts:2`.

CTX="docs/context"; OUT="$CTX/CONTEXT.md"; BUDGET="${CONTEXT_BUDGET_WORDS:-3000}"
cmd="${1:-build}"; shift || true
BASE="origin/main"; [ "${1:-}" = "--base" ] && BASE="${2:-origin/main}"
cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)" || exit 2

status_of() { grep -m1 -iE '^- *Trạng thái *:' "$1" | sed -E 's/^- *Trạng thái *: *//I'; }
title_of()  { grep -m1 '^# ' "$1" | sed 's/^# *//'; }
is_stable() { echo "$1" | grep -qiE '^ *(done|xong|ổn định|stable|deprecated)'; }
tokens_of() { grep -oE '`[^` ]+`' "$1" | tr -d '`' | sed -E 's/:[0-9]+(-[0-9]+)?$//' | sort -u; }
paths_of()  { tokens_of "$1" | while IFS= read -r p; do [ -f "$p" ] && echo "$p"; done; }

render() {
  echo "<!-- TỰ SINH bởi context.sh build. Không sửa tay: sửa PROJECT.md, STATE.md, features/*.md rồi build lại. -->"
  echo "# CONTEXT — đọc trước mọi việc"
  echo
  for f in "$CTX/PROJECT.md" "$CTX/STATE.md"; do
    [ -f "$f" ] && { sed '1s/^# /## /' "$f"; echo; }
  done
  cards=$(ls "$CTX"/features/*.md 2>/dev/null | sort)
  [ -z "$cards" ] && return 0
  echo "## Tính năng"
  echo "| Thẻ | Tính năng | Trạng thái |"
  echo "|---|---|---|"
  for c in $cards; do echo "| [\`$(basename "$c" .md)\`](features/$(basename "$c")) | $(title_of "$c") | $(status_of "$c") |"; done
  echo
  for c in $cards; do
    s=$(status_of "$c")
    if ! is_stable "$s"; then sed '1s/^# /### /' "$c"; echo; fi
  done
}

case "$cmd" in
build)
  [ -d "$CTX" ] || { echo "Chưa có $CTX/. Tạo từ templates/PROJECT.md, STATE.md, FEATURE.md."; exit 2; }
  render > "$OUT"
  words=$(wc -w < "$OUT" | tr -d ' ')
  echo "OK: $OUT ($words từ / ngân sách $BUDGET)"
  if [ "$words" -gt "$BUDGET" ]; then echo "WARN: vượt ngân sách. Rút gọn STATE/PROJECT, hoặc chuyển thẻ đã ổn định sang trạng thái Done (chỉ còn 1 dòng)."; fi
  ;;
status)
  [ -f "$OUT" ] || { echo "[context] Chưa có $OUT."; exit 0; }
  n=$(ls "$CTX"/features/*.md 2>/dev/null | wc -l | tr -d ' ')
  echo "[context] $OUT: $(wc -w < "$OUT" | tr -d ' ') từ, $n thẻ tính năng. Bước kế tiếp: $(grep -m1 -iE '^- *Bước kế tiếp *:' "$CTX/STATE.md" 2>/dev/null | sed -E 's/^- *Bước kế tiếp *: *//I')"
  ;;
check)
  fail=0; warn=0
  git rev-parse --verify -q "$BASE" >/dev/null || { echo "Base \`$BASE\` không tồn tại. Dùng --base <branch|commit>."; exit 2; }
  # Compare with the merge-base, not the tip of BASE: changes merged into BASE by other PRs are not this branch's changes.
  MB=$(git merge-base "$BASE" HEAD 2>/dev/null) || MB="$BASE"
  changed=$( { git diff --name-only "$MB"; git ls-files --others --exclude-standard; } | sort -u)
  # 1. CONTEXT.md up to date
  if [ -d "$CTX" ]; then
    if [ ! -f "$OUT" ] || ! diff -q <(render) "$OUT" >/dev/null 2>&1; then echo "FAIL: $OUT chưa build lại sau khi sửa context → chạy context.sh build"; fail=1; fi
  else echo "FAIL: chưa có $CTX/ (quy tắc 18)"; fail=1; fi
  # 2. cards whose files changed but card not updated
  mapped=""
  for c in $(ls "$CTX"/features/*.md 2>/dev/null); do
    # paths that existed at the merge-base but are gone now (deleted/renamed) and are still written in the card
    gone=$(tokens_of "$c" | while IFS= read -r p; do [ -e "$p" ] || { git cat-file -e "$MB:$p" 2>/dev/null && echo "$p"; }; done)
    [ -n "$gone" ] && { echo "FAIL: $c còn trỏ tới file đã xoá/đổi tên: $(echo "$gone" | tr '\n' ' ')→ sửa mục Điểm vào"; fail=1; }
    ps=$(paths_of "$c"); [ -z "$ps" ] && { echo "WARN: $c không có đường dẫn file nào tồn tại (kiểm mục Điểm vào)"; warn=1; continue; }
    mapped="$mapped
$ps"
    hit=$(echo "$changed" | grep -Fxf <(echo "$ps"))
    if [ -n "$hit" ] && ! echo "$changed" | grep -qFx "$c"; then
      echo "FAIL: $c chưa cập nhật, nhưng file của thẻ đã đổi: $(echo "$hit" | tr '\n' ' ')"; fail=1
    fi
    # 3. stale card: its files committed after the card's last commit
    ct=$(git log -1 --format=%ct -- "$c" 2>/dev/null); ft=$(git log -1 --format=%ct -- $ps 2>/dev/null)
    if [ -n "$ct" ] && [ -n "$ft" ] && [ "$ft" -gt "$ct" ] && ! echo "$changed" | grep -qFx "$c"; then
      echo "WARN: $c cũ hơn code của nó (commit file mới hơn thẻ) → rà lại"; warn=1
    fi
  done
  # 4. changed code files not covered by any card
  code=$(echo "$changed" | grep -E '\.(m|c)?[jt]sx?$|\.(py|kt|java|cs|go|dart|swift|vue|svelte)$' | grep -vE '(^|/)(__tests__|tests?)/|[._-](test|spec)\.' )
  orphan=$(echo "$code" | grep -v '^$' | grep -vFxf <(echo "$mapped" | grep -v '^$') 2>/dev/null)
  [ -n "$orphan" ] && { echo "WARN: file code đã đổi chưa thuộc thẻ nào (thêm vào mục Điểm vào của thẻ phù hợp): $(echo "$orphan" | tr '\n' ' ')"; warn=1; }
  # 5. (v1.13.0, rule 11a) impact.sh must have run on the current code: same file list + content hash as tools/impact-graph.py
  CODE_RE='\.(m|c)?[jt]sx?$|\.(py|kt|java|cs|go|dart|swift|vue|svelte)$'; TEST_RE='(^|/)(__tests__|tests?)/|[._-](test|spec)\.'
  icode=$(echo "$changed" | grep -E "$CODE_RE" | grep -vE "$TEST_RE" | grep -v 'node_modules/' | LC_ALL=C sort -u)
  if [ -n "$icode" ]; then
    cur=$(echo "$icode" | while IFS= read -r f; do if [ -e "$f" ]; then echo "$f $(git hash-object "$f")"; else echo "$f deleted"; fi; done | git hash-object --stdin)
    if grep -qs "impact-stamp: $cur " docs/spec/IMPACT-*.affected.md; then :
    elif echo "$changed" | grep -E '^docs/spec/IMPACT-[^/]+\.md$' | while IFS= read -r p; do [ -f "$p" ] && cat "$p"; done | grep -qiE 'impact\.sh không chạy được *:'; then
      echo "WARN: không có kết quả impact.sh cho code hiện tại; IMPACT ghi lý do không chạy được"; warn=1
    else
      echo "FAIL: code đã đổi sau lần đánh giá ảnh hưởng cuối (quy tắc 11a) → bash <thư mục skill>/tools/impact.sh --id <mã> --base $BASE, dán bảng vào IMPACT 1b"; fail=1
    fi
  fi
  # 6. (v1.13.0, rule 11b) a commit with tests only should come before the first commit that changes code
  if [ -n "$icode" ]; then
    test_first=0; code_commit=0
    for c in $(git rev-list --reverse --no-merges "$MB"..HEAD 2>/dev/null); do
      fs=$(git diff-tree --no-commit-id --name-only -r "$c")
      if echo "$fs" | grep -E "$CODE_RE" | grep -vE "$TEST_RE" | grep -q .; then code_commit=1; break; fi
      echo "$fs" | grep -qE "$TEST_RE" && test_first=1   # file test đuôi gì cũng tính (.sh, .feature, fixture…)
    done
    [ $code_commit -eq 1 ] && [ $test_first -eq 0 ] && { echo "WARN: không có commit chỉ chứa test trước commit sửa code đầu tiên (quy tắc 11b) → PR ghi rõ test giữ hành vi cũ đã chạy trên code cũ thế nào"; warn=1; }
  fi
  [ $fail -eq 1 ] && { echo "Kết luận: FAIL (quy tắc 18: không qua Gate 2)"; exit 1; }
  [ $warn -eq 1 ] && echo "Kết luận: PASS có WARN" || echo "Kết luận: PASS"
  ;;
*) echo "Dùng: context.sh build | check [--base <ref>] | status"; exit 2;;
esac
