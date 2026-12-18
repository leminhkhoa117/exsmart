import {
  accentRamp,
  inkRamp,
  makeSurfaces,
  normalizeHex,
  shellFor,
} from './color.js';

/* ------------------------------------------------------------------ */
/* Bảng màu gốc — giữ đúng token hiện tại của Exsmart                 */
/* ------------------------------------------------------------------ */

export const PROTOCOL_ACCENT = {
  50: '#eaf3ee',
  100: '#d3e7dc',
  200: '#a9cfbe',
  300: '#77b29b',
  400: '#5fbf9e',
  500: '#2e8a6b',
  600: '#0e6b52',
  700: '#0b5642',
  800: '#0a4535',
  900: '#09382c',
  950: '#052019',
};

export const PROTOCOL_INK = {
  50: '#f1f3ee',
  100: '#e7eae3',
  200: '#d8ddd4',
  300: '#c3c9bf',
  400: '#9aa39b',
  500: '#5f6a61',
  600: '#4a554c',
  700: '#3d4741',
  800: '#29332d',
  900: '#1a211d',
  950: '#0d1210',
};

export const PROTOCOL_DANGER = {
  50: '#f9ece8',
  100: '#f2d8d1',
  200: '#e5b3a6',
  300: '#d68d7a',
  400: '#c96a53',
  500: '#b8432c',
  600: '#9e3723',
  700: '#7f2c1c',
  800: '#612117',
  900: '#451812',
  950: '#2b0f0b',
};

export const PROTOCOL_WARN = {
  50: '#f8f1df',
  100: '#f0e3c3',
  200: '#e3cb92',
  300: '#d3b063',
  400: '#c19234',
  500: '#a9761b',
  600: '#8d6116',
  700: '#714d13',
  800: '#573b10',
  900: '#3e2a0c',
  950: '#261a07',
};

// Surfaces của theme sketch đi qua makeSurfaces() bên dưới.

/* ------------------------------------------------------------------ */
/* Themes                                                              */
/* ------------------------------------------------------------------ */

function makeTheme({ id, name, note, family, accent, ink, hue, sat, darkHue, danger, warn }) {
  return {
    id,
    name,
    note,
    family,
    accent,
    ink,
    danger: danger || '#b8432c',
    warn: warn || '#a9761b',
    shell: shellFor(accent),
    surfaces: makeSurfaces(hue, sat, darkHue),
  };
}

export const THEMES = [
  // Biến thể giấy sketch (đợt cải tạo Studio): cùng hệ token cũ nhưng mọi
  // preset nay là một sắc giấy của thế giới Sketchbook, mực luôn #1e1d1b.
  makeTheme({
    id: 'sketch-classic',
    name: 'Giấy vàng',
    note: 'Bản sketch gốc: giấy vàng kem, mực đen, nhấn vàng.',
    family: 'core',
    accent: '#9a7b00',
    ink: '#1e1d1b',
    hue: 45,
    sat: 28,
  }),
  makeTheme({
    id: 'sketch-coral',
    name: 'Giấy san hô',
    note: 'Giấy ấm ngả san hô, nhấn đỏ gạch.',
    family: 'warm',
    accent: '#c93a26',
    ink: '#1e1d1b',
    hue: 14,
    sat: 30,
  }),
  makeTheme({
    id: 'sketch-leaf',
    name: 'Giấy lá',
    note: 'Giấy xanh lá nhạt, nhấn xanh cỏ.',
    family: 'calm',
    accent: '#4e8a2a',
    ink: '#1e1d1b',
    hue: 95,
    sat: 18,
  }),
  makeTheme({
    id: 'sketch-sky',
    name: 'Giấy trời',
    note: 'Giấy xanh dương nhạt, nhấn xanh biển.',
    family: 'cool',
    accent: '#2273ae',
    ink: '#1e1d1b',
    hue: 205,
    sat: 22,
  }),
  makeTheme({
    id: 'sketch-grape',
    name: 'Giấy nho',
    note: 'Giấy tím nhạt, nhấn nho học thuật.',
    family: 'bold',
    accent: '#7557c9',
    ink: '#1e1d1b',
    hue: 262,
    sat: 16,
  }),
]

export const THEME_FAMILIES = [
  { id: 'all', label: 'Tất cả' },
  { id: 'core', label: 'Gốc' },
  { id: 'calm', label: 'Dịu' },
  { id: 'warm', label: 'Ấm' },
  { id: 'cool', label: 'Lạnh' },
  { id: 'bold', label: 'Rực' },
];

/* ------------------------------------------------------------------ */
/* Typography & shape                                                  */
/* ------------------------------------------------------------------ */

