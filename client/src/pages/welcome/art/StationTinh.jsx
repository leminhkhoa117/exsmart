import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CREAM } from './palette.js';

const MONO = { fontFamily: "'Roboto Mono', monospace" };
const CARD = 'M-42 -39 H38 L50 -27 V31 Q50 39 42 39 H-42 Q-50 39 -50 31 V-31 Q-50 -39 -42 -39 Z';
const KEY_W = 13;
const KEY_H = 9.2;

const KEYS = [
  { x: -30, y: -12.6, label: 'C', fill: RED, fs: 7.4 },
  { x: -15, y: -12.6, label: '%', fill: CREAM, fs: 7.4 },
  { x: 0, y: -12.6, label: '±', fill: CREAM, fs: 7.4 },
  { x: 15, y: -12.6, label: '÷', fill: BLU, fs: 7.9 },
  { x: -30, y: -1.4, label: '7', fill: CREAM, fs: 7.8 },
  { x: -15, y: -1.4, label: '8', fill: CREAM, fs: 7.8 },
  { x: 0, y: -1.4, label: '9', fill: CREAM, fs: 7.8 },
  { x: 15, y: -1.4, label: '×', fill: BLU, fs: 7.8 },
  { x: -30, y: 9.8, label: '4', fill: CREAM, fs: 7.8 },
  { x: -15, y: 9.8, label: '5', fill: CREAM, fs: 7.8 },
  { x: 0, y: 9.8, label: '6', fill: CREAM, fs: 7.8 },
  { x: 15, y: 9.8, label: '−', fill: BLU, fs: 8.0 },
  { x: -30, y: 21.0, label: '1', fill: CREAM, fs: 7.8 },
  { x: -15, y: 21.0, label: '2', fill: CREAM, fs: 7.8 },
  { x: 0, y: 21.0, label: '3', fill: CREAM, fs: 7.8 },
  { x: 15, y: 21.0, label: '+', fill: BLU, fs: 7.8 },
  { x: -30, y: 32.2, w: 28, label: '0', fill: CREAM, fs: 7.8 },
  { x: 0, y: 32.2, label: '.', fill: CREAM, fs: 8.0 },
  { x: 15, y: 32.2, label: '=', fill: GRN, fs: 7.8 },
];

const BARS = [
  { x: -28.3, top: 6.58, fill: RED, sw: 1.8 },
  { x: -10.7, top: 1.55, fill: YEL, sw: 1.8 },
  { x: 6.9, top: -3.48, fill: BLU, sw: 1.8 },
  { x: 24.5, top: -8.5, fill: PUR, sw: 2.2 },
];

function barPath(x, top, w = 12.2, base = 25, r = 2.4) {
  return `M${x} ${base} V${top + r} Q${x} ${top} ${x + r} ${top} H${x + w - r} Q${x + w} ${top} ${x + w} ${top + r} V${base} Z`;
}

function spark(cx, cy, r) {
  const k = r * 0.16;
  return `M${cx} ${cy - r} Q${cx + k} ${cy - k} ${cx + r} ${cy} Q${cx + k} ${cy + k} ${cx} ${cy + r} Q${cx - k} ${cy + k} ${cx - r} ${cy} Q${cx - k} ${cy - k} ${cx} ${cy - r} Z`;
}

