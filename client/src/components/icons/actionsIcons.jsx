/**
 * Nh?m icon: H?nh ??ng & tr?ng th?i: t?i, l?ch, th?i gian, s?a/x?a, x?c nh?n, c?nh b?o.
 * To? ?? 24?24, n?t currentColor; wrapper <Icon> trong ui.jsx truy?n stroke/fill g?c.
 */
export const ACTION_ICONS = {
  download: (
    <>
      <path d="M4 13.6v3.8a3 3 0 0 0 3 3h10a3 3 0 0 0 3-3v-3.8" strokeWidth="2" />
      <path
        d="M6.4 16.3h11.2v.9a2.2 2.2 0 0 1-2.2 2.2H8.6a2.2 2.2 0 0 1-2.2-2.2z"
        fill="currentColor"
        fillOpacity=".15"
        stroke="none"
      />
      <path d="M12 3.3v5.7" strokeWidth="2.2" />
      <path d="M12 13.6 7.6 8.8h8.8Z" fill="currentColor" fillOpacity=".18" strokeWidth="2" />
      <path d="M8.9 17.2h6.2" strokeWidth="1.5" />
    </>
  ),
  upload: (
    <>
      <path d="M4 13.6v3.8a3 3 0 0 0 3 3h10a3 3 0 0 0 3-3v-3.8" strokeWidth="2" />
      <path
        d="M6.4 16.3h11.2v.9a2.2 2.2 0 0 1-2.2 2.2H8.6a2.2 2.2 0 0 1-2.2-2.2z"
        fill="currentColor"
        fillOpacity=".15"
        stroke="none"
      />
      <path d="M12 17.2V8.4" strokeWidth="2.2" />
      <path d="M12 3.4 16.4 8.2H7.6Z" fill="currentColor" fillOpacity=".18" strokeWidth="2" />
      <path d="M8.9 17.2h6.2" strokeWidth="1.5" />
    </>
  ),
  calendar: (
    <>
      <rect x="3.5" y="5.3" width="17" height="15.5" rx="3" strokeWidth="2" />
      <rect x="4" y="5.8" width="16" height="4.5" rx="2.5" fill="currentColor" fillOpacity=".15" stroke="none" />
      <path d="M3.5 10.3h17" strokeWidth="2" />
      <path d="M8 3.1v3.4M16 3.1v3.4" strokeWidth="2.2" />
      <circle cx="8" cy="13.65" r=".9" fill="currentColor" stroke="none" />
      <circle cx="12" cy="13.65" r=".9" fill="currentColor" stroke="none" />
      <circle cx="16" cy="13.65" r=".9" fill="currentColor" stroke="none" />
      <circle cx="8" cy="17.15" r=".9" fill="currentColor" stroke="none" />
      <circle cx="12" cy="17.15" r=".9" fill="currentColor" stroke="none" />
      <rect x="14" y="15.15" width="4" height="4" rx="1.25" fill="currentColor" fillOpacity=".16" stroke="none" />
      <rect x="14.5" y="15.65" width="3" height="3" rx=".95" fill="currentColor" stroke="none" />
    </>
  ),
  clock: (
    <>
      <circle cx="12" cy="12" r="8.8" strokeWidth="2" />
      <path d="M12 4.2v1.6M19.8 12h-1.6M12 19.8v-1.6M4.2 12h1.6" strokeWidth="1.8" />
      <path d="M12 12 8.88 10.2" strokeWidth="2.2" />
      <path d="M12 12l4.33-2.5" strokeWidth="2.2" />
      <circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none" />
    </>
  ),
  history: (
    <>
      <path d="M4.12 15.68A8.7 8.7 0 1 0 4.47 7.65" strokeWidth="2" />
      <path d="M7.29 6.48 4.47 7.65 4.24 4.72" strokeWidth="2.2" />
      <path d="M12 4.3v1.55M19.7 12h-1.55M12 19.7v-1.55" strokeWidth="1.8" />
      <path d="M12 12 8.88 10.2" strokeWidth="2.2" />
      <path d="M12 12l4.33-2.5" strokeWidth="2.2" />
      <circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none" />
    </>
  ),
  refresh: (
    <>
      <path d="M4.87 8.83A7.8 7.8 0 0 1 19.13 8.83" strokeWidth="2.1" />
      <path d="M20.45 11.8 17.49 9.56 20.77 8.1Z" fill="currentColor" fillOpacity=".18" strokeWidth="2" />
      <path d="M19.13 15.17A7.8 7.8 0 0 1 4.87 15.17" strokeWidth="2.1" />
      <path d="M3.55 12.2 6.51 14.44 3.23 15.9Z" fill="currentColor" fillOpacity=".18" strokeWidth="2" />
      <circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none" />
    </>
  ),
  play: (
    <>
      <path
        d="M7.2 6.5V17.5Q7.2 19.6 9.07 18.48L18.46 12.98Q20.2 12 18.46 11.02L9.07 5.52Q7.2 4.4 7.2 6.5Z"
        fill="currentColor"
        fillOpacity=".13"
        strokeWidth="2.2"
      />
      <path d="M10.6 9.7v4.6L14.6 12Z" fill="currentColor" fillOpacity=".2" stroke="none" />
    </>
  ),
  mail: (
    <>
      <path
        d="M7.7 3.2h8.6a1.5 1.5 0 0 1 1.5 1.5v5.5H6.2V4.7a1.5 1.5 0 0 1 1.5-1.5Z"
        fill="currentColor"
        fillOpacity=".15"
        strokeWidth="2"
      />
      <path d="M8.7 6.75h2.6" strokeWidth="1.5" />
      <circle cx="14.7" cy="6.75" r="1.1" fill="currentColor" stroke="none" />
      <rect x="3" y="10.2" width="18" height="10.4" rx="3" strokeWidth="2" />
      <path d="M4.9 10.6h14.2L12 16.2Z" fill="currentColor" fillOpacity=".15" stroke="none" />
      <path d="M4.5 11 12 16.2 19.5 11" strokeWidth="2" />
    </>
  ),
  lock: (
    <>
      <path d="M7.8 10.4V8.4a4.2 4.2 0 0 1 8.4 0v2" strokeWidth="2.2" />
      <rect x="4.4" y="10.2" width="15.2" height="10.3" rx="3" strokeWidth="2" />
      <rect x="4.9" y="12" width="3.4" height="6.6" rx="1.6" fill="currentColor" fillOpacity=".18" stroke="none" />
      <circle cx="12" cy="14.2" r="1.45" fill="currentColor" stroke="none" />
      <path d="M12 15v1.9" strokeWidth="2" />
    </>
  ),
  users: (
    <>
      <circle cx="9" cy="7.9" r="3.3" fill="currentColor" fillOpacity=".16" strokeWidth="2" />
      <path
        d="M4.2 19.6v-.4a3.2 3.2 0 0 1 3.2-3.2h3.2a3.2 3.2 0 0 1 3.2 3.2v.4Z"
        fill="currentColor"
        fillOpacity=".14"
        stroke="none"
      />
      <path d="M3 20.2v-1.2a4.2 4.2 0 0 1 4.2-4.2h3.6a4.2 4.2 0 0 1 4.2 4.2v1.2" strokeWidth="2" />
      <path d="M15.9 4.9a3.3 3.3 0 0 1 0 6.2" strokeWidth="2" />
      <path d="M20.8 20.2v-1.3a4 4 0 0 0-2.5-3.71" strokeWidth="2" />
    </>
  ),
  edit: (
    <>
      <path
        d="M12.85 5.59 14.62 3.82A2.3 2.3 0 0 1 17.88 7.08L16.11 8.85Z"
        fill="currentColor"
        fillOpacity=".2"
        stroke="none"
      />
      <path d="M6.78 12.8 12.86 6.72l1.13 1.13-6.08 6.08Z" fill="currentColor" fillOpacity=".18" stroke="none" />
      <path d="M4.3 17.4l1.34-4.6 8.98-8.98a2.3 2.3 0 0 1 3.26 3.26l-8.98 8.98Z" strokeWidth="2" />
      <path d="M12.85 5.59 16.11 8.85" strokeWidth="1.5" />
      <path d="M4.3 17.4 4.75 15.87 5.83 16.95Z" fill="currentColor" strokeWidth="1.6" />
      <path d="M4.2 20.9h15.6" strokeWidth="2" />
    </>
  ),
  trash: (
    <>
      <path d="M5.9 9.2h4v8H6.45Z" fill="currentColor" fillOpacity=".16" stroke="none" />
      <path d="M3.6 6.6h16.8" strokeWidth="2.2" />
      <path d="M9 6.6V5.1A1.8 1.8 0 0 1 10.8 3.3h2.4A1.8 1.8 0 0 1 15 5.1v1.5" strokeWidth="2" />
      <path
        d="M5.8 6.6 6.7 18.4Q6.9 20.7 9.2 20.7h5.6q2.3 0 2.5-2.3l.9-11.8"
        strokeWidth="2"
      />
      <path d="M9.9 10.6v6M14.1 10.6v6" strokeWidth="1.7" />
    </>
  ),
  plus: <path d="M4.6 12h14.8M12 4.6v14.8" strokeWidth="2.2" />,
  minus: <path d="M4.6 12h14.8" strokeWidth="2.2" />,
  check: (
    <>
      <path d="M4.6 12.7 9.4 17.5 19.4 6.4" strokeWidth="2.2" />
      <path d="M4.4 20.9h5.6" strokeWidth="1.6" />
    </>
  ),
  alert: (
    <>
      <path d="M6.4 17.8h11.2l1.15 1.15H5.25Z" fill="currentColor" fillOpacity=".16" stroke="none" />
      <path
        d="M11.03 5.16Q12 3.3 12.97 5.16L19.73 18.04Q20.7 19.9 18.6 19.9H5.4Q3.3 19.9 4.28 18.04Z"
        strokeWidth="2"
      />
      <path d="M12 10.6v3" strokeWidth="2.1" />
      <circle cx="12" cy="16.35" r="1.25" fill="currentColor" stroke="none" />
    </>
  ),
  info: (
    <>
      <circle cx="12" cy="12" r="8.8" strokeWidth="2" />
      <circle cx="12" cy="7.9" r="1.3" fill="currentColor" stroke="none" />
      <path d="M12 11.85v4.85" strokeWidth="2.3" />
      <path d="M17.6 11.8A5.6 5.6 0 0 0 15.89 7.97" strokeWidth="1.5" />
    </>
  ),
};