export const TYPE_PAIRS = [
  {
    id: 'journal',
    name: 'Sketch Sans',
    note: 'Serif học thuật + UI Việt + mono số liệu.',
    display: "'Be Vietnam Pro', system-ui, sans-serif",
    sans: '"Be Vietnam Pro", Inter, system-ui, -apple-system, "Segoe UI", sans-serif',
    mono: '"Roboto Mono", ui-monospace, SFMono-Regular, Menlo, monospace',
    sample: 'PT',
  },
  {
    id: 'editorial',
    name: 'Editorial',
    note: 'Playfair Display + DM Sans + IBM Plex Mono.',
    display: '"Playfair Display", Georgia, Cambria, serif',
    sans: '"DM Sans", "Be Vietnam Pro", system-ui, sans-serif',
    mono: '"IBM Plex Mono", ui-monospace, SFMono-Regular, Menlo, monospace',
    sample: 'Aa',
  },
  {
    id: 'modern',
    name: 'Modern Serif',
    note: 'Fraunces mềm + Manrope + Roboto Mono.',
    display: '"Fraunces", Georgia, Cambria, serif',
    sans: '"Manrope", "Be Vietnam Pro", system-ui, sans-serif',
    mono: '"Roboto Mono", ui-monospace, monospace',
    sample: 'Aa',
  },
  {
    id: 'technical',
    name: 'Technical',
    note: 'Space Grotesk + DM Sans + IBM Plex Mono.',
    display: '"Space Grotesk", "DM Sans", system-ui, sans-serif',
    sans: '"DM Sans", "Be Vietnam Pro", system-ui, sans-serif',
    mono: '"IBM Plex Mono", ui-monospace, monospace',
    sample: '01',
  },
  {
    id: 'grotesk',
    name: 'Grotesk',
    note: 'Một mặt chữ hình học cho cả tiêu đề và UI.',
    display: '"Space Grotesk", "DM Sans", system-ui, sans-serif',
    sans: '"Space Grotesk", "DM Sans", system-ui, sans-serif',
    mono: '"IBM Plex Mono", ui-monospace, monospace',
    sample: 'Gg',
  },
];

export const SHAPES = [
  {
    id: 'sharp',
    name: 'Sắc cạnh',
    note: 'Gần như vuông, hợp bảng dữ liệu.',
    radius: 0.45,
  },
  {
    id: 'drafted',
    name: 'Drafted',
    note: 'Bo góc 4–8px như bản gốc.',
    radius: 1,
  },
  {
    id: 'soft',
    name: 'Mềm',
    note: 'Bo tròn rõ hơn, vẫn đủ nghiêm.',
    radius: 1.75,
  },
  {
    id: 'round',
    name: 'Bo tròn',
    note: 'Card và nút mềm, gần với mobile app.',
    radius: 2.6,
  },
];

/* ------------------------------------------------------------------ */
/* Effects                                                             */
/* ------------------------------------------------------------------ */

