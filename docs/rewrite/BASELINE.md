# BASELINE — số liệu trước rewrite (Node.js + MongoDB)

Ghi tại: 2026-12-13, nhánh rewrite/backend, mã nguồn gốc ecba273 (main).
Mục đích: so sánh trước/sau trên cùng hành trình thật (Strategy mục 7).

## Môi trường đo

- Máy dev Windows, Node v24.21.0, MongoDB 7 chạy Docker (cổng 127.0.0.1:27017), database test riêng pt-brain-baseline-test (không dùng DB dev pt-brain).
- Server Node cũ ở cổng 4100, NODE_ENV=development, SERVE_CLIENT=false.
- Script đo: scripts/baseline-measure.mjs (đăng ký user mới, seed 1 bản ghi BodyLog ngày 2026-12-01, warmup 3 lần, đo 30 lần mỗi endpoint, đo qua loopback localhost).

## Kết quả latency (ms) và payload trung bình — lượt đo chính thức

| Endpoint | p50 | p95 | avg | Payload TB |
| --- | --- | --- | --- | --- |
| GET /api/health | 2.3 | 3.6 | 2.5 | 103 B |
| GET /api/me (có cookie) | 5.3 | 6.3 | 5.2 | 431 B |
| GET /api/metrics?days=3650 (1 bản ghi) | 7.0 | 12.3 | 7.5 | 272 B |
| POST /api/calc/bmr {male,80kg,180cm,30t} | 5.7 | 7.4 | 5.8 | 135 B |
| POST /api/calc/one-rep-max {100kg,5 reps} | 5.3 | 6.7 | 5.4 | 233 B |

Lưu ý: số liệu loopback, DB gần như rỗng — chỉ dùng để so sánh tương đối với bản Rust cùng script ở cùng điều kiện, không phải số production/Render.

## Test trước rewrite

| Bộ test | Kết quả |
| --- | --- |
| npm run test:unit (không cần Mongo) | 50 file, 379 test passed |
| npm --prefix server test (đầy đủ, Mongo test) | 55 file, 426 test passed |

## Chưa đo ở P4 (sẽ đo ở lát tương ứng)

- Thời gian job tóm tắt PDF và chi phí AI mỗi tác vụ: đo ở S6 với cùng fixture PDF, qua fake upstream (không gọi AI thật) — ghi thêm vào file này khi S6 xong.
- Latency của các endpoint còn lại: đo thêm bằng chính script này (mở rộng danh sách endpoint) khi lát đó xong.

## Cập nhật S6 (2026-12-13)

- Job tóm tắt với fake AI loopback: ready ngay trong lần poll đầu (thực tế phụ thuộc AI thật, timeout cấu hình AI_TIMEOUT_MS=180s/lượt, trần job 15 phút). Đo với AI thật để chốt chi phí ở môi trường production.
- Mỗi job tóm tắt ghi usage vào aiusages (tokensIn/tokensOut/costUsd cộng dồn từ facts+writer+repair); quota chặn trước khi gọi AI theo từng kind/người dùng/ngày.
- PDF: pdf-extract theo trang (marker [[page N]]), giới hạn 150 trang / PDF_MAX_MB; xuất PDF bằng printpdf + NotoSans nhúng.
