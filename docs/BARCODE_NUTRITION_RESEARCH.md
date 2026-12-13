# Nghiên cứu: Quét mã vạch bao bì để nạp kcal vào nhật ký ăn

Ngày nghiên cứu: 2026-12-13. Phương pháp: tìm kiếm trình duyệt (DuckDuckGo) + mở trực tiếp
tài liệu chính thức + gọi thử API thật (Open Food Facts, USDA) trong phiên làm việc này.

## Kết luận nhanh

**Không cần tự làm cơ sở dữ liệu dinh dưỡng.** API tra cứu theo mã vạch đã có sẵn, miễn phí
và dùng được ngay: **Open Food Facts API v3** (chính là nguồn mà hàng loạt API thương mại
trả tiền đang đứng trên — đã xác minh trực tiếp, xem dưới). Phần cần tự làm chỉ gồm:

1. Quét mã vạch bằng camera (dùng thư viện mã nguồn mở, không tự viết bộ giải mã).
2. Một lớp chuẩn hoá + cache mỏng phía server để tôn trọng giới hạn tần suất của nguồn dữ liệu.
3. UX nhập "đã ăn bao nhiêu gam" và đổ số liệu vào luồng ghi bữa hiện có.

Tự xây CSDL dinh dưỡng từ đầu là không khả thi (hàng triệu sản phẩm đóng gói) và không cần thiết.

## 1. Open Food Facts API (khuyến nghị dùng làm nguồn chính)

Xác minh trên tài liệu chính thức (openfoodfacts.github.io/openfoodfacts-server/api/)
và gọi thử API thật trong ngày nghiên cứu:

- Đọc sản phẩm không cần đăng nhập; bắt buộc đặt **User-Agent** định danh ứng dụng
  dạng `AppName/Version (ContactEmail)`. Team OFF khuyến khích tạo tài khoản app +
  điền form khai báo sử dụng API để tránh bị hiểu nhầm là bot.
- Giới hạn tần suất (trích nguyên văn từ tài liệu):
  - **15 req/phút/IP** cho mọi truy vấn đọc sản phẩm (`GET /api/v*/product`).
  - **10 req/phút/IP** cho tìm kiếm (`/api/v*/search`).
  - Vượt giới hạn toàn cục sẽ nhận HTTP 503; lạm dụng có thể bị ban IP.
  - Hệ quả kiến trúc: **không gọi thẳng từ client của từng người dùng theo kiểu search-as-you-type**;
    nên proxy qua server PT Brain + cache để toàn bộ người dùng chia sẻ quota theo IP server
    (15 req/phút = 900 lượt/giờ cho các mã chưa có trong cache — đủ cho quy mô hiện tại).
- Endpoint sản phẩm: `GET https://world.openfoodfacts.org/api/v3/product/{barcode}.json`
  - Trả `status:"success"` kèm `product`, hoặc HTTP 404 + `status:"failure"` khi không có mã.
  - Trường dinh dưỡng nằm ở `product.nutriments` theo **100 g**:
    `energy-kcal_100g`, `energy_100g` (kJ), `proteins_100g`, `carbohydrates_100g`, `fat_100g`…
    Một số sản phẩm chỉ có kJ → kcal = kJ / 4,184. Một số có thêm `energy-kcal_serving`…
  - `product.quantity` là chuỗi như `"400 g e"` — cần parse lấy khối lượng gói.
    `product.serving_size` có khi vắng mặt.
- Gọi thử thật (2026-12-13):
  - Nutella `3017620422003`: kcal 539/100g, protein 6,3g, carb 57,5g, fat 30,9g, có ảnh sản phẩm — khớp 100% với ví dụ trên trang docs của Calorie API (một API trả tiền, xem mục 3).
  - Mã không tồn tại `0000000000000`: HTTP 404, `status:"failure"` — xử lý "không tìm thấy" sạch sẽ.
  - Tìm "vinamilk": 119 sản phẩm, các mẫu đều có mã vạch Việt Nam (đầu 893…) và số kcal
    (ví dụ sữa chua không đường 59,8 kcal/100g; phô mai chế biến 295,8 kcal/100g).
    => **Độ phủ hàng Việt Nam có thật nhưng không đầy đủ** (dữ liệu cộng đồng đóng góp):
    kỳ vọng tỉ lệ "không tìm thấy" cao với hàng nội địa ít phổ biến. Chuỗi fallback ở mục 5 là bắt buộc.

## 2. USDA FoodData Central (nguồn phụ tìm theo TÊN, không hợp tra thẳng mã vạch)

Xác minh trên API Guide chính thức (fdc.nal.usda.gov/api-guide) + gọi thử DEMO_KEY:

- Mọi request cần **API key data.gov** (đăng ký miễn phí); khoá phải giữ bí mật phía server.
  DEMO_KEY bị giới hạn rất thấp (trang docs ghi hạn mức theo ngày cho DEMO dùng thử).
