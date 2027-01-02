import { INK, YEL, RED, GRN, PUR, BLU, CREAM } from './palette.js';

const SANS = "'Be Vietnam Pro', system-ui, sans-serif";

/** Tia lấp lánh 4 cánh (cạnh lõm) tâm (cx, cy), bán kính r. */
function spark(cx, cy, r, k = 0.26) {
  const s = r * k;
  return `M${cx} ${cy - r}C${cx + s * 0.7} ${cy - s} ${cx + s} ${cy - s * 0.7} ${cx + r} ${cy}C${cx + s} ${cy + s * 0.7} ${cx + s * 0.7} ${cy + s} ${cx} ${cy + r}C${cx - s * 0.7} ${cy + s} ${cx - s} ${cy + s * 0.7} ${cx - r} ${cy}C${cx - s} ${cy - s * 0.7} ${cx - s * 0.7} ${cy - s} ${cx} ${cy - r}Z`;
}

/** Ngôi sao 5 cánh tâm (cx, cy), bán kính ngoài R. */
function star(cx, cy, R, r = R * 0.46, rot = -90) {
  const pts = [];
  for (let i = 0; i < 10; i += 1) {
    const a = ((rot + i * 36) * Math.PI) / 180;
    const rr = i % 2 === 0 ? R : r;
    pts.push(`${(cx + rr * Math.cos(a)).toFixed(2)} ${(cy + rr * Math.sin(a)).toFixed(2)}`);
  }
  return `M${pts.join('L')}Z`;
}

/* Thẻ giữa (xanh) có góc gấp trên-phải; thẻ trước có góc gấp dưới-phải. */
const BLUE_CARD_PATH = 'M75 21H130L139 30V66A8 8 0 0 1 131 74H75A8 8 0 0 1 67 66V29A8 8 0 0 1 75 21Z';
const FRONT_CARD_PATH = 'M48.5 24H111.5A9.5 9.5 0 0 1 121 33.5V78.5L113.5 86H48.5A9.5 9.5 0 0 1 39 76.5V33.5A9.5 9.5 0 0 1 48.5 24Z';

/* Các mốc ôn tập ngắt quãng trên thẻ trước. */
const STEPS = [
  { x: 49.6, label: '1d', fill: YEL, r: 2.8 },
  { x: 69.2, label: '3d', fill: GRN, r: 2.8 },
  { x: 88.8, label: '7d', fill: RED, r: 3.7, current: true },
  { x: 108.4, label: '14d', fill: BLU, r: 2.8 },
];
const TRACK_Y = 51.6;

/* Ba nút tự đánh giá: Again / Hard / Good (mặt buồn – thẳng – cười). */
const RATINGS = [
  { x: 45.8, fill: RED, mood: 'sad' },
  { x: 69.4, fill: YEL, mood: 'flat' },
  { x: 93.0, fill: GRN, mood: 'happy' },
];

const HALFTONE = Array.from({ length: 9 }, (_, i) => ({
  x: 8.1 + (i % 3) * 2.6,
  y: 85.4 + Math.floor(i / 3) * 2.6,
}));

