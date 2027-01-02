# Phòng chuyển động 3D — tài nguyên engine rig

Thư mục này chứa model + dữ liệu khung xương để engine rig của Anatomy for PT dựng hoạt ảnh 144 bài tập và 44 chuyển động cơ trong Exsmart:

- `anatomy-for-pt.glb` (5,9 MB): model giải phẫu 935 mesh / 1.779 node, mỗi node có `extras {t, b, h, l}` (tên cấu trúc, bên, loại, lớp cơ).
- `khop.json` (212 KB): 66 khớp, vị trí nghỉ, bảng gắn xương/cơ và đường trục cơ (`soi`).
- `khopbin.bin` (2 MB): dữ liệu quyền số/điểm bám đã giải nén cho rig.

Engine thực thi (Three.js bundle + lõi rig + wrapper Exsmart) được sinh từ `Anatomy-for-PT.html` bởi `anatomy-extract/scripts/build-movement-engine.mjs` và nằm ở `client/src/pages/movements/engine/movementEngine.generated.js`.

## Nguồn & giấy phép

- Model & dữ liệu khung (sau khi chỉnh sửa): **CC BY-SA 4.0** — kế thừa BodyParts3D 4.0 (CC BY 4.0), Z-Anatomy (CC BY-SA 4.0, Kousaku Okubo, Gauthier Kervyn), Brainder (CC BY-SA 3.0, Anderson Winkler), Cranial Nerves and Foramina (University of Dundee CAHID, CC BY 4.0), nqwrc/3d-anatomy. Khi dùng/ảnh/video phái sinh cần giữ ghi công đầy đủ và share-alike.
- Three.js: MIT (Copyright 2010–2026 Three.js Authors).
- Engine rig, hoạt ảnh, nội dung bài tập/chuyển động: từ Anatomy for PT (TikTok `@eskayvifit`). Giọng đọc, logo VIFIT Active, mũ lễ tri ân N1 không nằm trong thư mục này.
- Cần xác nhận quyền từ tác giả trước khi dùng thương mại chính thức (xem tài liệu phân tích `docs/03-ap-dung-vao-exsmart.md` mục 8).