export const EFFECT_GROUPS = [
  {
    key: 'transition',
    label: 'Chuyển trang',
    note: 'Cách trang mới xuất hiện khi đổi mục. Tốc độ của riêng từng kiểu ghi trong mỗi lựa chọn.',
    options: [
      { value: 'none', label: 'Không hiệu ứng', note: 'Trang hiện ngay · 0ms.' },
      { value: 'settle', label: 'Lên nhẹ', note: 'Fade + trượt lên theo nhịp Chuyển động bên dưới.' },
      { value: 'fade', label: 'Mờ dần', note: 'Chỉ opacity · 260ms.' },
      { value: 'slide-up', label: 'Trượt lên', note: 'Từ dưới trượt vào · 340ms.' },
      { value: 'slide-down', label: 'Trượt xuống', note: 'Từ trên thả xuống · 340ms.' },
      { value: 'slide-left', label: 'Trượt trái', note: 'Từ phải trượt vào · 340ms.' },
      { value: 'slide-right', label: 'Trượt phải', note: 'Từ trái trượt vào · 340ms.' },
      { value: 'scale', label: 'Phóng nhẹ', note: 'Scale 0.97 → 1 kèm fade · 300ms.' },
      { value: 'blur', label: 'Mờ nét', note: 'Nhòe dần nét + trượt nhẹ · 380ms.' },
      { value: 'flip', label: 'Lật trang', note: 'Xoay 3D nhẹ quanh trục ngang · 440ms.' },
      { value: 'bounce', label: 'Nảy nhẹ', note: 'Vượt đà rồi đứng lại · 540ms.' },
      { value: 'wipe', label: 'Quét ngang', note: 'Clip-path quét như mở màn · 400ms.' },
      { value: 'stagger', label: 'Từng khối', note: 'Các khối lần lượt hiện · 300ms, lệch 45ms/khối.' },
    ],
  },
  {
    key: 'motion',
    label: 'Chuyển động',
    note: 'Tốc độ transition, nhịp vào trang và độ nhấc.',
    options: [
      { value: 'off', label: 'Tắt', note: 'Không animation · 0ms.' },
      { value: 'calm', label: 'Điềm', note: 'Vào trang 180ms · hover 100ms · nhấc 0px.' },
      { value: 'subtle', label: 'Vừa', note: 'Vào trang 240ms · hover 160ms · nhấc 6px.' },
      { value: 'lively', label: 'Sống', note: 'Vào trang 420ms · hover 240ms · nhấc 12px.' },
      { value: 'cinematic', label: 'Điện ảnh', note: 'Vào trang 720ms · hover 320ms · nhấc 18px.' },
    ],
  },
  {
    key: 'bg',
    label: 'Nền trang',
    note: 'Lớp nền phía sau nội dung, không chặn thao tác.',
    options: [
      { value: 'radial', label: 'Quầng sáng', note: 'Một quầng accent từ trên.' },
      { value: 'plain', label: 'Phẳng', note: 'Chỉ màu giấy.' },
      { value: 'mesh', label: 'Mesh màu', note: 'Ba quầng màu loang.' },
      { value: 'grid', label: 'Lưới', note: 'Lưới kỹ thuật 32px.' },
      { value: 'dots', label: 'Chấm', note: 'Lưới chấm nhỏ.' },
      { value: 'blueprint', label: 'Bản vẽ', note: 'Lưới lớn + lưới mịn.' },
      { value: 'aurora', label: 'Cực quang', note: 'Hai quầng màu trôi chậm.' },
      { value: 'beam', label: 'Chùm sáng', note: 'Một dải sáng chéo.' },
      { value: 'rings', label: 'Vòng', note: 'Vòng đồng tâm từ góc.' },
    ],
  },
  {
    key: 'texture',
    label: 'Bề mặt',
    note: 'Lớp phủ rất nhẹ trên toàn giao diện.',
    options: [
      { value: 'none', label: 'Sạch', note: 'Không phủ.' },
      { value: 'grain', label: 'Hạt phim', note: 'Noise mịn.' },
      { value: 'scanlines', label: 'Scanline', note: 'Sọc ngang mảnh.' },
      { value: 'speckle', label: 'Đốm mực', note: 'Chấm li ti.' },
      { value: 'vignette', label: 'Viền tối', note: 'Tối bốn góc.' },
      { value: 'halftone', label: 'Halftone', note: 'Lưới chấm in ấn.' },
    ],
  },
  {
    key: 'cursor',
    label: 'Con trỏ',
    note: 'Hiệu ứng đi theo chuột, chỉ để định vị.',
    options: [
      { value: 'none', label: 'Mặc định', note: 'Không thêm gì.' },
      { value: 'glow', label: 'Quầng', note: 'Quầng accent mềm.' },
      { value: 'dot', label: 'Chấm', note: 'Chấm accent nhỏ.' },
      { value: 'ring', label: 'Vòng', note: 'Vòng tròn rỗng.' },
      { value: 'cross', label: 'Chữ thập', note: 'Tâm ngắm mảnh.' },
    ],
  },
  {
    key: 'hover',
    label: 'Hover panel',
    note: 'Phản hồi khi rê chuột lên card.',
    options: [
      { value: 'none', label: 'Không', note: 'Giữ nguyên.' },
      { value: 'border', label: 'Viền', note: 'Viền đậm hơn.' },
      { value: 'lift', label: 'Nâng', note: 'Nhấc nhẹ + bóng.' },
      { value: 'glow', label: 'Phát sáng', note: 'Quầng accent.' },
      { value: 'accent', label: 'Nhấn', note: 'Viền accent.' },
      { value: 'spotlight', label: 'Đèn chuột', note: 'Đốm sáng theo con trỏ.' },
    ],
  },
];

/* ------------------------------------------------------------------ */
/* Components                                                          */
/* ------------------------------------------------------------------ */