export default function FeatureLearn() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <defs>
        <clipPath id="fl-purple-clip">
          <rect x="18" y="17" width="70" height="53" rx="8.5" />
        </clipPath>
        <clipPath id="fl-blue-clip">
          <path d={BLUE_CARD_PATH} />
        </clipPath>
      </defs>

      {/* ===== Nền: blob xanh nhạt, chấm halftone, cung chấm bi ===== */}
      <path
        d="M12 52C9 31 29 14 55 9.5C82 5 113 8 136 23C155 36 155 61 141 77C126 92 97 95.5 67 93.5C41 92 16 76 12 52Z"
        fill={BLU}
        opacity="0.34"
      />
      <g fill={INK} opacity="0.32">
        {HALFTONE.map((d, i) => (
          <circle key={'hl' + i} cx={d.x} cy={d.y} r="0.72" />
        ))}
      </g>
      <path
        d="M6.6 41C4.4 55 7 70 15.2 81.6C20.2 88 27 92.2 34.6 94.4"
        stroke={INK}
        strokeOpacity="0.42"
        strokeWidth="1.5"
        strokeDasharray="0.1 3.7"
        strokeLinecap="round"
      />

      {/* ===== Đồng hồ báo thức nhỏ (góc trên-trái) ===== */}
      <g>
        <path d="M13.2 18.9L11.6 21.4M19.8 18.9L21.4 21.4" stroke={INK} strokeWidth="2" strokeLinecap="round" />
        <circle cx="12.3" cy="8.6" r="2.3" fill={YEL} stroke={INK} strokeWidth="1.6" />
        <circle cx="20.7" cy="8.6" r="2.3" fill={YEL} stroke={INK} strokeWidth="1.6" />
        <path d="M16.5 7.5V6.1" stroke={INK} strokeWidth="1.7" strokeLinecap="round" />
        <circle cx="16.5" cy="6" r="1.3" fill={RED} stroke={INK} strokeWidth="1.1" />
        <circle cx="16.5" cy="13.8" r="6" fill={CREAM} stroke={INK} strokeWidth="2.3" />
        <path d="M16.5 9.9V9.3M20.4 13.8H21M16.5 17.7V18.3M12.6 13.8H12" stroke={INK} strokeWidth="1" strokeLinecap="round" opacity="0.55" />
        <path d="M16.5 13.8L14.3 12.1M16.5 13.8L19.6 10.6" stroke={INK} strokeWidth="1.8" strokeLinecap="round" />
        <circle cx="16.5" cy="13.8" r="1.05" fill={RED} stroke={INK} strokeWidth="0.7" />
      </g>

      {/* ===== Huy hiệu vòng lặp ôn tập (góc trên-phải) ===== */}
      <g transform="rotate(8 133.6 13.9)">
        <circle cx="134.7" cy="15.3" r="8.3" fill={INK} />
        <circle cx="133.6" cy="13.9" r="8.3" fill={YEL} stroke={INK} strokeWidth="2.3" />
        <g transform="translate(133.6 13.9)">
          <g className="doodle-wiggle" style={{ animationDuration: '4.8s' }}>
            <path d="M-5.71-2.66A6.2 6.2 0 0 1-2.12-5.83" stroke={CREAM} strokeWidth="1.5" strokeLinecap="round" opacity="0.9" />
            <path d="M-4.25-1.14A4.4 4.4 0 0 1 3.81-2.2" stroke={INK} strokeWidth="2" strokeLinecap="round" />
            <path d="M1.32-3.3L3.81-2.2L4.1-4.91" stroke={INK} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
            <path d="M4.25 1.14A4.4 4.4 0 0 1-3.81 2.2" stroke={INK} strokeWidth="2" strokeLinecap="round" />
            <path d="M-1.32 3.3L-3.81 2.2L-4.1 4.91" stroke={INK} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
          </g>
        </g>
      </g>

      {/* ===== Thẻ sau: tím, nghiêng trái, tab chỉ mục + "Q" ===== */}
      <g transform="rotate(-17 53 43.5)">
        <rect x="18" y="17" width="70" height="53" rx="8.5" transform="translate(1.7 2.1)" fill={INK} />
        <path d="M30.5 19V14.4Q30.5 11.8 33.1 11.8H45.9Q48.5 11.8 48.5 14.4V19Z" fill={YEL} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
        <rect x="18" y="17" width="70" height="53" rx="8.5" fill={PUR} />
        <g clipPath="url(#fl-purple-clip)">
          <path d="M18 50L44 17H54L18 63Z" fill={CREAM} opacity="0.28" />
          <path d="M18 71L58 17H61.5L18 76Z" fill={CREAM} opacity="0.2" />
        </g>
        <rect x="18" y="17" width="70" height="53" rx="8.5" stroke={INK} strokeWidth="2.8" />
        <path d="M35 14.8H43.6" stroke={INK} strokeWidth="1.6" strokeLinecap="round" />
        <circle cx="29.5" cy="31.2" r="6.4" fill={CREAM} stroke={INK} strokeWidth="2.1" />
        <text x="29.5" y="34.1" textAnchor="middle" fontSize="8.4" fontWeight="900" fill={INK} style={{ fontFamily: SANS }}>Q</text>
        <rect x="39" y="23.6" width="24" height="4" rx="2" fill={INK} opacity="0.62" />
        <circle cx="67.6" cy="25.6" r="2" fill={RED} stroke={INK} strokeWidth="1.2" />
        <path d={star(29.8, 46, 5.3, 2.45)} fill={YEL} stroke={INK} strokeWidth="1.6" strokeLinejoin="round" />
        <rect x="25.8" y="56.2" width="7.4" height="2.4" rx="1.2" fill={INK} opacity="0.42" />
        <rect x="25.8" y="60.7" width="6.2" height="2.8" rx="1.4" fill={GRN} stroke={INK} strokeWidth="0.9" />
      </g>

      {/* ===== Thẻ giữa: xanh dương, nghiêng phải, góc gấp + "A" ===== */}
      <g transform="rotate(13 103 47.5)">
        <path d={BLUE_CARD_PATH} transform="translate(1.7 2.1)" fill={INK} />
        <path d={BLUE_CARD_PATH} fill={BLU} />
        <g clipPath="url(#fl-blue-clip)">
          <path d="M67 41L83 21H93L67 52Z" fill={CREAM} opacity="0.3" />
          <path d="M67 57L88 21H91.5L67 64Z" fill={CREAM} opacity="0.2" />
          <path d="M132.5 35Q135.5 46 131 59" stroke={CREAM} strokeWidth="2.6" strokeLinecap="round" opacity="0.6" />
        </g>
        <path d={BLUE_CARD_PATH} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
        <circle cx="80" cy="24.7" r="1.45" fill={RED} stroke={INK} strokeWidth="0.95" />
        <path d="M130 21L139 30L130 30Z" fill={CREAM} stroke={INK} strokeWidth="2.1" strokeLinejoin="round" />
        <path d="M131.6 28.7Q131.7 26.8 133.7 26.3" stroke={INK} strokeWidth="0.95" strokeLinecap="round" opacity="0.35" />
        <circle cx="129.8" cy="38.2" r="5.3" fill={CREAM} stroke={INK} strokeWidth="1.95" />
        <text x="129.8" y="40.85" textAnchor="middle" fontSize="7.2" fontWeight="900" fill={INK} style={{ fontFamily: SANS }}>A</text>
        <rect x="124.4" y="51" width="12.2" height="3.6" rx="1.8" fill={INK} opacity="0.6" />
        <rect x="126.6" y="57" width="8.6" height="3.2" rx="1.6" fill={INK} opacity="0.4" />
        <path d={star(133.9, 65.8, 3.7, 1.7)} fill={YEL} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" />
      </g>

      {/* ===== Thẻ trước: kem, "SM-2", tiến độ ôn tập, nút đánh giá ===== */}
      <g transform="rotate(-2 80 55)">
        <path d={FRONT_CARD_PATH} transform="translate(2.2 2.6)" fill={INK} />
        <path d={FRONT_CARD_PATH} fill={CREAM} stroke={INK} strokeWidth="3" strokeLinejoin="round" />

        {/* Vệt highlight vàng dưới tiêu đề */}
        <rect x="44.3" y="28" width="51.5" height="16.6" rx="4" fill={YEL} transform="rotate(-1.2 70.05 36.3)" />
        <text x="46.4" y="42" fontSize="16.8" fontWeight="900" letterSpacing="-0.2" fill={INK} style={{ fontFamily: SANS }}>SM-2</text>

        {/* Huy hiệu não bộ (ghi nhớ) */}
        <circle cx="106.4" cy="35.7" r="6.4" fill={PUR} stroke={INK} strokeWidth="2.1" />
        <g transform="translate(106.4 35.75) scale(0.47)">
          <path
            d="M0 5.8C-1.2 7.4-3.6 7.2-4.2 5.2C-6.2 5.4-8 3.6-7.6 1.6C-9.2 0.4-9.4-2.2-7.8-3.6C-8.2-5.6-6.4-7.2-4.4-6.8C-3.4-8.2-1.2-8.4 0-7.2C1.2-8.4 3.4-8.2 4.4-6.8C6.4-7.2 8.2-5.6 7.8-3.6C9.4-2.2 9.2 0.4 7.6 1.6C8 3.6 6.2 5.4 4.2 5.2C3.6 7.2 1.2 7.4 0 5.8Z"
            fill={CREAM}
            stroke={INK}
            strokeWidth="2.6"
            strokeLinejoin="round"
          />
          <path d="M0-6.6V5.8M-4.6-3.4C-3.4-4.4-2.2-4.4-1.2-3.6M-4.8 0.6C-3.6-0.4-2.4-0.4-1.4 0.4M4.6-3.4C3.4-4.4 2.2-4.4 1.2-3.6M4.8 0.6C3.6-0.4 2.4-0.4 1.4 0.4" stroke={INK} strokeWidth="2.1" strokeLinecap="round" />
        </g>

        {/* Trục lặp ngắt quãng: 1d · 3d · 7d · 14d */}
        <path d={`M49.6 ${TRACK_Y}H108.4`} stroke={INK} strokeOpacity="0.32" strokeWidth="1.8" strokeLinecap="round" strokeDasharray="1.4 3.6" />
        <path d={`M49.6 ${TRACK_Y}H88.8`} stroke={INK} strokeWidth="2.2" strokeLinecap="round" strokeDasharray="100" pathLength="100" className="idle-loop gym-drawline" />
        {STEPS.map((st) => (
          <g key={st.label}>
            <circle cx={st.x} cy={TRACK_Y} r={st.r} fill={st.fill} stroke={INK} strokeWidth={st.current ? 1.9 : 1.7} />
            {st.current && <circle cx={st.x - 1} cy={TRACK_Y - 1} r="1" fill={CREAM} />}
            <text x={st.x} y="61" textAnchor="middle" fontSize="5.9" fontWeight="800" fill={INK} style={{ fontFamily: SANS }}>{st.label}</text>
          </g>
        ))}

        {/* Ba nút đánh giá cảm xúc */}
        {RATINGS.map((b) => {
          const cx = b.x + 10.2;
          const y = 64.3;
          return (
            <g key={b.mood}>
              <rect x={b.x + 1} y={y + 1.35} width="20.4" height="11.7" rx="4.2" fill={INK} />
              <rect x={b.x} y={y} width="20.4" height="11.7" rx="4.2" fill={b.fill} stroke={INK} strokeWidth="2.05" />
              <path d={`M${cx - 7.3} ${y + 4.9}Q${cx - 7.1} ${y + 3.2} ${cx - 5.2} ${y + 2.7}`} stroke={CREAM} strokeWidth="1.25" strokeLinecap="round" opacity="0.9" />
              <circle cx={cx - 2.7} cy={y + 4.0} r="0.95" fill={INK} />
              <circle cx={cx + 2.7} cy={y + 4.0} r="0.95" fill={INK} />
              {b.mood === 'sad' && <path d={`M${cx - 2.9} ${y + 8.6}Q${cx} ${y + 6.2} ${cx + 2.9} ${y + 8.6}`} stroke={INK} strokeWidth="1.65" strokeLinecap="round" />}
              {b.mood === 'flat' && <path d={`M${cx - 2.7} ${y + 7.6}H${cx + 2.7}`} stroke={INK} strokeWidth="1.65" strokeLinecap="round" />}
              {b.mood === 'happy' && <path d={`M${cx - 3.2} ${y + 6.5}Q${cx} ${y + 10.1} ${cx + 3.2} ${y + 6.5}`} stroke={INK} strokeWidth="1.65" strokeLinecap="round" />}
            </g>
          );
        })}

        {/* Chân thẻ: đồng hồ nhỏ, vạch chữ, chấm màu, tia sáng */}
        <circle cx="49.3" cy="82.0" r="2.7" fill={CREAM} stroke={INK} strokeWidth="1.5" />
        <path d="M49.3 80.5V82L50.5 82.7" stroke={INK} strokeWidth="1.2" strokeLinecap="round" />
        <rect x="54" y="80.8" width="15.5" height="2.4" rx="1.2" fill={INK} opacity="0.32" />
        <circle cx="74.3" cy="82" r="1.75" fill={YEL} stroke={INK} strokeWidth="1" />
        <circle cx="78.7" cy="82" r="1.75" fill={RED} stroke={INK} strokeWidth="1" />
        <circle cx="83.1" cy="82" r="1.75" fill={GRN} stroke={INK} strokeWidth="1" />
        <path d="M88 82H103" stroke={INK} strokeOpacity="0.35" strokeWidth="1.7" strokeLinecap="round" strokeDasharray="0.1 3.2" />
        <path d={spark(107.3, 82, 2.6)} fill={YEL} stroke={INK} strokeWidth="1.1" strokeLinejoin="round" />

        {/* Góc gấp vàng */}
        <path d="M113.5 86L121 78.5L113.5 78.5Z" fill={YEL} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
        <path d="M116 82.2L118.2 82.2L118.2 80.1" stroke={INK} strokeWidth="1" strokeLinecap="round" strokeLinejoin="round" opacity="0.35" />
      </g>

      {/* ===== Điểm xuyết: sparkles ===== */}
      <path d={spark(50, 7.6, 3.3)} fill={RED} stroke={INK} strokeWidth="1.3" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.4s' }} />
      <path d={spark(148.6, 88.2, 5.4)} fill={YEL} stroke={INK} strokeWidth="1.6" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.1s' }} />
      <path d={spark(150.2, 27.8, 2.6)} fill={CREAM} stroke={INK} strokeWidth="1.2" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '1.1s' }} />
    </svg>
  );
}
