# QUEUE — hàng đợi rewrite Rust (việc xong thì xoá, không tích lịch sử)

Plan gốc: docs/REWRITE_RUST_PLAN.md

## Chuẩn bị (Mục 3 của plan)
- [x] P1 Duyệt quyết định D1-D6 (Mục 12) — đã khóa plan v2
- [x] P2 Toolchain Rust bằng Docker (D6): rust:1-slim = rustc 1.100.1; spike hello-Axum + mongodb 3.11 biên dịch và chạy trong container, /api/health đúng envelope
- [x] P3 Baseline test cũ: unit 50 file/379 passed; đầy đủ 55 file/426 passed (DB pt-brain-baseline-test)
- [x] P4 Đo baseline vào docs/rewrite/BASELINE.md + scripts/baseline-measure.mjs (job PDF/chi phí AI đo ở S6)
- [x] P5 Golden fixture S2/S4: server/tests/fixtures/calculators.json (37 case) + sm2.json (chuỗi 5 bước). Planner trích ở đầu S3
- [x] P6 Dựng khung verify theo plan khi bắt đầu M0 — scripts/verify.ps1 là gate duy nhất

## M0 kho gọn
- [x] Crate Axum tối thiểu: config, tracing, health/live/ready, AppError, CSRF guard — server container healthy, curl đúng envelope cũ
- [x] MongoDB driver + db/indexes cho users/sessions (giữ DB hiện tại), codegen schemars+ts-rs — index cũ nhận diện đúng spec, $jsonSchema validator đã áp (users warn, sessions error)
- [x] docker-compose bản Rust (mongo+test replica set rs0, init idempotent), scripts/verify.ps1 + check-bounds, cập nhật AGENTS.md
- [x] Xoá server/ Node khỏi nhánh (228 file, giữ lại tests/fixtures) sau khi fixture đã trích; graphify update

## Lát dọc (mỗi lát: unit + integration Mongo thật + browser journey + đọc độc lập nếu nhạy cảm)
- [x] S1 Auth + Me: email/password + Google OAuth, session đa thiết bị + grace rotation, lockout 5 lần, quên/đặt lại mật khẩu, quản lý phiên, xóa tài khoản (20 collection + file). E2E: health xanh; auth qua UI vào được /dashboard (heading dashboard chờ API metrics của S2). Review bảo mật độc lập: 0 critical; H1 XFF, M1-M4, L1-L7 đã sửa các mục mới phát sinh, mục kế thừa từ Node ghi trong commit.
- [x] S2 Body metrics + Calculators: engine port shared/calculators (37 golden fixture xanh), metrics list/summary/upsert + export CSV + anh tien trinh (disk/GridFS), calc 14 loai + lich su. Export PDF de S7. E2E auth+health xanh toan bo.
- [x] S3 Training: seed 110 bai tap (idempotent), programs CRUD + suggest quy tac + volume/apply-changes/suggestions, workouts strength+cardio + progression. suggest-ai/evaluate de S6 (501). Golden fixture planner/cardio/metrics/applchanges.
- [x] S4 Learning: curriculum cay bai/tiendo/quiz cham code (73 bai JSON nhung + validate fail-fast), flashcards SM-2, notes/terms, learning hub recommendations/next/summary/apply/dismiss/track. quiz-ai/ask/stream + /quizzes de S6 (501).
- [x] S5 Nutrition: meals tay + anh, meal-plans CRUD tay + adherence/reviews list (targets tinh bang code cho plan ai), barcode cache 30d/7d + OFF fake upstream trong test, favorites dish/meal. AI estimate/suggest/review de S6 (501).
- [x] S6 Research + AI: pipeline tóm tắt 3 bước (facts→writer→verify, lock+heartbeat+resume) với pdf-extract theo trang, SSE ask/chat (summary/lesson/muscle), vision (meal/body-assessment), quota nguyên tử, finder đa nguồn + synthesize + graph + legal fulltext, program/meal-plan AI, export MD/PDF/dịch/trích dẫn. PDF spike: pdf-extract đọc đúng text/trang trên fixture tự sinh. Test: fake AI/research loopback (wiremock-axum), quota chặn trước khi gọi AI, resume job dở sau restart, apply-to-plan bị chặn khi chưa kiểm chứng.
- [x] S7 Hoàn thiện: export PDF metrics/summaries đủ; backup Mongo giữ scripts/backup-mongo.ps1 + drill restore vào DB tạm; deploy D5 chốt Docker 1 container (server Rust phục vụ cả SPA tĩnh SERVE_CLIENT + CLIENT_DIST_DIR, render.yaml runtime docker, Dockerfile build client+rust); CI viết lại (.github/workflows/ci.yml: cargo gate + client + Playwright + docker build); tài liệu README/docs/DEPLOY.md cập nhật, Sentry server ghi rõ chưa tích hợp; cắt dấu vết Node ở root package.json. Smoke trên bản copy DB thật + verify lần cuối trước khi merge.