export const COMPONENT_GROUPS = [
  {
    key: 'button',
    label: 'Nút chính',
    note: 'Nút primary. Nút phụ và nút nguy hiểm giữ đúng vai trò.',
    options: [
      { value: 'solid', label: 'Solid', note: 'Đặc, tương phản.' },
      { value: 'soft', label: 'Soft', note: 'Nền tint, chữ accent.' },
      { value: 'outline', label: 'Outline', note: 'Viền, nền trong.' },
      { value: 'gradient', label: 'Gradient', note: 'Chuyển sắc accent.' },
      { value: 'brutal', label: 'Brutal', note: 'Viền mực + bóng lệch.' },
      { value: 'neon', label: 'Neon', note: 'Viền phát sáng.' },
    ],
  },
  {
    key: 'card',
    label: 'Panel / Card',
    note: 'Bề mặt chính chứa nội dung.',
    options: [
      { value: 'sheet', label: 'Sheet', note: 'Giấy nổi, mặc định.' },
      { value: 'flat', label: 'Flat', note: 'Phẳng, không bóng.' },
      { value: 'outline', label: 'Outline', note: 'Viền accent mảnh.' },
      { value: 'glass', label: 'Glass', note: 'Trong mờ + blur.' },
      { value: 'editorial', label: 'Editorial', note: 'Rule accent trên đầu.' },
      { value: 'brutal', label: 'Brutal', note: 'Viền dày + bóng lệch.' },
    ],
  },
  {
    key: 'input',
    label: 'Ô nhập',
    note: 'Input, select và textarea.',
    options: [
      { value: 'line', label: 'Line', note: 'Viền hairline, mặc định.' },
      { value: 'filled', label: 'Filled', note: 'Nền giấy đậm.' },
      { value: 'underline', label: 'Underline', note: 'Chỉ gạch chân.' },
      { value: 'boxed', label: 'Boxed', note: 'Viền mực 1.5px.' },
      { value: 'terminal', label: 'Terminal', note: 'Nền mực, chữ mono.' },
    ],
  },
  {
    key: 'tabs',
    label: 'Tabs',
    note: 'Thanh tab và trạng thái đang chọn.',
    options: [
      { value: 'underline', label: 'Underline', note: 'Gạch chân, mặc định.' },
      { value: 'segmented', label: 'Segmented', note: 'Track nền + tab nổi.' },
      { value: 'boxed', label: 'Boxed', note: 'Tab có viền.' },
      { value: 'pill', label: 'Pill', note: 'Tab bo tròn hoàn toàn.' },
      { value: 'bare', label: 'Bare', note: 'Chỉ chữ, không viền.' },
    ],
  },
  {
    key: 'badge',
    label: 'Badge',
    note: 'Nhãn trạng thái và metadata.',
    options: [
      { value: 'tag', label: 'Tag', note: 'Mono, góc vát, mặc định.' },
      { value: 'pill', label: 'Pill', note: 'Bo tròn hoàn toàn.' },
      { value: 'solid', label: 'Solid', note: 'Nền đặc theo tone.' },
      { value: 'outline', label: 'Outline', note: 'Chỉ viền + chữ.' },
      { value: 'dot', label: 'Dot', note: 'Có chấm trạng thái.' },
    ],
  },
  {
    key: 'metric',
    label: 'Chỉ số',
    note: 'Dải measurement strip và các ô số.',
    options: [
      { value: 'strip', label: 'Strip', note: 'Dải liền, mặc định.' },
      { value: 'cards', label: 'Cards', note: 'Mỗi số một card.' },
      { value: 'plate', label: 'Plate', note: 'Nền giấy, viền mảnh.' },
      { value: 'accent', label: 'Accent', note: 'Rule accent trên mỗi ô.' },
    ],
  },
  {
    key: 'table',
    label: 'Bảng',
    note: 'Bảng dữ liệu lâm sàng.',
    options: [
      { value: 'ruled', label: 'Ruled', note: 'Hairline từng hàng.' },
      { value: 'zebra', label: 'Zebra', note: 'Hàng chẵn có nền.' },
      { value: 'boxed', label: 'Boxed', note: 'Khung + header nền.' },
      { value: 'ledger', label: 'Ledger', note: 'Nét đứt kiểu sổ cái.' },
      { value: 'airy', label: 'Airy', note: 'Thoáng hơn, viền nhạt.' },
    ],
  },
  {
    key: 'shell',
    label: 'Sidebar',
    note: 'Thanh điều hướng cố định bên trái.',
    options: [
      { value: 'pine', label: 'Theme', note: 'Theo màu shell của theme.' },
      { value: 'ink', label: 'Ink', note: 'Đen trung tính.' },
      { value: 'accent', label: 'Accent', note: 'Accent đậm.' },
      { value: 'gradient', label: 'Gradient', note: 'Accent chuyển vào shell.' },
    ],
  },
  {
    key: 'header',
    label: 'Top bar',
    note: 'Thanh header dính trên cùng.',
    options: [
      { value: 'glass', label: 'Liquid Glass', note: 'Khúc xạ + specular, mặc định.' },
      { value: 'solid', label: 'Solid', note: 'Nền surface đặc.' },
      { value: 'hairline', label: 'Hairline', note: 'Trong suốt, chỉ rule.' },
      { value: 'accent', label: 'Accent', note: 'Rule accent 2px.' },
    ],
  },
  {
    key: 'pageHead',
    label: 'Page header',
    note: 'Tiêu đề đầu mỗi trang.',
    options: [
      { value: 'rule', label: 'Rule', note: 'Rule dưới, mặc định.' },
      { value: 'banner', label: 'Banner', note: 'Nền accent nhạt.' },
      { value: 'mono', label: 'Mono', note: 'Tiêu đề mono, in hoa.' },
      { value: 'center', label: 'Center', note: 'Căn giữa.' },
    ],
  },
];

