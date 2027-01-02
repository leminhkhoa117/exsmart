import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CREAM } from './palette.js';

const line = { stroke: INK, strokeLinecap: 'round', strokeLinejoin: 'round' };

// Trang trên cùng bên trái: góc trên trái được cắt chéo để gấp dog-ear.
const PAGE_L = 'M65 41 C55.04 30.21 40.95 27 27.87 30.79 L20 42.5 L20 76.4 C34 71.2 50 71.4 65 80 Z';
const PAGE_R = 'M65 41 C77 28 95 26 111 34 L111 76.4 C95 71.2 79 71.4 65 80 Z';
// Khối giấy dày bên dưới (dải theo mép dưới hai trang) và bìa cứng nhô ra ngoài.
const BAND =
  'M20 76.4 C34 71.2 50 71.4 65 80 C79 71.4 95 71.2 111 76.4 L111 84.4 C95 79.4 79 79.6 65 88 C50 79.6 34 79.4 20 84.4 Z';
const LEAF_1 = 'M20 79.8 C34 74.6 50 74.8 65 83.4 C79 74.8 95 74.6 111 79.8';
const LEAF_2 = 'M20 81.9 C34 76.7 50 76.9 65 85.5 C79 76.9 95 76.7 111 81.9';
const COVER =
  'M65 51.5 C50 41.5 32 41.5 17.2 46 L17.2 88.6 C32.8 83.4 49.2 83.6 65 92.6 C80.8 83.6 97.2 83.4 112.8 88.6 L112.8 44.5 C97.5 36.5 80 38.5 65 51.5 Z';
// Nếp gấp góc trên trái (tam giác lật vào trong trang).
const FLAP_L = 'M20 42.5 L27.87 30.79 L27.87 39.29 Z';
// Kẹp giấy vẽ trong hệ toạ độ cục bộ (rộng ~5.2, cao ~14.3).
const CLIP = 'M-2.6 4.6 V-4.6 A2.6 2.6 0 0 1 2.6 -4.6 V5 A2.1 2.1 0 0 1 -1.6 5 V-3.4 A1.1 1.1 0 0 1 0.6 -3.4 V3.6';

const DOTS_TR = Array.from({ length: 9 }, (_, i) => ({
  x: 144.9 + (i % 3) * 2.7,
  y: 33.4 + Math.floor(i / 3) * 2.7,
}));
const DOTS_L = Array.from({ length: 6 }, (_, i) => ({
  x: 7.6 + (i % 2) * 2.7,
  y: 55.6 + Math.floor(i / 2) * 2.7,
}));

