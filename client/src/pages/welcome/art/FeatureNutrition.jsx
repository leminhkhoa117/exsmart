import { INK, YEL, RED, ORANGE, GRN, BLU, CYAN, VOLT, CREAM } from './palette.js';

const MONO = "'Roboto Mono', ui-monospace, SFMono-Regular, monospace";
const rad = (deg) => (deg * Math.PI) / 180;
/* Cung tròn thuận chiều kim đồng hồ (góc 0° = phải, 90° = xuống). */
const arc = (cx, cy, r, a0, a1) => {
  const pt = (a) => `${(cx + r * Math.cos(rad(a))).toFixed(2)} ${(cy + r * Math.sin(rad(a))).toFixed(2)}`;
  return `M ${pt(a0)} A ${r} ${r} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${pt(a1)}`;
};

/* Vòng macro P/C/F: 3 cung màu (đạm/xanh, carb/cam, béo/đỏ) + chữ cái ở giữa. */
const MACRO_ARCS = [
  { d: arc(21, 22, 8.5, 198, 306), color: GRN },
  { d: arc(21, 22, 8.5, 318, 420), color: ORANGE },
  { d: arc(21, 22, 8.5, 72, 186), color: RED },
];

/* Vạch chia ml chạy dọc thành phải của bình. */
const TICKS = [42, 46.5, 51, 55.5, 60, 64.5, 69, 73.5, 78, 82].map((y, i) => ({ y, major: i % 2 === 0 }));

const BUBBLES = [
  { cx: 45.2, cy: 54.3, r: 1.9 },
  { cx: 60.8, cy: 54.2, r: 1.5 },
  { cx: 47.6, cy: 78.4, r: 2.3 },
  { cx: 60.1, cy: 77.2, r: 1.7 },
  { cx: 58.8, cy: 82.1, r: 1.35 },
];

const HALFTONE = [
  { cx: 5, cy: 8.8, r: 1.2 },
  { cx: 8.4, cy: 5.6, r: 1 },
  { cx: 12.1, cy: 4.2, r: 0.8 },
  { cx: 143, cy: 92.4, r: 1.7 },
  { cx: 147.4, cy: 89.4, r: 1.35 },
  { cx: 147.9, cy: 94.3, r: 1.15 },
  { cx: 151.3, cy: 86.1, r: 1.05 },
  { cx: 151.5, cy: 91.7, r: 0.9 },
];

/* Giọt nước bắn quanh nắp bình. */
const DROPS = [
  { x: 80.2, y: 13.4, s: 0.78, fill: BLU, rot: 18 },
  { x: 90.8, y: 20.2, s: 1, fill: CYAN, rot: 24 },
  { x: 98, y: 32.2, s: 0.72, fill: BLU, rot: 30 },
];

/* Hạt ngũ cốc + hạt đậu rải dưới chân bình và táo. */
const OATS = [
  { x: 77.6, y: 89, rot: -26 },
  { x: 85.8, y: 92.6, rot: 10 },
  { x: 95.6, y: 87, rot: -34 },
];
const SEEDS = [
  { cx: 82.8, cy: 84.6, r: 1.8, fill: ORANGE },
  { cx: 91.7, cy: 93.5, r: 1.5, fill: RED },
  { cx: 100.7, cy: 91.5, r: 1.1, fill: YEL },
];