/* ------------------------------------------------------------------ */
/* Liquid Glass component config                                       */
/* ------------------------------------------------------------------ */

export const GLASS_SHAPES = [
  { value: 'sharp', label: 'Vuông', note: '0px', radius: '0px' },
  { value: 'soft', label: 'Bo nhẹ', note: '4px', radius: '4px' },
  { value: 'rounded', label: 'Bo vừa', note: '10px', radius: '10px' },
  { value: 'pill', label: 'Pill', note: 'Tròn hoàn toàn', radius: '999px' },
  { value: 'circle', label: 'Circle', note: '50%', radius: '50%' },
];

export const GLASS_VARIANTS = [
  { value: 'regular', label: 'Regular' },
  { value: 'clear', label: 'Clear' },
  { value: 'tinted', label: 'Tinted' },
  { value: 'panel', label: 'Panel' },
  { value: 'sunken', label: 'Sunken' },
];

export const GLASS_LENS_MODES = [
  { value: 'auto', label: 'Tự động' },
  { value: 'on', label: 'Bật' },
  { value: 'off', label: 'Tắt' },
];

export const GLASS_COMPONENT_DEFS = [
  {
    key: 'header',
    label: 'Top bar',
    note: 'Header dính trên cùng.',
    defaults: {
      enabled: true, variant: 'regular', clarity: 0.82, opacity: 0.3,
      shape: 'sharp', lens: 'auto', bezel: 28, refraction: 54,
    },
  },
  {
    key: 'chrome',
    label: 'Top bar controls',
    note: 'Chip breadcrumb, nút icon và hồ sơ trong top bar.',
    defaults: {
      enabled: true, variant: 'regular', clarity: 0.85, opacity: 0.55,
      shape: 'pill', lens: 'off', bezel: 8, refraction: 0,
    },
  },
  {
    key: 'bottomNav',
    label: 'Bottom nav',
    note: 'Thanh điều hướng mobile.',
    defaults: {
      enabled: true, variant: 'regular', clarity: 0.5, opacity: 0.6,
      shape: 'sharp', lens: 'auto', bezel: 14, refraction: 20,
    },
  },
  {
    key: 'sidebar',
    label: 'Sidebar',
    note: 'Thanh điều hướng cố định bên trái.',
    defaults: {
      enabled: true, variant: 'regular', clarity: 0.06, opacity: 0.98,
      shape: 'sharp', lens: 'off', bezel: 20, refraction: 0,
    },
  },
  {
    key: 'card',
    label: 'Panel / Card',
    note: 'Panel nội dung cấp ngoài.',
    defaults: {
      enabled: true, variant: 'regular', clarity: 0.92, opacity: 0.22,
      shape: 'rounded', lens: 'auto', bezel: 20, refraction: 30,
    },
  },
  {
    key: 'alert',
    label: 'Alert',
    note: 'Callout info / cảnh báo / thành công.',
    defaults: {
      enabled: true, variant: 'clear', clarity: 0.96, opacity: 0.08,
      shape: 'rounded', lens: 'off', bezel: 10, refraction: 0,
    },
  },
  {
    key: 'button',
    label: 'Nút',
    note: 'Primary, secondary, ghost, danger.',
    defaults: {
      enabled: true, variant: 'tinted', clarity: 0.94, opacity: 0.55,
      shape: 'pill', lens: 'auto', bezel: 12, refraction: 16,
    },
  },
  {
    key: 'input',
    label: 'Ô nhập',
    note: 'Input, select, textarea.',
    defaults: {
      enabled: true, variant: 'sunken', clarity: 0.94, opacity: 0.18,
      shape: 'soft', lens: 'off', bezel: 8, refraction: 0,
    },
  },
  {
    key: 'tabs',
    label: 'Tabs',
    note: 'Thanh tab và tab.',
    defaults: {
      enabled: true, variant: 'clear', clarity: 0.95, opacity: 0.12,
      shape: 'pill', lens: 'off', bezel: 8, refraction: 0,
    },
  },
  {
    key: 'badge',
    label: 'Badge',
    note: 'Nhãn trạng thái nhỏ.',
    defaults: {
      enabled: true, variant: 'clear', clarity: 0.98, opacity: 0.08,
      shape: 'pill', lens: 'off', bezel: 6, refraction: 0,
    },
  },
  {
    key: 'metric',
    label: 'Chỉ số',
    note: 'Ô số liệu trong metric strip.',
    defaults: {
      enabled: true, variant: 'clear', clarity: 0.95, opacity: 0.08,
      shape: 'auto', lens: 'off', bezel: 12, refraction: 0,
    },
  },
  {
    key: 'table',
    label: 'Bảng',
    note: 'Khung bảng dữ liệu.',
    defaults: {
      enabled: true, variant: 'regular', clarity: 0.92, opacity: 0.1,
      shape: 'rounded', lens: 'off', bezel: 10, refraction: 0,
    },
  },
  {
    key: 'modal',
    label: 'Modal / Sheet',
    note: 'Dialog, drawer, sheet.',
    defaults: {
      enabled: true, variant: 'panel', clarity: 0.9, opacity: 0.38,
      shape: 'rounded', lens: 'auto', bezel: 18, refraction: 26,
    },
  },
  {
    key: 'menu',
    label: 'Menu / Popover',
    note: 'Menu, popover, picker.',
    defaults: {
      enabled: true, variant: 'panel', clarity: 0.92, opacity: 0.35,
      shape: 'soft', lens: 'auto', bezel: 12, refraction: 16,
    },
  },
  {
    key: 'pageHead',
    label: 'Page head',
    note: 'Tiêu đề đầu trang.',
    defaults: {
      enabled: true, variant: 'clear', clarity: 0.96, opacity: 0.04,
      shape: 'sharp', lens: 'off', bezel: 10, refraction: 0,
    },
  },
];

