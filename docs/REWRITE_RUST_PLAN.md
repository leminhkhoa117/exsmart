# PT Brain — Plan rewrite backend Node.js sang Rust (Axum)

- **Nhánh:** rewrite/backend (tạo từ main @ ecba273)
- **Ngày lập:** 2026-12-13
- **Trạng thái:** BẢN PLAN v2 — ĐÃ KHÓA 2026-12-13 (D1-D6 đã duyệt, xem Mục 12)
- **Đích:** Rust + Axum/Tokio + MongoDB (driver chính thức mongodb 3.x), modular monolith một binary, giữ nguyên client React + Vite
- **Áp dụng:** strategy 8 mục của chủ dự án (kiểm kê 4 nhóm → khung tối thiểu → lát dọc → dữ liệu → gate → tài liệu/quy trình → đo lường → mốc M0–M4)
- **Nguyên tắc gói gọn:** chẩn đoán trước khi viết lại; giữ cam kết, bỏ cấu trúc cũ; một nguồn sự thật cho hợp đồng dữ liệu; lát dọc chạy thật; không hạ tầng suy đoán; một gate; đo bằng số liệu.

> **Điểm lệch có chủ đích (D1/D2, chốt 2026-12-13):** strategy mục 2 gợi ý SQLx/PostgreSQL và mục 4 khuyến nghị khởi động sạch — plan này giữ nguyên MongoDB hiện tại thay vào đó. Toàn bộ hệ quả của quyết định này được xử lý ở Mục 2.3, 6 và 10. Các phần còn lại của strategy giữ nguyên.

> File này là plan sống. Hàng đợi việc chạy (ngắn) nằm ở docs/rewrite/QUEUE.md — việc xong thì xoá khỏi QUEUE, không tích lịch sử ở đây. Code, test và runtime là sự thật; docs chỉ giữ yêu cầu cấp cao và con trỏ tới code.

---

## 1. Kiểm kê: giữ gì, bỏ gì (Strategy mục 1)

### 1.0 Hiện trạng đã kiểm kê (2026-12-13)

| Hạng mục | Con số/thực tế |
| --- | --- |
| Backend cũ | server/src (Node 20+, Express 4, Mongoose 9, zod 4), ~18.805 LOC |
| Client | client/src (React 18 + Vite 5), ~40.247 LOC — GIỮ NGUYÊN |
| shared/ (dùng chung client+server) | ~18.177 LOC JS thuần (calculators, planner, SM-2, anatomy, muscles, curriculum 73 bài, nutrition config, password policy) |
| Route handlers | 135 (GET 55, POST 50, DELETE 19, PATCH 8, PUT 3) tại server/src/routes |
| Controllers / services | 21 controllers, 60 file services (research ~22 file, ai ~19 file) |
| Models | 24 Mongoose models (Phụ lục B) |
| Validation | 15 file zod ở server/src/validation |
| Test cũ | 66 file trong server/tests (đơn vị + tích hợp API + bảo mật auth), 4 spec Playwright ở e2e |
| Hạ tầng cũ | MongoDB 7 (docker-compose + Atlas), Render free (runtime node, STORAGE_DRIVER=mongo/GridFS vì không có đĩa bền) |
| Bên ngoài | AI OpenAI-compatible (opencode-go, timeout 180s, quota 30/ngày/user), Google OAuth PKCE, Resend email, PubMed/Europe PMC/OpenAlex/Crossref/Unpaywall/Semantic Scholar, Open Food Facts (barcode) |

### 1.1 Nhóm A — Cam kết lâu dài (core guarantee bắt buộc)

Mỗi guarantee phải có test bảo vệ tương ứng trong lát liên quan.

1. **Toàn vẹn và riêng tư dữ liệu:** mọi dữ liệu sức khoẻ/học tập thuộc đúng một user; không đường nào đọc dữ liệu user khác (mọi query lọc user_id, test IDOR chéo user cho từng lát).
2. **Bí mật không lộ:** mật khẩu chỉ lưu dạng băm (giữ bcrypt tương thích dữ liệu cũ; Argon2id qua rehash-on-login là nâng cấp sau — Mục 12-D4), refresh/reset token chỉ lưu hash SHA-256, không log cookie/Authorization/token, lỗi 5xx không trả message nội bộ cho client, AI key chỉ ở backend.
3. **Thu hồi phiên ngay:** access token 15 phút nhưng bị kiểm tra phiên ở DB mỗi request; đổi mật khẩu/logout toàn bộ làm mất hiệu lực ngay (authVersion), đúng hành vi requireAuth hiện tại.
4. **Chống lạm dụng và tốn phí:** rate-limit auth/login (IP + hash email, khoá 15 phút sau 5 lần sai), AI 10 req/phút + quota ngày theo user (cộng nguyên tử trong DB), barcode bị chặn nhịp upstream, CSRF bằng Origin/Sec-Fetch-Site/X-Requested-With, upload giới hạn dung lượng + MIME.
5. **Toàn vẹn dữ liệu:** MongoDB không có khoá ngoại/CHECK kiểu quan hệ nên toàn vẹn đặt bằng unique/sparse/TTL index + $jsonSchema validator cho collection chính + transaction cho thao tác nhiều collection (xoá tài khoản) + test IDOR/nhất quán ở mọi lát; xoá tài khoản xoá sạch dữ liệu + file của user; lịch sử (calc history, learning events, AI usage) là append-only/không sửa sau ghi.
6. **Chân lý có nguồn:** không tóm tắt từ abstract thay fulltext (giữ FULLTEXT_REQUIRED), AI phải trích số trang + trích nguyên văn, kết quả chưa kiểm chứng không được áp vào giáo án (needsReview) — giữ nguyên ở lát Research.
7. **Không lộ dữ liệu qua log bên thứ ba:** Sentry không nhận query string (token/OAuth), log server không ghi token đặt lại mật khẩu.

### 1.2 Nhóm B — Tài sản thiết kế: GIỮ NGUYÊN 100%

- Toàn bộ client/: React app, DESIGN.md tokens (ink/paper/pine..., font Source Serif 4 / Be Vietnam Pro / Roboto Mono), components, Liquid Glass, Theme Studio, Human Atlas 3D, ảnh curriculum + ATTRIBUTION, logo PT Brain.
- PRODUCT.md (người dùng, nguyên tắc sản phẩm, WCAG AA) là ràng buộc cho mọi lát.
- Rewrite chỉ được đụng client/src/api theo từng lát (kiểu dữ liệu sinh tự động), không đổi hành vi UI.

