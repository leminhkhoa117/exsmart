import { INK, YEL, RED, GRN, PUR, BLU, CYAN, CREAM } from './palette.js';

/* ---------- helpers hình học ---------- */
const rad = (deg) => (deg * Math.PI) / 180;
const f = (n) => Number(n.toFixed(2));
const polar = (cx, cy, r, deg) => [cx + r * Math.cos(rad(deg)), cy - r * Math.sin(rad(deg))];
const arc = (cx, cy, r, a0, a1) => {
  const [x0, y0] = polar(cx, cy, r, a0).map(f);
  const [x1, y1] = polar(cx, cy, r, a1).map(f);
  const large = Math.abs(a1 - a0) > 180 ? 1 : 0;
  return `M ${x0} ${y0} A ${f(r)} ${f(r)} 0 ${large} ${a1 > a0 ? 0 : 1} ${x1} ${y1}`;
};
const star = (cx, cy, R, ratio = 0.3) => {
  const pts = [];
  for (let i = 0; i < 8; i += 1) {
    const a = rad(90 + i * 45);
    const rr = i % 2 === 0 ? R : R * ratio;
    pts.push(`${f(cx + rr * Math.cos(a))} ${f(cy - rr * Math.sin(a))}`);
  }
  return `M ${pts.join(' L ')} Z`;
};

const FONT = "'Be Vietnam Pro', system-ui, -apple-system, sans-serif";

/* ---------- mặt đồng hồ cân ---------- */
const DIAL = { x: 92, y: 58 };
const dialAngle = (t) => 210 - 240 * t;
const ZONES = [
  { from: 0, to: 0.4, color: GRN },
  { from: 0.43, to: 0.7, color: YEL },
  { from: 0.73, to: 1, color: RED },
];
const TICKS = Array.from({ length: 21 }, (_, i) => {
  const t = i / 20;
  const major = i % 2 === 0;
  const a = dialAngle(t);
  const [x0, y0] = polar(DIAL.x, DIAL.y, major ? 16.8 : 17.9, a).map(f);
  const [x1, y1] = polar(DIAL.x, DIAL.y, 19.9, a).map(f);
  return { x0, y0, x1, y1, major };
});
const NUMBERS = [
  { label: '0', x: 82.1, y: 63.7 },
  { label: '50', x: 92, y: 46.6 },
  { label: '100', x: 101, y: 62.1 },
];
const NEEDLE_D = (() => {
  const a = rad(50);
  const ux = Math.cos(a);
  const uy = -Math.sin(a);
  const vx = -uy;
  const vy = ux;
  const p = (along, side) => `${f(DIAL.x + along * ux + side * vx)} ${f(DIAL.y + along * uy + side * vy)}`;
  return `M ${p(-4.4, 0)} L ${p(2.3, -1.9)} L ${p(19, 0)} L ${p(2.3, 1.9)} Z`;
})();

/* ---------- thước dây mềm ---------- */
const TAPE_TAIL = 'M 20.5 31 C 20.5 40 34.4 42.6 34.5 52.6 C 34.6 61.8 17 61 14.6 69.8 C 12.6 77.4 21.2 78.6 30.8 84.6';
const SPIRAL_D = Array.from({ length: 61 }, (_, i) => {
  const k = i / 60;
  const a = rad(150 + k * 1.75 * 360);
  const r = 1.5 + k * 7.7;
  return `${i === 0 ? 'M' : 'L'} ${f(20.5 + r * Math.cos(a))} ${f(23.5 - r * Math.sin(a))}`;
}).join(' ');

/* ---------- đường ECG + lưới giấy ---------- */
const ECG_D =
  'M 10.4 106.2 ' +
  'C 15 106.2 17.4 104.3 20.8 104.3 ' +
  'C 24.2 104.3 25.4 106.2 28.8 106.2 ' +
  'C 33 106.2 35 104.6 38.6 104.6 ' +
  'C 42 104.6 43.5 106.2 47.5 106.2 ' +
  'C 56 106.2 58 104.7 64.5 104.7 ' +
  'C 71 104.7 73 106.2 81 106.2 ' +
  'C 89 106.2 91 104.7 98.5 104.7 ' +
  'C 106 104.7 108 106.2 115.5 106.2 ' +
  'C 123 106.2 125 104.7 132 104.7 ' +
  'C 136 104.7 139 106.2 143.5 106.2 ' +
  'C 147.5 106.2 148.8 102.5 152.8 102.5 ' +
  'C 156.8 102.5 157.8 106.2 161.2 106.2 ' +
  'L 165.4 110.3 L 172.4 80.2 L 178.6 111.5 L 183.4 106.2 ' +
  'C 187 106.2 189.2 105.2 192.5 104.9 ' +
  'C 196 104.6 196.8 99.4 201 99.4 ' +
  'C 205.2 99.4 206.6 105.1 210.6 106 ' +
  'C 214.2 106.4 219 106.2 226 106.2';