const GLASS_COMPONENT_BY_KEY = new Map(GLASS_COMPONENT_DEFS.map((item) => [item.key, item]));
const GLASS_VARIANT_VALUES = new Set(GLASS_VARIANTS.map((item) => item.value));
const GLASS_SHAPE_VALUES = new Set(GLASS_SHAPES.map((item) => item.value));
const GLASS_LENS_VALUES = new Set(GLASS_LENS_MODES.map((item) => item.value));

/**
 * Các default Liquid cũ từng được lưu vào localStorage. Chúng quá trong
 * (header ~1%, sidebar ~0.9%) nên người đã bật Liquid trước bản sửa vẫn thấy
 * top bar/sidebar biến mất. Chỉ migrate khi clarity + opacity vẫn đúng cặp
 * default cũ — field nào người dùng đã chỉnh thì giữ nguyên.
 */
const LEGACY_GLASS_DEFAULTS = {
  header: { clarity: 0.96, opacity: 0.14, bezel: 20, refraction: 30 },
  bottomNav: { clarity: 0.94, opacity: 0.16, bezel: 14, refraction: 20 },
  sidebar: { clarity: 0.94, opacity: 0.1, bezel: 20, refraction: 0 },
  button: { clarity: 0.94, opacity: 0.3, bezel: 12, refraction: 16 },
  metric: { clarity: 0.95, opacity: 0.08, bezel: 12, refraction: 0, shape: 'rounded' },
};

/**
 * Header từng có các default cũ trong localStorage (khi bật Liquid hoặc bấm Áp
 * dụng trong Studio): clarity/opacity cũ, kèm bezel/refraction cũ. Chỉ migrate
 * đúng các cặp default đó sang default mới; field người dùng tự kéo thì giữ
 * nguyên.
 */
const PREVIOUS_HEADER_DEFAULTS = [
  { clarity: 0.5, opacity: 0.56, bezel: 20, refraction: 30 },
  { clarity: 0.68, opacity: 0.42, bezel: 22, refraction: 34 },
  { clarity: 0.78, opacity: 0.34, bezel: 22, refraction: 34 },
];
const PREVIOUS_HEADER_OPTICS = [
  { bezel: 20, refraction: 30 },
  { bezel: 22, refraction: 34 },
];

