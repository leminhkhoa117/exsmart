import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CREAM } from './palette.js';

const MONO = "'Roboto Mono', ui-monospace, monospace";

/* Lưới bàn phím máy tính (toạ độ cục bộ, thân -25..25 × -38..38) */
const KEY_W = 8.7;
const KEY_H = 7.2;
const KEY_LIP = 1.5;
const KEY_COLS = [-21.15, -9.95, 1.25, 12.45];
const KEY_CX = [-16.8, -5.6, 5.6, 16.8];
const KEY_ROWS = [-13.5, -3.55, 6.4, 16.35, 26.3];
const DIGITS = [
  ['7', '8', '9'],
  ['4', '5', '6'],
  ['1', '2', '3'],
];

/* Biểu đồ: 4 cột cao dần, đáy chung y = 14.2 (toạ độ cục bộ thẻ) */
const BARS = [
  { x: -19.4, top: 5.6, fill: RED },
  { x: -9.0, top: 1.0, fill: YEL },
  { x: 1.4, top: -3.6, fill: BLU },
  { x: 11.8, top: -8.2, fill: GRN },
];
const BAR_CX = [-15.9, -5.5, 4.9, 15.3];

const HALFTONE_BL = Array.from({ length: 9 }, (_, i) => ({
  x: 5.9 + (i % 3) * 2.2,
  y: 82.6 + Math.floor(i / 3) * 2.2,
}));
const HALFTONE_TR = Array.from({ length: 6 }, (_, i) => ({
  x: 148.8 + (i % 3) * 2.3,
  y: 5.9 + Math.floor(i / 3) * 2.3,
}));

/** Sao lấp lánh 4 cánh (viền mực). */
function spark(cx, cy, r) {
  const k = r * 0.24;
  return [
    `M${cx} ${cy - r}`,
    `C${cx + k} ${cy - k} ${cx + k} ${cy - k} ${cx + r} ${cy}`,
    `C${cx + k} ${cy + k} ${cx + k} ${cy + k} ${cx} ${cy + r}`,
    `C${cx - k} ${cy + k} ${cx - k} ${cy + k} ${cx - r} ${cy}`,
    `C${cx - k} ${cy - k} ${cx - k} ${cy - k} ${cx} ${cy - r}Z`,
  ].join('');
}

/** Cột bo tròn 2 góc trên, đáy phẳng nằm trên trục. */
function barPath(x, top) {
  const w = 7;
  const r = 1.7;
  const b = 14.2;
  return `M${x} ${b}V${top + r}Q${x} ${top} ${x + r} ${top}H${x + w - r}Q${x + w} ${top} ${x + w} ${top + r}V${b}Z`;
}

/** Phím máy tính có "chân" mực dày phía dưới; trạng thái pressed nhấn xuống. */
function CalcKey({ x, y, w = KEY_W, fill = CREAM, pressed = false, children }) {
  const yy = pressed ? y + KEY_LIP : y;
  return (
    <g>
      {!pressed && <rect x={x} y={y + KEY_LIP} width={w} height={KEY_H} rx="2.1" fill={INK} />}
      <rect x={x} y={yy} width={w} height={KEY_H} rx="2.1" fill={fill} stroke={INK} strokeWidth="1.5" />
      {children}
    </g>
  );
}

function KeyText({ x, y, size = 5.6, fill = INK, children }) {
  return (
    <text x={x} y={y} textAnchor="middle" fontSize={size} fontWeight="700" fill={fill} style={{ fontFamily: MONO }}>
      {children}
    </text>
  );
}

function Sparkle({ x, y, r, fill, delay = '0s', sw = 1.2 }) {
  return (
    <path
      d={spark(x, y, r)}
      fill={fill}
      stroke={INK}
      strokeWidth={sw}
      strokeLinejoin="round"
      className="doodle-pop"
      style={{ animationDelay: delay }}
    />
  );
}

