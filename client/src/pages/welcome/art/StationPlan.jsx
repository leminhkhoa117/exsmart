import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CYAN, VOLT, CREAM } from './palette.js';

const MONO = "'Roboto Mono', ui-monospace, monospace";

const ROWS = [
  { label: 'SQUAT', value: '3×12', y: 53.4, leader: [68.0, 102.1] },
  { label: 'RDL', value: '3×8', y: 65.0, leader: [58.6, 106.5] },
  { label: 'ROW', value: '3×10', y: 76.6, leader: [58.6, 102.1] },
  { label: 'CORE', value: 'RIR 2', y: 88.2, leader: [63.2, 97.7] },
];

function tickPath(y) {
  return `M30.6 ${(y + 0.15).toFixed(2)} l1.9 1.8 3.2 -4.2`;
}

function sparkle(r) {
  const c = +(r * 0.16).toFixed(2);
  return `M0 ${-r} Q${c} ${-c} ${r} 0 Q${c} ${c} 0 ${r} Q${-c} ${c} ${-r} 0 Q${-c} ${-c} 0 ${-r} Z`;
}

export default function StationPlan() {
  const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };
  const notePath = 'M3 0 H32 Q35 0 35 3 V17.5 L29 24 H3 Q0 24 0 21 V3 Q0 0 3 0 Z';

  return (
    <svg viewBox="0 0 240 120" className="h-full w-full" fill="none" aria-hidden="true">
      {/* nền blob xanh lá + chấm halftone góc trái */}
      <ellipse cx="110" cy="64" rx="96" ry="44" fill={GRN} opacity="0.36" />
      <g fill={INK}>
        <circle cx="6.7" cy="7.8" r="1.3" opacity="0.5" />
        <circle cx="10.9" cy="7.8" r="1" opacity="0.36" />
        <circle cx="15.1" cy="7.8" r="0.8" opacity="0.24" />
        <circle cx="6.7" cy="12" r="1" opacity="0.36" />
        <circle cx="10.9" cy="12" r="1.25" opacity="0.5" />
        <circle cx="6.7" cy="16.2" r="0.8" opacity="0.24" />
      </g>
      {/* bóng đổ phẳng dưới bảng kẹp */}
      <ellipse cx="82" cy="110.9" rx="58" ry="4.2" fill={INK} opacity="0.14" />

      {/* ===== BẢNG KẸP ===== */}
      <g transform="rotate(-3 80 60)">
        <rect x="20.6" y="13.4" width="126" height="98" rx="10" fill={INK} />
        <rect x="18" y="11" width="126" height="98" rx="10" fill={YEL} {...frame} />
        <rect x="22.5" y="15.5" width="117" height="89" rx="6.8" stroke={INK} strokeWidth="1.4" opacity="0.2" />

        {/* tab chỉ mục tím nhô khỏi mép bảng */}
        <path d="M136 52.6 H144.6 Q147.6 52.6 147.6 55.6 V64.6 Q147.6 67.6 144.6 67.6 H136 Z" fill={PUR} stroke={INK} strokeWidth="2" strokeLinejoin="round" />
        <circle cx="142.6" cy="60.1" r="1.25" fill={INK} opacity="0.8" />

        {/* lớp giấy phía sau, hơi lệch */}
        <g transform="rotate(1.3 82 64)">
          <rect x="26.5" y="22.5" width="112" height="80.5" rx="3" fill={CREAM} stroke={INK} strokeWidth="2.2" />
          <path d="M134.4 37 H137.4 M134.4 73.5 H137.4" stroke={INK} strokeWidth="1.2" strokeLinecap="round" opacity="0.28" />
        </g>

        {/* tờ giấy chính + góc gấp */}
        <path d="M25.5 26 H127.5 Q130.5 26 130.5 29 V93 L122 101.5 H25.5 Q22.5 101.5 22.5 98.5 V29 Q22.5 26 25.5 26 Z" fill={CREAM} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
        <path d="M122 101.5 V93.8 Q122 93 122.8 93 H130.5 Z" fill={YEL} stroke={INK} strokeWidth="2" strokeLinejoin="round" />

        {/* tiêu đề + nhãn PLAN */}
        <rect x="26.8" y="36.2" width="38.6" height="5.6" rx="1.6" fill={YEL} />
        <text x="29.2" y="41.3" fontFamily={MONO} fontSize="9.6" fontWeight="700" letterSpacing="-0.25" fill={INK}>TUẦN 4</text>
        <rect x="96.2" y="33" width="28.4" height="10.2" rx="5.1" fill={RED} stroke={INK} strokeWidth="1.9" />
        <text x="110.4" y="39.85" textAnchor="middle" fontFamily={MONO} fontSize="6.6" fontWeight="700" letterSpacing="0.3" fill={INK}>PLAN</text>
        <path d="M29.2 46.6 H123.4" stroke={INK} strokeWidth="1.3" strokeLinecap="round" strokeDasharray="0.5 3.2" opacity="0.45" />

        {/* checklist 4 dòng */}
        {ROWS.map((row, i) => (
          <g key={row.label} className="station-row" style={{ '--row': i }}>
            <rect x="29.4" y={row.y - 3.6} width="7.2" height="7.2" rx="1.8" fill={INK} />
            <path
              d={tickPath(row.y)}
              stroke={GRN}
              strokeWidth="2.3"
              strokeLinecap="round"
              strokeLinejoin="round"
              className="idle-loop gym-tick"
              style={{ animationDelay: `${i * 0.5}s`, animationFillMode: 'both' }}
            />
            <text x="41.2" y={row.y + 2.45} fontFamily={MONO} fontSize="7.7" fontWeight="700" fill={INK}>{row.label}</text>
            <path d={`M${row.leader[0]} ${row.y + 0.4} H${row.leader[1]}`} stroke={INK} strokeWidth="1.3" strokeLinecap="round" strokeDasharray="0.4 2.8" opacity="0.34" />
            <text x="123.6" y={row.y + 2.45} textAnchor="end" fontFamily={MONO} fontSize="7.4" fontWeight="700" fill={INK}>{row.value}</text>
          </g>
        ))}

        {/* kẹp kim loại: quai treo có lỗ, thân kẹp 2 lớp, đinh tán, highlight */}
        <rect x="68.6" y="6.7" width="24.8" height="12.6" rx="4.8" fill={BLU} stroke={INK} strokeWidth="2.4" />
        <circle cx="81" cy="10.45" r="2.05" fill={INK} />
        <path d="M80 10 A1.35 1.35 0 0 1 81.35 9.35" stroke={CREAM} strokeWidth="0.85" strokeLinecap="round" opacity="0.85" />
        <rect x="59.3" y="16.2" width="46.3" height="14.8" rx="5.2" fill={INK} />
        <rect x="57.8" y="14.2" width="46.4" height="14.6" rx="5.2" fill={BLU} stroke={INK} strokeWidth="2.6" />
        <path d="M62.4 17.7 Q63.4 16.8 65.4 16.8 H85.2" stroke={CREAM} strokeWidth="1.5" strokeLinecap="round" opacity="0.92" />
        <path d="M85.2 16.8 H94.8 Q96.6 17 97 18.9" stroke={CREAM} strokeWidth="1.5" strokeLinecap="round" opacity="0.92" />
        <path d="M62.4 26.2 H99.4" stroke={CYAN} strokeWidth="1.5" strokeLinecap="round" opacity="0.85" />
        {[64.6, 97.4].map((cx) => (
          <g key={cx}>
            <circle cx={cx} cy="22" r="2.15" fill={YEL} stroke={INK} strokeWidth="1.6" />
            <circle cx={cx - 0.6} cy="21.4" r="0.55" fill={CREAM} />
          </g>
        ))}
      </g>

      {/* ===== STICKY NOTE GÓC PHẢI ===== */}
      <g transform="translate(131 11.5) rotate(5)">
        <path d={notePath} transform="translate(1.6 1.7)" fill={INK} opacity="0.9" />
        <path d={notePath} fill={BLU} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
        <path d="M29 24 V18.4 Q29 17.5 29.9 17.5 H35 Z" fill={CREAM} stroke={INK} strokeWidth="1.9" strokeLinejoin="round" />
        <text x="17.2" y="13.7" textAnchor="middle" fontFamily={MONO} fontSize="6.8" fontWeight="700" letterSpacing="-0.1" fill={INK}>T2 · T5</text>
        <path d="M6.4 17.4 Q15.8 18.8 27.4 17.2" stroke={INK} strokeWidth="1.35" strokeLinecap="round" opacity="0.45" />
      </g>

      {/* ===== DOTTED ARC + ĐỒNG HỒ + SPARKLE ===== */}
      <path d="M167.8 12.6 C180 5.4 193.6 7.2 200.4 16.6" stroke={INK} strokeWidth="2" strokeLinecap="round" strokeDasharray="0.2 4.4" className="doodle-dash" />
      <path d="M199.2 17.8 L203.8 19.3 L202.6 14.7" stroke={INK} strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />

      <g transform="translate(198.5 40.8) rotate(5)">
        <rect x="-3.6" y="-16.8" width="7.2" height="5.6" rx="1.8" fill={RED} stroke={INK} strokeWidth="2.2" />
        <circle cx="0" cy="0" r="12.2" fill={BLU} stroke={INK} strokeWidth="2.6" />
        <path d="M-9.8 -7.4 A12.3 12.3 0 0 1 -3.2 -11.8" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" opacity="0.9" />
        <circle cx="0" cy="0" r="8.7" fill={CREAM} stroke={INK} strokeWidth="1.9" />
        <path d="M0 -6.9 V-5.4 M6.9 0 H5.4 M0 6.9 V5.4 M-6.9 0 H-5.4" stroke={INK} strokeWidth="1.25" strokeLinecap="round" opacity="0.55" />
        <path d="M0 0 L-0.6 -6" stroke={INK} strokeWidth="1.9" strokeLinecap="round" />
        <path d="M0 0 L4.2 -3.2" stroke={INK} strokeWidth="2.3" strokeLinecap="round" />
        <path className="station-hand" d="M0.8 0.7 L5 3.4" stroke={RED} strokeWidth="1.6" strokeLinecap="round" />
        <circle cx="0" cy="0" r="1.5" fill={INK} />
      </g>

      <g transform="translate(222 23) rotate(8)">
        <path d={sparkle(8)} fill={PUR} stroke={INK} strokeWidth="2" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.3s', animationFillMode: 'both' }} />
      </g>
      <g transform="translate(176.2 33.2) rotate(-10)">
        <path d={sparkle(4.6)} fill={VOLT} stroke={INK} strokeWidth="1.7" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '1.1s', animationFillMode: 'both' }} />
      </g>
      <g transform="translate(226 53) rotate(12)">
        <path d={sparkle(3.5)} fill={RED} stroke={INK} strokeWidth="1.5" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '1.8s', animationFillMode: 'both' }} />
      </g>

      {/* ===== TẠ ĐƠN 2 LỚP ĐĨA ===== */}
      <g transform="translate(184.4 88) rotate(-5) scale(0.955)">
        <ellipse cx="0" cy="16.5" rx="41" ry="4.3" fill={INK} opacity="0.16" />

        {/* tay cầm + khấc */}
        <rect x="-19" y="-3.8" width="38" height="7.6" rx="3.4" fill={CREAM} stroke={INK} strokeWidth="2.6" />
        <path d="M-12 -2.2 V2.2 M-8 -2.2 V2.2 M-4 -2.2 V2.2 M0 -2.2 V2.2 M4 -2.2 V2.2 M8 -2.2 V2.2 M12 -2.2 V2.2" stroke={INK} strokeWidth="1.25" strokeLinecap="round" opacity="0.6" />

        {/* đĩa ngoài đỏ */}
        <circle cx="-37.4" cy="0" r="14" fill={RED} stroke={INK} strokeWidth="2.8" />
        <circle cx="37.4" cy="0" r="14" fill={RED} stroke={INK} strokeWidth="2.8" />
        <path d="M-48.0 -4.9 A11.7 11.7 0 0 1 -40.4 -11.3" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" opacity="0.9" />
        <path d="M48.0 -4.9 A11.7 11.7 0 0 0 40.4 -11.3" stroke={CREAM} strokeWidth="1.7" strokeLinecap="round" opacity="0.9" />

        {/* đĩa trong cam */}
        <circle cx="-28.2" cy="0" r="11" fill={ORANGE} stroke={INK} strokeWidth="2.5" />
        <circle cx="28.2" cy="0" r="11" fill={ORANGE} stroke={INK} strokeWidth="2.5" />
        <path d="M-35.3 -3.3 A7.8 7.8 0 0 1 -30.2 -7.5" stroke={CREAM} strokeWidth="1.6" strokeLinecap="round" opacity="0.9" />
        <path d="M35.3 -3.3 A7.8 7.8 0 0 0 30.2 -7.5" stroke={CREAM} strokeWidth="1.6" strokeLinecap="round" opacity="0.9" />
        <text x="-28.6" y="2.55" textAnchor="middle" fontFamily={MONO} fontSize="7.4" fontWeight="700" letterSpacing="-0.25" fill={INK}>5 KG</text>
        <text x="28.6" y="2.55" textAnchor="middle" fontFamily={MONO} fontSize="7.4" fontWeight="700" letterSpacing="-0.25" fill={INK}>5 KG</text>

        {/* collar vàng + highlight */}
        <rect x="-18.6" y="-6.4" width="4.4" height="12.8" rx="1.7" fill={YEL} stroke={INK} strokeWidth="2" />
        <rect x="14.2" y="-6.4" width="4.4" height="12.8" rx="1.7" fill={YEL} stroke={INK} strokeWidth="2" />
        <path d="M-16.4 -3.2 V-0.7 M16.4 -3.2 V-0.7" stroke={CREAM} strokeWidth="1.2" strokeLinecap="round" opacity="0.9" />
      </g>
    </svg>
  );
}