function migrateLegacyGlassComponent(key, input, next, def) {
  const clarity = Number(input.clarity);
  const opacity = Number(input.opacity);

  if (key === 'header' && Number.isFinite(clarity) && Number.isFinite(opacity)) {
    const previous = PREVIOUS_HEADER_DEFAULTS.find(
      (pair) =>
        Math.abs(clarity - pair.clarity) < 0.005 &&
        Math.abs(opacity - pair.opacity) < 0.005,
    );
    if (previous) {
      next.clarity = def.clarity;
      next.opacity = def.opacity;
      if (Number(input.bezel) === previous.bezel) next.bezel = def.bezel;
      if (Number(input.refraction) === previous.refraction) next.refraction = def.refraction;
    } else if (
      Math.abs(clarity - def.clarity) < 0.005 &&
      Math.abs(opacity - def.opacity) < 0.005
    ) {
      // Đã lưu clarity/opacity mới nhưng optics vẫn là default cũ: nâng optics.
      const previousOptics = PREVIOUS_HEADER_OPTICS.find(
        (pair) => Number(input.bezel) === pair.bezel && Number(input.refraction) === pair.refraction,
      );
      if (previousOptics) {
        next.bezel = def.bezel;
        next.refraction = def.refraction;
      }
    }
  }

  const legacy = LEGACY_GLASS_DEFAULTS[key];
  if (!legacy) return next;

  const exact = clarity === legacy.clarity && opacity === legacy.opacity;
  // Người dùng có thể đã kéo slider quanh default cũ; bắt cả vùng "gần như
  // trong suốt" để top bar/sidebar không tiếp tục biến mất sau khi nâng cấp.
  const nearLegacy =
    key !== 'metric' &&
    Number.isFinite(clarity) &&
    Number.isFinite(opacity) &&
    clarity >= 0.9 &&
    clarity <= 1 &&
    opacity >= 0 &&
    opacity <= (key === 'button' ? 0.35 : 0.2);
  if (!exact && !nearLegacy) return next;

  next.clarity = def.clarity;
  next.opacity = def.opacity;
  if (Number(input.bezel) === legacy.bezel) next.bezel = def.bezel;
  if (Number(input.refraction) === legacy.refraction) next.refraction = def.refraction;
  if (legacy.shape && next.shape === legacy.shape) next.shape = def.shape;
  return next;
}

const clamp01 = (value, fallback) => {
  const number = Number(value);
  return Number.isFinite(number) ? Math.min(1, Math.max(0, number)) : fallback;
};

function normalizeGlassComponent(key, source) {
  const def = GLASS_COMPONENT_BY_KEY.get(key).defaults;
  const input = source && typeof source === 'object' ? source : {};
  const bezel = Number(input.bezel);
  const refraction = Number(input.refraction);
  const normalized = {
    enabled: typeof input.enabled === 'boolean' ? input.enabled : def.enabled,
    variant: GLASS_VARIANT_VALUES.has(input.variant) ? input.variant : def.variant,
    clarity: clamp01(input.clarity, def.clarity),
    opacity: clamp01(input.opacity, def.opacity),
    shape: GLASS_SHAPE_VALUES.has(input.shape) ? input.shape : def.shape,
    lens: GLASS_LENS_VALUES.has(input.lens) ? input.lens : def.lens,
    bezel: Number.isFinite(bezel) ? Math.min(60, Math.max(0, bezel)) : def.bezel,
    refraction: Number.isFinite(refraction)
      ? Math.min(100, Math.max(0, refraction))
      : def.refraction,
  };
  return migrateLegacyGlassComponent(key, input, normalized, def);
}

export const DEFAULT_GLASS_COMPONENTS = Object.fromEntries(
  GLASS_COMPONENT_DEFS.map((item) => [item.key, normalizeGlassComponent(item.key)]),
);

export function getGlassShapeRadius(shape) {
  return GLASS_SHAPES.find((item) => item.value === shape)?.radius || 'inherit';
}

export function getGlassShapeLabel(shape) {
  return GLASS_SHAPES.find((item) => item.value === shape)?.label || shape;
}

/* ------------------------------------------------------------------ */
/* Defaults & helpers                                                  */
/* ------------------------------------------------------------------ */

export const DEFAULT_CUSTOMIZATION = {
  version: 1,
  themeId: 'sketch-classic',
  typeId: 'journal',
  shapeId: 'drafted',
  accentOverride: null,
  material: 'standard',
  glassComponents: DEFAULT_GLASS_COMPONENTS,
  effects: {
    transition: 'settle',
    motion: 'subtle',
    bg: 'radial',
    texture: 'none',
    cursor: 'none',
    hover: 'border',
  },
  appearance: {
    mode: 'system',
    background: null,
    brightness: 100,
  },
  components: {
    button: 'solid',
    card: 'sheet',
    input: 'line',
    tabs: 'underline',
    badge: 'tag',
    metric: 'strip',
    table: 'ruled',
    shell: 'pine',
    header: 'glass',
    pageHead: 'rule',
  },
};