export default function StationTinh() {
  const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };

  return (
    <svg viewBox="0 0 240 120" className="h-full w-full" fill="none" aria-hidden="true">
      {/* Nền tím nhạt + quỹ đạo chấm bi */}
      <ellipse cx="119" cy="64" rx="110" ry="48" fill={PUR} opacity="0.32" />
      <ellipse cx="119" cy="64" rx="114" ry="51" stroke={INK} strokeWidth="1.4" strokeDasharray="2 6" opacity="0.32" />
      <g className="doodle-bob" style={{ animationDuration: '3.6s' }}>
        <circle cx="184" cy="105.8" r="2.6" fill={GRN} stroke={INK} strokeWidth="1.5" />
      </g>

      {/* Chấm halftone góc trên phải */}
      {[6.8, 11.1, 15.4].map((y, r) =>
        [204, 210, 216, 222].map((x, c) => {
          const rad = 2.1 - c * 0.31 - r * 0.31;
          return rad < 0.45 ? null : (
            <circle key={`ht-${r}-${c}`} cx={x} cy={y} r={rad} fill={INK} opacity={0.22 + rad * 0.14} />
          );
        })
      )}

      {/* Cụm nút phép tính + − × ÷ */}
      <g className="doodle-float" style={{ animationDelay: '-0.6s' }}>
        <circle cx="11.0" cy="84.8" r="4.6" fill={RED} stroke={INK} strokeWidth="1.9" />
        <path d="M8.8 84.8 H13.2 M11.0 82.6 V87.0" stroke={INK} strokeWidth="2.0" strokeLinecap="round" />
        <path d="M7.7 83.7 A3.8 3.8 0 0 1 9.3 81.9" stroke={CREAM} strokeWidth="1.1" strokeLinecap="round" opacity="0.8" />

        <circle cx="22.8" cy="84.2" r="4.6" fill={YEL} stroke={INK} strokeWidth="1.9" />
        <path d="M20.9 82.3 L24.7 86.1 M24.7 82.3 L20.9 86.1" stroke={INK} strokeWidth="1.9" strokeLinecap="round" />
        <path d="M19.6 83.2 A3.8 3.8 0 0 1 21.2 81.4" stroke={CREAM} strokeWidth="1.1" strokeLinecap="round" opacity="0.8" />

        <circle cx="11.4" cy="96.4" r="4.6" fill={BLU} stroke={INK} strokeWidth="1.9" />
        <path d="M9.2 96.4 H13.6" stroke={INK} strokeWidth="2.0" strokeLinecap="round" />
        <path d="M8.1 95.3 A3.8 3.8 0 0 1 9.7 93.5" stroke={CREAM} strokeWidth="1.1" strokeLinecap="round" opacity="0.8" />

        <circle cx="23.0" cy="96.8" r="4.6" fill={GRN} stroke={INK} strokeWidth="1.9" />
        <path d="M20.8 96.8 H25.2" stroke={INK} strokeWidth="2.0" strokeLinecap="round" />
        <circle cx="23.0" cy="94.5" r="0.95" fill={INK} />
        <circle cx="23.0" cy="99.1" r="0.95" fill={INK} />
        <path d="M19.7 95.7 A3.8 3.8 0 0 1 21.3 93.9" stroke={CREAM} strokeWidth="1.1" strokeLinecap="round" opacity="0.8" />
      </g>

      {/* Bút chì nằm dưới chân thẻ biểu đồ */}
      <g transform="translate(142 107) rotate(-5)">
        <rect x="-26.5" y="-3.5" width="6.4" height="7" rx="2.2" fill={RED} stroke={INK} strokeWidth="1.9" />
        <rect x="-20.8" y="-3.6" width="4.2" height="7.2" rx="0.8" fill={CREAM} stroke={INK} strokeWidth="1.7" />
        <path d="M-19.9 -2.4 V2.4 M-18.4 -2.4 V2.4" stroke={INK} strokeWidth="0.9" strokeLinecap="round" opacity="0.45" />
        <rect x="-16.6" y="-3.6" width="30.6" height="7.2" rx="0.8" fill={YEL} />
        <path d="M-16.6 0.9 H14 V2.8 Q14 3.6 13.2 3.6 H-15.8 Q-16.6 3.6 -16.6 2.8 Z" fill={ORANGE} opacity="0.88" />
        <path d="M-13.4 -1.7 H9" stroke={CREAM} strokeWidth="1.2" strokeLinecap="round" opacity="0.85" />
        <rect x="-16.6" y="-3.6" width="30.6" height="7.2" rx="0.8" stroke={INK} strokeWidth="1.9" />
        <path d="M14 -3.6 L25 0 L14 3.6 Z" fill={CREAM} stroke={INK} strokeWidth="1.9" strokeLinejoin="round" />
        <path d="M20.8 -1.45 L25 0 L20.8 1.45 Z" fill={INK} />
      </g>

      {/* Máy tính bỏ túi */}
      <g transform="translate(64 62) rotate(-5)">
        <rect x="-32.2" y="-42.2" width="68" height="90" rx="11" fill={PUR} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
        <rect x="-35" y="-45" width="68" height="90" rx="11" fill={CREAM} {...frame} />

        {/* Màn hình */}
        <rect x="-30" y="-40.5" width="58" height="22.8" rx="4.6" fill={YEL} stroke={INK} strokeWidth="2.4" />
        <path d="M-26 -38.95 H19" stroke={CREAM} strokeWidth="1" strokeLinecap="round" opacity="0.75" />
        <rect x="-26.4" y="-37.5" width="50.8" height="16.8" rx="2.6" fill={CREAM} stroke={INK} strokeWidth="1.7" />
        <circle cx="-23.9" cy="-35.45" r="0.8" fill={RED} />
        <circle cx="-20.9" cy="-35.45" r="0.8" fill={PUR} />
        <circle cx="-17.9" cy="-35.45" r="0.8" fill={BLU} />
        <circle cx="21.3" cy="-35.45" r="0.9" fill={GRN} stroke={INK} strokeWidth="0.6" />
        <text x="-1" y="-24.45" textAnchor="middle" fontSize="12.5" fontWeight="700" letterSpacing="0.2" fill={INK} style={MONO}>2450</text>

        {/* Bàn phím */}
        {KEYS.map((k, i) => {
          const w = k.w || KEY_W;
          const colored = k.fill !== CREAM;
          return (
            <g key={i} data-key={k.label}>
              <rect x={k.x} y={k.y} width={w} height={KEY_H} rx="2.5" fill={k.fill} stroke={INK} strokeWidth="1.7" />
              {colored && (
                <path
                  d={`M${k.x + 2.2} ${k.y + 4.2} V${k.y + 2.7} Q${k.x + 2.2} ${k.y + 1.95} ${k.x + 2.95} ${k.y + 1.95} H${k.x + 4.2}`}
                  stroke={CREAM}
                  strokeWidth="1.25"
                  strokeLinecap="round"
                  opacity="0.82"
                />
              )}
              <text x={k.x + w / 2} y={k.y + KEY_H / 2 + k.fs * 0.36} textAnchor="middle" fontSize={k.fs} fontWeight="700" fill={INK} style={MONO}>
                {k.label}
              </text>
            </g>
          );
        })}
      </g>

      {/* Tờ note công thức TDEE */}
      <g transform="translate(1 2) rotate(-3.5 26 13.5)">
        <rect x="5" y="4.5" width="42" height="17.2" rx="2.2" fill={YEL} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
        <text x="9" y="11.2" fontSize="8.2" fontWeight="700" fill={INK} style={MONO}>TDEE =</text>
        <text x="8.4" y="17.8" fontSize="7.0" fontWeight="700" fill={INK} style={MONO}>BMR×1,55</text>
        <circle cx="43.2" cy="8.4" r="1.5" fill={RED} stroke={INK} strokeWidth="1.1" />
        <circle cx="42.75" cy="7.95" r="0.4" fill={CREAM} />
      </g>

      {/* Thẻ biểu đồ 1RM */}
      <g transform="translate(173 59) rotate(3)">
        <path d={CARD} transform="translate(2.6 2.8)" fill={PUR} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
        <path d={CARD} fill={CREAM} {...frame} />
        <path d="M38 -39 L50 -27 L38 -27 Z" fill={YEL} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />

        {/* Tiêu đề + nhãn 100 */}
        <text x="-38" y="-24.3" fontSize="9.6" fontWeight="700" fill={INK} style={MONO}>1RM</text>
        <text x="-18.4" y="-24.3" fontSize="7.3" fontWeight="700" fill={INK} opacity="0.55" style={MONO}>kg</text>
        <rect x="6.2" y="-32.4" width="28" height="10.4" rx="5.2" fill={GRN} stroke={INK} strokeWidth="1.6" />
        <path d="M12.9 -25.9 V-29.1 M11.3 -27.5 L12.9 -29.1 L14.5 -27.5" stroke={INK} strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
        <text x="15.7" y="-24.6" fontSize="7.3" fontWeight="700" fill={INK} style={MONO}>100</text>
        <path d="M-41 -17.8 H41" stroke={INK} strokeWidth="1.2" strokeLinecap="round" strokeDasharray="1.6 3" opacity="0.3" />

        {/* Lưới + trục */}
        <path d="M-31 -8.25 H40 M-31 8.25 H40" stroke={INK} strokeWidth="1.1" strokeLinecap="round" strokeDasharray="2 2.8" opacity="0.26" />
        <path d="M-31 -15.4 V25.8 M-31 25 H40" stroke={INK} strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" />
        <text x="-33.8" y="-6.0" textAnchor="end" fontSize="7.3" fontWeight="700" fill={INK} opacity="0.55" style={MONO}>100</text>
        <text x="-33.8" y="10.8" textAnchor="end" fontSize="7.3" fontWeight="700" fill={INK} opacity="0.55" style={MONO}>50</text>

        {/* Cột tăng dần */}
        {BARS.map((b, i) => (
          <g key={i} className="station-bar" style={{ '--bar': i }}>
            <path d={barPath(b.x, b.top)} fill={b.fill} stroke={INK} strokeWidth={b.sw} strokeLinejoin="round" />
            <path d={`M${b.x + 2.3} ${b.top + 4.2} V22.6`} stroke={CREAM} strokeWidth="1.25" strokeLinecap="round" opacity="0.6" />
          </g>
        ))}
        <path d={spark(32.7, -1.5, 2.6)} fill={CREAM} stroke={INK} strokeWidth="1.2" className="doodle-pop" style={{ animationDelay: '-0.7s' }} />

        {/* Đường xu hướng + mũi tên */}
        <g className="station-trend">
        <path
          d="M-22.2 2.3 C-17.0 1.1 -10.0 -1.0 -4.6 -2.2 S6.3 -5.6 13.0 -6.8 S24.1 -10.0 30.6 -11.3"
          stroke={INK}
          strokeWidth="4.4"
          strokeLinecap="round"
        />
        <path
          d="M-22.2 2.3 C-17.0 1.1 -10.0 -1.0 -4.6 -2.2 S6.3 -5.6 13.0 -6.8 S24.1 -10.0 30.6 -11.3"
          stroke={GRN}
          strokeWidth="2.2"
          strokeLinecap="round"
        />
        <path d="M38.55 -13.35 L33.55 -9.5 L32.3 -14.35 Z" fill={GRN} stroke={INK} strokeWidth="1.8" strokeLinejoin="round" />
        {[[-22.2, 2.3], [-4.6, -2.2], [13.0, -6.8]].map(([cx, cy], i) => (
          <circle key={i} cx={cx} cy={cy} r="2.0" fill={CREAM} stroke={INK} strokeWidth="1.8" />
        ))}
        <circle cx="30.6" cy="-11.3" r="2.6" fill={GRN} stroke={INK} strokeWidth="1.9" />
        </g>

        {/* Nhãn trục hoành */}
        {[[-22.2, 'T1'], [-4.6, 'T2'], [13.0, 'T3']].map(([x, label]) => (
          <text key={label} x={x} y="33.6" textAnchor="middle" fontSize="7.3" fontWeight="700" fill={INK} opacity="0.6" style={MONO}>{label}</text>
        ))}
        <rect x="23.4" y="26.4" width="14.4" height="9.2" rx="4.6" fill={INK} />
        <text x="30.6" y="33.6" textAnchor="middle" fontSize="7.3" fontWeight="700" fill={CREAM} style={MONO}>T4</text>

        {/* Băng dính góc trên trái */}
        <g className="doodle-wiggle" style={{ animationDelay: '-0.8s' }}>
          <g transform="rotate(-7 -36 -39)">
            <path
              d="M-48.4 -43.8 H-24.8 L-23.4 -42.5 L-24.8 -41.2 L-23.4 -39.9 L-24.8 -38.6 L-23.4 -37.3 L-24.8 -36 H-48.4 L-46.9 -37.3 L-48.4 -38.6 L-46.9 -39.9 L-48.4 -41.2 L-46.9 -42.5 Z"
              fill={BLU}
              fillOpacity="0.84"
              stroke={INK}
              strokeWidth="1.6"
              strokeLinejoin="round"
            />
            <path d="M-44.5 -41.7 H-35" stroke={CREAM} strokeWidth="1.1" strokeLinecap="round" opacity="0.65" />
          </g>
        </g>
      </g>

      {/* Sparkle điểm xuyết */}
      <path d={spark(107.5, 11.2, 6.0)} fill={YEL} stroke={INK} strokeWidth="1.4" className="doodle-pop" style={{ animationDelay: '-0.2s' }} />
      <path d={spark(229.8, 10.0, 5.0)} fill={PUR} stroke={INK} strokeWidth="1.3" className="doodle-pop" style={{ animationDelay: '-1.1s' }} />
      <path d={spark(107.5, 109.3, 4.2)} fill={RED} stroke={INK} strokeWidth="1.3" className="doodle-pop" style={{ animationDelay: '-1.9s' }} />
    </svg>
  );
}
