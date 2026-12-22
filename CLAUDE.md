# CLAUDE.md — Rules luôn áp dụng

skill-version: v1.14.0 · Cách làm: dùng skill `serious-bear-app-builder` khi bắt đầu INIT, UPDATE, HOTFIX, release (gõ `/serious-bear-app-builder` nếu chưa tự load); hỏi đáp trả lời từ file này + `docs/context/CONTEXT.md`, không nạp skill. Nguồn: https://github.com/lanhmanh/claude-app-create-rules

## Context dự án (đọc trước mọi việc)
@docs/context/CONTEXT.md

## Quy tắc cứng

**Gate và flow**
1. Flow INIT (chưa có spec), UPDATE (thêm/sửa/bỏ tính năng, fix), HOTFIX (chỉ khi người dùng nói rõ "hotfix"): phân tích → tài liệu → **Gate 1** → code + test → PR → **Gate 2** → merge.
2. Không code trước Gate 1; không merge, không tag trước Gate 2; không gate nào được bỏ. HOTFIX chỉ rút gọn: IMPACT ≤5 dòng + bảng ảnh hưởng (11a), Gate 1 một câu xác nhận.
3. MVP: INIT chỉ làm F-xx Must; Should/Could vào backlog trong SPEC. Một F-xx mỗi PR, diff ≤~400 dòng `[AI assum]`, vượt thì tách.
4. Một lỗi sửa 3 lần không qua → dừng, báo người dùng.

**Tài liệu**
5. Tài liệu trước source và đi cùng mọi PR, kể cả fix nhỏ: README/GUIDE/RELEASE, spec, thẻ tính năng `docs/context/features/`, CHANGELOG `[Unreleased]` sửa trong cùng PR; đổi cài đặt/build/chạy → sửa README trước tiên. PR liệt kê tài liệu đã sửa hoặc lý do không sửa; rà tài liệu khớp code trước Gate 2.
6. README đứng đầu repo: tạo khung trước tiên, điền lệnh khi ARCHITECTURE chốt, có bảng "Bắt đầu nhanh" (lệnh, kết quả mong đợi); GUIDE không chép README. Viết ngắn, dùng bảng và ID, không lặp giữa các file.
7. Spec phải có: flow Mermaid cho mỗi F-xx, user story, usecase, architecture. Đổi ARCHITECTURE → ADR. Migration hoặc breaking change → rollback trong IMPACT.
8. Guide (README, GUIDE, RELEASE) mở đầu bằng Tóm tắt flow (Mermaid ≤8 node, bảng Lần đầu/Lần sau) và Checklist lần đầu, lần sau, link tới anchor `<a id="ascii-id"></a>` của mục chi tiết; đổi một bước → sửa cả ba.

**Evidence**
9. Mọi đánh giá gắn `[Evidence: path:line]`, `[Ref: URL, ngày]` hoặc `[AI assum]`; đã xác nhận → `[Confirmed: người, ngày]`.

**Chất lượng và regression**
10. Chất lượng: L1–L6, L2b, DoD (SKILL mục 5).
11. Không phá tính năng cũ (UPDATE, HOTFIX, mọi fix): (a) IMPACT liệt kê **hết** màn hình, function, API, job bị ảnh hưởng trực tiếp và gián tiếp, kèm `[Evidence]`; **mặc định bắt buộc dùng Graphify** cho mọi stack qua một lệnh `bash <thư mục skill>/tools/impact.sh --id <id>` (graph tự khớp HEAD; `--unit` trước Gate 1, theo git diff sau lần sửa code cuối của **mỗi** PR; TS/JS tự gộp `impact-ts.mjs`); `context.sh check` FAIL nếu code đổi sau lần chạy cuối; Graphify chưa cài → hỏi người dùng cài, không cài được thì ghi lý do trong IMPACT; rồi grep mục "không thấy nơi gọi" và phần công cụ không thấy (SKILL mục 9); (b) viết test giữ hành vi cũ **trước** khi sửa code, chạy pass trên code cũ, commit riêng, rồi sửa/thêm test theo thay đổi; (c) chạy **toàn bộ** test, số test không giảm; (d) PR có bảng regression + smoke test từng màn hình; (e) chạm ngoài IMPACT → dừng, cập nhật IMPACT, báo.

