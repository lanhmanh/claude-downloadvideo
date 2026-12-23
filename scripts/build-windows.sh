#!/usr/bin/env bash
# Build DownloadVideo cho Windows x64, nén zip kèm SHA256 vào dist/.
#
# Dùng:  scripts/build-windows.sh [--no-test]
#   Trên Windows (Git Bash): build target x86_64-pc-windows-msvc (cần Visual Studio Build Tools).
#   Trên macOS/Linux: build chéo target x86_64-pc-windows-gnu (cần rustup và mingw-w64:
#     macOS: brew install rustup mingw-w64 && rustup-init -y).
#   --no-test   bỏ bước cargo test (khi build chéo, test luôn chạy trên máy hiện tại)
# Kết quả: dist/DownloadVideo-<version>-windows-x64.zip và .zip.sha256
set -euo pipefail
cd "$(dirname "$0")/.."

RUN_TEST=1
while [ $# -gt 0 ]; do
  case "$1" in
    --no-test) RUN_TEST=0; shift ;;
    -h|--help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "Tham số lạ: $1" >&2; exit 2 ;;
  esac
done

for d in "$HOME/.cargo/bin" /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do
  [ -x "$d/rustup" ] && { PATH="$d:$PATH"; break; }
done
command -v cargo >/dev/null || { echo "Chưa có cargo. Cài Rust: https://rustup.rs" >&2; exit 1; }

case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) TARGET=x86_64-pc-windows-msvc ;;
  *)
    TARGET=x86_64-pc-windows-gnu
    command -v x86_64-w64-mingw32-gcc >/dev/null || {
      echo "Thiếu mingw-w64 (x86_64-w64-mingw32-gcc). macOS: brew install mingw-w64" >&2; exit 1; }
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
    ;;
esac

if command -v rustup >/dev/null; then
  rustup target list --installed | grep -qx "$TARGET" || { echo "Thêm target $TARGET…"; rustup target add "$TARGET"; }
else
  [ "$(rustc -vV | sed -n 's/^host: //p')" = "$TARGET" ] || {
    echo "Cần rustup để thêm target $TARGET. Cài: https://rustup.rs" >&2; exit 1; }
fi

# Không nhúng đường dẫn máy build (tên tài khoản trong $HOME, thư mục dự án) vào binary.
# Trên Windows Git Bash, rustc thấy đường dẫn dạng C:\Users\…, nên đổi sang dạng đó.
H="$HOME"; P="$PWD"
if command -v cygpath >/dev/null; then H=$(cygpath -w "$HOME"); P=$(cygpath -w "$PWD"); fi
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$H=~"$'\x1f'"--remap-path-prefix=$P=."

VER=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
echo "== DownloadVideo $VER · Windows x64 ($TARGET) · $(cargo --version)"

if [ "$RUN_TEST" = 1 ]; then
  cargo test --locked --release -q
fi

cargo build --locked --release --target "$TARGET"
EXE="target/$TARGET/release/downloadvideo.exe"
[ -f "$EXE" ] || { echo "Không thấy $EXE" >&2; exit 1; }

for leak in "$HOME/" "$PWD/" "$H" "$P"; do
  if LC_ALL=C grep -qaF "$leak" "$EXE"; then
    echo "Binary còn đường dẫn máy build (lộ tên tài khoản hoặc thư mục dự án). Không đóng gói." >&2; exit 1
  fi
done
STAGE="target/windows/DownloadVideo"
rm -rf "$STAGE"
mkdir -p "$STAGE" dist
cp "$EXE" "$STAGE/DownloadVideo.exe"
cp README.md LICENSE "$STAGE/"

ZIP="dist/DownloadVideo-$VER-windows-x64.zip"
rm -f "$ZIP" "$ZIP.sha256"
if command -v zip >/dev/null; then
  (cd target/windows && zip -qr "../../$ZIP" DownloadVideo)
else
  powershell.exe -NoProfile -Command "Compress-Archive -Path 'target/windows/DownloadVideo' -DestinationPath '$ZIP'"
fi
if command -v shasum >/dev/null; then SHA=(shasum -a 256); else SHA=(sha256sum); fi
(cd dist && "${SHA[@]}" "$(basename "$ZIP")" > "$(basename "$ZIP").sha256")

echo "== Xong"
ls -lh "$ZIP"
cat "$ZIP.sha256"
