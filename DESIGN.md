---
name: Exsmart
description: Sổ tay huấn luyện dựa trên bằng chứng cho PT và học viên — phong cách Sketchbook.
colors:
  paper: "#fbf7ec"
  surface: "#fffdf6"
  surface-2: "#f4edd9"
  ink: "#1e1d1b"
  ink-soft: "rgba(30, 29, 27, 0.74)"
  ink-muted: "rgba(30, 29, 27, 0.56)"
  yellow: "#ffd84d"
  red: "#ff6b5a"
  green: "#9bd770"
  purple: "#b79cff"
  blue: "#7fc8f8"
  paper-dark: "#171410"
  surface-dark: "#23201a"
  ink-dark: "#f3ecdb"
typography:
  display:
    fontFamily: "Be Vietnam Pro, system-ui, sans-serif"
    fontSize: "clamp(28px, 4vw, 40px)"
    fontWeight: 900
    textTransform: uppercase
    lineHeight: 1.08
    letterSpacing: "-0.02em"
  body:
    fontFamily: "Be Vietnam Pro, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.6
  hand:
    fontFamily: "Dancing Script, 'Be Vietnam Pro', cursive"
    fontSize: "17px"
    fontWeight: 600
  label:
    fontFamily: "Roboto Mono, ui-monospace, monospace"
    fontSize: "11px"
    fontWeight: 600
    textTransform: uppercase
    letterSpacing: "0.08em"
  metric:
    fontFamily: "Roboto Mono, ui-monospace, monospace"
    fontSize: "clamp(22px, 6vw, 30px)"
    fontWeight: 600
    letterSpacing: "-0.04em"
rounded:
  card: "22px 18px 24px 20px"
  control: "16px"
  pill: "999px"
components:
  button-primary:
    backgroundColor: "{colors.yellow}"
    textColor: "{colors.ink}"
    border: "2px solid {colors.ink}"
    rounded: "{rounded.pill}"
    shadow: "3px 3px 0 {colors.ink}"
    height: "36px"
  panel:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    border: "2px solid {colors.ink}"
    rounded: "{rounded.card}"
    shadow: "5px 5px 0 {colors.ink}"
    padding: "20px"
  badge:
    backgroundColor: "{colors.surface-2}"
    textColor: "{colors.ink}"
    border: "2px solid {colors.ink}"
    rounded: "{rounded.pill}"
    padding: "2px 8px"
---

# Design System: Exsmart — Sketchbook

## Overview

**Creative North Star: "The Sketchbook"**

Exsmart được trình bày như một cuốn sổ tay tập luyện vẽ tay: giấy sáng
`#fbf7ec` chấm bi, mực đen `#1e1d1b`, viền 2px, bóng cứng lệch khối, màu
phẳng năm sắc (vàng, đỏ san hô, xanh lá, tím, xanh dương) và vài dòng chữ tay
Dancing Script. Thế giới này kế thừa trực tiếp từ trang giới thiệu công khai và thay
thế hệ "Protocol Sheet" (pine/serif/hairline) trước đây.

Điều hướng nằm trên thanh header (không còn sidebar trái): 5 mục chính —
Tổng quan, Cơ thể, Kế hoạch, Kiến thức, Công cụ. Menu "Tất cả" chứa 10 mục
còn lại theo 4 nhóm (Tổng quan chỉ nằm trên header, không lặp lại trong menu).
Mobile dùng drawer mở từ header + bottom nav 4 mục; logo dẫn về Tổng quan.
Thanh header luôn giữ **Liquid Glass** (`Glass` + `BAR_GLASS_OPTICS`).

## Colors

- **Giấy**: `paper #fbf7ec` là nền trang (chấm bi mờ ở `index.css`), `surface #fffdf6` là
  mặt panel/card/input, `surface-2 #f4edd9` là vùng phụ (header panel, hover).
