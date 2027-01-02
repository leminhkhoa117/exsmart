// Grid 24 × 24. Nét phụ và mảng nhấn dùng chung màu với viền của Icon.
const wash = { fill: 'currentColor', fillOpacity: 0.15 };
const ink = { fill: 'currentColor', stroke: 'none' };
const ribbon = 'M6 20.5V6a2.5 2.5 0 0 1 2.5-2.5h7A2.5 2.5 0 0 1 18 6v14.5L12 16Z';

export const DOMAIN_ICONS = {
  activity: (
    <>
      <path d="M3.6 12h2.6l1.9 3L11 4.5l2.6 15 2.7-9.6 1.5 2.1h2.6" strokeWidth="1.8" />
      <circle cx="20.2" cy="12" r="1.45" {...ink} />
      <path d="M8.93 12 11 4.5l2.6 15 2.11-7.5Z" {...wash} stroke="none" />
    </>
  ),
  calculator: (
    <>
      <rect x="4.8" y="3.25" width="14.4" height="17.5" rx="2.8" strokeWidth="1.8" />
      <path d="M4.8 9V6q0-2.75 2.8-2.75h8.8q2.8 0 2.8 2.75v3Z" {...wash} stroke="none" />
      <path d="M5 9h14M13.2 6.2h2.6" strokeWidth="1.4" />
      <path d="M8.35 12h0m3.65 0h0m3.65 0h0M8.35 15h0m3.65 0h0m3.65 0h0" strokeWidth="1.65" />
      <path d="M8.35 18h7.3" strokeWidth="1.55" />
    </>
  ),
  scale: (
    <>
      <path d="M7.6 3.5h8.8c3.1 0 4.8 1.8 4.5 5l-.8 8.1c-.25 2.6-1.7 4-4.4 4H8.3c-2.7 0-4.15-1.4-4.4-4l-.8-8.1c-.3-3.2 1.4-5 4.5-5Z" strokeWidth="1.8" />
      <path d="M6.7 8.7Q12 4.2 17.3 8.7l-2.4 3.6H9.1Z" {...wash} strokeWidth="1.4" />
      <path d="m12 12.2 1.2-2.5" strokeWidth="1.5" />
      <path d="M7.6 15.1l.3 2.3m8.5-2.3-.3 2.3" strokeWidth="1.85" />
    </>
  ),
  flame: (
    <>
      <path d="M10.2 3.2c5.4 2.3 6.6 6 5.7 9 1.5-.7 2.4-2.1 2.8-3.4 3.5 6.4-.5 12.1-6.7 12.1-4.5 0-7.6-3.1-7.6-7.1 0-4.9 6.6-6.2 5.8-10.6Z" strokeWidth="1.8" />
      <path d="M12 20.9c-4.5-.9-4.6-5.2-.4-9.1-.1 3.1 3.9 3.4 3.6 6.2-.15 1.5-1.5 2.9-3.2 2.9Z" {...wash} strokeWidth="1.5" />
    </>
  ),
  dumbbell: (
    <g transform="rotate(-32 12 12)">
      <path d="M8.4 12h7.2M1.5 12h.8m19.4 0h.8" strokeWidth="1.9" />
      <rect x="5.1" y="5.8" width="3.3" height="12.4" rx="1.45" {...wash} />
      <rect x="15.6" y="5.8" width="3.3" height="12.4" rx="1.45" {...wash} />
      <path d="M5.1 8H4q-1.7 0-1.7 1.7v4.6Q2.3 16 4 16h1.1m13.8-8H20q1.7 0 1.7 1.7v4.6Q21.7 16 20 16h-1.1" strokeWidth="1.4" />
    </g>
  ),
  utensils: (
    <>
      <path d="M4 3.5 3.85 8a3.4 3.4 0 0 0 6.8 0l-.15-4.5M7.25 3.5V8m0 3.5v9" strokeWidth="1.85" />
      <path d="M19 13.5h-4.8C14.2 8.2 16 4.9 19 3.5Zm0 0v7" {...wash} strokeWidth="1.85" />
    </>
  ),
  drop: (
    <>
      <path d="M11 3.4C10 6.5 4.3 10 4.3 14a6.7 6.7 0 0 0 13.4 0C17.7 10 12 6.5 11 3.4Z" {...wash} strokeWidth="1.8" />
      <path d="M14.4 14a3.4 3.4 0 0 1-3.4 3.4" strokeWidth="1.5" />
      <path d="M18.7 4.2c-.4 1.1-1.9 2.4-1.9 3.6a1.9 1.9 0 1 0 3.8 0c0-1.2-1.5-2.5-1.9-3.6Z" {...ink} />
    </>
  ),
  ruler: (
    <g transform="rotate(-39 12 12)">
      <rect x="2.3" y="8.1" width="19.4" height="7.8" rx="1.5" strokeWidth="1.8" />
      <path d="M2.5 13.2h19v1.1q0 1.5-1.5 1.5H4q-1.5 0-1.5-1.5Z" {...wash} stroke="none" />
      <path d="M8.7 8.2v3.3m3.2-3.3v1.9m3.2-1.9v3.3m3.2-3.3v1.9" strokeWidth="1.45" />
      <circle cx="5.6" cy="12" r="1.1" {...ink} />
    </g>
  ),
  body: (
    <>
      <circle cx="12" cy="4.8" r="2.2" {...ink} />
      <path d="M4.5 15.6 6 10.8q.6-1.9 2.6-1.9h6.8q2 0 2.6 1.9l1.5 4.8" strokeWidth="1.9" />
      <path d="M8.2 9h7.6l-.5 3.3-.9 2.8H9.6l-.9-2.8Z" {...wash} stroke="none" />
      <path d="M8.7 12.3q1.2 2.5.8 4.1l-1 4.1m6.8-8.2q-1.2 2.5-.8 4.1l1 4.1" strokeWidth="1.95" />
      <path d="M9.6 15.1 12 16l2.4-.9" strokeWidth="1.45" />
    </>
  ),
  target: (
    <>
      <circle cx="12" cy="12" r="7.7" strokeWidth="1.65" />
      <circle cx="12" cy="12" r="4.35" strokeWidth="1.4" />
      <circle cx="12" cy="12" r="2.65" {...wash} stroke="none" />
      <circle cx="12" cy="12" r="1.45" {...ink} />
      <path d="M12 3v2.5M12 21v-2.5M3 12h2.5M21 12h-2.5" strokeWidth="1.55" />
    </>
  ),
  book: (
    <>
      <path d="M12 7Q8.5 4.4 3.2 5v12.5Q8.5 17 12 19.6Z" {...wash} stroke="none" />
      <path d="M12 7Q8.5 4.4 3.2 5v12.5Q8.5 17 12 19.6q3.5-2.6 8.8-2.1V5Q15.5 4.4 12 7v12.6" strokeWidth="1.8" />
      <path d="M6.2 9q1.6 0 2.9.6m-2.9 2.8q1.6 0 2.9.6" strokeWidth="1.4" />
      <path d="M15.1 5.5 18 5v7l-1.45-1.2-1.45 1.7Z" {...ink} />
    </>
  ),
  cards: (
    <>
      <path d="m4.4 8.6.9-3.4q.5-2 2.7-1.5l11.1 2.6q2.2.5 1.9 2.7l-.9 6.2q-.3 1.9-2.7 1.5v-6q0-2.2-2.2-2.2H5.4Z" {...wash} strokeWidth="1.55" />
      <path d="M5.4 8.5h9.8q2.2 0 2.2 2.2v5.7l-4 4h-8q-2.2 0-2.2-2.2v-7.5q0-2.2 2.2-2.2Z" strokeWidth="1.8" />
      <path d="M13.4 20.4v-3q0-1 1-1h3" strokeWidth="1.35" />
      <circle cx="6.7" cy="12.5" r="1" {...ink} />
      <path d="M10 12.5h3.7m-7 3.6h3.3" strokeWidth="1.45" />
    </>
  ),
  notebook: (
    <>
      <rect x="5.6" y="3.4" width="14.5" height="17.2" rx="2.5" strokeWidth="1.8" />
      <path d="M3.5 7.3h4.1M3.5 12h4.1m-4.1 4.7h4.1" strokeWidth="1.9" />
      <path d="M14 3.5h3.5v6L15.75 8 14 9.5Z" {...ink} />
      <path d="M10.7 12.6h6m-6 3.6h4" strokeWidth="1.45" />
    </>
  ),
  clipboard: (
    <>
      <path d="M8.5 5.2H7q-2.5 0-2.5 2.5v10.5q0 2.5 2.5 2.5h10q2.5 0 2.5-2.5V7.7q0-2.5-2.5-2.5h-1.5" strokeWidth="1.8" />
      <path d="M8.2 6.9 9 4.1q.25-.9 1.3-.9h3.4q1.05 0 1.3.9l.8 2.8Z" {...wash} strokeWidth="1.55" />
      <path d="m7.6 11.2 1.1 1.1 2-2.3m-3.1 6 1.1 1.1 2-2.3m2.7-3.6h3m-3 4.8h3" strokeWidth="1.5" />
    </>
  ),
  camera: (
    <>
      <rect x="3.1" y="6.1" width="17.8" height="13.3" rx="2.8" strokeWidth="1.8" />
      <path d="M6.5 3.35h3.2M6.3 10v5.5" strokeWidth="1.4" />
      <circle cx="13.1" cy="12.9" r="3.9" {...wash} strokeWidth="1.6" />
      <circle cx="13.1" cy="12.9" r="1.35" {...ink} />
      <circle cx="18" cy="9" r=".8" {...ink} />
    </>
  ),
  checkCircle: (
    <>
      <circle cx="12" cy="12" r="8.65" {...wash} strokeWidth="1.8" />
      <path d="M6.6 11A5.5 5.5 0 0 1 12 6.5" strokeWidth="1.35" />
      <path d="m8.4 13 2.5 2.5 5.3-6" strokeWidth="2.1" />
    </>
  ),
  bolt: (
    <>
      <path d="M14.7 3.2 4.8 13l6.1.8-1.6 7 9.9-9.8-6.1-.8Z" strokeWidth="1.9" />
      <path d="m4.8 13 8.3-2.8 6.1.8-9.9 9.8 1.6-7Z" {...wash} stroke="none" />
    </>
  ),
  bookmark: (
    <>
      <path d={ribbon} strokeWidth="1.8" />
      <path d="M6 8h12V6q0-2.5-2.5-2.5h-7Q6 3.5 6 6Z" {...wash} strokeWidth="1.4" />
    </>
  ),
  bookmarkFill: (
    <path d={`${ribbon} M9.5 6.3a1.7 1.7 0 0 0 0 3.4h5a1.7 1.7 0 0 0 0-3.4Z`} fillRule="evenodd" fill="currentColor" strokeWidth="1.4" />
  ),
  palette: (
    <>
      <path d="M3.2 12.7c0-5.2 4.7-9.3 10-9.3 4.5 0 7.6 3.2 7.6 7.2 0 2.5-1.5 3.7-4 3.7h-1.2c-2 0-2.4 1.7-1.5 3.1 1.2 1.9-.4 3.3-2.9 3.3-4.7 0-8-3.2-8-8Z" {...wash} strokeWidth="1.8" />
      <g {...ink}>
        <circle cx="6.8" cy="12" r="1.2" />
        <circle cx="9.1" cy="8.3" r="1.2" />
        <circle cx="13.2" cy="7" r="1.2" />
        <circle cx="17" cy="9.5" r="1.2" />
      </g>
      <circle cx="9.8" cy="16" r="1.35" strokeWidth="1.35" />
    </>
  ),
  layers: (
    <>
      <path d="M3.3 7.8 11 3.7q1-.55 2 0l7.7 4.1-7.7 4.1q-1 .55-2 0Z" {...wash} strokeWidth="1.8" />
      <path d="m3.3 12 7.7 4.1q1 .55 2 0l7.7-4.1M3.3 16.2l7.7 4.1q1 .55 2 0l7.7-4.1" strokeWidth="1.8" />
    </>
  ),
  sparkles: (
    <>
      <path d="M10 6q1 6 6.8 7.2Q11 14.4 10 20.4q-1-6-6.8-7.2Q9 12 10 6Z" {...wash} strokeWidth="1.8" />
      <path d="M17.5 2.5q.6 3.2 3.8 3.8-3.2.6-3.8 3.8-.6-3.2-3.8-3.8 3.2-.6 3.8-3.8ZM18.7 15.6q.5 2.3 2.8 2.8-2.3.5-2.8 2.8-.5-2.3-2.8-2.8 2.3-.5 2.8-2.8Z" {...ink} />
      <circle cx="4.8" cy="6" r="1.15" {...ink} />
    </>
  ),
  chat: (
    <>
      <path d="M12 4c5.4 0 8.9 3.1 8.9 7.5S17.4 19 12 19q-1.7 0-3-.4l-5 1.8 1.5-4.1q-2.4-2-2.4-4.8C3.1 7.1 6.6 4 12 4Z" {...wash} strokeWidth="1.8" />
      <path d="M8 11.5h0m4 0h0m4 0h0" strokeWidth="2.45" />
    </>
  ),
  send: (
    <>
      <path d="m10.5 13 10-9.5-4.7 17Z" {...wash} stroke="none" />
      <path d="m3.4 9.3 17.1-5.8-4.7 17-5.3-7.5Z" strokeWidth="1.8" />
      <path d="m10.5 13 5.5-5.2M3.5 15.8l2.1-2M5 20.5l4.1-4" strokeWidth="1.5" />
    </>
  ),
};