const WAVE = 'M 32 51.2 C 35.5 48.4 39.5 53 43.6 50.8 C 47.6 48.6 52.4 52.8 56.8 50.4 C 61.2 48 65.6 51.8 70 50';
const BOTTLE_BODY = 'M 37.6 38 C 37 45 37 51 38.4 57.5 C 39.2 61 39.2 64 38.5 67.5 C 37 74 36.8 80.5 39.2 84.8 C 41.4 88.2 46.4 89.4 54 89.4 C 61.6 89.4 66.6 88.2 68.8 84.8 C 71.2 80.5 71 74 69.5 67.5 C 68.8 64 68.8 61 69.6 57.5 C 71 51 71 45 70.4 38 Z';
const BOTTLE_INNER = 'M 40.8 38 C 40.3 45 40.3 51 41.6 57.4 C 42.4 60.8 42.4 64 41.7 67.5 C 40.3 73.8 40.2 79.8 42.3 83.4 C 44.2 86 48.6 86.6 54 86.6 C 59.4 86.6 63.8 86 65.7 83.4 C 67.8 79.8 67.7 73.8 66.3 67.5 C 65.6 64 65.6 60.8 66.4 57.4 C 67.7 51 67.7 45 67.2 38 Z';
const APPLE_BODY = 'M 118 45.2 C 113.5 40.6 104 40.4 98.8 46.6 C 93.2 53.4 92.8 64.6 96.8 73.4 C 100.6 81.6 107.8 86.6 113.8 86.2 C 116.2 86 118 84.9 118 84.9 C 118 84.9 119.8 86 122.2 86.2 C 128.2 86.6 135.4 82 139.4 74 C 141.2 70.4 142.4 66 142.3 62 C 135.4 61.6 132.6 55.2 138.4 52.2 C 133.8 49.8 134.2 43.6 139.6 42.2 C 134.8 39.4 124 39.6 118 45.2 Z';
const APPLE_FLESH = 'M 139.6 42.2 C 134.2 43.6 133.8 49.8 138.4 52.2 C 132.6 55.2 135.4 61.6 142.3 62 L 138.4 62.9 C 130.2 62.2 127.4 55.3 132.8 52 C 128.4 49.5 129.2 43.6 134.8 42.3 Z';
const SCOOP_CUP = 'M -11 0 H 11 C 10.8 5.6 6.4 9 0 9 C -6.4 9 -10.8 5.6 -11 0 Z';
const DROP = 'M 0 -5.2 C 2.2 -2.2 3.4 -0.2 3.4 1.6 C 3.4 3.6 1.9 5 0 5 C -1.9 5 -3.4 3.6 -3.4 1.6 C -3.4 -0.2 -2.2 -2.2 0 -5.2 Z';

