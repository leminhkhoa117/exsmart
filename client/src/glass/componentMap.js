/**
 * Map component class → nhóm Liquid Glass.
 *
 * Chỉ là dữ liệu: runtime quyết định element nào được gắn lens, element nào chỉ
 * dùng CSS glass. Thứ tự trong mảng có ý nghĩa: surface cha được xử lý trước để
 * surface con biết mình đang nằm trong glass.
 */

export const LIQUID_COMPONENT_SELECTORS = [
  // Header trong app + header nổi của trang giới thiệu (landing) dùng chung nhóm kính.
  { key: 'header', selector: '.app-header, .landing-header', macro: true, allowNested: false },
  {
    key: 'chrome',
    selector: '.app-header .header-control, .app-header .header-crumb',
    macro: false,
    allowNested: true,
  },
  {
    key: 'bottomNav',
    selector: 'nav[aria-label="Điều hướng nhanh"]',
    macro: true,
    allowNested: false,
  },
  // Sidebar trái đã bỏ (đợt sketch): khóa cấu hình 'sidebar' giữ nguyên tên
  // để tương thích customization đã lưu, nay chỉ áp cho drawer mobile.
  { key: 'sidebar', selector: '.app-drawer', macro: true, allowNested: false },
  { key: 'modal', selector: '[role="dialog"]', macro: true, allowNested: false },
  { key: 'menu', selector: '[role="menu"]', macro: true, allowNested: false },
  { key: 'card', selector: '.panel, .card', macro: true, allowNested: false },
  { key: 'alert', selector: '.alert', macro: false, allowNested: true },
  { key: 'table', selector: '.table-scroll', macro: false, allowNested: false },
  { key: 'table', selector: '.table-clinical', macro: false, allowNested: false },
  { key: 'pageHead', selector: '.page-head', macro: false, allowNested: false },
  { key: 'metric', selector: '.metric', macro: false, allowNested: true },
  { key: 'tabs', selector: '.tabbar', macro: false, allowNested: true },
  { key: 'tabs', selector: '.tab', macro: false, allowNested: true },
  { key: 'input', selector: '.input', macro: false, allowNested: true },
  { key: 'input', selector: '.select', macro: false, allowNested: true },
  { key: 'input', selector: '.textarea', macro: false, allowNested: true },
  { key: 'badge', selector: '.badge', macro: false, allowNested: true },
  {
    key: 'button',
    selector:
      '.btn, .btn-primary, .btn-secondary, .btn-ghost, .btn-danger, .app-header button, .app-drawer button, [role="dialog"] button',
    macro: false,
    allowNested: true,
  },
];

export function buttonVariant(element, fallback) {
  if (element.classList.contains('btn-ghost')) return 'clear';
  if (element.classList.contains('btn-danger')) return 'tinted';
  if (element.classList.contains('btn-primary')) return 'tinted';
  if (element.classList.contains('btn-secondary')) return 'regular';
  // Nút icon trong chrome (top bar, sidebar) không phải primary action:
  // để clear để không biến mọi icon thành một viên accent.
  if (element.closest('.app-header, .app-drawer')) return 'clear';
  return fallback;
}

export function resolveVariant(key, element, config) {
  if (key === 'button') return buttonVariant(element, config.variant);
  return config.variant;
}