- Có dữ liệu **Global Branded Foods** với trường `gtinUpc`, `brandOwner`,
  `servingSize/servingSizeUnit`, `foodNutrients[]` (Energy nutrientId 1008, kcal).
- **Hạn chế đã kiểm chứng bằng gọi thật:** tìm kiếm theo chuỗi UPC
  (`query=049000050103&dataType=Branded`) trả **0 kết quả**, trong khi tìm theo tên
  ("Coca-Cola") trả 2.968 kết quả kèm gtinUpc dạng GTIN-14 có đệm số 0
  (`00049000050103`). Tức là endpoint search không tra thẳng theo mã vạch —
  không biết tên sản phẩm thì không dùng USDA để cứu các mã OFF thiếu được.
  Giá trị của USDA: nguồn phụ khi người dùng **gõ tên món** (tìm kiếm branded Mỹ), không phải barcode-first.

## 3. Các API thương mại (chỉ cân nhắc khi cần quy mô/support)

Đã tìm thấy qua tìm kiếm trình duyệt; điểm chung: trả tiền để mua lớp chuẩn hoá,
catalog bổ sung và SLA — dữ liệu nền phần lớn vẫn là Open Food Facts.

| Dịch vụ | Cách tra mã vạch | Ghi chú đã xác minh |
|---|---|---|
| Calorie API | `GET /api/v1/search/barcode/{upc}` + header `X-API-Key` | Tài liệu ghi rõ: kiểm tra catalog nội bộ trước, **sau đó Open Food Facts**; miss cả hai = HTTP 404. Ví dụ Nutella trong docs cho số liệu khớp y hệt OFF trực tiếp. |
| Nutritionix (Syndigo) | UPC Lookup / `/v2/search/item?upc=...` | Doanh nghiệp, **billed annually / liên hệ bán hàng** — không hợp quy mô hiện tại. Mạnh về branded Mỹ. |
| API.SH, FoodBase, YMove, Nutribase… | UPC/EAN → JSON dinh dưỡng | Lớp vỏ thương mại trên các nguồn mở; cần trả phí theo gói. |

Khuyến nghị: **giai đoạn 1 dùng OFF trực tiếp (miễn phí)**. Chỉ cân nhắc trả tiền khi
tỉ lệ miss ở hàng Việt Nam gây khó chịu cho người dùng thật và/hoặc cần catalog Mỹ chính xác hơn.

## 4. Quét mã vạch phía client (không tự viết bộ giải mã)

Hai lớp, theo thứ tự ưu tiên:

1. **Native `BarcodeDetector` API** (Chrome/Edge có sẵn): đọc trực tiếp từ khung hình video,
   lọc format `ean_13`, `ean_8`, `upc_a`, `code_128`… Nhẹ và nhanh trên Android Chrome.
   Safari/Firefox hỗ trợ hạn chế/không có → không thể dùng độc nhất.
2. **`@zxing/browser`** (mã nguồn mở, đã kiểm chứng README qua CDN):
   `BrowserMultiFormatOneDReader` + `decodeFromVideoDevice(deviceId, previewEl, callback)`
   (hỗ trợ `controls.stop()`, `switchTorch()` bật đèn pin), có sẵn dynamic `import()`
   để chỉ tải chunk khi mở màn hình quét. Tự viết bộ giải mã EAN từ đầu là việc không nên làm.

Yêu cầu bắt buộc:

- **Secure context**: `getUserMedia` chỉ chạy trên HTTPS (production Render đã có) hoặc localhost.
  Mở dev qua LAN bằng HTTP sẽ không mở được camera — phải có đường nhập mã bằng tay.
- Camera sau (`facingMode: 'environment'`), khoá decode sau lần đọc đầu tiên,
  kiểm **check-digit EAN-13/UPC-A** (mod-10) để loại mã đọc sai.
- Trạng thái lỗi phải có đường thoát: chưa cấp quyền camera / không có camera / đọc không ra
  → hiện ô nhập mã tay (gõ/chụp lại) và nút chuyển sang các chế độ nhập hiện có.
- Nhớ dừng stream (dừng track) khi đóng màn hình quét — lỗi rò camera kinh điển.

## 5. Kiến trúc đề xuất cho PT Brain (giai đoạn 1)

Nguyên tắc: **tận dụng tối đa luồng ghi bữa hiện có**, không thêm đường lưu mới.

### Luồng người dùng

Thêm chế độ thứ 4 vào `ENTRY_MODES` của `NutritionPage` (hiện có: AI đọc ảnh / AI tính calo / Tự nhập calo):

**AI đọc ảnh · AI tính calo · Quét mã vạch · Tự nhập calo**