const GRID_X_D = Array.from({ length: 13 }, (_, i) => `M ${150 + i * 7} 78 V 113`).join(' ');
const GRID_Y_D = Array.from({ length: 6 }, (_, i) => `M 150 ${78 + i * 7} H 234`).join(' ');

/* ---------- trái tim ---------- */
const HEART_D =
  'M 190 61.5 ' +
  'C 184.5 57 169 48 169 36.5 ' +
  'C 169 27 176.5 21.5 183 21.5 ' +
  'C 186.5 21.5 189.2 23.2 190 26.2 ' +
  'C 190.8 23.2 193.5 21.5 197 21.5 ' +
  'C 203.5 21.5 211 27 211 36.5 ' +
  'C 211 48 195.5 57 190 61.5 Z';
const HEART_SHADE =
  'M 201.5 25.2 ' +
  'C 205.6 27.4 208.4 31.6 208.4 36.6 ' +
  'C 208.2 46.2 195.8 54.8 190.4 59.8 ' +
  'C 196.2 53.6 201.6 46.4 202.5 39.2 ' +
  'C 203.1 33.4 201.4 28.6 198.2 25.8 Z';
const PULSE_IN = arc(190, 42, 32.5, 30, 72);
const PULSE_OUT = arc(190, 42, 38, 37, 63);
const ORBIT_RING = arc(20.5, 23.5, 9.2, 148, 196);

const BODY_HATCH = Array.from({ length: 6 }, (_, i) => {
  const x = 72 + i * 10;
  return `M ${x + 0.9} 94.1 L ${x - 0.7} 96.1`;
}).join(' ');