### 1.3 Nhóm C — Kiến thức nghiệp vụ: trích thành tài liệu + fixture + test

Không bê nguyên code JS sang. Mỗi khối dưới đây viết lại thành module Rust thuần (không I/O), có golden fixture đối chiếu hành vi cũ (chạy logic JS cũ lấy input/output mẫu, ghi JSON vào server/tests/fixtures, test Rust assert trùng):

- shared/calculators (1RM, BMR/TDEE, macro, Navy, LBM, FFMI, BMI, HR zones, volume, MA7) + shared/config/nutrition (ngưỡng) + shared/analytics/warnings.
- shared/training/planner (split, prescription, progressive overload, deload) + cardio.
- shared/learning/sm2 (thuật toán ôn tập), shared/learning/contexts (metadata 73 bài).
- shared/curriculum: 6 module/73 bài + đáp án quiz — chuyển thành dữ liệu JSON (sinh một lần từ shared bằng script dev, commit output JSON, Rust nhúng bằng include_str). Client vẫn giữ shared để render.
- shared/muscles (59 cơ) + shared/anatomy: dữ liệu tham chiếu; server chỉ cần cho MuscleChat — chuyển JSON tương tự.
- Luật validation trong server/src/validation (15 file) — chuyển thành ràng buộc kiểu Rust + validator + JSON Schema (Mục 2.4), không dịch máy móc từng dòng zod.
- Luật research: chính sách SSRF (accessPolicy), xếp hạng relevance/ranker, probe OA, trích dẫn (citations), định dạng export — bằng chứng là 66 file test cũ; các mẫu server/tests garcia-lopez-2010, morton-2018, ralston-2017, schoenfeld-2019, steves-2016 giữ lại làm fixture đầu vào cho lát Research.
- Prompt AI (services/ai) + PROMPT_VERSION: coi là kiến thức nghiệp vụ — chuyển template prompt vào module ai/prompts của Rust, có test kiểm cấu trúc (đủ trường, đúng version), không bê logic gọi API.

### 1.4 Nhóm D — Code/spec cũ: chỉ tham khảo

- Express routes/controllers, Mongoose schemas, multer/pino/bcryptjs/jsonwebtoken/express-rate-limit: đọc để hiểu hành vi, KHÔNG dịch từng file. Chỉ dùng lại khi đã đánh giá với nhu cầu cụ thể. Hai điểm giữ vì client đang bám vào: cấu trúc cookie pt_access/pt_refresh/pt_oauth và envelope response {data}/{error:{code,message,details}} (Mục 2.4).
- Lưu trữ cũ duy nhất là git history (nhánh main). Không tạo thư mục legacy/ trong cây code — agent/người sẽ đọc lẫn sang nó.
- Hệ quả lên thứ tự làm việc: M0 xoá server/ Node trên nhánh rewrite SAU KHI đã trích xong fixture của lát đầu. Trước mốc đó server/ cũ còn nguyên để chạy baseline và sinh fixture.

---

## 2. Quyết định kiến trúc (đã tra docs.rs/crates.io ngày 2026-12-13)

### 2.1 Hình dạng hệ thống

- **Một binary modular monolith:** crate pt-brain-server trong server/, chạy Tokio multi-thread. Không microservice, không message bus, không job queue ngoài tiến trình, không Redis/cache riêng khi chưa có bằng chứng cần (strategy mục 3).
- **MongoDB giữ nguyên** (local/Atlas hiện tại) qua driver chính thức mongodb 3.11.0 trên Tokio — dữ liệu, tài khoản và file GridFS cũ dùng tiếp, không chuyển đổi. Collection lồng nhau (Summary.content, MealPlan 7 ngày, Program days...) port từ Mongoose schema thành serde struct gần 1-1; ràng buộc đặt bằng index + validator + transaction trong code (Mục 2.3, 6).
- **Client SPA giữ nguyên**, nói qua /api như cũ. SSE giữ đúng format event delta|done|error + data JSON vì client/src/api/sse.js đang đọc format này.

### 2.2 Stack crate (ổn định mới nhất tại ngày tra, ghim bằng Cargo.lock)

| Nhóm | Crate (version crates.io 2026-12-13) | Vai trò / lý do |
| --- | --- | --- |
| Web | axum 0.8.9 | Router/handler/extractor; routing dùng cú pháp {id} (KHÔNG còn :id như Express) |
| Middleware | tower-http 0.7.1 (+ tower 0.5.3) | Cors, Compression, TraceLayer, SetSensitiveHeaders, CatchPanic |
| Runtime | tokio 1.54.2 (macros, rt-multi-thread, fs, process, signal) | spawn job nền; spawn_blocking cho việc nặng CPU (parse PDF) |
| DB | mongodb 3.11.0 (features mặc định dns-resolver, rustls-tls) + bson 3.1.0 | Driver chính thức MongoDB cho Rust, async trên Tokio, hỗ trợ GridFS; cần Rust từ 1.94.1, MongoDB từ 4.4 |
| Serde/schema | serde 1.0.230, serde_json 1.0.157, schemars 1.2.3 | DTO một nguồn → JSON Schema |
| Sinh TS | ts-rs 12.0.1 | Cùng DTO Rust → kiểu TypeScript cho client (2.4) |
| Validation | validator 0.21.0 (chốt ở spike M0; phương án thay: garde 0.23.0) | Validate DTO ở biên; luật nghiệp vụ thuần nằm ở module domain |
| Auth | jsonwebtoken 12.0.0 (HS256 như cũ), bcrypt 0.19.3 | Giữ định dạng JWT/cookie; bcrypt tương thích trực tiếp hash bcryptjs cũ trong Mongo nên tài khoản cũ đăng nhập ngay (D4). Argon2id 0.6.0 là nâng cấp sau bằng rehash-on-login |
| HTTP client | reqwest 0.13.5 (rustls-tls, json, stream) | AI/Google/Resend/research APIs/OpenFoodFacts, timeout từng upstream |
| Log/đo | tracing 0.1.44, tracing-subscriber 0.3.23 (json + env-filter) | Thay pino; span theo request, redaction token/cookie như cũ |
| Error tracking | sentry 0.49.6 (+ sentry-tower nếu cần) | Tương đương @sentry/node, tắt khi không có DSN |
| Rate limit | tower-governor 0.8.0 | Thay express-rate-limit, in-memory theo tiến trình (ghi rõ hạn chế 1 instance) |
| Thời gian/ID | chrono 0.4.46, uuid 1.29.3 (v4 mặc định; cân nhắc v7 ở M0) | date, khoá chính |
| Tiền/số | rust_decimal 1.43.0 + Decimal128 của bson | costUsd tính bằng Decimal ở tầng app rồi lưu Decimal128 — không dùng f64 cho tiền |
| PDF/XML/HTML | pdf-extract 0.12.1 (trên lopdf 0.48.0), printpdf 0.13.1, quick-xml 0.42.0, scraper 0.29.0 | Chỉ chốt ở lát Research sau spike với fixture PDF thật (Mục 10) |
| Test | wiremock 0.6.5, mockall 0.15.0, axum-test 21.1.0 (tuỳ chọn) | Fake upstream loopback; tích hợp dùng MongoDB test thật (container riêng, database pt-brain-test) |