1. Bấm nút quét (icon camera sẵn có) → modal quét (toàn màn hình trên mobile).
2. Quét trúng mã → gọi `GET /api/foods/barcode/:gtin` → hiện thẻ sản phẩm:
   ảnh nhỏ, tên, hãng, bảng dinh dưỡng **trên 100 g** (mono, có đơn vị),
   nguồn dữ liệu ("Open Food Facts") và ô **"Đã ăn (g)"** mặc định bằng 1 khẩu phần
   (parse từ `serving_size`/`quantity`) hoặc 100 g.
3. Kcal/macro quy đổi trực tiếp theo số gam đã ăn → bấm "Thêm vào bữa"
   là đổ thành một món của chế độ Tự nhập (sửa tên/portion/kcal trước khi lưu nếu muốn),
   lưu bằng `createManualMeal` như hiện tại. Tổng kcal ngày (`analysis.totals`)
   và "Tổng hôm nay" tự cộng như mọi bữa khác — không cần sửa phần tổng hợp.

### Backend

- Route mới trong nhóm foods (đăng nhập bắt buộc như các route meals):
  `GET /api/foods/barcode/:code` — validate ^\\d{8,14}$ + check-digit ở server.
- Service tra cứu theo chuỗi fallback:
  1. Cache nội bộ (collection Mongo `FoodCache`, khoá theo GTIN đã chuẩn hoá) →
  2. Open Food Facts (User-Agent `PTBrain/1.0 (email liên hệ)`) →
  3. (tuỳ chọn, giai đoạn 2) USDA theo tên nếu người dùng sửa tên để tìm.
- Chuẩn hoá trả về một shape duy nhất:

  ```json
  {
    "found": true, "source": "openfoodfacts", "gtin": "3017620422003",
    "name": "Nutella", "brand": "Ferrero",
    "imageUrl": "https://…",
    "quantityText": "400 g",
    "serving": { "amount": 15, "unit": "g" },
    "per100g": { "kcal": 539, "proteinG": 6.3, "carbsG": 57.5, "fatG": 30.9 }
  }
  ```

- Ghi nhận nguồn gốc trong bản ghi bữa: nới enum `source` của Meal/manualMealSchema
  thêm `'barcode'`, `confidence: 'high'` chỉ khi dữ liệu đủ 4 chỉ số,
  `assumptions: ["Tra mã vạch <gtin> trên Open Food Facts (số liệu theo nhãn nhà sản xuất)"]`.
  Hiển thị attribution "Dữ liệu dinh dưỡng: Open Food Facts (CC BY-SA)" cạnh thẻ sản phẩm.

### Việc tự làm (không có API nào làm thay)

- Bộ quét (mục 4), cache + chuẩn hoá (mục 5), quy đổi gam đã ăn (hàm thuần, viết test được),
  và UX xử lý miss (gợi ý: nhập tay / chụp ảnh AI / tìm theo tên).

## 6. Lộ trình triển khai gợi ý

1. **Chuẩn bị:** tạo tài khoản app trên Open Food Facts + điền form API usage
   (email liên hệ thật cho User-Agent); quyết định gắn nhãn nguồn CC BY-SA trên UI.
2. **MVP (1–2 ngày):** endpoint barcode + cache + chuẩn hoá; màn hình quét
   (BarcodeDetector → ZXing fallback, lazy chunk); thẻ sản phẩm + ô gam đã ăn;
   đổ vào luồng Tự nhập hiện có; test hàm check-digit/quy đổi.
3. **Cứng hoá:** xử lý miss thân thiện, dừng camera đúng cách, giới hạn tần suất endpoint,
   đo tỉ lệ miss thực tế trên hàng Việt Nam.
4. **Giai đoạn 2 (chỉ khi cần):** tìm theo tên qua USDA (cần data.gov key),
   hoặc cân nhắc API thương mại (Calorie API) nếu miss-rate quá cao;
   đóng góp ngược sản phẩm thiếu lên Open Food Facts (WRITE cần đăng nhập riêng).

## 7. Rủi ro và giới hạn đã biết

- **Miss-rate hàng Việt Nam:** dữ liệu cộng đồng — hàng phổ thông (Vinamilk, sữa, mì gói…)
  thường có, hàng lạ/khu vực có thể thiếu. Phải chấp nhận và xử lý bằng fallback, không hứa "quét là có".
- **Độ chính xác:** số liệu OFF do nhà sản xuất/cộng đồng nhập; có thể sai lệch theo công thức từng đợt.
  Luôn cho người dùng xem số trên 100 g và sửa trước khi lưu; không dùng màu làm tín hiệu duy nhất.
- **Quota:** 15 req/phút/IP phía OFF — cache server là bắt buộc, không gọi search-as-you-type.
- **Quyền riêng tư:** mã vạch không phải dữ liệu nhạy cảm, nhưng lịch sử quét của từng người dùng
  không nên lưu lâu hơn nhu cầu cache dùng chung (cache theo GTIN, không gắn user).
