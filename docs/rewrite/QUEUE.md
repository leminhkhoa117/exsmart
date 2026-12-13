# QUEUE — hàng đợi rewrite Rust (việc xong thì xoá, không tích lịch sử)

Plan gốc: docs/REWRITE_RUST_PLAN.md

## Chuẩn bị (Mục 3 của plan)
- [x] P1 Duyệt quyết định D1-D6 (Mục 12) — đã khóa plan v2
- [ ] P2 Cài + kiểm tra toolchain Rust (local MSVC hoặc Docker), thử hello-Axum
- [ ] P3 Chạy baseline npm run test:unit trên Node cũ, ghi kết quả
- [ ] P4 Đo baseline latency/payload/job vào docs/rewrite/BASELINE.md
- [ ] P5 Trích golden fixture lát S1/S2 từ shared calculators + SM-2 + planner
- [ ] P6 Dựng khung verify theo plan khi bắt đầu M0

## M0 kho gọn
- [ ] Crate Axum tối thiểu: config, tracing, health/live/ready, AppError, CSRF guard
- [ ] MongoDB driver + db/indexes cho users/sessions (giữ DB hiện tại), codegen schemars+ts-rs
- [ ] docker-compose bản Rust, scripts/verify, cập nhật AGENTS.md
- [ ] Xoá server/ Node khỏi nhánh sau khi fixture đã trích; graphify update

## Lát dọc (mỗi lát: unit + integration Mongo thật + browser journey + đọc độc lập nếu nhạy cảm)
- [ ] S1 Auth + Me (Google OAuth ở cuối lát)
- [ ] S2 Body metrics + Calculators
- [ ] S3 Training (exercises/programs/workouts)
- [ ] S4 Learning (curriculum/flashcards/notes/terms/events)
- [ ] S5 Nutrition (meals tay, meal-plans tay, barcode/favorites) + fake OpenFoodFacts
- [ ] S6 Research + AI (job nền tóm tắt, SSE ask/chat, vision, quota) + spike PDF trước pipeline
- [ ] S7 Hoàn thiện: export, backup Mongo (giữ script hiện có), deploy D5, tài liệu vận hành, cắt Node hoàn toàn