### 2.3 Đặc thù Axum/MongoDB driver phải tuân thủ (từ docs.rs bản đang dùng)

- Handler là async fn nhận extractor theo thứ tự: State, Path/Query/Json/headers/cookies TRƯỚC, **Multipart LUÔN CUỐI** (nó tiêu thụ body). Upload PDF/ảnh đặt DefaultBodyLimit theo route (mặc định Axum 2MB — PDF cần PDF_MAX_MB=20MB, ảnh 8–10MB).
- State: một AppState (clone rẻ: mongodb::Client/Database, reqwest::Client, Arc của Config) bọc Arc, chia sẻ qua State extractor; module con dùng FromRef.
- Lỗi: một enum AppError (thiserror) implement IntoResponse, map lỗi DB/validation/upload/AI thành đúng mã code cũ (VALIDATION_ERROR, DUPLICATE_KEY→409, INVALID_ID, UPLOAD_ERROR, PAYLOAD_TOO_LARGE, RATE_LIMITED...). 5xx không phải AppError có chủ đích thì message generic.
- SSE: axum response sse::Sse với stream Item=Result(Event, Infallible), bật KeepAlive; giữ event delta/done/error như client.
- Middleware bằng tower layer (from_fn cho CSRF/rate-limit/auth theo từng nhóm route — KHÔNG auth toàn cục vì /health và /auth không cần).
- Mongo driver: Client::with_uri_str(MONGO_URI) → Database → Collection với serde struct (ObjectId làm _id). Không có Mongoose schema/hook: logic băm mật khẩu, backfill hasPassword/googleLinked... chuyển vào service Rust và chạy lúc khởi động như bản cũ ở config/db.js.
- Index là code: lúc khởi động tạo lại idempotent toàn bộ index (unique/sparse/TTL/text); unique index bị drift (dữ liệu cũ trùng) thì fail-fast kèm log rõ, không âm thầm chạy tiếp. Bổ sung $jsonSchema validator cho collection chính khi chốt schema từng lát.
- Transaction đa-collection chỉ chạy khi Mongo là replica set (Atlas mặc định có; local standalone KHÔNG có) → docker-compose bản rewrite chạy mongo:7 dạng single-node replica set rs0 cho dev/test.
- GridFS: dùng GridFsBucket của driver, namespace uploads + tên kind/filename như fileStore.js hiện tại; Range/HEAD/416 port nguyên logic sendStoredFile.
- Query dựng bằng bson doc!/aggregation pipeline: sai tên field chỉ lộ lúc chạy test — bù bằng integration test phủ mọi endpoint của lát và struct khi đọc dữ liệu cũ chấp nhận field thừa (không sập vì document lịch sử).
- Việc nặng CPU (parse/giải nén PDF, tạo PDF) chạy trong spawn_blocking, không chạy trong async handler.
- Graceful shutdown: tokio::signal (SIGINT/SIGTERM) đóng listener, job dở được đánh dấu để khởi động lại resume (bài học từ resumeInterruptedSummaries + SummaryJobLock).

### 2.4 Hợp đồng dữ liệu một nguồn (strategy mục 2)

- DTO Rust (serde + schemars JsonSchema + ts-rs TS) là nguồn duy nhất. Sinh ra: (1) JSON Schema từng DTO (commit, CI kiểm tra đã sinh lại chưa bằng chạy codegen rồi git diff --exit-code), (2) kiểu TS client/src/api/generated.ts.
- Giữ envelope cũ để client không sửa hàng loạt: thành công {data: ...}, lỗi {error:{code,message,details?}}, health {data:{ok,service,db,uptimeSec,time}}.
- Sinh codegen bằng binary phụ nhỏ xtask (cargo run -p xtask -- codegen), không viết script shell rời rạc.
- OpenAPI/utoipa 6.0.0: KHÔNG làm ở M0–M3 (tránh annotation trùng DTO). Chỉ cân nhắc ở M4 nếu cần tài liệu API công khai (D3).

### 2.5 Cấu trúc module Rust

    server/
      Cargo.toml            # một crate, binary pt-brain-server
      (không có migrations SQL — ràng buộc nằm ở src/db/indexes.rs + validator trong code)
      src/
        main.rs             # config → connect Mongo + tạo index → resume jobs → serve
        lib.rs  app.rs      # Router + tower layers (Cors/Trace/Compression/CSRF)
        config.rs           # env fail-fast (tương đương config/env.js)
        error.rs            # AppError → JSON {error}
        db.rs               # MongoDB Client/Database, ping có timeout cho /ready (chi tiết index xem db.rs)
        contract/           # DTO dùng chung sinh schema/TS
        auth/               # tokens (JWT/cookie), session, google oauth, mailer, password
        me/                 # hồ sơ, đổi mật khẩu, quản lý phiên, xoá tài khoản, ai-usage
        body/               # BodyLog/metrics, ảnh, export CSV/PDF
        calc/               # máy tính (logic thuần từ shared/calculators) + lịch sử
        training/           # exercises, programs (+planner thuần), workouts
        learning/           # curriculum, flashcards (SM-2 thuần), quizzes, notes, terms, events, recommendations
        nutrition/          # meals, meal-plans, foods/barcode, favorites
        research/           # papers, finder, metadata clients, summaries pipeline, citations, exports
        ai/                 # client OpenAI-compatible (stream+non-stream), quota, prompts
        files/              # lưu/đọc file user (disk local), Range cho PDF
        jobs/               # job tóm tắt chạy nền + resume sau restart
      tests/                # integration theo lát, chạy với MongoDB thật
        fixtures/           # golden input/output trích từ logic cũ

