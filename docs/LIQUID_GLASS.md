# Liquid Glass

Vật liệu kính có khúc xạ thật cho PT Brain: bề mặt bẻ ánh sáng phía sau qua
vành cong, có specular rim, fallback frosted và fallback đục.

## Kiến trúc

| Lớp | File | Vai trò |
| --- | --- | --- |
| Optics | `client/src/glass/optics.js` | Toán thuần: profile bezel, LUT Snell, khoảng cách tới mép, displacement map, specular, scale. Không DOM. |
| Filters | `client/src/glass/filters.js` | Registry `<filter>` SVG ref-counted; một geometry dùng chung một node. |
| Mode | `client/src/glass/mode.js` | Settings localStorage + quyết định `refract` / `frost` / `solid`; theo dõi `prefers-reduced-transparency`. |
| Engine | `client/src/glass/engine.js` | `attachGlass(el, optics) → { update, destroy }`, ResizeObserver throttle 90 ms, LRU map/specular, gắn CSS custom properties. |
| Material | `client/src/glass/glass.css` | Toàn bộ hình thức nằm trong `@layer components`, chỉ đọc custom properties; variant đổi biến, không hard-code. |
| React | `client/src/glass/Glass.jsx` | Wrapper mỏng `as`, `variant`, `optics`; `useGlass.js` cho settings. |
| Contrast | `client/src/glass/contrast.js` | OKLab lightness, parse màu computed, registry source, `data-tone` có hysteresis. Tuỳ chọn. |
| Lab | `client/src/pages/GlassLab.jsx` | `/glass-lab`: slider trial session-only, nền ảnh động, copy JSON. |

## Dùng

```jsx
import Glass from '../glass/Glass.jsx';
import { SMALL_GLASS_OPTICS } from '../glass/config.js';

<Glass as="nav" variant="regular" optics={{ bezel: 18, refraction: 26 }}>
  …
</Glass>

<Glass as={Link} to="/body-log" variant="tinted" optics={SMALL_GLASS_OPTICS} className="btn-primary">
  Ghi số đo
</Glass>
```

Variant: `regular` (nav/toolbar/player), `clear` (icon button trên ảnh),
`tinted` (một primary action), `panel` (menu/sheet có text), `sunken` (well
bên trong một surface kính khác).

Theme Studio: **Top bar → Liquid Glass** bật material cho header thật và
preview; các lựa chọn Solid/Hairline/Accent trả header về nền theme tương ứng.
Tab **Component** có showcase 4 variant trên nền ảnh.

Trong **Liquid Glass**, header có thêm nhóm **Top bar controls** cho chip
breadcrumb, nút icon và chip hồ sơ. Các control này là kính lồng kính: chỉ
nhận wash phẳng + vành, không bật lens hay backdrop-filter; nhờ vậy top bar
đọc được như một khối material thống nhất thay vì nhiều viên accent rời.

Defaults nằm ở `config.js`. Đừng hard-code alpha/blur trong component; đổi
variant hoặc custom property để clarity vẫn hoạt động.

Cấu hình Liquid cũ từng lưu trong `localStorage` (header ~0.96/0.14, sidebar
~0.94/0.1) được migrate ngay trong `normalizeCustomization`: chỉ đổi nhóm còn
ở vùng trong suốt cũ, giữ các field người dùng đã chỉnh. Nhờ vậy người đã bật
Liquid trước bản sửa không còn top bar/sidebar biến mất sau khi tải lại.

Header mặc định thiên kính lỏng trong, bóng, khúc xạ mạnh: clarity 0.82 /
opacity 0.30 (tint ~5%), bezel 28 / refraction 54, dispersion 0.18 (RGB split
mảnh ở mép kính), specular 1.0; blur của riêng header tách khỏi clarity
(`--lg-frost` ~6px) để nền phía sau vừa tan mềm vừa còn nhận ra màu. Các cặp
default cũ (0.5 / 0.56, 0.68 / 0.42, 0.78 / 0.34) và optics cũ (20 / 30,
22 / 34) được migrate khi người dùng chưa kéo slider khác.

Header nổi của trang giới thiệu (`Welcome.jsx`, class `.landing-header`) cũng
bọc `<Glass>` và dùng chung nhóm cấu hình `header` với top bar trong app; nền
giấy sketch luôn sáng nên trong dark mode nó vẫn giữ kính tông sáng + viền mực.
Nút bên trong landing không nằm trong selector `chrome`/`button` của top bar.

## Toán & quy ước

