/**
 * MasteryRing — con dấu "thành thạo" vẽ hoàn toàn bằng SVG theo ngôn ngữ
 * sketchbook: vành mực có rãnh giấy, cung tiến độ màu phẳng theo ngưỡng
 * (<40 đỏ, 40–79 vàng, ≥80 xanh lá), vạch chia độ quanh vành, kim tròn ở
 * đầu cung, bóng đổ cứng và dấu check / sparkle cho mốc cao.
 *
 * Mọi chi tiết nằm trong viewBox 0 0 100 100 nên co giãn đúng theo `size`
 * (46 → 84px). Nét mực dùng currentColor để tự đảo sáng/tối; rãnh giấy và
 * quầng badge dùng đúng màu panel (#fffdf6 / #23201a).
 */

const INK = '#1e1d1b';
const YELLOW = '#ffd84d';
const RED = '#ff6b5a';
const GREEN = '#9bd770';

const ACCENTS = {
  low: { hex: RED, swatch: 'bg-[#ff6b5a]' },
  mid: { hex: YELLOW, swatch: 'bg-[#ffd84d]' },
  high: { hex: GREEN, swatch: 'bg-[#9bd770]' },
};

const RING_R = 35; // bán kính giữa của vành mực
const INK_W = 11.4; // bề dày vành mực (viền 2 + rãnh 7.4 + viền 2)
const CHANNEL_W = 7.4; // rãnh giấy bên trong vành
const ARC_W = 7; // cung tiến độ nằm gọn trong rãnh, chừa khe giấy mảnh

const round = (n) => Math.round(n * 100) / 100;

function polar(angle, radius = RING_R) {
  const rad = (angle * Math.PI) / 180;
  return [round(50 + radius * Math.cos(rad)), round(50 + radius * Math.sin(rad))];
}

function arcPath(radius, from, to) {
  const [x0, y0] = polar(from, radius);
  const [x1, y1] = polar(to, radius);
  return `M ${x0} ${y0} A ${radius} ${radius} 0 0 1 ${x1} ${y1}`;
}

function sparklePath(cx, cy, r) {
  return `M ${cx} ${round(cy - r)} Q ${cx} ${cy} ${round(cx + r)} ${cy} Q ${cx} ${cy} ${cx} ${round(cy + r)} Q ${cx} ${cy} ${round(cx - r)} ${cy} Q ${cx} ${cy} ${cx} ${round(cy - r)} Z`;
}

// 40 vạch chia độ: mỗi 2.5% một vạch nhỏ, 5% vạch vừa, 10% vạch đậm.
const TICKS = Array.from({ length: 40 }, (_, i) => {
  const pct = i * 2.5;
  const angle = -90 + pct * 3.6;
  const major = pct % 10 === 0;
  const half = !major && pct % 5 === 0;
  const [x1, y1] = polar(angle, major ? 43.2 : half ? 44.6 : 45.9);
  const [x2, y2] = polar(angle, 48.3);
  return {
    pct,
    x1,
    y1,
    x2,
    y2,
    width: major ? 2.1 : half ? 1.5 : 1.1,
    opacity: major ? 0.95 : half ? 0.58 : 0.34,
  };
});

// Bốn cung la bàn chéo quanh con số, chừa khoảng trống ở 3h và 9h cho "100%".
const COMPASS = [45, 135, 225, 315].map((a) => arcPath(25, a - 15, a + 15));

// Sparkle vàng đặt ở các góc trống khi đạt 100%.
const SPARKLES = [
  { d: sparklePath(10, 10, 5.8), w: 1.7 },
  { d: sparklePath(89.4, 89.1, 3.6), w: 1.45 },
  { d: sparklePath(10.8, 88.8, 2.8), w: 1.35 },
];

