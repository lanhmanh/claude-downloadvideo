#!/usr/bin/env bash
# Build DownloadVideo cho macOS: build release, đóng gói DownloadVideo.app, ký ad-hoc, nén zip kèm SHA256 vào dist/.
#
# Dùng:  scripts/build-macos.sh [--arch universal|x86_64|arm64] [--no-test]
#   --arch      universal (mặc định): một app chạy cả Intel và Apple Silicon (cần rustup + 2 target)
#   --no-test   bỏ bước cargo test
# Kết quả: dist/DownloadVideo-<version>-macos-<arch>.zip và .zip.sha256
set -euo pipefail
cd "$(dirname "$0")/.."

ARCH=universal
RUN_TEST=1
while [ $# -gt 0 ]; do
  case "$1" in
    --arch) ARCH="${2:-}"; shift 2 ;;
    --no-test) RUN_TEST=0; shift ;;
    -h|--help) sed -n '2,8p' "$0"; exit 0 ;;
    *) echo "Tham số lạ: $1" >&2; exit 2 ;;
  esac
done

[ "$(uname -s)" = "Darwin" ] || { echo "Chỉ chạy trên macOS (cần lipo, codesign, ditto)." >&2; exit 1; }

case "$ARCH" in
  universal) TARGETS=(x86_64-apple-darwin aarch64-apple-darwin) ;;
  x86_64) TARGETS=(x86_64-apple-darwin) ;;
  arm64) TARGETS=(aarch64-apple-darwin) ;;
  *) echo "--arch phải là universal, x86_64 hoặc arm64" >&2; exit 2 ;;
esac

# Ưu tiên cargo của rustup (có nhiều target); Rust cài bằng Homebrew chỉ có target của máy.
for d in "$HOME/.cargo/bin" /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do
  [ -x "$d/rustup" ] && { PATH="$d:$PATH"; break; }
done
command -v cargo >/dev/null || { echo "Chưa có cargo. Cài Rust: https://rustup.rs" >&2; exit 1; }

if command -v rustup >/dev/null; then
  installed=$(rustup target list --installed)
  for t in "${TARGETS[@]}"; do
    grep -qx "$t" <<<"$installed" || { echo "Thêm target $t…"; rustup target add "$t"; }
  done
else
  host=$(rustc -vV | sed -n 's/^host: //p')
  if [ "${#TARGETS[@]}" -gt 1 ] || [ "${TARGETS[0]}" != "$host" ]; then
    echo "Cần rustup để build ${TARGETS[*]} (máy chỉ có $host). Cài: brew install rustup && rustup-init, hoặc dùng --arch phù hợp máy." >&2
    exit 1
  fi
fi

# Không nhúng đường dẫn máy build (tên tài khoản trong $HOME, thư mục dự án) vào binary.
# Trên Windows Git Bash, rustc thấy đường dẫn dạng C:\Users\…, nên đổi sang dạng đó.
H="$HOME"; P="$PWD"
if command -v cygpath >/dev/null; then H=$(cygpath -w "$HOME"); P=$(cygpath -w "$PWD"); fi
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$H=~"$'\x1f'"--remap-path-prefix=$P=."

VER=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
echo "== DownloadVideo $VER · macOS $ARCH · $(cargo --version)"

if [ "$RUN_TEST" = 1 ]; then
  cargo test --locked --release -q
fi

export MACOSX_DEPLOYMENT_TARGET=10.15
BINS=()
for t in "${TARGETS[@]}"; do
  cargo build --locked --release --target "$t"
  BINS+=("target/$t/release/downloadvideo")
done

STAGE=target/macos
APP="$STAGE/DownloadVideo.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS"
if [ "${#BINS[@]}" -gt 1 ]; then
  lipo -create -output "$APP/Contents/MacOS/downloadvideo" "${BINS[@]}"
else
  cp "${BINS[0]}" "$APP/Contents/MacOS/downloadvideo"
fi
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>DownloadVideo</string>
  <key>CFBundleDisplayName</key><string>DownloadVideo</string>
  <key>CFBundleIdentifier</key><string>io.github.lanhmanh.downloadvideo</string>
  <key>CFBundleExecutable</key><string>downloadvideo</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VER}</string>
  <key>CFBundleVersion</key><string>${VER}</string>
  <key>LSMinimumSystemVersion</key><string>10.15</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
for leak in "$HOME/" "$PWD/" "$H" "$P"; do
  if LC_ALL=C grep -qaF "$leak" "$APP/Contents/MacOS/downloadvideo"; then
    echo "Binary còn đường dẫn máy build (lộ tên tài khoản hoặc thư mục dự án). Không đóng gói." >&2; exit 1
  fi
done
# Ký ad-hoc: chạy được trên máy khác (Gatekeeper vẫn cảnh báo vì chưa có Developer ID).
codesign --force --deep -s - "$APP"
codesign --verify "$APP"

mkdir -p dist
ZIP="dist/DownloadVideo-$VER-macos-$ARCH.zip"
rm -f "$ZIP" "$ZIP.sha256"
ditto -c -k --keepParent "$APP" "$ZIP"
(cd dist && shasum -a 256 "$(basename "$ZIP")" > "$(basename "$ZIP").sha256")

echo "== Xong"
lipo -info "$APP/Contents/MacOS/downloadvideo"
ls -lh "$ZIP"
cat "$ZIP.sha256"
