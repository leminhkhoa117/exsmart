/**
 * Nhóm icon: Điều hướng & khung ứng dụng: menu, mũi tên, tìm kiếm, cửa sổ, hiển thị.
 * Sketchbook technical: nét chính 2.0–2.3, nét phụ 1.4–1.5, mảng nhấn fillOpacity thấp,
 * chấm đặc currentColor. Toạ độ 24×24; wrapper <Icon> trong ui.jsx truyền stroke gốc.
 */
export const NAV_ICONS = {
  dashboard: (
    <>
      <rect
        x="3"
        y="3"
        width="7"
        height="7"
        rx="2"
        fill="currentColor"
        fillOpacity="0.2"
        strokeWidth="2"
      />
      <rect x="14" y="3" width="7" height="7" rx="2" strokeWidth="2" />
      <circle cx="17.5" cy="6.5" r="1.05" fill="currentColor" stroke="none" />
      <rect x="3" y="14" width="7" height="7" rx="2" strokeWidth="2" />
      <rect x="14" y="14" width="7" height="7" rx="2" fill="currentColor" strokeWidth="2" />
    </>
  ),
  settings: (
    <>
      <path
        d="M18.88 10.72 20.93 10.9A9 9 0 0 1 20.93 13.1L18.88 13.28A7 7 0 0 1 17.77 15.96L19.09 17.54A9 9 0 0 1 17.54 19.09L15.96 17.77A7 7 0 0 1 13.28 18.88L13.1 20.93A9 9 0 0 1 10.9 20.93L10.72 18.88A7 7 0 0 1 8.04 17.77L6.46 19.09A9 9 0 0 1 4.91 17.54L6.23 15.96A7 7 0 0 1 5.12 13.28L3.07 13.1A9 9 0 0 1 3.07 10.9L5.12 10.72A7 7 0 0 1 6.23 8.04L4.91 6.46A9 9 0 0 1 6.46 4.91L8.04 6.23A7 7 0 0 1 10.72 5.12L10.9 3.07A9 9 0 0 1 13.1 3.07L13.28 5.12A7 7 0 0 1 15.96 6.23L17.54 4.91A9 9 0 0 1 19.09 6.46L17.77 8.04A7 7 0 0 1 18.88 10.72Z"
        strokeWidth="2.05"
      />
      <circle cx="12" cy="12" r="3.55" strokeWidth="1.8" />
      <path d="M8.5 11.38a3.55 3.55 0 0 1 2.29-2.72" strokeWidth="2.5" />
      <circle cx="12" cy="12" r="1.25" fill="currentColor" stroke="none" />
    </>
  ),
  logout: (
    <>
      <path
        d="M12.6 3.2H6.2A2.3 2.3 0 0 0 3.9 5.5v10a2.3 2.3 0 0 0 2.3 2.3h6.4"
        strokeWidth="2.05"
      />
      <path d="M7.2 6.9h2.8" strokeWidth="1.45" />
      <path d="M3 21h18" strokeWidth="1.5" />
      <path d="M10.4 10.5h10.2" strokeWidth="2.1" />
      <path d="M16.6 6.5l4 4-4 4" strokeWidth="2.1" />
    </>
  ),
  sun: (
    <>
      <circle cx="12" cy="12" r="3.3" fill="currentColor" fillOpacity="0.16" strokeWidth="2.05" />
      <circle cx="12" cy="12" r="1.05" fill="currentColor" stroke="none" />
      <path d="M12 5.2V3.2M12 18.8v2M5.2 12h-2M18.8 12h2" strokeWidth="2.05" />
      <path
        d="M6.77 6.77 5.85 5.85M17.23 17.23l.92.92M17.23 6.77l.92-.92M6.77 17.23l-.92.92"
        strokeWidth="1.95"
      />
    </>
  ),
  moon: (
    <>
      <path
        d="M8.95 4.54A8.3 8.3 0 1 0 19.47 15.05 7.5 7.5 0 0 1 8.95 4.54Z"
        fill="currentColor"
        fillOpacity="0.15"
        strokeWidth="2.05"
      />
      <path
        d="M17.3 4.1l.44 1.46 1.46.44-1.46.44-.44 1.46-.44-1.46-1.46-.44 1.46-.44Z"
        fill="currentColor"
        strokeWidth="1"
      />
      <circle cx="12.4" cy="5.9" r="1" fill="currentColor" stroke="none" />
    </>
  ),
  menu: (
    <>
      <path d="M3.6 5.8h16.8M3.6 18.2h16.8" strokeWidth="2.15" />
      <path d="M3.6 12h10.8" strokeWidth="2.15" />
      <circle cx="19" cy="12" r="1.4" fill="currentColor" stroke="none" />
    </>
  ),
  grip: (
    <>
      <circle cx="8.4" cy="5.8" r="1.9" fill="currentColor" stroke="none" />
      <circle cx="15.6" cy="5.8" r="1.9" fill="currentColor" stroke="none" />
      <circle cx="8.4" cy="12" r="1.9" fill="currentColor" stroke="none" />
      <circle cx="15.6" cy="12" r="1.9" fill="currentColor" stroke="none" />
      <circle cx="8.4" cy="18.2" r="1.9" fill="currentColor" stroke="none" />
      <circle cx="15.6" cy="18.2" r="1.9" fill="currentColor" stroke="none" />
    </>
  ),
  more: (
    <>
      <circle cx="5.1" cy="12" r="1.95" fill="currentColor" stroke="none" />
      <circle cx="12" cy="12" r="1.95" fill="currentColor" stroke="none" />
      <circle cx="18.9" cy="12" r="1.95" fill="currentColor" stroke="none" />
    </>
  ),
  close: <path d="M5 5l14 14M19 5 5 19" strokeWidth="2.3" />,
  chevronDown: <path d="M5.4 8.8 12 15.2l6.6-6.4" strokeWidth="2.3" />,
  chevronRight: <path d="M8.8 5.4 15.2 12l-6.4 6.6" strokeWidth="2.3" />,
  arrowRight: (
    <>
      <path d="M3.8 12h16.4" strokeWidth="2.15" />
      <path d="M14.6 6.4 20.2 12l-5.6 5.6" strokeWidth="2.15" />
      <path d="M3.8 16h4.6" strokeWidth="1.5" />
    </>
  ),
  arrowUpRight: (
    <>
      <path d="M5.8 18.6 19 5.4" strokeWidth="2.15" />
      <path d="M8.4 5.4H19v10.6" strokeWidth="2.2" />
    </>
  ),
  external: (
    <>
      <path
        d="M10.4 4.6H6.8A2.4 2.4 0 0 0 4.4 7v10.2a2.4 2.4 0 0 0 2.4 2.4h10.2a2.4 2.4 0 0 0 2.4-2.4v-3.8"
        strokeWidth="2.05"
      />
      <path d="M8 10.6V7.8h3.2" strokeWidth="1.45" />
      <path d="M9.2 14.8 20.1 3.9" strokeWidth="2.15" />
      <path d="M14.6 3.9h5.5v5.5" strokeWidth="2.15" />
    </>
  ),
  filter: (
    <>
      <path
        d="M3.1 3.5h17.8l-6.6 9.7v5.4l-4.6 1.9v-7.3Z"
        fill="currentColor"
        fillOpacity="0.15"
        strokeWidth="2.05"
      />
      <path d="M9 7h6" strokeWidth="1.5" />
      <circle cx="12" cy="10.3" r="1.05" fill="currentColor" stroke="none" />
    </>
  ),
  search: (
    <>
      <circle cx="9.9" cy="9.9" r="6.7" fill="currentColor" fillOpacity="0.14" strokeWidth="2.2" />
      <path d="M6.52 8.99A3.5 3.5 0 0 1 8.99 6.52" strokeWidth="1.5" />
      <circle cx="12" cy="7.2" r="0.9" fill="currentColor" stroke="none" />
      <path d="M14.8 14.8 20.1 20.1" strokeWidth="2.6" />
      <path d="M14.34 18.86l1.8 1.8" strokeWidth="1.4" />
    </>
  ),
};
