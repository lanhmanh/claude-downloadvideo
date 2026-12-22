#!/usr/bin/env bash
# Tải video từ Facebook, YouTube, Dailymotion, TikTok... (mọi trang yt-dlp hỗ trợ)
#
# Cách dùng:
#   ./dl.sh URL [URL...]                 tải video
#   ./dl.sh -i URL                       chỉ phân tích: xem tiêu đề, thời lượng, các định dạng
#   ./dl.sh -c chrome URL                dùng cookie của trình duyệt (video riêng tư/cần đăng nhập)
#   ./dl.sh -l URL                       livestream: tải từ đầu buổi live
#   ./dl.sh -a URL                       chỉ lấy audio (mp3)
#   ./dl.sh URL -- <tham số yt-dlp khác>  truyền thêm tham số cho yt-dlp
set -euo pipefail

DIR="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(dirname "$DIR")"
OUT="$ROOT/downloads"
mkdir -p "$OUT"

args=(--config-locations "$DIR/yt-dlp.conf" -P "$OUT")
mode=download

while getopts "ic:la" opt; do
  case $opt in
    i) mode=info ;;
    c) args+=(--cookies-from-browser "$OPTARG") ;;
    l) args+=(--live-from-start --wait-for-video 30) ;;
    a) args+=(-x --audio-format mp3 -f "ba/b") ;;
    *) sed -n '2,11p' "$0"; exit 1 ;;
  esac
done
shift $((OPTIND - 1))
[ $# -eq 0 ] && { sed -n '2,11p' "$0"; exit 1; }

# Tách tham số thêm sau "--"
urls=(); extra=()
seen=0
for a in "$@"; do
  if [ "$a" = "--" ]; then seen=1; continue; fi
  if [ $seen -eq 1 ]; then extra+=("$a"); else urls+=("$a"); fi
done

if [ "$mode" = info ]; then
  for u in "${urls[@]}"; do
    yt-dlp "${args[@]}" ${extra[@]+"${extra[@]}"} \
      --print "Trang:      %(extractor_key)s" \
      --print "ID:         %(id)s" \
      --print "Kênh:       %(uploader)s" \
      --print "Tiêu đề:    %(title).150B" \
      --print "Thời lượng: %(duration_string)s" \
      --print "Live:       %(live_status)s" \
      --print "Tên file:   %(filename)s" \
      -- "$u"
    yt-dlp "${args[@]}" ${extra[@]+"${extra[@]}"} -F -- "$u"
  done
else
  yt-dlp "${args[@]}" ${extra[@]+"${extra[@]}"} -- "${urls[@]}"
fi