export default function MasteryRing({ value = 0, size = 52, label = 'Mastery' }) {
  const clamped = Math.max(0, Math.min(100, Number(value) || 0));
  const shown = Math.round(clamped);
  // Ngưỡng màu/trạng thái bám theo con số đã làm tròn để khớp với số hiển thị.
  const accent = shown >= 80 ? ACCENTS.high : shown >= 40 ? ACCENTS.mid : ACCENTS.low;
  const status = shown >= 80 ? 'Vững' : shown >= 40 ? 'Đang lên' : 'Mới bắt đầu';
  const dashOffset = 100 - clamped;
  const [headX, headY] = polar(-90 + clamped * 3.6);
  const complete = shown >= 100;
  const safe = shown >= 80;
  const numSize = complete ? 21 : 23;
  const pctSize = 14.5;

  return (
    <div className="flex items-center gap-2" title={`${label}: ${clamped}%`}>
      <svg
        width={size}
        height={size}
        viewBox="0 0 100 100"
        role="img"
        aria-label={`${label} ${clamped}%`}
        className="shrink-0 text-[#1e1d1b] dark:text-[#f3ecdb]"
      >
        {/* Vạch chia độ quanh vành */}
        <g fill="none" stroke="currentColor" strokeLinecap="round">
          {TICKS.map((t) => (
            <line
              key={t.pct}
              x1={t.x1}
              y1={t.y1}
              x2={t.x2}
              y2={t.y2}
              strokeWidth={t.width}
              strokeOpacity={t.opacity}
            />
          ))}
        </g>

        {/* Bóng đổ cứng lệch nhẹ xuống dưới - phải */}
        <circle
          cx="50"
          cy="50"
          r={RING_R}
          fill="none"
          strokeWidth={INK_W}
          transform="translate(1.7 2.05)"
          className="stroke-[#1e1d1b] dark:stroke-[#000]"
          strokeOpacity="0.9"
        />

        {/* Vành mực, đĩa giấy, rãnh giấy và đĩa màu nhạt bên trong */}
        <circle cx="50" cy="50" r={RING_R} fill="none" stroke="currentColor" strokeWidth={INK_W} />
        <circle cx="50" cy="50" r="29.8" className="fill-[#fffdf6] dark:fill-[#23201a]" />
        <circle
          cx="50"
          cy="50"
          r={RING_R}
          fill="none"
          strokeWidth={CHANNEL_W}
          className="stroke-[#fffdf6] dark:stroke-[#23201a]"
        />
        <circle cx="50" cy="50" r="27.6" fill={accent.hex} fillOpacity="0.15" />

        {/* Vòng chấm định hướng trong rãnh + cung la bàn quanh con số */}
        <circle
          cx="50"
          cy="50"
          r={RING_R}
          fill="none"
          stroke="currentColor"
          strokeWidth="1.3"
          strokeOpacity="0.24"
          strokeDasharray="2 3.8"
          strokeLinecap="round"
          transform="rotate(-90 50 50)"
        />
        <g
          fill="none"
          stroke="currentColor"
          strokeWidth="1.1"
          strokeLinecap="round"
          strokeOpacity="0.36"
        >
          {COMPASS.map((d) => (
            <path key={d} d={d} />
          ))}
        </g>
        <circle cx="50" cy="25" r="0.95" fill="currentColor" fillOpacity="0.4" />
        <circle cx="50" cy="75" r="0.95" fill="currentColor" fillOpacity="0.4" />

        {/* Cung tiến độ: nét dày, đầu bo tròn, chạy theo chiều kim đồng hồ từ 12h */}
        <circle
          cx="50"
          cy="50"
          r={RING_R}
          fill="none"
          stroke={accent.hex}
          strokeWidth={ARC_W}
          strokeLinecap="round"
          pathLength="100"
          strokeDasharray="100"
          strokeDashoffset={dashOffset}
          transform="rotate(-90 50 50)"
          className="transition-[stroke-dashoffset] duration-700 motion-reduce:transition-none"
        />

        {/* Vệt sáng mảnh chạy dọc mép ngoài của cung */}
        <circle
          cx="50"
          cy="50"
          r="37.3"
          fill="none"
          stroke="#fffdf6"
          strokeWidth="1.2"
          strokeOpacity="0.55"
          strokeLinecap="round"
          pathLength="100"
          strokeDasharray="100"
          strokeDashoffset={dashOffset}
          transform="rotate(-90 50 50)"
          className="transition-[stroke-dashoffset] duration-700 motion-reduce:transition-none"
        />

        {/* Kim tròn ở đầu cung */}
        <g
          transform={`translate(${headX} ${headY})`}
          className="transition-transform duration-700 motion-reduce:transition-none"
        >
          <circle r="4.8" fill={accent.hex} stroke={INK} strokeWidth="1.8" />
          <circle cx="-1.5" cy="-1.5" r="1.25" fill="#fffdf6" fillOpacity="0.72" />
        </g>

        {/* 100%: sparkle vàng ở các góc trống */}
        {complete && (
          <g fill={YELLOW} stroke={INK} strokeLinejoin="round" paintOrder="stroke">
            {SPARKLES.map((s) => (
              <path key={s.d} d={s.d} strokeWidth={s.w} />
            ))}
          </g>
        )}

        {/* ≥80%: badge check xanh lá ở góc trên phải */}
        {safe && (
          <g>
            <circle cx="86.2" cy="13.4" r="10" className="fill-[#fffdf6] dark:fill-[#23201a]" />
            <circle cx="86.2" cy="13.4" r="7.3" fill={GREEN} stroke={INK} strokeWidth="2" />
            <path
              d="M -2.75 0.15 L -0.7 2.2 L 3.15 -2"
              fill="none"
              stroke={INK}
              strokeWidth="2.1"
              strokeLinecap="round"
              strokeLinejoin="round"
              transform="translate(86.2 13.4)"
            />
          </g>
        )}

        {/* Con số % ở giữa: số đậm, dấu % nhỏ hơn một nhịp */}
        <text
          x="50"
          y="50"
          textAnchor="middle"
          dominantBaseline="central"
          fill="currentColor"
          fontSize={numSize}
          className="font-mono font-extrabold"
        >
          {shown}
          <tspan fontSize={pctSize} fillOpacity="0.78" dx="0.2" dy="-0.9">
            %
          </tspan>
        </text>
      </svg>

      <div className="min-w-0">
        <p className="font-mono text-[11px] font-bold uppercase leading-tight tracking-[0.12em] text-[#1e1d1b] dark:text-[#f3ecdb]">
          {label}
        </p>
        <p className="mt-0.5 flex items-center gap-1.5 text-[11px] font-semibold leading-tight text-[#1e1d1b]/70 dark:text-[#f3ecdb]/75">
          <span
            aria-hidden="true"
            className={`inline-block h-1.5 w-1.5 shrink-0 rounded-full border border-[#1e1d1b] dark:border-[#f3ecdb] ${accent.swatch}`}
          />
          {status}
        </p>
      </div>
    </div>
  );
}