export default function FeatureCalc() {
  const row = (i) => KEY_ROWS[i];
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      {/* ===== Nền blob tím nhạt ===== */}
      <path
        d="M12 53C11 29 36 7 78 6.5C114 6 148 21 149.5 48C150.5 73 124 93.5 82 93.5C44 93.5 13 77 12 53Z"
        fill={PUR}
        opacity="0.34"
      />

      {/* Cung chấm bi chạy phía sau */}
      <path
        d="M7.6 80C4.6 57 6 30 26.5 15.5C44.5 3.6 74 3 102 6.4C128 9.6 149 20 155 42"
        stroke={INK}
        strokeWidth="1.7"
        strokeLinecap="round"
        strokeDasharray="0.1 4.6"
        opacity="0.36"
      />

      {/* Halftone chấm bi */}
      <g fill={INK} opacity="0.3">
        {HALFTONE_BL.map((d, i) => (
          <circle key={'bl' + i} cx={d.x} cy={d.y} r="0.55" />
        ))}
        {HALFTONE_TR.map((d, i) => (
          <circle key={'tr' + i} cx={d.x} cy={d.y} r="0.55" />
        ))}
      </g>

      {/* Mũi tên chấm bi nối máy tính → biểu đồ */}
      <g opacity="0.72">
        <path d="M69.8 29.2C75.6 27.4 82 30.2 86.2 36.6" stroke={INK} strokeWidth="1.6" strokeLinecap="round" strokeDasharray="0.1 3.1" />
        <path d="M88.5 40.5L85.35 38.65L88.45 36.85Z" fill={INK} stroke={INK} strokeWidth="0.7" strokeLinejoin="round" />
      </g>

      {/* ===== Máy tính bỏ túi ===== */}
      <g className="doodle-float" style={{ animationDuration: '4.6s' }}>
        <g transform="translate(43.5 51.5) rotate(-6)">
          {/* Khối cạnh (lớp sau) + mặt trước viền mực dày */}
          <rect x="-22.6" y="-35.6" width="50" height="76" rx="8.5" fill={INK} />
          <rect x="-25" y="-38" width="50" height="76" rx="8.5" fill={CREAM} stroke={INK} strokeWidth="3" />

          {/* Ốc vít nhỏ + chấm thương hiệu + dải pin mặt trời */}
          <circle cx="-18" cy="-35" r="1.05" fill={CREAM} stroke={INK} strokeWidth="0.85" />
          <path d="M-18.6 -34.4L-17.4 -35.6" stroke={INK} strokeWidth="0.7" strokeLinecap="round" />
          <circle cx="-15.1" cy="-35" r="0.6" fill={INK} opacity="0.5" />
          <circle cx="-12.9" cy="-35" r="0.6" fill={INK} opacity="0.5" />
          <rect x="6.5" y="-35.95" width="13" height="1.65" rx="0.5" fill={BLU} stroke={INK} strokeWidth="0.8" />
          <path d="M10.83 -35.95V-34.3M15.17 -35.95V-34.3" stroke={INK} strokeWidth="0.65" />

          {/* Màn hình TDEE + chỉ báo vạch tăng */}
          <rect x="-20" y="-32.2" width="40" height="15.2" rx="3.2" fill={YEL} stroke={INK} strokeWidth="2.3" />
          <path d="M-16.6 -29.7H-12.6" stroke={CREAM} strokeWidth="1.1" strokeLinecap="round" opacity="0.85" />
          <text x="-17.5" y="-21.6" fontSize="8.4" fontWeight="700" letterSpacing="0.2" fill={INK} style={{ fontFamily: MONO }}>
            TDEE
          </text>
          <rect x="9.1" y="-23.1" width="2.2" height="2.8" rx="0.7" fill={INK} />
          <rect x="11.8" y="-24.9" width="2.2" height="4.6" rx="0.7" fill={INK} />
          <rect x="14.5" y="-26.6" width="2.2" height="6.3" rx="0.7" fill={RED} />

          {/* Hàng phím chức năng: C % ± ÷ */}
          <CalcKey x={KEY_COLS[0]} y={row(0)} fill={ORANGE}>
            <KeyText x={KEY_CX[0]} y={row(0) + 5.35} size={5.0}>C</KeyText>
          </CalcKey>
          <CalcKey x={KEY_COLS[1]} y={row(0)}>
            <KeyText x={KEY_CX[1]} y={row(0) + 5.3} size={4.9}>%</KeyText>
          </CalcKey>
          <CalcKey x={KEY_COLS[2]} y={row(0)}>
            {/* Dấu ± vẽ nét để đồng đều độ đậm với các phím khác */}
            <path
              d={`M${KEY_CX[2] - 1.75} ${row(0) + 2.775}H${KEY_CX[2] + 1.75}M${KEY_CX[2]} ${row(0) + 1.45}V${row(0) + 4.1}M${KEY_CX[2] - 1.75} ${row(0) + 5.72}H${KEY_CX[2] + 1.75}`}
              stroke={INK}
              strokeWidth="1.2"
              strokeLinecap="round"
            />
          </CalcKey>
          <CalcKey x={KEY_COLS[3]} y={row(0)}>
            <path d={`M${KEY_CX[3] - 2.45} ${row(0) + 3.6}H${KEY_CX[3] + 2.45}`} stroke={INK} strokeWidth="1.5" strokeLinecap="round" />
            <circle cx={KEY_CX[3]} cy={row(0) + 1.75} r="0.72" fill={INK} />
            <circle cx={KEY_CX[3]} cy={row(0) + 5.45} r="0.72" fill={INK} />
          </CalcKey>

          {/* 9 phím số */}
          {DIGITS.map((r, ri) =>
            r.map((d, ci) => (
              <CalcKey key={d} x={KEY_COLS[ci]} y={row(ri + 1)}>
                <KeyText x={KEY_CX[ci]} y={row(ri + 1) + 5.55} size={5.7}>{d}</KeyText>
              </CalcKey>
            ))
          )}

          {/* Cột toán tử: × − + (phím + đang nhấn, màu xanh lá) */}
          <CalcKey x={KEY_COLS[3]} y={row(1)} fill={BLU}>
            <path
              d={`M${KEY_CX[3] - 1.55} ${row(1) + 2.05}L${KEY_CX[3] + 1.55} ${row(1) + 5.15}M${KEY_CX[3] + 1.55} ${row(1) + 2.05}L${KEY_CX[3] - 1.55} ${row(1) + 5.15}`}
              stroke={INK}
              strokeWidth="1.5"
              strokeLinecap="round"
            />
          </CalcKey>
          <CalcKey x={KEY_COLS[3]} y={row(2)} fill={BLU}>
            <path d={`M${KEY_CX[3] - 2.45} ${row(2) + 3.6}H${KEY_CX[3] + 2.45}`} stroke={INK} strokeWidth="1.65" strokeLinecap="round" />
          </CalcKey>
          <CalcKey x={KEY_COLS[3]} y={row(3)} fill={GRN} pressed>
            <path
              d={`M${KEY_CX[3] - 2.45} ${row(3) + KEY_LIP + 3.6}H${KEY_CX[3] + 2.45}M${KEY_CX[3]} ${row(3) + KEY_LIP + 1.15}V${row(3) + KEY_LIP + 6.05}`}
              stroke={INK}
              strokeWidth="1.65"
              strokeLinecap="round"
            />
          </CalcKey>

          {/* Hàng cuối: 0 · phím = đỏ nổi bật */}
          <CalcKey x={KEY_COLS[0]} y={row(4)}>
            <KeyText x={KEY_CX[0]} y={row(4) + 5.55} size={5.7}>0</KeyText>
          </CalcKey>
          <CalcKey x={KEY_COLS[1]} y={row(4)}>
            <circle cx={KEY_CX[1]} cy={row(4) + 3.6} r="1.05" fill={INK} />
          </CalcKey>
          <CalcKey x={KEY_COLS[2]} y={row(4)} w={19.9} fill={RED}>
            <path
              d={`M8.45 ${row(4) + 2.35}H13.95M8.45 ${row(4) + 4.85}H13.95`}
              stroke={CREAM}
              strokeWidth="1.6"
              strokeLinecap="round"
            />
          </CalcKey>
        </g>
      </g>

      {/* ===== Thẻ biểu đồ ===== */}
      <g transform="translate(118 54) rotate(5)">
        {/* Bóng khối + giấy thẻ */}
        <rect x="-26.2" y="-22.2" width="56" height="48" rx="6" fill={INK} />
        <rect x="-28" y="-24" width="56" height="48" rx="6" fill={CREAM} stroke={INK} strokeWidth="2.6" />

        {/* Vệt highlight cột cao nhất */}
        <rect x="9.5" y="-10.6" width="11.6" height="25.2" rx="2.4" fill={YEL} opacity="0.55" />

        {/* Lưới trục mờ + vạch chia trục tung */}
        <g stroke={INK} strokeWidth="0.9" opacity="0.22" strokeDasharray="1.6 2.1" strokeLinecap="round">
          <path d="M-20.4 5.2H21.4" />
          <path d="M-20.4 -1.6H21.4" />
          <path d="M-20.4 -8.4H21.4" />
        </g>
        <path d="M-24.3 5.2H-22.3M-24.3 -1.6H-22.3M-24.3 -8.4H-22.3" stroke={INK} strokeWidth="1.1" strokeLinecap="round" opacity="0.55" />

        {/* Thanh tiêu đề tím */}
        <rect x="-23.6" y="-19.8" width="47.2" height="5.6" rx="2.5" fill={PUR} stroke={INK} strokeWidth="1.5" />
        <circle cx="-19.9" cy="-17" r="1.15" fill={CREAM} />
        <text x="-17.6" y="-15.75" fontSize="3.6" fontWeight="700" letterSpacing="0.25" fill={CREAM} style={{ fontFamily: MONO }}>
          KCAL
        </text>
        <circle cx="14.2" cy="-17" r="0.85" fill={CREAM} />
        <circle cx="17.2" cy="-17" r="0.85" fill={CREAM} />
        <circle cx="20.2" cy="-17" r="0.85" fill={CREAM} />

        {/* 4 cột cao dần: đỏ · vàng · xanh dương · xanh lá */}
        {BARS.map((b, i) => (
          <path key={i} d={barPath(b.x, b.top)} fill={b.fill} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" />
        ))}

        {/* Trục toạ độ + mũi tên trục tung */}
        <path d="M-21.6 -11.2V14.2H22.2" stroke={INK} strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" />
        <path d="M-23.4 -9.3L-21.6 -11.6L-19.8 -9.3" stroke={INK} strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />

        {/* Đường trend tăng + mũi tên + nút dữ liệu */}
        <path
          d="M-17.8 3.6C-14 3.2-10.6 1.4-7.6-1.2C-4.6-3.7-0.4-5.4 5.4-6C9.4-6.5 13.6-10.2 17.4-11.4"
          stroke={INK}
          strokeWidth="1.7"
          strokeLinecap="round"
        />
        <path d="M14.5 -11.7L17.45 -11.4L15.35 -9.4" stroke={INK} strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" />
        <circle cx="5.4" cy="-5.95" r="2.2" fill={CREAM} stroke={INK} strokeWidth="1.6" />
        <circle cx="5.4" cy="-5.95" r="0.85" fill={RED} />

        {/* Nhãn trục hoành dạng vạch nhỏ */}
        <g fill={INK} opacity="0.4">
          {BAR_CX.map((cx, i) => (
            <rect key={i} x={cx - 1.9} y="17.9" width="3.8" height="1.4" rx="0.7" />
          ))}
        </g>

        {/* Băng dính góc trên-phải (vàng) + góc dưới-trái (xanh lá) */}
        <g transform="rotate(45 25.8 -22.2)">
          <rect x="18.8" y="-24.6" width="14" height="4.8" rx="0.8" fill={YEL} stroke={INK} strokeWidth="1.3" />
          <path d="M21.4 -22.2H30.2" stroke={INK} strokeWidth="1" strokeDasharray="1.6 2" strokeLinecap="round" opacity="0.4" />
        </g>
        <g transform="rotate(45 -26.2 22.2)">
          <rect x="-32.7" y="19.9" width="13" height="4.6" rx="0.8" fill={GRN} stroke={INK} strokeWidth="1.3" />
          <path d="M-29.4 22.2H-23" stroke={INK} strokeWidth="1" strokeDasharray="1.5 1.9" strokeLinecap="round" opacity="0.4" />
        </g>
      </g>

      {/* ===== Nhãn công thức BMR × 1.55 ===== */}
      <g className="doodle-float" style={{ animationDuration: '4.2s', animationDelay: '-1.2s' }}>
        <g transform="translate(114.5 15) rotate(-2)">
          <rect x="-19.1" y="-3.8" width="41" height="10.4" rx="3.2" fill={YEL} stroke={INK} strokeWidth="2.2" />
          <rect x="-20.5" y="-5.2" width="41" height="10.4" rx="3.2" fill={CREAM} stroke={INK} strokeWidth="2.2" />
          <rect x="2.4" y="-1.3" width="14.8" height="5" rx="1.4" fill={YEL} />
          <text x="0" y="2.05" textAnchor="middle" fontSize="5.4" fontWeight="700" fill={INK} style={{ fontFamily: MONO }}>
            BMR × 1.55
          </text>
        </g>
      </g>

      {/* ===== Thước kẻ + bút chì ===== */}
      <g transform="translate(120 90) rotate(3.5)">
        <rect x="-25" y="-2.5" width="50" height="5" rx="1.4" fill={BLU} stroke={INK} strokeWidth="1.8" />
        {Array.from({ length: 13 }, (_, i) => {
          const x = -21 + i * 3.5;
          const long = i % 2 === 0;
          return (
            <path
              key={i}
              d={`M${x} -1.55V${long ? 0.35 : -0.6}`}
              stroke={INK}
              strokeWidth="0.95"
              strokeLinecap="round"
            />
          );
        })}
      </g>
      <g className="doodle-wiggle" style={{ animationDuration: '5.2s' }}>
        <g transform="translate(116 88) rotate(-7)">
          {/* Cục tẩy đỏ + đai xanh */}
          <path
            d="M-13.2 -2.4H-10.6V2.4H-13.2C-14.5 2.4-15.2 1.4-15.2 0C-15.2-1.4-14.5-2.4-13.2-2.4Z"
            fill={RED}
            stroke={INK}
            strokeWidth="1.7"
            strokeLinejoin="round"
          />
          <rect x="-10.7" y="-2.4" width="2.1" height="4.8" fill={BLU} stroke={INK} strokeWidth="1.6" />
          {/* Thân bút vàng + rãnh sáng */}
          <rect x="-8.7" y="-2.4" width="17.3" height="4.8" fill={YEL} stroke={INK} strokeWidth="1.7" />
          <path d="M-6.3 -1.05H6.3" stroke={CREAM} strokeWidth="0.95" strokeLinecap="round" opacity="0.8" />
          {/* Gỗ + ngòi chì */}
          <path d="M8.6 -2.4L14.6 0L8.6 2.4Z" fill={CREAM} stroke={INK} strokeWidth="1.7" strokeLinejoin="round" />
          <path d="M12.4 -1L15.8 0L12.4 1Z" fill={INK} stroke={INK} strokeWidth="0.8" strokeLinejoin="round" />
        </g>
      </g>

      {/* ===== Dấu toán học bay lơ lửng ===== */}
      <g className="doodle-wiggle" style={{ animationDuration: '4.4s' }}>
        <g transform="translate(78.8 17.4) rotate(13)">
          <path d="M-3.3 0H3.3M0 -3.3V3.3" stroke={RED} strokeWidth="2.4" strokeLinecap="round" />
        </g>
      </g>
      <g transform="translate(146.8 15.2) rotate(-8)">
        <path d="M-3 0H3" stroke={INK} strokeWidth="2" strokeLinecap="round" />
        <circle cx="0" cy="-2.55" r="0.95" fill={INK} />
        <circle cx="0" cy="2.55" r="0.95" fill={INK} />
      </g>
      <g transform="translate(37.5 6.8) rotate(-20)">
        <path d="M-3.2 0H3.2" stroke={BLU} strokeWidth="2.2" strokeLinecap="round" />
      </g>
      <g transform="translate(9.3 67.5) rotate(14)">
        <path d="M-2.2 -2.2L2.2 2.2M2.2 -2.2L-2.2 2.2" stroke={RED} strokeWidth="2" strokeLinecap="round" />
      </g>

      {/* ===== Sparkles ===== */}
      <Sparkle x={19} y={8.2} r={3.0} fill={YEL} delay="0.15s" />
      <Sparkle x={78.8} y={7.4} r={2.5} fill={CREAM} delay="0.9s" />
      <Sparkle x={152.6} y={60.5} r={2.6} fill={YEL} delay="1.6s" />
      <Sparkle x={82.3} y={88.3} r={2.5} fill={RED} delay="2.1s" sw={1.1} />
    </svg>
  );
}