Ranh giới (kiểm tra tự động ở gate): handler mỏng (extractor + gọi service + map lỗi), logic thuần không I/O/DB, truy vấn DB nằm trong module của lát đó, không module nào import chéo handler của module khác.

### 2.6 Hạ tầng nền tối thiểu (strategy mục 2)

- GET /api/health: ping DB (timeout 2s) → 503 nếu DB down, giữ format cũ; GET /api/health/live: chỉ process. Bổ sung GET /api/ready (DB ping OK) cho healthcheck Docker/Render.
- Lỗi có kiểu dạng JSON thống nhất; không trả bí mật ra client (1.1-2).
- Dev cách ly: docker-compose bản rewrite giữ mongo:7 nhưng chạy dạng single-node replica set rs0 (loopback 27017 như cũ, cùng database pt-brain và dữ liệu dev hiện tại); test dùng Mongo riêng cổng 127.0.0.1:27018 với database pt-brain-test (được phép drop database test này giữa các suite — phạm vi đã duyệt sẵn, không đụng DB dev). Fake loopback cho AI/Resend/Google/OpenFoodFacts/research APIs khi test (7.3). Không test nào gọi AI/email thật.
- .env.example GIỮ NGUYÊN ánh xạ cũ (Phụ lục C): MONGO_URI giữ nguyên tên và giá trị, JWT_*, AI_*, GOOGLE_*, RESEND_*, CLIENT_ORIGIN không đổi — người vận hành không phải học lại cấu hình.

---

## 3. Chuẩn bị (trước M0)

| # | Việc | Kết quả kiểm chứng |
| --- | --- | --- |
| P1 | Duyệt Mục 12 (D1–D6) | Quyết định chốt bằng văn bản trong file này |
| P2 | Cài toolchain: rustup stable (ghim rust-toolchain.toml), rustfmt, clippy; kiểm tra linker Windows (MSVC cần Visual Studio Build Tools) build bằng Docker theo D6 (driver mongodb 3.11 cần Rust từ 1.94.1 — ghim toolchain đủ mới ngay từ đầu) | cargo --version chạy được; hello-Axum biên dịch + chạy mẫu (không commit) |
| P3 | Chạy baseline npm run test:unit trên Node cũ | Kết quả xanh ghi lại; test đỏ sẵn thì ghi rõ để không đổ cho rewrite |
| P4 | Đo baseline (Mục 8) trên Node+Mongo hiện tại | docs/rewrite/BASELINE.md có số latency các endpoint chính, payload, thời gian job mẫu |
| P5 | Trích golden fixture lát đầu (shared/calculators + SM-2 + planner) từ code JS cũ | JSON fixture commit vào server/tests/fixtures (trước khi xoá server Node) |
| P6 | Dựng QUEUE.md theo lát S1..S7 | Hàng đợi ngắn, mỗi lát một khối việc (đã có bản đầu trong docs/rewrite/QUEUE.md) |

Exit criteria: toolchain biên dịch được Axum tối thiểu (local hoặc Docker), baseline test+metric đã có, fixture lát đầu đã trích.

---

## 4. M0 — Kho gọn: khung, gate, core guarantee (strategy mốc 1)

Phạm vi M0 (không nghiệp vụ người dùng ngoài health):

1. Thay server/ Node bằng crate Rust tối thiểu (client/, shared/ giữ cho client): main khởi động, config fail-fast, tracing JSON, graceful shutdown.
2. Axum: /api/health (ping DB timeout), /api/health/live, /api/ready; AppError thống nhất; tower Cors/Compression/Trace/CatchPanic; CSRF guard chuyển nguyên luật cũ sang middleware (Origin/Sec-Fetch-Site/X-Requested-With, nới localhost/LAN chỉ ngoài production).
3. Kết nối MongoDB bằng driver chính thức với MONGO_URI hiện tại (giữ database pt-brain, dữ liệu cũ nguyên vẹn): db/indexes.rs tạo idempotent toàn bộ index của users/sessions + $jsonSchema validator cho users/sessions; chạy lại các backfill khởi động cũ (hasPassword/googleLinked) bằng update tương đương có log số bản ghi. Không migration SQL, không xoá dữ liệu.
4. Hợp đồng: contract/ với DTO mẫu (HealthResponse, UserProfile, AppErrorBody), xtask codegen sinh JSON Schema + client/src/api/generated.ts; CI kiểm tra freshness.
5. Gate scripts/verify (PowerShell dev + cùng lệnh CI) theo Mục 7.1.
6. docker-compose rewrite: mongo:7 single-node replica set rs0 (loopback 27017 như cũ) + mongo-test (27018); server build đa tầng (rust slim → debian-slim runtime, user không root), healthcheck /api/ready. render.yaml chưa đụng ở M0 (D5 ở M4).
7. Cập nhật AGENTS.md: mục Rust (build/test, quy tắc index khởi động (idempotent, fail-fast khi drift), graphify update sau khi sửa code).
8. Xoá server/ Node khỏi nhánh rewrite ở commit cuối M0 (đã trích fixture P5). Client chạy qua Vite proxy trỏ cổng Rust.

Exit: curl /api/health trả db up; verify xanh; client mở được qua proxy; graphify update đã chạy.

---

## 5. Lát dọc S1..S7 (strategy mục 3)

Quy tắc mỗi lát: luồng chạy thật UI→DB, kiểm tra trình duyệt thật khi lát xong; logic thuần module riêng + unit test; handler mỏng; test tích hợp MongoDB thật; không hạ tầng trước nhu cầu; việc dài/nặng chạy nền có resume. Lát nhạy cảm (auth, riêng tư, chi phí AI, toàn vẹn) bắt buộc đọc độc lập chỉ-đọc trước khi coi xong.