- **Mực**: `ink #1e1d1b` cho chữ, viền và bóng; `ink-soft` (74%) cho thân
  bài, `ink-muted` (56%) chỉ cho nhãn mono nhỏ — không dùng tỉ lệ mờ hơn cho chữ.
- **Năm sắc phẳng**: vàng `#ffd84d` (hành động chính, mục active, highlight),
  đỏ `#ff6b5a` (nguy hiểm + chú thích tay), xanh lá `#9bd770`, tím `#b79cff`,
  xanh dương `#7fc8f8` (chip/icon theo nhóm tính năng). Chữ trên nền 5 sắc
  luôn là mực tối `tintInk`, kể cả ở dark mode.
- **Semantic text**: danger `#a02c1c`, success `#2c6a43`, warn `#7a5200` trên
  nền tint tương ứng (redSoft/greenSoft/yellowSoft).

### Dark mode (Sketch dark)

Bản tối giữ cấu trúc: giấy `#171410`, surface `#23201a`, mực kem `#f3ecdb`
(viền và bóng cứng cũng theo mực kem/đen). Năm sắc phẳng giữ nguyên làm nền
chip/nút, tint chuyển sang rgba cùng màu ở độ mờ ~16–18%. Chuyển đổi bằng
StyleX `createTheme` (`sketchDark`) áp lên wrapper gốc khi người dùng bật tối
(class `.dark` trên `<html>` vẫn được giữ cho các trang chưa migrate).

## Typography

- **Display**: Be Vietnam Pro 900, uppercase, tracking -0.02em — chỉ ở tiêu đề
  trang và nút CTA. Tông dấu tiếng Việt cần line-height ≥ 1.08.
- **UI**: Be Vietnam Pro 400–800 cho thân bài, nhãn form và nút.
- **Hand**: Dancing Script 700 cho chú thích ngắn (logo, gợi ý), cỡ ≥ 20px, màu đỏ;
  không dùng cho text nhỏ hay thông tin quan trọng.
- **Mono**: Roboto Mono cho nhãn uppercase, số liệu/công thức (tabular-nums).

## Shape, shadows & rules

- **Card/Panels**: bo góc lệch `22px 18px 24px 20px`, viền 2px mực, bóng cứng
  `5px 5px 0`. Trong vùng dữ liệu dày (bảng, editor) chỉ dùng một cấp bóng
  này, không xoay card (xoay ±0.8° chỉ dành cho trang giới thiệu).
- **Controls**: nút dạng pill viền 2px + bóng `3px 3px 0`, hover nhấc
  (-1px, bóng 5px), active nén (2px, bóng 1px). Input bo 16px, focus bằng
  bóng cứng thay vì ring pine cũ.
- **The Flat Rule**: độ sâu đến từ viền 2px + bóng cứng một hướng, không
  gradient, không blur — ngoại trừ chính thanh header Liquid Glass.
- **Focus**: outline 3px mực (vàng ở dark) offset 2px ở mọi bề mặt.

## Implementation (StyleX)

- Token khai báo một nơi ở `client/src/styles/tokens.stylex.js`
  (`defineVars` cho sáng + `createTheme` cho tối). Build bằng
  `@stylexjs/unplugin` trong `vite.config.js`.
- Primitive dùng chung (`Card`, `Panel`, `PageHeader`, `Stat`, `Badge`,
  `Alert`, `Field`, `Segmented`, `EmptyState`, `Modal`…) viết bằng StyleX
  trong `components/ui.jsx`, giữ nguyên API props; phần tử không trộn StyleX
  với Tailwind cùng thuộc tính.
- Các trang chưa migrate tạm dùng class cầu nối sketch trong `index.css`
  (`.panel/.btn/.input/.badge/.table-clinical…`); xóa từng class khi không
  còn tham chiếu.
- Liquid Glass thu hẹp còn chrome điều hướng (header luôn bật; bottom nav,
  drawer, modal theo cấu hình material cũ). Theme Studio (`/studio`) đã cải
  tạo thành biến thể sketch: 5 sắc giấy + tab Vật liệu cho chrome phụ.