**Chi phí và tự động hóa**
12. Hỏi trước khi thêm thứ tốn tiền, kèm ước tính và `[Ref]`. Test không gọi API tính phí (dùng mock). Phát sinh ngoài dự kiến → dừng, báo.
13. Không thêm CI, workflow, scheduled task, cron, hook khi chưa được xác nhận. Ngoại lệ người dùng đã đồng ý cài mặc định: hook `log-prompt`; hook `SessionStart` `session-start.sh` (build context + giữ graph Graphify khớp HEAD); git hook của `graphify hook install` (chỉ dựng lại code, không gọi LLM). Lệnh tự ghi CLAUDE.md/AGENTS.md hay skill (`graphify install`, `graphify claude install`, `gitnexus analyze`, `gitnexus setup`) vẫn cần xác nhận.

**Code và bảo mật**
14. Dependency và công cụ: commit lockfile, ghim version, ghi license `[Ref]`, hạn chế thêm thư viện; license phải cho phép mục đích dùng (dự án công ty, app kiếm tiền là thương mại: không dùng công cụ license noncommercial như GitNexus).
15. Bảo mật: không commit secret, có `.env.example`, validate input, fixture không dùng dữ liệu cá nhân thật. Mọi PR chạy L6 `tools/security-check.sh`; FAIL (secret, lỗ hổng High/Critical, file cấm, mẫu rủi ro cao) → không qua Gate 2. Mọi output gửi đi (zip, artifact, file, tài liệu, history, mô tả PR) quét `--dir` trước, không chứa secret hay dữ liệu cá nhân thật (SKILL mục 10).

**Release**
16. PR đổi hành vi → tăng `version` SemVer của app (`package.json`/`app.json`) trong cùng PR; build store tăng thêm `versionCode`/`buildNumber`.
17. Build, release theo `docs/guide/RELEASE.md`, giữ file khớp trạng thái hiện tại. Build cloud, submit store, deploy production, tag: chỉ khi người dùng yêu cầu rõ, sau Gate 2.

**State và history**
18. Context `docs/context/`: `PROJECT.md` (dự án, ≤20 dòng), `STATE.md` (đang làm, bước kế tiếp, Handoff), `features/F-xx-<slug>.md` (một thẻ mỗi tính năng, ≤25 dòng, có đường dẫn file thật); `CONTEXT.md` ghép tự động bằng `context.sh build`, không sửa tay, có commit, ≤3.000 từ. Đầu session đọc `CONTEXT.md` trước mọi việc; cuối mỗi bước sửa STATE; cuối session hoặc trước khi context đầy ghi Handoff; PR chạm tính năng sửa thẻ trong cùng PR rồi build lại; `context.sh check` FAIL → không qua Gate 2 (SKILL mục 11).
19. Prompt history: đầu **mọi lượt** (kể cả hỏi đáp) append nguyên văn prompt người dùng vào `docs/history/YYYY-MM-DD.md` kèm giờ, che secret; hook đã ghi (`tail -n 5`) thì bỏ qua. Không commit riêng: đi chung commit kế tiếp có sửa code/tài liệu trên branch đang làm; không push thẳng `main`; repo public hỏi trước một lần (SKILL mục 7).

## Cấu trúc thư mục
`README.md`, `CHANGELOG.md`, `docs/context/` (`CONTEXT.md` tự sinh, `PROJECT.md`, `STATE.md`, `features/F-xx-<slug>.md`), `docs/spec/` (`SPEC.md`, `USER-STORY.md`, `ARCHITECTURE.md`, `IMPACT-<id>.md`), `docs/adr/NNNN-<slug>.md`, `docs/guide/` (`GUIDE.md`, `RELEASE.md`), `docs/history/YYYY-MM-DD.md`

## Commit và PR
Conventional Commits. Branch: `init/<slug>`, `feature/<slug>`, `fix/<slug>`, `hotfix/<slug>`. PR theo `templates/PR.md` của skill.

## Quy ước riêng của dự án (ưu tiên hơn quy tắc trên khi mâu thuẫn)
- `docs/` (spec, ADR, guide, context, history) **chỉ giữ trên máy**, nằm trong `.gitignore`, không commit, không đính vào PR. Vẫn viết và cập nhật đầy đủ theo quy tắc, chỉ không đưa lên repo. Tài liệu public duy nhất là `README.md` (cài đặt + sử dụng) ở root. `[Confirmed: chủ repo, 2026-12-23]`
- Đổi hành vi app → cập nhật `README.md` trong cùng PR (thay cho GUIDE/HELP trên repo).
- Repo public: email commit noreply, `user.name` là handle GitHub; chạy sub-agent `security-reviewer` + `security-check.sh` + `cargo audit` trước mỗi lần push.