const THEME_BY_ID = new Map(THEMES.map((theme) => [theme.id, theme]));
const TYPE_BY_ID = new Map(TYPE_PAIRS.map((pair) => [pair.id, pair]));
const SHAPE_BY_ID = new Map(SHAPES.map((shape) => [shape.id, shape]));
const EFFECT_VALUES = new Map(
  EFFECT_GROUPS.map((group) => [group.key, new Set(group.options.map((option) => option.value))]),
);
const COMPONENT_VALUES = new Map(
  COMPONENT_GROUPS.map((group) => [
    group.key,
    new Set(group.options.map((option) => option.value)),
  ]),
);

export function getTheme(id) {
  return THEME_BY_ID.get(id) || THEMES[0];
}

export function getTypePair(id) {
  return TYPE_BY_ID.get(id) || TYPE_PAIRS[0];
}

export function getShape(id) {
  return SHAPE_BY_ID.get(id) || SHAPES[1];
}

export function getAccentScale(theme, accentOverride) {
  if (theme.exact && !accentOverride) return PROTOCOL_ACCENT;
  return accentRamp(accentOverride || theme.accent);
}

export function getInkScale(theme) {
  return theme.exact ? PROTOCOL_INK : inkRamp(theme.ink);
}

export function getDangerScale(theme) {
  return theme.exact ? PROTOCOL_DANGER : accentRamp(theme.danger, { accessible: false });
}

export function getWarnScale(theme) {
  return theme.exact ? PROTOCOL_WARN : accentRamp(theme.warn, { accessible: false });
}

export function getOptionLabel(groupKey, value) {
  const group = EFFECT_GROUPS.find((item) => item.key === groupKey);
  return group?.options.find((option) => option.value === value)?.label || value;
}

export function getComponentLabel(groupKey, value) {
  const group = COMPONENT_GROUPS.find((item) => item.key === groupKey);
  return group?.options.find((option) => option.value === value)?.label || value;
}

function normalizeAppearance(raw) {
  const brightness = Number(raw?.brightness);
  return {
    mode: ['light', 'dark', 'system'].includes(raw?.mode) ? raw.mode : 'system',
    background: normalizeHex(raw?.background) || null,
    brightness: Number.isFinite(brightness) ? Math.min(130, Math.max(60, brightness)) : 100,
  };
}

export function normalizeCustomization(input) {
  const base = {
    ...DEFAULT_CUSTOMIZATION,
    effects: { ...DEFAULT_CUSTOMIZATION.effects },
    appearance: { ...DEFAULT_CUSTOMIZATION.appearance },
    components: { ...DEFAULT_CUSTOMIZATION.components },
    glassComponents: Object.fromEntries(
      GLASS_COMPONENT_DEFS.map((item) => [item.key, { ...DEFAULT_GLASS_COMPONENTS[item.key] }]),
    ),
  };
  if (!input || typeof input !== 'object') return base;

  const next = {
    ...base,
    version: 1,
    themeId: THEME_BY_ID.has(input.themeId) ? input.themeId : base.themeId,
    typeId: TYPE_BY_ID.has(input.typeId) ? input.typeId : base.typeId,
    shapeId: SHAPE_BY_ID.has(input.shapeId) ? input.shapeId : base.shapeId,
    accentOverride: normalizeHex(input.accentOverride) || null,
    material: input.material === 'liquid' ? 'liquid' : 'standard',
    appearance: normalizeAppearance(input.appearance),
    glassComponents: Object.fromEntries(
      GLASS_COMPONENT_DEFS.map((item) => [
        item.key,
        normalizeGlassComponent(item.key, input.glassComponents?.[item.key]),
      ]),
    ),
  };

  for (const group of EFFECT_GROUPS) {
    const value = input.effects?.[group.key];
    if (EFFECT_VALUES.get(group.key)?.has(value)) next.effects[group.key] = value;
  }
  for (const group of COMPONENT_GROUPS) {
    const value = input.components?.[group.key];
    if (COMPONENT_VALUES.get(group.key)?.has(value)) next.components[group.key] = value;
  }

  return next;
}

export function countActiveEffects(effects) {
  let count = 0;
  if (effects.transition && effects.transition !== 'settle') count += 1;
  if (effects.motion !== 'subtle') count += 1;
  if (effects.bg !== 'radial') count += 1;
  if (effects.texture !== 'none') count += 1;
  if (effects.cursor !== 'none') count += 1;
  if (effects.hover !== 'border') count += 1;
  return count;
}

export function countComponentChanges(components) {
  return Object.entries(DEFAULT_CUSTOMIZATION.components).filter(
    ([key, value]) => components[key] !== value,
  ).length;
}