export default function StationDo() {
  const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };
  return (
    <svg viewBox="0 0 240 120" className="h-full w-full" fill="none" aria-hidden="true">
      {/* nền: blob xanh nhạt */}
      <ellipse cx="120" cy="61" rx="102" ry="45" transform="rotate(-4 120 61)" fill={BLU} opacity="0.3" />

      {/* lưới giấy sau đoạn QRS */}
      <g stroke={BLU} strokeWidth="1" opacity="0.52" strokeLinecap="round">
        <path d={GRID_X_D} />
        <path d={GRID_Y_D} />
      </g>

      {/* thước dây mềm cuộn bên trái */}
      <g>
        <path d={TAPE_TAIL} stroke={INK} strokeWidth="11.2" strokeLinecap="round" strokeLinejoin="round" />
        <path d={TAPE_TAIL} stroke={YEL} strokeWidth="8.3" strokeLinecap="round" strokeLinejoin="round" />
        <path d={TAPE_TAIL} stroke={INK} strokeWidth="7.4" strokeDasharray="1.3 4" strokeLinecap="butt" opacity="0.82" />
        <path d={TAPE_TAIL} stroke={INK} strokeWidth="7.9" strokeDasharray="2 19.2" strokeLinecap="butt" opacity="0.95" />
        <g transform="rotate(32 32.2 85.6)">
          <rect x="27.6" y="83.1" width="9.2" height="5" rx="1.8" fill={BLU} stroke={INK} strokeWidth="1.9" />
          <circle cx="32.6" cy="85.6" r="1.05" fill={INK} />
        </g>
        <circle cx="20.5" cy="23.5" r="11.8" fill={YEL} {...frame} strokeWidth="2.8" />
        <path d={ORBIT_RING} stroke={CREAM} strokeWidth="1.6" strokeLinecap="round" opacity="0.9" />
        <path d={SPIRAL_D} stroke={INK} strokeWidth="1.7" strokeLinejoin="round" strokeLinecap="round" />
        <circle cx="20.5" cy="23.5" r="1.9" fill={INK} />
      </g>

      {/* đường ECG chạy dưới cân, dựng nhọn QRS dưới tim */}
      <g>
        <path
          d={ECG_D}
          stroke={INK}
          strokeWidth="5.4"
          strokeLinecap="round"
          strokeLinejoin="round"
          pathLength="300"
          strokeDasharray="300"
          className="idle-loop gym-ecg"
        />
        <path
          d={ECG_D}
          stroke={PUR}
          strokeWidth="2.7"
          strokeLinecap="round"
          strokeLinejoin="round"
          pathLength="300"
          strokeDasharray="300"
          className="idle-loop gym-ecg"
        />
        <circle cx="10.4" cy="106.2" r="3" fill={PUR} stroke={INK} strokeWidth="2.2" />
        <circle cx="229.4" cy="106.2" r="3.9" fill={RED} stroke={INK} strokeWidth="2.4" />
        <circle cx="228.2" cy="105" r="1.05" fill={CREAM} opacity="0.9" />
      </g>

      {/* cân sức khỏe */}
      <g>
        {/* khối cạnh + gân chống trượt */}
        <rect x="44" y="27" width="96" height="71" rx="17" fill={BLU} {...frame} />
        <path d={BODY_HATCH} stroke={INK} strokeWidth="1.2" strokeLinecap="round" opacity="0.55" />
        {/* thân trước */}
        <rect x="44" y="21" width="96" height="71" rx="17" fill={CREAM} {...frame} />
        <circle cx="54.5" cy="28.4" r="1.15" fill={INK} opacity="0.3" />
        <circle cx="129.5" cy="28.4" r="1.15" fill={INK} opacity="0.3" />

        {/* bàn đạp cảm biến chân */}
        <g transform="rotate(-8 56.6 81.1)">
          <rect x="50.2" y="77.4" width="12.8" height="7.4" rx="3.7" fill={BLU} fillOpacity="0.62" stroke={INK} strokeWidth="1.8" />
          <circle cx="55" cy="81.1" r="0.95" fill={INK} opacity="0.55" />
          <circle cx="58.2" cy="81.1" r="0.95" fill={INK} opacity="0.55" />
        </g>
        <g transform="rotate(8 127.4 81.1)">
          <rect x="121" y="77.4" width="12.8" height="7.4" rx="3.7" fill={BLU} fillOpacity="0.62" stroke={INK} strokeWidth="1.8" />
          <circle cx="125.8" cy="81.1" r="0.95" fill={INK} opacity="0.55" />
          <circle cx="129" cy="81.1" r="0.95" fill={INK} opacity="0.55" />
        </g>

        {/* mặt đồng hồ */}
        <circle cx="92" cy="58" r="28" fill={CREAM} {...frame} />
        <circle cx="92" cy="58" r="24.3" fill={BLU} fillOpacity="0.36" stroke={INK} strokeWidth="1.3" />
        <path d={arc(92, 58, 23.05, 132, 160)} stroke={CREAM} strokeWidth="0.95" strokeLinecap="round" opacity="0.95" />
        <circle cx="79.1" cy="38.9" r="0.75" fill={CREAM} opacity="0.95" />

        {/* cung phân vùng */}
        {ZONES.map((z) => (
          <path
            key={z.color}
            d={arc(92, 58, 21.5, dialAngle(z.from), dialAngle(z.to))}
            stroke={z.color}
            strokeWidth="2"
            strokeLinecap="round"
          />
        ))}

        {/* vạch chia */}
        {TICKS.map((tk, i) => (
          <line
            key={i}
            x1={tk.x0}
            y1={tk.y0}
            x2={tk.x1}
            y2={tk.y1}
            stroke={INK}
            strokeWidth={tk.major ? 1.75 : 1.1}
            strokeLinecap="round"
            opacity={tk.major ? 1 : 0.7}
          />
        ))}

        {/* highlight mặt kính phủ trên vạch chia */}
        <path d="M 82.2 39.6 L 71.4 56.4" stroke={CREAM} strokeWidth="3.2" strokeLinecap="round" opacity="0.66" />
        <path d="M 85.2 41.6 L 74.4 58.4" stroke={CREAM} strokeWidth="1.4" strokeLinecap="round" opacity="0.55" />

        {/* số trên mặt cân */}
        {NUMBERS.map((n) => (
          <text
            key={n.label}
            x={n.x}
            y={n.y}
            fill={INK}
            fontFamily={FONT}
            fontSize="5.5"
            fontWeight="800"
            textAnchor="middle"
            dominantBaseline="central"
          >
            {n.label}
          </text>
        ))}

        {/* nhãn kg */}
        <rect x="84.4" y="69.6" width="15.2" height="8.4" rx="4.2" fill={YEL} stroke={INK} strokeWidth="1.5" />
        <text x="92" y="73.9" fill={INK} fontFamily={FONT} fontSize="5.3" fontWeight="800" letterSpacing="0.1" textAnchor="middle" dominantBaseline="central">
          kg
        </text>

        {/* kim đỏ xoay quanh tâm */}
        <g className="idle-loop gym-needle" style={{ transformBox: 'view-box', transformOrigin: '92px 58px' }}>
          <path d={NEEDLE_D} fill={RED} stroke={INK} strokeWidth="1.7" strokeLinejoin="round" />
        </g>
        <circle cx="92" cy="58" r="3.3" fill={INK} />
        <circle cx="92" cy="58" r="1.3" fill={YEL} />
      </g>

      {/* bong bóng nước bay lên giữa cân và tim */}
      <g className="doodle-float">
        <g>
          <circle cx="151.2" cy="62.4" r="4.4" fill={CREAM} stroke={INK} strokeWidth="1.7" />
          <path d={arc(151.2, 62.4, 2.85, 305, 352)} stroke={BLU} strokeWidth="1.6" strokeLinecap="round" />
          <path d={arc(151.2, 62.4, 2.7, 112, 152)} stroke={CYAN} strokeWidth="1.4" strokeLinecap="round" />
        </g>
        <g>
          <circle cx="153.8" cy="49.6" r="2.9" fill={CREAM} stroke={INK} strokeWidth="1.6" />
          <path d={arc(153.8, 49.6, 1.85, 305, 352)} stroke={BLU} strokeWidth="1.4" strokeLinecap="round" />
          <path d={arc(153.8, 49.6, 1.7, 112, 152)} stroke={CYAN} strokeWidth="1.2" strokeLinecap="round" />
        </g>
        <g>
          <circle cx="155.4" cy="37.8" r="1.9" fill={CREAM} stroke={INK} strokeWidth="1.5" />
          <path d={arc(155.4, 37.8, 1.15, 115, 150)} stroke={CYAN} strokeWidth="1.1" strokeLinecap="round" />
        </g>
      </g>

      {/* quầng vàng + orbit chấm bi quanh tim */}
      <ellipse cx="190" cy="42" rx="24.5" ry="23.5" fill={YEL} opacity="0.42" />
      <ellipse
        cx="190"
        cy="43"
        rx="30.5"
        ry="27.5"
        transform="rotate(-12 190 43)"
        stroke={INK}
        strokeWidth="1.75"
        strokeDasharray="0.4 5.4"
        strokeLinecap="round"
        opacity="0.36"
      />

      {/* trái tim đập + vòng pulse */}
      <g className="doodle-pop" style={{ animationDelay: '0.15s' }}>
        <path d={PULSE_IN} stroke={RED} strokeWidth="2.5" strokeLinecap="round" />
      </g>
      <g className="doodle-pop" style={{ animationDelay: '0.62s' }}>
        <path d={PULSE_OUT} stroke={RED} strokeWidth="2.1" strokeLinecap="round" opacity="0.7" />
      </g>
      <g className="idle-loop gym-heart">
        <path d={HEART_D} fill={RED} />
        <path d={HEART_SHADE} fill={INK} opacity="0.15" />
        <path d="M 175.2 31.2 C 176 27.6 179.2 24.9 183.2 25.2" stroke={CREAM} strokeWidth="2.6" strokeLinecap="round" opacity="0.92" />
        <circle cx="174.4" cy="36.4" r="1.25" fill={CREAM} opacity="0.9" />
        <path d="M 193 28.8 C 192.2 34.5 191.3 40.5 191.2 47 C 191.2 50 191.8 52.4 192.5 54.4" stroke={INK} strokeWidth="1.5" strokeLinecap="round" opacity="0.4" />
        <path d="M 192.1 37 C 194.7 38.4 197 40.8 198.2 44.2" stroke={INK} strokeWidth="1.4" strokeLinecap="round" opacity="0.4" />
        <path d="M 191.5 44.6 C 189.3 45.6 187.5 47.6 186.3 50.2" stroke={INK} strokeWidth="1.35" strokeLinecap="round" opacity="0.4" />
        <path d={HEART_D} stroke={INK} strokeWidth="3" strokeLinejoin="round" strokeLinecap="round" />
      </g>

      {/* sparkles + halftone */}
      <path d={star(146, 14.6, 6.6)} fill={YEL} stroke={INK} strokeWidth="1.7" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.25s' }} />
      <path d={star(226.8, 54, 4.4, 0.32)} fill={PUR} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.9s' }} />
      <g fill={INK} opacity="0.32">
        <circle cx="9.6" cy="7.6" r="1" />
        <circle cx="14.8" cy="6.7" r="0.82" />
        <circle cx="19.9" cy="6.1" r="0.66" />
        <circle cx="24.9" cy="5.9" r="0.52" />
        <circle cx="224.6" cy="62.8" r="1.35" />
        <circle cx="230.2" cy="62.8" r="0.95" />
        <circle cx="224.6" cy="68" r="1.05" />
        <circle cx="230.2" cy="68" r="0.75" />
        <circle cx="224.6" cy="72.8" r="0.8" />
        <circle cx="230.2" cy="72.8" r="0.6" />
      </g>
    </svg>
  );
}