### S1 — Auth + Me (nền mọi lát sau)
- Luồng: đăng ký → đăng nhập → hồ sơ → đổi mật khẩu → đăng xuất; quên/đặt lại mật khẩu (email giả lập); quản lý phiên; xoá tài khoản.
- Endpoint: /auth/* (Google cuối lát) và /me/* như routes cũ. Cookie pt_access/pt_refresh (15m/30 ngày hoặc cookie phiên), pt_oauth cho Google PKCE.
- Collection: users, sessions (xoay refresh có prev-hash grace cho 2 tab), password_resets (token_hash + expires 30 phút, dùng một lần; có thể nằm trong users như cũ).
- Logic thuần: chính sách mật khẩu từ shared/security/password.js — unit test với case cũ trong authValidation.test.js.
- Bảo mật: bcrypt tương thích hash cũ (D4), JWT HS256, extractor AuthUser kiểm session+authVersion mỗi request, rate limit auth/login/forgot bằng tower-governor (khoá IP + SHA-256(email) như cũ), lỗi đăng nhập generic chống dò email.
- Test: sai mật khẩu/counter khoá tạm 5 lần, xoay refresh (token cũ dùng lại lần hai bị từ chối, grace cho tab song song), thu hồi phiên, reset hết hạn/dùng 2 lần, xoá tài khoản kéo theo dữ liệu con, IDOR /me người khác.
- Browser: e2e/auth.spec.js xanh với Rust ở :4100.

### S2 — Body metrics + Calculators
- Luồng: nhập cân nặng hôm nay → dashboard biểu đồ + MA7 + cảnh báo → máy tính 1RM/BMR/TDEE... → lịch sử tính.
- Endpoint: /metrics/* (gồm export.csv), /calc/*; ảnh tiến trình cuối lát.
- Collection: body_logs (unique user_id+date, computed snapshot lúc ghi), calc_histories append-only.
- Logic thuần: port shared/calculators + warnings; golden fixture P5 xanh 100% trước khi nối handler.
- Test: upsert 1 bản ghi/ngày, CSV đúng format cũ, snapshot không đổi khi công thức đổi, xoá lịch sử từng mục/toàn bộ.

### S3 — Training
- Luồng: tạo giáo án wizard (hoặc suggest thuần) → log buổi tập → progression/volume theo nhóm cơ.
- Endpoint: /exercises, /programs/* (suggest, suggest-ai ở S6, CRUD, volume, suggestions, apply-changes, evaluate/evaluations ở S6), /workouts/*.
- Collection: exercises (seed 105 bài idempotent từ dữ liệu seed/exercises.js cũ, upsert theo slug lúc khởi động hoặc xtask seed), programs (days/exercises/cardio JSONB có DTO chặt), workout_sessions (sets JSONB, computed lúc ghi).
- Logic thuần: shared/training/planner + programService/programMetrics tương đương thuần.
- Test: overload/deload với fixture; transaction tạo giáo án gán đúng user.

### S4 — Learning
- Luồng: đọc bài → quiz chấm điểm → tiến độ/mastery; ôn flashcard đến hạn; notes/terms; trang gợi ý học tiếp.
- Endpoint: /curriculum/* (tree, lesson, progress, quiz; quiz-ai/ask/stream ở S6), /flashcards/*, /notes, /terms, /learning/* (recommendations, next, summary, apply, dismiss, track). /quizzes thuộc S6 (AI).
- Collection: curriculum_progresses (unique user+slug, mastery=60% quiz tốt nhất + tối đa 40 điểm hành động như cũ), flashcards SM-2, learning_events append-only (TTL index 180 ngày như cũ), notes, terms.
- Dữ liệu: bài học JSON nhúng từ shared (1.3); server validate dữ liệu bài lúc khởi động fail-fast như validateCurriculumLessons cũ.
- Test: chấm quiz theo đáp án trong dữ liệu bài; SM-2 fixture; recommendations không lộ user khác.

### S5 — Nutrition
- Luồng: tra mã vạch → lưu món yêu thích → dùng lại một chạm; thực đơn 7 ngày tự tạo → kích hoạt → adherence; ghi bữa tay.
- Endpoint: /foods/barcode/:code, /foods/favorites/*, /meals/* (tay trước, AI ở S6), /meal-plans/* (CRUD tay + adherence trước, AI ở S6).
- Collection: food_cache (cache cả negative theo GTIN, TTL index trên expires_at như oa_verifications cũ), food_favorites (unique user+name+portion, items JSONB), meals, meal_plans (cycle_days đúng 7 ngày bằng DTO+CHECK), meal_plan_reviews.
- Fake: Open Food Facts loopback cho test.
- Test: quét lại barcode đã cache không gọi upstream lần hai (đếm request fake), lưu lại cùng món thì cập nhật, adherence đúng fixture.

### S6 — Research + AI (khó nhất, làm cuối nhóm tính năng)
- Luồng: dán DOI/tải PDF → job nền tóm tắt 3 bước có trích dẫn → đọc bản đã kiểm chứng → hỏi stream → xuất MD/PDF/dịch; tìm kiếm + tổng hợp nghiên cứu.
- Endpoint: /summaries/* (export.md|pdf, export-translation.txt, citation, source.pdf Range, retry, review, apply-to-plan, ask + ask/stream, xoá chat, PATCH meta), /papers/*, /research/search|synthesize|fulltext|graph, stream curriculum/muscles, /quizzes, /body-assessments vision, các đầu AI của S3/S5 (/programs suggest-ai/evaluate, /meal-plans suggest-ai/reviews, /meals estimate).
- Job nền: summary status=processing + progress trong DB, spawn tokio task (parse PDF trong spawn_blocking), giữ nguyên cơ chế SummaryJobLock: insert document khoá unique theo (user_id, cache_key) + TTL index expires_at, release tường minh trong finally như cũ, khởi động resume job processing dở (hết khoá thì failed) — tương đương resumeInterruptedSummaries cũ.
- AI client: reqwest tới AI_BASE_URL OpenAI-compatible; non-stream cho pipeline (timeout cấu hình, mặc định 180s), stream cho SSE; quota ai_usage tăng nguyên tử bằng findOneAndUpdate với $inc + upsert theo (user_id, dateKey) — tránh race read-modify-write; ghi token + costUsd (Decimal128) cùng thao tác.
- Research clients: PubMed E-utilities, Europe PMC (XML quick-xml), OpenAlex, Crossref, Unpaywall, Semantic Scholar — mỗi upstream một module mỏng, timeout 10s, User-Agent polite pool theo CONTACT_EMAIL, chính sách SSRF port nguyên luật + test từ researchAccess.test.js. PDF: spike chốt thư viện trích text với 5 PDF mẫu cũ trước khi viết pipeline (Mục 10-R1).
- Fake: AI/research/email giả lập loopback (wiremock), fixture XML/JSON từ test cũ.
- Test: PDF mẫu → facts có số trang; bản chưa kiểm chứng bị chặn apply-to-plan; chạm quota thì từ chối trước khi gọi AI; SSE đúng delta/done/error; kill giữa chừng job được resume lần khởi động sau.

### S7 — Hoàn thiện + mở người dùng ngoài (strategy mốc M4)
- Đầu còn sót: ảnh BodyAssessment vision (nếu chưa ở S6), export PDF metrics/summaries, Google login nếu chưa xong S1.
- Rà soát Mục 1.1 bằng bộ test xuyên lát, rate-limit toàn diện, văn bản lưu trữ/xoá dữ liệu cho người dùng, tiếp tục backup Mongo bằng scripts/backup-mongo.ps1 hiện có + kiểm tra restore vào database tạm định kỳ như quy trình cũ.
- Deploy: chốt D5, cấu hình production (MONGO_URI như cũ, COOKIE_SECURE=true, TRUST_PROXY theo hop thật), healthcheck /api/ready, rollback = quay lại image/commit trước (lưu ý dữ liệu Mongo dùng chung với schema mới — rollback code phải tương thích ngược với dữ liệu đã ghi, serde struct khi đọc chấp nhận field thừa).
- Xoá dấu vết Node khỏi nhánh (lockfile server, Dockerfile cũ) ở commit cắt cuối; cập nhật README/DEPLOY.

---

## 6. Dữ liệu (strategy mục 4) — bản plan đã điều chỉnh theo D1

- **Quyết định D1 (chủ dự án, 2026-12-13): GIỮ NGUYÊN MongoDB hiện tại.** Không khởi động sạch, không script chuyển đổi. Rust server đọc/ghi cùng database pt-brain (local/Atlas), cùng collections, _id ObjectId như cũ; tài khoản và mật khẩu bcrypt cũ đăng nhập tiếp được ngay.
- Điểm lệch có chủ đích: strategy mục 4 khuyến nghị khởi động sạch và ràng buộc toàn vẹn trong DB quan hệ. Đánh đổi được chấp nhận: toàn vẹn = unique/sparse/TTL index (tạo bằng code lúc khởi động, idempotent) + $jsonSchema validator cho collection chính + transaction khi cần (replica set) + test nhất quán. Ghi rõ để không ai quên là Mongo không có khoá ngoại.
- Dữ liệu cũ dung sai: struct Rust khi ĐỌC chấp nhận field thừa (không đặt deny_unknown_fields) vì document cũ có thể thiếu/thừa field so với Mongoose schema; khi GHI luôn qua DTO đầy đủ. Các backfill nhẹ lúc khởi động của db.js cũ (hasPassword, googleLinked) chuyển thành update idempotent có log số bản ghi đổi.
- Schema versioning: thêm trường schemaVersion vào document mới ghi từ Rust ở các collection nghiệp vụ chính khi chốt từng lát, để đường đi tiếp/đi ngược rõ ràng.
- Thao tác phá huỷ (drop database/collection, xoá volume, xoá hàng loạt ngoài môi trường test) vẫn cần người chủ duyệt trước khi chạy. Riêng database test pt-brain-test ở cổng 27018 được phép drop giữa suite test tự động.

## 7. Kiểm thử và gate (strategy mục 5)

### 7.1 Một gate duy nhất
scripts/verify.ps1 (dev) và CI cùng lệnh, thứ tự rẻ→đắt để fail nhanh:
1. cargo fmt --check
2. Codegen freshness: xtask codegen rồi git diff --exit-code trên schema/TS đã sinh
3. cargo clippy -- -D warnings
4. cargo test --lib --bins (unit thuần, không DB)
5. cargo test --tests (integration, MongoDB test riêng cổng 27018 database pt-brain-test, tự tạo index như khởi động thường)
6. Client: lint + test:glass + build (đảm bảo không phá frontend)
7. Kiểm tra ranh giới: giới hạn kích thước file (~600 dòng, vượt thì tách module), cấm import chéo handler (danh sách module từ 2.5)
8. Playwright journey chỉ theo lô khi xong lát hoặc trên CI, không chạy sau mỗi sửa nhỏ

### 7.2 Ba lớp test mỗi lát
- **Đơn vị:** logic thuần đối chiếu golden fixture trích từ JS cũ.
- **Tích hợp:** handler thật + MongoDB thật (axum-test/reqwest vào binary test); upstream đều fake; có test quyền chéo user (IDOR) cho từng endpoint có id.
- **Trình duyệt:** giữ nguyên 4 spec Playwright (health, auth, public, muscle-chat-drag), đổi webServer trỏ binary Rust :4100. Journey mới thêm khi lát xong.

### 7.3 Môi trường giả lập
Fake loopback cho AI (JSON/SSE mẫu theo kịch bản), Resend (log link, không gửi thật), Google (token/userinfo mẫu), OpenFoodFacts (đếm request), research APIs (fixture XML/JSON). Test tích hợp mặc định trỏ về fake; không tốn tiền AI thật khi chạy test.

## 8. Đo lường trước/sau (strategy mục 7)

Định nghĩa chỉ số TRƯỚC lát đầu (đo P4 trên hệ cũ, đo lại sau từng lát lớn):
- Latency p50/p95: /api/health, /api/me, GET /api/metrics, POST /api/calc/:type (kịch bản curl lặp cố định)
- Kích thước payload trung bình các GET chính (bytes)
- Thời gian job tóm tắt một PDF mẫu đầu-cuối (s) và chi phí AI/lượt (token vào/ra, costUsd)
- Số test xanh/tổng ở gate hệ cũ vs hệ mới cùng lát

So sánh cùng hành trình, cùng dữ liệu mẫu; ghi docs/rewrite/BASELINE.md. Không suy diễn từ benchmark thư viện.

## 9. Tài liệu và quy trình (strategy mục 6)

- File này = yêu cầu cấp cao + con trỏ tới code. QUEUE.md = hàng đợi ngắn duy nhất (xong thì xoá).
- AGENTS.md cập nhật ở M0 cho người và agent (lệnh, quy tắc index khởi động idempotent/fail-fast, cổng dev/test).
- Brief mỗi lát: luồng người dùng, endpoint, bảng DB, fixture nguồn, fake upstream, tiêu chí xong, nhạy cảm cần đọc độc lập hay không.
- Agent song song: chỉ khi lát đủ lớn; mỗi agent một lát, quyền sở hữu file rõ (module riêng 2.5), worktree riêng, người điều phối review toàn bộ diff.
- Sau mỗi sửa code: graphify update . (theo AGENTS.md hiện tại).

## 10. Rủi ro chính

| # | Rủi ro | Giảm thiểu |
| --- | --- | --- |
| R1 | Thư viện PDF Rust (trích text theo trang, tạo PDF) yếu hơn pdf-parse/pdfkit | Spike đầu S6 với 5 PDF mẫu cũ; trích text bằng lopdf tự viết phần tối thiểu nếu cần; xuất PDF printpdf — chốt bằng fixture so sánh, không tin quảng cáo crate |
| R2 | Windows thiếu linker MSVC | P2 kiểm tra sớm; phương án B: build/test trong Docker Linux |
| R3 | Driver Mongo Rust không có ODM/hook như Mongoose: sai tên field trong query/pipeline chỉ lộ lúc chạy; dữ liệu cũ lệch schema có thể làm struct parse lỗi | Integration test phủ mọi endpoint của lát; struct đọc dung sai field thừa; index tạo lại lúc khởi động fail-fast kèm log; $jsonSchema validator từng collection ở lát đó |
| R4 | Quy mô 135 handler + pipeline research | Lát dọc S1→S7, Research/AI cuối; fixture/test cũ là lưới an toàn; không refactor client |
| R5 | Lệch hành vi tinh tế (cookie grace window, thông báo VN, envelope) | Giữ contract ở biên (2.4); test viết từ spec cũ (authSecurity, session) |
| R6 | Render free không đĩa bền + runtime Node | D5 ở S7: Docker image hoặc nền tảng có volume; file user tiếp tục GridFS khi STORAGE_DRIVER=mongo như hiện tại nên rủi ro nhẹ hơn — vẫn phải chốt runtime/region |
| R7 | tower-governor in-memory khác express-rate-limit | Chấp nhận 1 instance, ghi hạn chế; chuyển store DB/Redis chỉ khi đa instance thật |
| R8 | mongodb crate 3.11 đòi Rust từ 1.94.1; toolchain cũ không biên dịch được | P2 ghim rust-toolchain đủ mới ngay từ đầu; CI dùng cùng toolchain |

## 11. Lộ trình mốc (strategy mục 8)

1. **M0 kho gọn:** khung, gate, core guarantee, health/ready, hợp đồng.
2. **M1 luồng chính:** S1 Auth+Me → S2 Body+Calc chạy thật UI→DB.
3. **M2 riêng tư chủ dự án:** S3 Training + S4 Learning.
4. **M3 phủ luồng còn lại:** S5 Nutrition → S6 Research/AI.
5. **M4 mở người dùng ngoài:** S7 (bảo mật, rate limit, khôi phục tài khoản, lưu trữ/xoá dữ liệu, deploy D5).

Mỗi mốc kết thúc: verify xanh + browser journey của lát + cập nhật QUEUE.

## 12. Quyết định cần duyệt trước M0

| # | Quyết định | Khuyến nghị |
| --- | --- | --- |
| D1 | Dữ liệu | **CHỐT 2026-12-13: giữ nguyên MongoDB hiện tại**, không chuyển đổi, không khởi động sạch (Mục 6) |
| D2 | DB đích | **CHỐT 2026-12-13: MongoDB qua driver chính thức mongodb 3.11.0** (thay gợi ý SQLx/PostgreSQL trong strategy — lệch có chủ đích, lý do ở Mục 6) |
| D3 | Hợp đồng: schemars+ts-rs hay OpenAPI/utoipa? | **CHỐT 2026-12-13: schemars + ts-rs từ M0**; utoipa ở M4 nếu cần docs công khai |
| D4 | Băm mật khẩu | Giữ bcrypt (crate bcrypt 0.19) để tương thích hash bcryptjs cũ trong Mongo; Argon2id là nâng cấp tuỳ chọn sau này bằng rehash-on-login |
| D5 | Deploy sau M4 | **CHỐT 2026-12-13: chốt phương án cụ thể ở S7** (Docker image trên Render hoặc tương đương); render.yaml Node hiện tại chắc chắn thay |
| D6 | Toolchain dev | **CHỐT 2026-12-13: Docker** — máy dev không có VS Build Tools/linker MSVC (đã kiểm tra P2), toàn bộ cargo build/test chạy trong container; cài Build Tools sau nếu muốn native |

## Phụ lục A — Endpoint theo lát (từ server/src/routes hiện tại)

- Không auth: GET /health, /health/live. /auth: providers, google/start, google/callback, register, login, refresh, logout, forgot-password, reset-password.
- S1: /auth/*, /me, /me/ai-usage, /me/welcome-seen, /me/password, /me/sessions (GET, DELETE một, DELETE others), DELETE /me.
- S2: /metrics/* (GET, summary, export.csv, export.pdf, :date/photos POST, photos/:filename, :date GET/PUT), /calc/history GET/DELETE, /calc/history/:id DELETE, /calc/:type POST.
- S3: /exercises GET; /programs (suggest, suggest-ai S6, GET, POST, :id/volume, :id/suggestions, :id/apply-changes, :id/evaluate S6, :id/evaluations S6, :id GET/PATCH/DELETE); /workouts (progression/:exercise, GET, POST, :id GET/PATCH/DELETE).
- S4: /curriculum (GET tree, lessons/:slug GET, progress/:slug PUT, lessons/:slug/quiz POST; quiz-ai/ask/ask-stream thuộc S6), /flashcards (GET, POST, PATCH, DELETE, :id/review), /notes CRUD, /terms CRUD, /learning (recommendations, next, summary, lessons/:slug/apply, dismiss, track).
- S5: /foods/barcode/:code, /foods/favorites (GET, POST, :id/use POST, :id DELETE); /meals (GET, summary, manual POST, estimate S6, POST ảnh S6, :id/photo, PATCH, DELETE); /meal-plans (GET, suggest-ai S6, POST, :id/adherence, :id/reviews GET + POST S6, :id/activate, PUT, DELETE).
- S6: /summaries/* (POST multipart, GET list, :id/export.md, :id/export.pdf, :id/export-translation.txt, :id/citation, :id/source.pdf, :id/apply-to-plan, :id/review, :id/retry, :id/translate, DELETE abstract-only, DELETE :id/chat, PATCH :id, GET :id, DELETE :id, :id/ask/stream, :id/ask), /papers CRUD, /research (search, synthesize, fulltext, graph), /muscles/chat(+stream), /quizzes POST, /body-assessments/* (GET, POST ảnh vision, evidence, :id/photos/:filename, :id GET/DELETE), các stream ask của curriculum.

## Phụ lục B — Model Mongoose → collection MongoDB (24 model, giữ nguyên tên collection và _id ObjectId)

Ràng buộc “ở DB” trong Mongo = index (unique/sparse/TTL/text) tạo bằng code lúc khởi động + $jsonSchema validator cho collection chính ở từng lát. Không có khoá ngoại — quan hệ giữa collection do tầng app đảm bảo + transaction khi cần.

| Model cũ | Collection đích | Index/ràng buộc đáng chú ý (giữ như cũ) |
| --- | --- | --- |
| User | users | email unique (lowercase), googleId unique sparse |
| Session | sessions | tokenHash unique, index(userId, expiresAt); userId là ref — xoá tài khoản xoá tay trong transaction ở tầng app |
| BodyLog | body_logs | unique(userId, dateKey), computed là subdocument snapshot như cũ |
| CalcHistory | calc_histories | append-only, index(userId, date desc) |
| Exercise | exercises | slug unique, text index nameVi/nameEn như cũ |
| Program | programs | days/exercises/cardio là subdocument mảng như cũ, validate bằng DTO Rust |
| WorkoutSession | workout_sessions | sets subdocument mảng, computed như cũ |
| Paper | papers | index(userId, doi) sparse, index(userId, pmid) sparse, tags như cũ |
| Summary | summaries | content/facts là document tự do (Mixed cũ) — parse qua DTO khi đọc; status bằng enum ở tầng app |
| SummaryJobLock | summary_job_locks | unique(userId, cacheKey), TTL index expiresAt như cũ |
| OaVerification | oa_verifications | doi unique lowercase, TTL index expiresAt như cũ |
| Term | terms | unique(userId, en) |
| Flashcard | flashcards | index(userId, dueDate), trường SM-2 như cũ |
| Note | notes | paperId/summaryId/appliedToProgramId là ref nullable |
| AiUsage | ai_usages | unique(userId, dateKey), tăng nguyên tử bằng $inc upsert, costUsd lưu Decimal128 |
| BodyAssessment | body_assessments | analysis document tự do, images subdocument mảng |
| Meal | meals | analysis.items subdocument mảng như cũ |
| MealPlan | meal_plans | cycleDays subdocument mảng đúng 7 ngày (validate DTO + test); preferences subdocument |
| MealPlanReview | meal_plan_reviews | unique(userId, planId, weekStart) |
| PlanEvaluation | plan_evaluations | content document tự do |
| CurriculumProgress | curriculum_progresses | unique(userId, lessonSlug), appliedActions subdocument mảng |
| LearningEvent | learning_events | append-only, TTL index 180 ngày trên createdAt như cũ |
| FoodCache | food_cache | gtin unique, payload document như cũ |
| FoodFavorite | food_favorites | unique(userId, name, portion), items subdocument mảng |

## Phụ lục C — Biến môi trường

**Giữ nguyên toàn bộ ánh xạ cũ** từ server/src/config/env.js + .env.example (đã chốt ở D1/D2): MONGO_URI giữ nguyên tên và giá trị mặc định (mongodb://127.0.0.1:27017/pt-brain ở local, mongodb+srv qua driver khi deploy Atlas — driver bật sẵn dns-resolver). Không đổi: NODE_ENV, PORT, LOG_LEVEL, TRUST_PROXY, JWT_ACCESS_SECRET, JWT_REFRESH_SECRET, ACCESS_TOKEN_TTL, REFRESH_TOKEN_TTL_DAYS, SESSION_REFRESH_TTL_HOURS, CLIENT_ORIGIN, APP_PUBLIC_URL, COOKIE_SECURE, SERVE_CLIENT (M4 quyết lại), GOOGLE_CLIENT_ID/SECRET/REDIRECT_URI, RESEND_API_KEY, MAIL_FROM, PASSWORD_RESET_TTL_MINUTES, STORAGE_DRIVER (disk/mongo GridFS như cũ), AI_PROVIDER/BASE_URL/API_KEY/MODEL/VISION_MODEL/TIMEOUT_MS/DAILY_LIMIT_PER_USER, CONTACT_EMAIL, OPENFOODFACTS_USER_AGENT, PDF_MAX_MB, SENTRY_*. Bổ sung tuỳ chọn: RUST_LOG (độ chi tiết tracing; vẫn tôn trọng LOG_LEVEL). Production fail-fast nếu JWT secret còn giá trị mặc định — giữ luật cũ.

## Phụ lục D — Test cũ → đích đến

66 file server/tests không dịch máy móc: (a) test logic thuần → unit Rust + golden fixture (calculators, SM-2 qua learning, planner qua plan/training, relevance/crossref/oaCandidates...); (b) test API tích hợp (api, authSecurity, curriculumApi, learningApi, researchApi, resumeJob...) → integration Rust viết lại theo spec hành vi; (c) mẫu PDF/JSON trong server/tests giữ làm fixture đầu vào. Playwright e2e giữ spec, chỉ đổi lệnh khởi động server (7.2).

---

*Hết bản plan v2 (2026-12-13, đã khóa D1-D6). Chuẩn bị P1-P5 đã xong 2026-12-13 (Mục 3); tiếp theo vào M0 (Mục 4).*