export default function FeatureReader() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      {/* ===== Nền blob vàng + trang trí nền ===== */}
      <path
        d="M13 51 C11 27 37 9 78 8 C119 7 147 23 148 49 C149 74 122 92 82 93 C44 94 16 77 13 51 Z"
        fill={YEL}
        opacity="0.5"
      />
      {/* Cung chấm bi vòng qua đỉnh sách */}
      <path
        d="M40.5 15.5 C58 6.8 96 6 121.5 14.5"
        stroke={INK}
        strokeWidth="1.8"
        strokeLinecap="round"
        strokeDasharray="0.1 5.2"
        opacity="0.42"
      />
      {/* Halftone dots + dấu cộng nhỏ */}
      <g fill={INK} opacity="0.32">
        {DOTS_TR.map((d, i) => (
          <circle key={'tr' + i} cx={d.x} cy={d.y} r="0.8" />
        ))}
        {DOTS_L.map((d, i) => (
          <circle key={'l' + i} cx={d.x} cy={d.y} r="0.8" />
        ))}
      </g>
      <path d="M143.8 30.4 H149 M146.4 27.8 V33" {...line} strokeWidth="1.9" opacity="0.7" />
      <path d="M9.6 83.2 H14 M11.8 80.8 V85.6" {...line} strokeWidth="1.9" opacity="0.65" />

      {/* ===== Sách mở dày ===== */}
      <g transform="rotate(-3 65 56)">
        {/* Bóng đổ phẳng dưới sách */}
        <path d={COVER} transform="translate(2 2)" fill={INK} opacity="0.11" />
        {/* Bìa cứng tím */}
        <path d={COVER} fill={PUR} {...line} strokeWidth="2.8" />

        {/* Khối giấy dày: 3 lớp lá giấy xếp chồng dưới mép trang */}
        <path d={BAND} fill={CREAM} {...line} strokeWidth="2.2" />
        <path d={LEAF_1} {...line} strokeWidth="1.5" />
        <path d={LEAF_2} {...line} strokeWidth="1.5" />

        {/* Ribbon bookmark đỏ thả từ gáy, nằm trước khối giấy */}
        <path d="M62.8 75 L67.2 75 L67.4 94 L65 91.1 L62.6 94.1 Z" fill={RED} {...line} strokeWidth="2.2" />
        <path d="M64.2 82.6 C64.15 85 64.1 87.4 64.1 89.4" stroke={CREAM} strokeWidth="1.2" strokeLinecap="round" opacity="0.6" />

        {/* Hai trang trên cùng */}
        <path d={PAGE_L} fill={CREAM} {...line} strokeWidth="3" />
        <path d={PAGE_R} fill={CREAM} {...line} strokeWidth="3" />

        {/* Gáy sách: bóng rãnh gáy + nếp giấy cong vào trong */}
        <path d="M65 41 C62.6 51 62.6 69 65 80 L61.4 77.5 C59 65 59 50.5 61.4 40.3 Z" fill={INK} opacity="0.07" />
        <path d="M65 41 C67.4 51 67.4 69 65 80 L68.6 77.5 C71 65 71 50.5 68.6 40.3 Z" fill={INK} opacity="0.07" />
        <path d="M61.4 40.3 C59 50.5 59 65 61.4 77.5" {...line} strokeWidth="1.5" opacity="0.5" />
        <path d="M68.6 40.3 C71 50.5 71 65 68.6 77.5" {...line} strokeWidth="1.5" opacity="0.5" />
        <path d="M65 41.4 C64.5 53 64.5 68 65 79.4" {...line} strokeWidth="2.6" />

        {/* Góc trang gấp (dog-ear) ở góc trên trái */}
        <g>
          <path d={FLAP_L} fill={CREAM} />
          <path d={FLAP_L} fill={YEL} opacity="0.34" />
          <path d="M22.2 39.6 L24.4 37.9 M24.6 39.7 L26.5 38.2" {...line} strokeWidth="1.2" opacity="0.45" />
          <path d={FLAP_L} {...line} strokeWidth="2.2" />
        </g>

        {/* Kẹp giấy xanh ở mép trên trang trái */}
        <g transform="translate(55.4 33.4) rotate(23) scale(0.9)">
          <path d={CLIP} {...line} strokeWidth="1.95" />
        </g>

        {/* --- Trang trái: tiêu đề, đoạn chữ, highlight vàng, dấu kiểm --- */}
        <path d="M31.6 43 C36.4 42.1 42.6 42.2 48 42.8" {...line} strokeWidth="3.2" />
        <circle cx="51.4" cy="42.4" r="1.7" fill={RED} {...line} strokeWidth="1.1" />
        <path d="M31.6 48 C37.4 47.3 45 47.4 52 47.8" {...line} strokeWidth="1.9" opacity="0.6" />
        <path d="M31.2 53.4 C37.8 52.5 46 52.5 54.6 53" stroke={YEL} strokeWidth="5.2" strokeLinecap="round" />
        <path d="M32 53 C36.6 52.5 41 52.5 45.2 52.72" {...line} strokeWidth="2" />
        <path d="M47.8 52.8 C50 52.86 52 52.9 53.8 52.94" {...line} strokeWidth="2" />
        <path d="M31.6 58.4 C36.8 57.8 42.4 57.9 48.4 58.2" {...line} strokeWidth="1.9" opacity="0.6" />
        <path d="M31.6 63 C35.2 62.5 39 62.6 42.8 62.9" {...line} strokeWidth="1.9" opacity="0.6" />
        <path d="M44.8 63 L46.2 64.3 L48.6 61.6" stroke={GRN} strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" />

        {/* --- Trang phải: các dòng chữ ngắn + ô biểu đồ mini --- */}
        <path d="M72.6 40.4 C76 39.9 80 39.95 84.5 40.3" {...line} strokeWidth="1.9" opacity="0.8" />
        <path d="M72.6 44.1 C76 43.6 80.5 43.65 86.5 44" {...line} strokeWidth="1.9" opacity="0.58" />
        <path d="M72.6 47.8 C75.6 47.4 79.2 47.45 83.8 47.75" {...line} strokeWidth="1.9" opacity="0.58" />
        <path d="M72.6 51.6 C75.2 51.25 77.8 51.3 80.6 51.55" {...line} strokeWidth="1.9" opacity="0.5" />

        <rect x="69.8" y="58.2" width="14.6" height="11.4" rx="1.8" fill={BLU} fillOpacity="0.24" {...line} strokeWidth="1.9" />
        <path d="M71.4 63.3 H82.6" stroke={INK} strokeWidth="1.2" strokeLinecap="round" strokeDasharray="1.5 1.8" opacity="0.42" />
        <path d="M71.2 67.7 H82.8" {...line} strokeWidth="1.6" opacity="0.85" />
        <rect x="71.8" y="64.3" width="3" height="3" rx="0.7" fill={RED} {...line} strokeWidth="1.4" />
        <rect x="76" y="62.5" width="3" height="4.8" rx="0.7" fill={YEL} {...line} strokeWidth="1.4" />
        <rect x="80.2" y="60.8" width="3" height="6.5" rx="0.7" fill={GRN} {...line} strokeWidth="1.4" />
      </g>

      {/* ===== Sticky note xanh lá dán ở góc trên trái ===== */}
      <g transform="rotate(-7 29 22.5)">
        <path
          d="M22.4 14.4 H35.4 Q36.8 14.4 36.8 15.8 V25 L31 30.6 H22.4 Q21 30.6 21 29.2 V15.8 Q21 14.4 22.4 14.4 Z"
          fill={GRN}
          {...line}
          strokeWidth="2.2"
        />
        <path d="M31 30.6 V27 Q31 25.6 32.4 25.6 H36.8 Z" fill={CREAM} {...line} strokeWidth="1.8" />
        <path d="M23.8 20 C26.2 19.7 29.2 19.7 32.4 20" {...line} strokeWidth="2.2" />
        <path d="M23.8 23.6 C25.6 23.4 27.6 23.4 29.6 23.6" {...line} strokeWidth="2.2" opacity="0.75" />
      </g>

      {/* ===== Bút chì nằm chéo góc dưới trái ===== */}
      <g transform="translate(8.6 91.9) rotate(-4.5)">
        <rect x="0" y="-3" width="6.4" height="6" rx="2.3" fill={RED} {...line} strokeWidth="2.2" />
        <rect x="7.6" y="-3.2" width="19.4" height="6.4" fill={ORANGE} {...line} strokeWidth="2.3" />
        <path d="M10.6 0.1 H25.4" {...line} strokeWidth="1.2" opacity="0.35" />
        <path d="M26.8 -3.2 L38.2 0 L26.8 3.2 Z" fill={CREAM} {...line} strokeWidth="2.2" />
        <path d="M33.4 -1.35 L39.4 0 L33.4 1.35 Z" fill={INK} {...line} strokeWidth="1.2" />
        <rect x="5.2" y="-3.35" width="3.8" height="6.7" rx="0.9" fill={YEL} {...line} strokeWidth="2.1" />
        <path d="M7.1 -2.2 V2.2" {...line} strokeWidth="1.2" opacity="0.5" />
      </g>

      {/* ===== Kính lúp ===== */}
      <g className="doodle-wiggle">
        {/* Tay cầm tím: thân + ren + highlight */}
        <g transform="translate(114.6 59.9) rotate(45)">
          <rect x="3" y="-4.1" width="31.5" height="8.2" rx="4.1" fill={PUR} {...line} strokeWidth="2.8" />
          <path d="M9.6 -3.8 V3.8 M12.3 -3.8 V3.8 M15 -3.8 V3.8" {...line} strokeWidth="1.8" />
          <path d="M19.6 -2.1 C23 -2.35 26.6 -2.3 29.8 -2" stroke={CREAM} strokeWidth="1.9" strokeLinecap="round" />
        </g>

        {/* Vành ngoài vàng + vệt sáng trên vành */}
        <circle cx="101.5" cy="46.8" r="16.2" fill={YEL} {...line} strokeWidth="3" />
        <path d="M88 41.9 A14.4 14.4 0 0 1 92.7 35.4" stroke={CREAM} strokeWidth="1.8" strokeLinecap="round" />

        {/* Mắt kính xanh dương nhạt */}
        <circle cx="101.5" cy="46.8" r="12.4" fill={CREAM} />
        <circle cx="101.5" cy="46.8" r="12.4" fill={BLU} fillOpacity="0.45" />

        {/* Bên trong mắt kính: chữ Aa phóng đại, highlight vàng, dòng phụ */}
        <path d="M95.4 52.2 C98.8 51.4 103.4 51.4 107.6 52" stroke={YEL} strokeWidth="4.4" strokeLinecap="round" />
        <text
          x="101.5"
          y="51.7"
          textAnchor="middle"
          fontSize="13.8"
          fontWeight="800"
          letterSpacing="-0.3"
          fontFamily="'Be Vietnam Pro', system-ui, sans-serif"
          fill={INK}
        >
          Aa
        </text>
        <path d="M97.6 55.9 C99.2 55.72 101 55.72 102.6 55.9 M104.2 55.9 C104.9 55.86 105.4 55.84 105.9 55.82" {...line} strokeWidth="1.9" opacity="0.75" />

        {/* Viền trong của mắt kính */}
        <circle cx="101.5" cy="46.8" r="12.4" {...line} strokeWidth="2.3" />

        {/* Vệt sáng trên mặt kính */}
        <path d="M92.1 43 A10.2 10.2 0 0 1 95.2 38.8" stroke={CREAM} strokeWidth="2" strokeLinecap="round" />
        <circle cx="98.1" cy="38.9" r="1.25" fill={CREAM} />

        {/* Khớp nối vàng giữa vành và tay cầm */}
        <g transform="translate(114.6 59.9) rotate(45)">
          <rect x="-2.8" y="-5.2" width="7.6" height="10.4" rx="2.6" fill={YEL} {...line} strokeWidth="2.6" />
          <path d="M-0.6 -3.2 C0.6 -3.35 1.8 -3.3 2.8 -3.1" stroke={CREAM} strokeWidth="1.5" strokeLinecap="round" />
        </g>
      </g>

      {/* ===== Sparkles ===== */}
      <path
        d="M135.5 15.3 C136.3 18.9 137.9 20.5 141.5 21.3 C137.9 22.1 136.3 23.7 135.5 27.3 C134.7 23.7 133.1 22.1 129.5 21.3 C133.1 20.5 134.7 18.9 135.5 15.3 Z"
        fill={RED}
        {...line}
        strokeWidth="1.8"
        className="doodle-pop"
        style={{ animationDelay: '0.2s' }}
      />
      <path
        d="M12.6 18.4 C13.2 21.2 14.4 22.4 17.2 23 C14.4 23.6 13.2 24.8 12.6 27.6 C12 24.8 10.8 23.6 8 23 C10.8 22.4 12 21.2 12.6 18.4 Z"
        fill={PUR}
        {...line}
        strokeWidth="1.4"
        className="doodle-pop"
        style={{ animationDelay: '0.8s' }}
      />
      <path
        d="M132.4 45.6 C132.9 47.8 133.9 48.8 136.1 49.3 C133.9 49.8 132.9 50.8 132.4 53 C131.9 50.8 130.9 49.8 128.7 49.3 C130.9 48.8 131.9 47.8 132.4 45.6 Z"
        fill={YEL}
        {...line}
        strokeWidth="1.4"
        className="doodle-pop"
        style={{ animationDelay: '1.3s' }}
      />
    </svg>
  );
}
