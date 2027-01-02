# Dữ liệu chuyển động cơ & vai trò cơ (tĩnh)

Hai file dữ liệu tĩnh, không cần API/DB, dùng cho mục **Chuyển động cơ** trong `/muscles` và chip vai trò cơ trong Thư viện bài tập:

- `muscle-movements.json` (122 KB): **44 "Chuyển động từng phần cơ"** — nguồn tham chiếu ghi trong từng mục (`nguon`). Mỗi mục đã nối với concept FMA của BodyParts3D 4.0 (`fma`, `atlasElements`) và slug cơ Exsmart (`slugs`), đồng thời chứa danh sách bài tập tham khảo (`lienKet`).
- `exercise-seed-roles.json` (176 KB): **vai trò cơ chi tiết** (chính / phụ / đối kháng / ổn định) cho **56/110** bài tập seed Exsmart, đối chiếu từ 144 bài của Anatomy for PT (khớp tên chắc chắn hoặc soát thủ công) và chuyển động cơ liên quan. Chỉ là thông tin tham khảo thêm, không thay thế dữ liệu huấn luyện chính thức.
- `exercises-movements.json` (172 KB): 144 bài tập (mã trùng rig engine) kèm các bước thực hiện, lưu ý/lỗi/dấu hiệu dừng, key cơ theo vai trò và `muscleNames` tiếng Việt — dùng cho Phòng chuyển động 3D (`/movements`). Tài nguyên model/engine của phòng này nằm ở `client/public/movements/`.

## Nguồn & giấy phép

- Nội dung chuyển động cơ, vai trò cơ và nguồn tham khảo: **Anatomy for PT** (TikTok `@eskayvifit`). Giọng đọc, logo, mũ lễ tri ân không nằm trong bộ dữ liệu này.
- Mã concept FMA và tên cấu trúc: **BodyParts3D 4.0** (Database Center for Life Science, CC BY 4.0).
- Kiểm tra lại giấy phép trước khi dùng thương mại ngoài phạm vi nội bộ — xem tài liệu phân tích `docs/03-ap-dung-vao-exsmart.md` (mục 8) trong bộ kết quả trích xuất.
