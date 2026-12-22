#!/usr/bin/env bash
# UserPromptSubmit hook: append the user's prompt to docs/history/YYYY-MM-DD.md.
# Installed by default at step 0 of the skill (CLAUDE.md rules 13 and 19). Never blocks the prompt.
# Timezone: set PROMPT_HISTORY_TZ (e.g. Asia/Ho_Chi_Minh); default is the machine's local time.

input=$(cat)
dir="${CLAUDE_PROJECT_DIR:-$PWD}/docs/history"

# Prompt text: field "prompt" in the hook input JSON [AI assum: verify with claude --debug].
if command -v jq >/dev/null 2>&1; then
  prompt=$(printf '%s' "$input" | jq -r '.prompt // .user_prompt // empty')
else
  prompt=$(printf '%s' "$input" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d.get("prompt") or d.get("user_prompt") or "")' 2>/dev/null)
fi
[ -z "$prompt" ] && exit 0

# Mask common secrets.
prompt=$(printf '%s' "$prompt" | sed -E \
  -e 's/(gh[pousr]_|github_pat_)[A-Za-z0-9_]{20,}/[REDACTED]/g' \
  -e 's/sk-[A-Za-z0-9_-]{20,}/[REDACTED]/g' \
  -e 's/AKIA[0-9A-Z]{16}/[REDACTED]/g' \
  -e 's/(xox[abpr]-)[A-Za-z0-9-]{10,}/[REDACTED]/g' \
  -e 's/([Bb]earer )[A-Za-z0-9._~+\/=-]{16,}/\1[REDACTED]/g' \
  -e 's/((password|passwd|pwd|secret|token|api[_-]?key)[[:space:]]*[:=][[:space:]]*)[^[:space:]]+/\1[REDACTED]/Ig')

tzv="${PROMPT_HISTORY_TZ:-}"
if [ -n "$tzv" ]; then d=$(TZ="$tzv" date +%F); t=$(TZ="$tzv" date '+%H:%M (UTC%:z)')
else d=$(date +%F); t=$(date '+%H:%M (UTC%:z)'); fi

mkdir -p "$dir" || exit 0
f="$dir/$d.md"
[ -f "$f" ] || printf '# Prompt history — %s\n' "$d" > "$f"
{ printf '\n## %s\n' "$t"; printf '%s\n' "$prompt" | sed 's/^/> /'; } >> "$f"
exit 0
