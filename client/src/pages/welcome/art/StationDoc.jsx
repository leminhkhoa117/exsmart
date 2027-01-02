import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CREAM } from './palette.js';

const MONO = "'Roboto Mono', monospace";
const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };
const ARC_DOTS = [
  [167.6, 25.4, 1.4],
  [176.6, 23.2, 1.6],
  [185.7, 23.5, 1.8],
  [194.5, 26.3, 1.8],
  [202.1, 31.5, 1.6],
  [208.0, 38.5, 1.4],
];
const HALFTONE = [
  [211.2, 104.6, 1.2],
  [206.2, 108.4, 1.45],
  [216.8, 107.2, 1.3],
  [211.8, 111.0, 1.25],
  [222.0, 109.8, 1.55],
  [227.4, 112.2, 1.2],
];

export default function StationDoc() {
  return (
    <svg viewBox="0 0 240 120" className="h-full w-full" fill="none" aria-hidden="true">
      <defs>
        <clipPath id="station-doc-lens">
          <circle cx="180" cy="56" r="16.8" />
        </clipPath>
      </defs>

      {/* Nền blob + vòng chấm trang trí */}
      <ellipse cx="120" cy="62" rx="111" ry="47.5" fill={YEL} opacity="0.4" />
      {ARC_DOTS.map(([cx, cy, r], i) => (
        <circle key={'arc-' + i} cx={cx} cy={cy} r={r} fill={INK} opacity="0.42" />
      ))}

      {/* Sách mở dày dặn, hơi nghiêng như đặt trên bàn */}
      <g transform="rotate(-2.5 90 68)">
        {/* Bìa cứng */}
        <path
          d="M14.4 42.6 C38 29.2 67 28.4 91 38.2 C115 28.4 145 31.0 165.6 43.4 L165.6 97.8 C143 94.4 116 95.6 91 103.9 C66 95.6 39 94.3 14.4 98.8 Z"
          fill={BLU}
          {...frame}
        />

        {/* Các lớp trang xòe phía sau */}
        <path
          d="M18.6 43.1 C40 33.5 68 33.5 91 40.1 L91 100.4 C68 92.2 43 90.6 18.6 95.6 Z"
          fill={CREAM}
          stroke={INK}
          strokeWidth="2"
          strokeLinejoin="round"
        />
        <path
          d="M91 40.1 C113 33.8 142 35.4 161.4 44.2 L161.4 94.8 C139 91.0 114 92.2 91 100.4 Z"
          fill={CREAM}
          stroke={INK}
          strokeWidth="2"
          strokeLinejoin="round"
        />
        <path
          d="M22.2 42.7 C42 34.8 69 35.0 91 40.7 L91 97.3 C68.5 89.4 44 88.4 22.2 92.5 Z"
          fill={CREAM}
          stroke={INK}
          strokeWidth="2"
          strokeLinejoin="round"
        />
        <path
          d="M91 40.7 C113 35.0 142 36.8 158.2 44.6 L158.2 92.0 C138 88.6 113.5 89.6 91 97.3 Z"
          fill={CREAM}
          stroke={INK}
          strokeWidth="2"
          strokeLinejoin="round"
        />

        {/* Hai trang trên cùng */}
        <path
          d="M25.8 42.4 C44 36.4 70 36.6 91 41.2 L91 94.2 C70 87.6 50 86.2 36.2 88.4 L25.8 78.0 Z"
          fill={CREAM}
          {...frame}
        />
        <path
          d="M91 41.2 C112 36.4 140 37.8 154.8 44.8 L154.8 89.0 C137 86.8 113 88.2 91 94.2 Z"
          fill={CREAM}
          {...frame}
        />

        {/* Gáy cong + bóng gấp giấy */}
        <path d="M91 41.2 C85.6 54 85.6 80 91 94.2 C88.4 80 88.4 54 91 41.2 Z" fill={INK} opacity="0.11" />
        <path d="M91 41.2 V94.2" stroke={INK} strokeWidth="2.8" strokeLinecap="round" />

        {/* Góc trang gấp màu vàng */}
        <path d="M25.8 78.0 L36.2 88.4 L25.8 89.6 Z" fill={YEL} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />

        {/* Trang trái: tiêu đề mục 01 + đoạn văn + highlight + ghi chú đỏ */}
        <rect x="30.4" y="45.9" width="11" height="8" rx="2" fill={YEL} stroke={INK} strokeWidth="1.7" />
        <text x="35.9" y="52.2" textAnchor="middle" fontSize="6.5" fontWeight="800" fill={INK} style={{ fontFamily: MONO }}>
          01
        </text>
        <path d="M43.8 48.6 H72.5" stroke={INK} strokeWidth="2.8" strokeLinecap="round" />
        <path d="M43.8 53.2 H61.5" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.45" />
        <path
          d="M31 59.2 H82.4 M31 63.2 H74 M31 67.2 H79.4"
          stroke={INK}
          strokeWidth="1.8"
          strokeLinecap="round"
          opacity="0.5"
        />
        <path d="M33.4 74.4 L82.2 73.4 M34.6 80.6 L64.6 79.7" stroke={YEL} strokeWidth="5.8" strokeLinecap="round" />
        <path d="M35.2 74.0 H80 M36.2 80.2 H62.4" stroke={INK} strokeWidth="2" strokeLinecap="round" />
        <path d="M68.8 79.5 l2.3 2.6 4.8 -5.3" stroke={RED} strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" />
        <text x="82.4" y="86.4" textAnchor="end" fontSize="6" fontWeight="700" fill={INK} opacity="0.5" style={{ fontFamily: MONO }}>
          12
        </text>

        {/* Trang phải: tiêu đề mục 02 + hình người giải phẫu + biểu đồ cột + chú giải */}
        <rect x="95.8" y="45.4" width="11.4" height="7.8" rx="2" fill={PUR} stroke={INK} strokeWidth="1.7" />
        <text x="101.5" y="51.5" textAnchor="middle" fontSize="6.4" fontWeight="800" fill={INK} style={{ fontFamily: MONO }}>
          02
        </text>
        <path d="M110.5 47.8 H138" stroke={INK} strokeWidth="2.8" strokeLinecap="round" />
        <path d="M110.5 52.2 H126.5" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.45" />

        {/* Khung hình người giải phẫu tí hon */}
        <rect x="95.8" y="55.6" width="23.2" height="23.2" rx="3.2" fill={BLU} fillOpacity="0.26" stroke={INK} strokeWidth="2" />
        <circle cx="107.2" cy="59.8" r="2.1" fill={YEL} stroke={INK} strokeWidth="1.7" />
        <path
          d="M103.4 63.4 C104.7 62.6 109.7 62.6 111 63.4 L112 68.2 L110.2 73.6 H104.2 L102.4 68.2 Z"
          fill={RED}
          stroke={INK}
          strokeWidth="1.8"
          strokeLinejoin="round"
        />
        <path d="M102.6 64.4 L99.8 69.2 L101 72.8 M111.8 64.4 L114.6 69.2 L113.4 72.8" stroke={INK} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
        <path d="M105.2 73.6 V77.2 M109.2 73.6 V77.2" stroke={INK} strokeWidth="1.8" strokeLinecap="round" />
        <path
          d="M105.2 66.1 C106 65.5 107 65.6 107.2 66.3 M107.2 66.3 C107.6 65.6 108.5 65.4 109.2 66.0"
          stroke={INK}
          strokeWidth="1.3"
          strokeLinecap="round"
          opacity="0.55"
        />
        <path d="M105.3 68.4 C105.2 70.1 105.5 71.6 106 72.9" stroke={CREAM} strokeWidth="1.3" strokeLinecap="round" opacity="0.85" />

        {/* Biểu đồ cột mini */}
        <path d="M122.8 75.6 H150.4" stroke={INK} strokeWidth="2" strokeLinecap="round" />
        <rect x="124.8" y="67.2" width="4.4" height="8.4" rx="1.2" fill={BLU} stroke={INK} strokeWidth="1.8" />
        <rect x="131.6" y="64.4" width="4.4" height="11.2" rx="1.2" fill={PUR} stroke={INK} strokeWidth="1.8" />
        <rect x="138.4" y="61.2" width="4.4" height="14.4" rx="1.2" fill={YEL} stroke={INK} strokeWidth="1.8" />
        <rect x="145.2" y="58.2" width="4.4" height="17.4" rx="1.2" fill={RED} stroke={INK} strokeWidth="1.8" />
        <path d="M96.6 83.2 H116.4" stroke={INK} strokeWidth="1.9" strokeLinecap="round" opacity="0.55" />
        <path d="M121.6 83.2 H144.6" stroke={INK} strokeWidth="1.9" strokeLinecap="round" opacity="0.75" />
        <path d="M128.8 83.2 H136.2" stroke={PUR} strokeWidth="2.8" strokeLinecap="round" />

        {/* Ribbon bookmark đỏ buông từ gáy */}
        <path
          d="M92 94.8 C92.2 98.8 94.2 101.4 93.4 104.8 C92.9 107.2 93.6 109.6 93.4 112.6 L96.3 109 L99.2 112.6 C99.6 110 98.2 107.4 98.6 104.8 C99 102.2 99.2 99.5 98.6 94.8 Z"
          fill={RED}
          stroke={INK}
          strokeWidth="2.3"
          strokeLinejoin="round"
        />
        <path d="M94.5 99.2 C94.7 102.2 95.6 104.4 95.3 106.8" stroke={CREAM} strokeWidth="1.4" strokeLinecap="round" opacity="0.75" />
      </g>

      {/* Bút chì vàng nằm chéo phía trước */}
      <g transform="translate(48 107) rotate(-3.2)">
        <rect x="-41.4" y="-4.1" width="9.2" height="8.2" rx="3.4" fill={RED} stroke={INK} strokeWidth="2.2" />
        <rect x="-27.2" y="-4.1" width="49.2" height="8.2" rx="1" fill={YEL} stroke={INK} strokeWidth="2.2" />
        <path d="M-25.4 2.0 H20.5" stroke={ORANGE} strokeWidth="1.8" strokeLinecap="round" opacity="0.85" />
        <path d="M-25 -1.6 H19.5" stroke={CREAM} strokeWidth="1.5" strokeLinecap="round" opacity="0.9" />
        <rect x="-33.2" y="-4.3" width="6.4" height="8.6" rx="1.2" fill={BLU} stroke={INK} strokeWidth="2.2" />
        <path d="M-31.2 -4.1 V4.1 M-28.8 -4.1 V4.1" stroke={INK} strokeWidth="1.3" opacity="0.5" />
        <path d="M22 -4.1 L36.6 0 L22 4.1 Z" fill={CREAM} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
        <path d="M25 -2.1 L31.8 -0.8 M25 2.1 L31.8 0.8" stroke={INK} strokeWidth="1.3" strokeLinecap="round" opacity="0.4" />
        <path d="M32.4 -1.55 L40.4 0 L32.4 1.55 Z" fill={INK} />
      </g>

      {/* Kẹp giấy tím ghim mép trên trang trái */}
      <g transform="translate(80.6 40.6) rotate(10)">
        <path
          d="M-3.2 8.2 V-5.2 A3.5 3.5 0 0 1 3.8 -5.2 V7.4 A2.5 2.5 0 0 1 -1.2 7.4 V-2.6 A1.5 1.5 0 0 1 1.8 -2.6 V5.4"
          stroke={INK}
          strokeWidth="3.6"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
        <path
          d="M-3.2 8.2 V-5.2 A3.5 3.5 0 0 1 3.8 -5.2 V7.4 A2.5 2.5 0 0 1 -1.2 7.4 V-2.6 A1.5 1.5 0 0 1 1.8 -2.6 V5.4"
          stroke={PUR}
          strokeWidth="1.9"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </g>

      {/* Giấy note vàng dán mép trên */}
      <g transform="rotate(-7 38 30)">
        <path
          d="M27.6 19.5 H48.4 Q51 19.5 51 22.1 V34.4 L45 40.5 H27.6 Q25 40.5 25 37.9 V22.1 Q25 19.5 27.6 19.5 Z"
          fill={YEL}
          stroke={INK}
          strokeWidth="2.4"
          strokeLinejoin="round"
        />
        <path d="M29.6 26.8 H40.8" stroke={INK} strokeWidth="2.2" strokeLinecap="round" />
        <path d="M43.4 27 l1.4 1.6 l2.5 -3.1" stroke={RED} strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
        <path d="M29.6 32 H41.2" stroke={INK} strokeWidth="1.7" strokeLinecap="round" opacity="0.55" />
        <path d="M29.6 36.2 H38.4" stroke={INK} strokeWidth="1.7" strokeLinecap="round" opacity="0.55" />
        <path d="M51 34.4 L45 40.5 V35 Q45 34.4 45.6 34.4 Z" fill={CREAM} stroke={INK} strokeWidth="2" strokeLinejoin="round" />
      </g>

      {/* Kính lúp: vành 2 lớp, mắt kính xanh + chữ phóng đại */}
      <g className="doodle-wiggle station-lens">
        {/* Tay cầm tím + khâu ren + khóa vàng */}
        <g transform="translate(196.6 72.6) rotate(45)">
          <rect x="7.5" y="-5.2" width="32" height="10.4" rx="5.2" fill={PUR} stroke={INK} strokeWidth="2.8" />
          <path
            d="M15 -4.2 V4.2 M19.4 -4.2 V4.2 M23.8 -4.2 V4.2 M28.2 -4.2 V4.2 M32.6 -4.2 V4.2"
            stroke={INK}
            strokeWidth="1.4"
            strokeLinecap="round"
            opacity="0.38"
          />
          <path d="M13 -2.7 H34.8" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" opacity="0.9" />
          <rect x="-1" y="-6.2" width="10.2" height="12.4" rx="2.4" fill={YEL} stroke={INK} strokeWidth="2.4" />
          <path d="M2.2 -4.9 V4.9 M5.2 -4.9 V4.9" stroke={INK} strokeWidth="1.3" strokeLinecap="round" opacity="0.45" />
        </g>

        {/* Vành ngoài xanh dương + vành trong kem */}
        <circle cx="180" cy="56" r="25.5" fill={BLU} stroke={INK} strokeWidth="3" />
        <path d="M158.2 49.1 A22.95 22.95 0 0 1 172.9 34.1" stroke={CREAM} strokeWidth="1.8" strokeLinecap="round" opacity="0.9" />
        <circle cx="180" cy="56" r="20.8" fill={CREAM} stroke={INK} strokeWidth="2" />

        {/* Mắt kính + nội dung phóng đại */}
        <circle cx="180" cy="56" r="16.8" fill={CREAM} />
        <circle cx="180" cy="56" r="16.8" fill={BLU} opacity="0.38" />
        <g clipPath="url(#station-doc-lens)">
          <rect x="167.6" y="52.4" width="24.8" height="8.2" rx="1.6" fill={YEL} transform="rotate(-4 180 56)" />
          <text x="180" y="59.8" textAnchor="middle" fontSize="17" fontWeight="800" fill={INK} style={{ fontFamily: MONO }}>
            Aa
          </text>
          <path d="M170.8 64.6 H190" stroke={INK} strokeWidth="2.2" strokeLinecap="round" />
          <path d="M170.8 68.9 H184.6" stroke={INK} strokeWidth="1.9" strokeLinecap="round" opacity="0.6" />
        </g>
        <path d="M164.9 56.4 C164.8 47.8 169.8 41.9 176.8 41.0" stroke={CREAM} strokeWidth="2.8" strokeLinecap="round" />
        <path d="M191.3 67.4 C192.8 66.3 193.9 64.8 194.6 63.0" stroke={CREAM} strokeWidth="1.9" strokeLinecap="round" opacity="0.9" />
        <circle cx="180" cy="56" r="16.8" fill="none" stroke={INK} strokeWidth="2" />
      </g>

      {/* Sao lấp lánh + halftone dots */}
      <path
        d="M217.5 20.5 l2.3 5.7 5.7 2.3 -5.7 2.3 -2.3 5.7 -2.3 -5.7 -5.7 -2.3 5.7 -2.3 z"
        fill={RED}
        stroke={INK}
        strokeWidth="2.2"
        strokeLinejoin="round"
        className="doodle-pop"
        style={{ animationDelay: '0.4s' }}
      />
      <path
        d="M16.5 17.8 l1.5 3.9 3.9 1.5 -3.9 1.5 -1.5 3.9 -1.5 -3.9 -3.9 -1.5 3.9 -1.5 z"
        fill={GRN}
        stroke={INK}
        strokeWidth="1.8"
        strokeLinejoin="round"
        className="doodle-pop"
        style={{ animationDelay: '0.9s' }}
      />
      {HALFTONE.map(([cx, cy, r], i) => (
        <circle key={'ht-' + i} cx={cx} cy={cy} r={r} fill={INK} opacity="0.3" />
      ))}
    </svg>
  );
}