export default function FeatureNutrition() {
  const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <defs>
        <clipPath id="fn-bottle-clip">
          <path d={BOTTLE_INNER} />
        </clipPath>
        <clipPath id="fn-apple-clip">
          <path d={APPLE_BODY} />
        </clipPath>
        <clipPath id="fn-scoop-clip">
          <path d={SCOOP_CUP} />
        </clipPath>
      </defs>

      {/* ===== Blob vàng + chấm halftone nền ===== */}
      <path
        d="M 24 18 C 38 7 65 5 88 8 C 112 11 138 14 149 35 C 156 52 152 74 132 85 C 113 95 88 94 62 92 C 38 90 16 82 9 64 C 4 49 9 30 24 18 Z"
        fill={YEL}
        opacity="0.55"
      />
      <g fill={INK} opacity="0.24">
        {HALFTONE.map((dot) => (
          <circle key={dot.cx + '-' + dot.cy} cx={dot.cx} cy={dot.cy} r={dot.r} />
        ))}
      </g>

      {/* Cung nét đứt trang trí hai bên */}
      <path d="M 16 39.5 C 7.5 48 7 60 15.5 69" fill="none" stroke={INK} strokeWidth="2.1" strokeLinecap="round" strokeDasharray="0.4 5" opacity="0.38" />
      <path d="M 147.5 23 C 153.2 34.5 154.2 50 150.4 64" fill="none" stroke={INK} strokeWidth="2.1" strokeLinecap="round" strokeDasharray="0.4 5" opacity="0.34" />

      {/* Bóng đổ phẳng dưới bình và táo */}
      <ellipse cx="56" cy="90.8" rx="20" ry="2.8" fill={INK} opacity="0.12" />
      <ellipse cx="119.5" cy="88" rx="17" ry="2.8" fill={INK} opacity="0.12" />

      {/* ===== Vòng macro P/C/F ===== */}
      <g>
        <circle cx="22.4" cy="23.4" r="12.2" fill={INK} opacity="0.14" />
        <circle cx="21" cy="22" r="12.2" fill={CREAM} stroke={INK} strokeWidth="2.8" />
        {MACRO_ARCS.map((seg) => (
          <path key={seg.color} d={seg.d} fill="none" stroke={seg.color} strokeWidth="4" strokeLinecap="round" />
        ))}
        <text x="21" y="22.2" textAnchor="middle" fontSize="5" fontWeight="900" fill={INK} style={{ fontFamily: MONO }}>P</text>
        <text x="17.9" y="27.2" textAnchor="middle" fontSize="5" fontWeight="900" fill={INK} style={{ fontFamily: MONO }}>C</text>
        <text x="24.1" y="27.2" textAnchor="middle" fontSize="5" fontWeight="900" fill={INK} style={{ fontFamily: MONO }}>F</text>
      </g>

      {/* ===== Thanh năng lượng góc trên phải ===== */}
      <g>
        <rect x="121.4" y="8.7" width="31" height="10.6" rx="5.3" fill={INK} opacity="0.14" />
        <rect x="120" y="7.2" width="31" height="10.6" rx="5.3" fill={CREAM} stroke={INK} strokeWidth="2.4" />
        <path d="M 126.1 8.9 L 122.4 12.7 H 125.1 L 124 16.2 L 128.1 12 H 125.4 Z" fill={ORANGE} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" />
        <rect x="131.4" y="9.8" width="4.8" height="5.4" rx="1.3" fill={YEL} stroke={INK} strokeWidth="1.4" />
        <rect x="137.6" y="9.8" width="4.8" height="5.4" rx="1.3" fill={ORANGE} stroke={INK} strokeWidth="1.4" />
        <rect x="143.8" y="9.8" width="4.8" height="5.4" rx="1.3" fill={RED} stroke={INK} strokeWidth="1.4" />
      </g>

      {/* ===== Bình lắc: nắp gân + van lật + quai + thân chia ml + nước + nhãn ===== */}
      <g transform="rotate(-3 54 58)">
        <g className="doodle-bob" style={{ animationDelay: '-0.4s' }}>
          {/* Quai cầm bên phải nắp */}
          <path d="M 70.5 26.4 C 77.5 23.2 84.6 24.4 84.6 29.4 C 84.6 34.4 78 35.8 71 32.8" fill="none" stroke={INK} strokeWidth="5.4" strokeLinecap="round" />
          <path d="M 70.5 26.4 C 77.5 23.2 84.6 24.4 84.6 29.4 C 84.6 34.4 78 35.8 71 32.8" fill="none" stroke={ORANGE} strokeWidth="2.4" strokeLinecap="round" />

          {/* Thân bình */}
          <path d={BOTTLE_BODY} fill={CREAM} {...frame} />

          {/* Nước, nhãn, vạch ml, bọt khí — cắt gọn theo lòng bình */}
          <g clipPath="url(#fn-bottle-clip)">
            <path d={`${WAVE} L 70 96 L 32 96 Z`} fill={BLU} />
            <path d={WAVE} fill="none" stroke={INK} strokeWidth="2.2" strokeLinecap="round" />
            <rect x="34" y="56.8" width="40" height="15.8" fill={YEL} stroke={INK} strokeWidth="2.6" />
            <path d="M 43.4 60.4 V 69" fill="none" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" opacity="0.85" />
            <text x="53.4" y="65.4" textAnchor="middle" fontSize="8" fontWeight="900" fill={INK} style={{ fontFamily: MONO }}>H2O</text>
            <text x="53.4" y="70.6" textAnchor="middle" fontSize="4.2" fontWeight="800" fill={INK} style={{ fontFamily: MONO, letterSpacing: '0.25px' }}>ISO +</text>
            {BUBBLES.map((b) => (
              <g key={b.cx + '-' + b.cy}>
                <circle cx={b.cx} cy={b.cy} r={b.r} fill={CYAN} stroke={INK} strokeWidth="1.5" />
                <circle cx={b.cx - b.r * 0.3} cy={b.cy - b.r * 0.32} r={b.r * 0.26} fill={CREAM} />
              </g>
            ))}
            {TICKS.map((tick) => (
              <line
                key={tick.y}
                x1={tick.major ? 62.6 : 64.2}
                y1={tick.y}
                x2="65.8"
                y2={tick.y}
                stroke={INK}
                strokeWidth="1.5"
                strokeLinecap="round"
                opacity={tick.major ? 0.85 : 0.58}
              />
            ))}
            <path d="M 43.4 74.4 C 43 77 43.5 80 44.8 82.6" fill="none" stroke={CREAM} strokeWidth="2.2" strokeLinecap="round" />
          </g>

          {/* Vòng cổ xanh */}
          <rect x="34.4" y="31.6" width="39.2" height="6.4" rx="2.8" fill={BLU} stroke={INK} strokeWidth="2.8" />
          <path d="M 36.8 34.8 H 41.5" fill="none" stroke={CREAM} strokeWidth="1.8" strokeLinecap="round" opacity="0.8" />

          {/* Nắp vặn có gân */}
          <path d="M 40.5 23.2 H 67.5 C 70 23.2 71.8 25 71.8 27.5 V 33 H 36.2 V 27.5 C 36.2 25 38 23.2 40.5 23.2 Z" fill={GRN} stroke={INK} strokeWidth="3" strokeLinejoin="round" />
          {[42.8, 46.8, 50.8, 54.8, 58.8, 62.8, 66.8].map((x) => (
            <line key={x} x1={x} y1="25.8" x2={x} y2="31" stroke={INK} strokeWidth="1.6" strokeLinecap="round" opacity="0.38" />
          ))}
          <path d="M 39.2 31 V 27.6 C 39.2 26.2 40 25.2 41.2 24.8" fill="none" stroke={CREAM} strokeWidth="2" strokeLinecap="round" opacity="0.85" />

          {/* Van uống push-pull + nắp lật */}
          <rect x="51.6" y="10.2" width="6.8" height="7.4" rx="2.6" fill={CREAM} stroke={INK} strokeWidth="2.6" />
          <path d="M 53.6 12.3 H 56.4" fill="none" stroke={INK} strokeWidth="1.5" strokeLinecap="round" />
          <path d="M 44.6 24.8 C 44.6 18.2 48.6 14.4 55 14.4 C 61.4 14.4 65.4 18.2 65.4 24.8 Z" fill={RED} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
          <path d="M 47.7 22.6 C 48.2 19.8 50 17.8 52.4 16.9" fill="none" stroke={CREAM} strokeWidth="2.2" strokeLinecap="round" />
          <path d="M 63 19.2 L 71.2 17.4 C 73.2 17 74.2 19.4 72.4 20.3 L 64.4 23.2 Z" fill={ORANGE} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
          <path d="M 66.8 20.5 L 71 19.4" fill="none" stroke={INK} strokeWidth="1.4" strokeLinecap="round" opacity="0.6" />
        </g>
      </g>

      {/* Giọt nước bắn quanh nắp */}
      <g className="doodle-float" style={{ animationDelay: '-1.5s' }}>
        {DROPS.map((drop) => (
          <g key={drop.x} transform={`translate(${drop.x} ${drop.y}) rotate(${drop.rot}) scale(${drop.s})`}>
            <path d={DROP} fill={drop.fill} stroke={INK} strokeWidth="2.1" strokeLinejoin="round" />
            <path d="M -1.5 1.7 C -1.3 2.9 -0.4 3.7 0.7 3.8" fill="none" stroke={CREAM} strokeWidth="1.3" strokeLinecap="round" />
          </g>
        ))}
      </g>

      {/* ===== Táo đỏ cắn dở: cuống, lá gân, thịt quả trắng, đốm vỏ ===== */}
      <g transform="rotate(3 118 64)">
        <g className="doodle-float" style={{ animationDelay: '-0.9s' }}>
          <path d={APPLE_BODY} fill={RED} {...frame} />
          <g clipPath="url(#fn-apple-clip)">
            <path d={APPLE_BODY} fill={INK} opacity="0.12" transform="translate(-4.5 -4)" />
          </g>
          {/* Thịt quả trắng lộ ra ở vết cắn */}
          <path d={APPLE_FLESH} fill={CREAM} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
          {/* Bóng highlight + đốm vỏ */}
          <path d="M 102.6 53.6 C 103.2 50 105.4 47 108.2 45.4" fill="none" stroke={CREAM} strokeWidth="2.8" strokeLinecap="round" />
          <circle cx="101.4" cy="58.6" r="1.4" fill={CREAM} />
          <circle cx="100.5" cy="67.5" r="1.1" fill={CREAM} opacity="0.85" />
          <circle cx="105" cy="76.5" r="1" fill={YEL} />
          <circle cx="111.8" cy="72" r="0.9" fill={CREAM} opacity="0.75" />
          <circle cx="125.8" cy="80.8" r="1" fill={CREAM} opacity="0.7" />
          <circle cx="131" cy="72.8" r="0.9" fill={YEL} opacity="0.9" />
          {/* Cuống + lõm cuống */}
          <path d="M 118.4 45.4 C 117.8 41.2 118.6 37.4 121.4 34.4" fill="none" stroke={INK} strokeWidth="4.4" strokeLinecap="round" />
          <path d="M 118.4 45.4 C 117.8 41.2 118.6 37.4 121.4 34.4" fill="none" stroke={ORANGE} strokeWidth="2" strokeLinecap="round" />
          <path d="M 112.8 44.2 C 115 46.8 121 46.8 123.2 44.2" fill="none" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.45" />
          {/* Lá có gân + highlight */}
          <path d="M 121.2 38 C 123.2 31 130.4 26.8 141.6 28.4 C 140 36.6 131.8 41.4 121.2 38 Z" fill={GRN} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
          <path d="M 123.6 37.2 C 128 34.4 133 32 138.6 29.8" fill="none" stroke={INK} strokeWidth="1.8" strokeLinecap="round" />
          <path d="M 128.2 35 L 128 32.2 M 132.6 32.9 L 132.8 30.7 M 130.6 33.9 L 133.4 36.2" fill="none" stroke={INK} strokeWidth="1.3" strokeLinecap="round" opacity="0.7" />
          <path d="M 126.4 32.6 C 129.2 30.6 132.4 29.6 135.8 29.3" fill="none" stroke={CREAM} strokeWidth="1.8" strokeLinecap="round" />
        </g>
      </g>

      {/* ===== Muỗng điện giải + hạt ngũ cốc ===== */}
      <g transform="translate(22.5 85) rotate(-5)">
        <path d="M -9.5 0.2 L -15.5 -1.2" fill="none" stroke={INK} strokeWidth="5.4" strokeLinecap="round" />
        <path d="M -9.5 0.2 L -15.5 -1.2" fill="none" stroke={ORANGE} strokeWidth="2.6" strokeLinecap="round" />
        <path d={SCOOP_CUP} fill={CREAM} />
        <g clipPath="url(#fn-scoop-clip)">
          <rect x="-12" y="3.4" width="24" height="6.6" fill={BLU} />
          <path d="M -7.8 4.3 C -7 5.6 -5.4 6.4 -3.6 6.7" fill="none" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" />
        </g>
        <path d={SCOOP_CUP} fill="none" {...frame} strokeWidth="2.8" />
        <path d="M -9.4 0 C -8.8 -4.8 -4.6 -8.6 0.2 -8.6 C 4.8 -8.6 8.8 -5 9.6 0 Z" fill={VOLT} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
        <circle cx="-3.2" cy="-4.2" r="0.85" fill={INK} opacity="0.5" />
        <circle cx="1.8" cy="-5.6" r="0.8" fill={INK} opacity="0.5" />
        <circle cx="4.4" cy="-2.6" r="0.9" fill={INK} opacity="0.5" />
        <circle cx="-6" cy="-1.8" r="0.7" fill={INK} opacity="0.5" />
        <path d="M -6.2 -3.6 C -4.8 -5.9 -2.4 -7 0.2 -7.2" fill="none" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" />
        <circle cx="13.2" cy="-3" r="1.1" fill={CYAN} stroke={INK} strokeWidth="1.2" />
        <circle cx="14.6" cy="1.4" r="0.9" fill={CREAM} stroke={INK} strokeWidth="1.2" />
      </g>

      {OATS.map((oat) => (
        <g key={oat.x} transform={`translate(${oat.x} ${oat.y}) rotate(${oat.rot})`}>
          <ellipse rx="3.9" ry="2.3" fill={CREAM} stroke={INK} strokeWidth="1.8" />
          <path d="M -2.2 0 C -0.8 -0.7 0.8 -0.7 2.2 0" fill="none" stroke={INK} strokeWidth="1.3" strokeLinecap="round" opacity="0.55" />
        </g>
      ))}
      {SEEDS.map((seed) => (
        <circle key={seed.cx} cx={seed.cx} cy={seed.cy} r={seed.r} fill={seed.fill} stroke={INK} strokeWidth="1.4" />
      ))}

      {/* ===== Sparkles + dấu cộng ===== */}
      <path d="M 100.5 6.9 l 1.15 2.55 2.55 1.15 -2.55 1.15 -1.15 2.55 -1.15 -2.55 -2.55 -1.15 2.55 -1.15 z" fill={CREAM} stroke={INK} strokeWidth="1.8" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.4s' }} />
      <path d="M 11 43.5 V 47.5 M 9 45.5 H 13" fill="none" stroke={ORANGE} strokeWidth="2.2" strokeLinecap="round" />
      <path d="M 146.8 73.2 l 1 2.3 2.3 1 -2.3 1 -1 2.3 -1 -2.3 -2.3 -1 2.3 -1 z" fill={CREAM} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '1s' }} />
    </svg>
  );
}
