# RELEASE — DownloadVideo

- Version: v0.1.0 [DRAFT] · Stack: Rust + eframe/egui `[Evidence: docs/spec/ARCHITECTURE.md §2]`
- Máy build: macOS (bản macOS) · Windows (bản Windows) · Cập nhật: 2026-12-22
- Phát hành: file build đính kèm GitHub Releases của repo, không ký số, chi phí 0 `[AI assum]`

## Tóm tắt flow
```mermaid
flowchart LR
  P[1. Chuẩn bị máy] --> L[2. Build + test local] --> S[3. Security L6] --> V[4. Version up] --> G{Gate 2}
  G --> M[5a. Build macOS] & W[5b. Build Windows]
  M --> R[6. GitHub Release + trạng thái]
  W --> R
```

| # | Bước | Lần đầu | Lần sau | Chi tiết |
|---|---|---|---|---|
| 1 | Chuẩn bị máy | Cài Rust (+ MSVC Build Tools trên Windows) | `git pull` | [→](#machine-setup) |
| 2 | Build + test local | B1–B3 | B1–B3 | [→](#local-build) |
| 3 | Security | `security-check.sh` + sub-agent `security-reviewer` | Như lần đầu | [→](#local-build) |
| 4 | Version up | `0.1.0` | Tăng SemVer trong `Cargo.toml` | [→](#version) |
| 5 | Build từng nền tảng | macOS universal, Windows x64 | Như lần đầu | [→](#desktop) |
| 6 | Release + trạng thái | Tạo GitHub Release, tag | Như lần đầu | [→](#status) |
| ↺ | Có lỗi | | | [Rollback](#rollback) · [Xử lý lỗi](#troubleshoot) |

<a id="checklist-first-release"></a>
## Checklist lần đầu
- [ ] `rustc --version` chạy được trên từng máy build → [chi tiết](#machine-setup)
- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` đều exit 0 → [chi tiết](#local-build)
- [ ] Security PASS: `security-check.sh --base <ref>`, sub-agent `security-reviewer`, `--dir` trên thư mục bản build → [chi tiết](#local-build)
- [ ] `Cargo.toml` version `0.1.0`, CHANGELOG có mục `v0.1.0` → [chi tiết](#version)
- [ ] Có file build macOS và Windows; mở thử từng file được → [chi tiết](#desktop)
- [ ] GitHub Release có file build và SHA256; cập nhật bảng trạng thái, STATE; tag `v0.1.0` → [chi tiết](#status)

<a id="checklist-next-release"></a>
## Checklist những lần sau
- [ ] `git pull` → B1–B3 pass → [chi tiết](#local-build)
- [ ] Security PASS → [chi tiết](#local-build)
- [ ] Tăng SemVer; CHANGELOG `[Unreleased]` → `vX.Y.Z` → [chi tiết](#version)
- [ ] Build lại hai nền tảng, mở thử → [chi tiết](#desktop)
- [ ] GitHub Release, bảng trạng thái, STATE, tag → [chi tiết](#status)
- [ ] Có lỗi → [Rollback](#rollback)

<a id="status"></a>
## 0. Trạng thái phát hành
| Nền tảng | Phạm vi | Lần đầu | Bản phát hành | Kênh |
|---|---|---|---|---|
| macOS (arm64 + x86_64) | Có | Chưa | — | GitHub Releases |
| Windows x64 | Có | Chưa | — | GitHub Releases |

<a id="machine-setup"></a>
## 1. Chuẩn bị máy (một lần)
| # | Bước | macOS | Windows | Kết quả mong đợi |
|---|---|---|---|---|
| P1 | Rust | `curl https://sh.rustup.rs -sSf \| sh` hoặc `brew install rust` | rustup-init.exe + Visual Studio Build Tools (C++) | `cargo --version` chạy được `[Ref: https://www.rust-lang.org/tools/install, 2026-12-22]` |
| P2 | Target universal (macOS) | `rustup target add aarch64-apple-darwin x86_64-apple-darwin` | — | Lệnh exit 0 |
| P3 | Lấy source | `git clone https://github.com/lanhmanh/claude-downloadvideo.git` | giống macOS | Có `Cargo.toml` |

<a id="local-build"></a>
## 2. Build và test local (L1, L6)
| # | Lệnh | Kết quả mong đợi |
|---|---|---|
| B1 | `cargo fmt --check && cargo clippy --all-targets -- -D warnings` | Không lỗi |
| B2 | `cargo test` | Tất cả pass |
| B3 | `cargo build --release` | Có `target/release/downloadvideo[.exe]` |
| B4 | `bash <thư mục skill>/tools/security-check.sh --base <tag trước>` + sub-agent `security-reviewer` + `--dir dist/` | Kết luận PASS |

<a id="desktop"></a>
## 3. Build từng nền tảng [DRAFT]
- macOS universal: build hai target rồi `lipo -create -output dist/downloadvideo-macos target/aarch64-apple-darwin/release/downloadvideo target/x86_64-apple-darwin/release/downloadvideo` `[AI assum]` đóng gói `.app` sẽ chốt khi code xong.
- Windows: `cargo build --release` → `dist/downloadvideo-windows-x64.exe`.
- Ghi SHA256: `shasum -a 256 dist/*` (macOS) · `Get-FileHash dist\* -Algorithm SHA256` (PowerShell).

<a id="version"></a>
## 4. Version và tài liệu mỗi lần release
1. Tăng `version` trong `Cargo.toml` theo SemVer.
2. `CHANGELOG.md`: `[Unreleased]` → `vX.Y.Z — ngày`.
3. Cập nhật bảng 0, `docs/context/STATE.md`, README và GUIDE nếu lệnh đổi.
4. Sau Gate 2 và khi người dùng yêu cầu: `git tag vX.Y.Z && git push origin vX.Y.Z`, rồi `gh release create vX.Y.Z dist/*`.

<a id="rollback"></a>
## 5. Rollback
| Việc | Cách quay lại |
|---|---|
| Bản phát hành lỗi | Đánh dấu Release lỗi là pre-release hoặc xóa file, hướng người dùng về bản trước |
| Source | `git checkout v<bản trước>` → B3 |

<a id="troubleshoot"></a>
## 6. Xử lý lỗi build
| Triệu chứng | Nguyên nhân | Lệnh kiểm | Cách sửa |
|---|---|---|---|
| Windows `link.exe not found` | Thiếu MSVC Build Tools | `where link` | Cài Visual Studio Build Tools, workload C++ `[Ref: https://rust-lang.github.io/rustup/installation/windows-msvc.html, 2026-12-22]` |