- `t = 0` ở mép, `t = 1` ở chỗ bezel gặp mặt phẳng.
- LUT 128 mẫu, `SLAB_DEPTH = 0.5`, `ior = 1.5`; chuẩn hoá max = 1.
- `rim()` trả `inset` dương vào trong và pháp tuyến hướng ra ngoài.
- Map dùng 128 là trung tính. Với `feDisplacementMap`, kênh R > 128 lấy mẫu
  từ bên phải, nên ở mép trái R > 128 mới kéo đúng nội dung phía trong ra
  vành. Đây là chủ ý vật lý, không phải lỗi dấu.
- `scale = refraction × 255 / 127`; nửa dải 127/255 cho đúng refraction px.

## Tương phản

- Liquid sáng có ambient accent phía sau nội dung, nên `ink-400/500` gốc chỉ
  còn ~3.8–4.6:1 cho nhãn 9.5–11px. Trong Liquid sáng, hai bậc này được map về
  `ink-600`; Liquid tối map về `ink-300`. Standard giữ nguyên thang ink.
- Badge semantic giữ tint (pine/warn/danger/neutral) thay vì bị nền kính trong
  suốt; mực dùng accent-800 / warn-900 / danger-800 / ink-700.
- Placeholder light dùng ink-600, dark dùng ink-400.
- `test:glass` có kiểm tra contrast cho 20 theme × light/dark trên nền ambient
  xấu nhất; ngưỡng 4.5:1.

## Quy tắc bắt buộc

1. **Không** đặt `opacity`, `filter`, `mask`, `mix-blend-mode` (hoặc
   `will-change` của chúng) trên ancestor của glass. Ancestor đó thành
   backdrop root và kính không còn thấy trang. Animation kính dùng transform;
   fade sibling, không fade parent. Dialog chứa glass chỉ fade `::backdrop`.
2. Glass lồng glass chỉ thấy surface ngoài: dùng `sunken` hoặc một wash phẳng.
3. Chi phí: mỗi surface tính lại backdrop mỗi frame khi phía sau chuyển động.
   Giữ số surface ít; dispersion = 0 trên surface lớn; tối đa một lens lớn
   trên màn hình; không tilt/move lens lớn theo pointer; đèn mềm phía sau
   dùng gradient, không `filter: blur()`.
4. Chỉ dùng ở floating layer: nav, player, toolbar, menu, primary action, tile
   là control. Không dán lên mọi card.
5. Không hard-code tint alpha/blur theo surface; dùng variant + clarity.
6. Tôn trọng `prefers-reduced-motion` và `prefers-reduced-transparency`.
7. **Top bar** là surface duy nhất được lens toàn chiều ngang; control bên
   trong dùng nhóm `chrome` với wash phẳng + rim. Light mode dùng tint sữa
   trắng; chỉ áp trong `data-material="liquid"` để Standard không đổi.
8. **Drawer mobile** dùng material `sidebar` nhưng density 100%: nó phủ lên
   nội dung nên không được để chữ phía sau đọc xuyên qua nav.

## Kiểm thử

```bash
npm run test:glass   # Node test runner, 20 test optics/filters/mode/contrast
npm run lint
npm run build
```

- Chromium: `data-lg-mode="refract"`, có `--lg-filter: url(#lg-N)`.
- Safari/Firefox: `frost`, không có filter node.
- Transparency off: `solid`, nền đục, `backdrop-filter: none`.
- Lab: `/glass-lab` (đăng nhập), kéo slider; đóng trang trả về settings thật.

## Hiệu năng

- Map/specular cache LRU 96; LUT cache theo profile + ior.
- ResizeObserver throttle 90 ms; map dùng `offsetWidth/Height`, không dùng
  `getBoundingClientRect`, nên transform không làm map đổi.
- Specular density = min(dpr, 2), nhưng 1 khi diện tích > 500.000 px².
- Đổi border-radius mà không đổi kích thước thì gọi `handle.update({})` hoặc
  render lại wrapper; ResizeObserver không bắt được thay đổi radius.

## Biết trước

- Chỉ Chromium vẽ được `url(#filter)` trong `backdrop-filter`; iOS luôn WebKit
  nên luôn frost.
- `feImage` nhận PNG data URL; filter registry giữ map trong DOM. Đổi geometry
  nhiều lần trong lúc kéo slider sẽ tạo/xoá filter liên tục — chỉ làm trong lab.
- Ảnh specular là data URL gắn inline vào element; đừng log style của glass.
- Contrast cần app đăng ký lightness source; nếu không có source, `attachContrast`
  giữ tone cũ. Hiện API sẵn sàng nhưng chưa bật mặc định trên header.
