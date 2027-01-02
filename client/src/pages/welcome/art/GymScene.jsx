import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CYAN, CREAM } from './palette.js';

const MONO = "'Roboto Mono', ui-monospace, SFMono-Regular, monospace";

/* Vạch chia mặt số cân: 17 vạch từ 150° (dưới trái) vòng qua đỉnh tới 30° (dưới phải). */
const DIAL_CX = 646;
const DIAL_CY = 286;
const DIAL_TICKS = Array.from({ length: 17 }, (_, i) => {
  const angle = ((150 + i * 15) * Math.PI) / 180;
  const major = i % 2 === 0;
  const r1 = major ? 23.2 : 25.6;
  const r2 = 28.5;
  return {
    x1: (DIAL_CX + Math.cos(angle) * r1).toFixed(2),
    y1: (DIAL_CY + Math.sin(angle) * r1).toFixed(2),
    x2: (DIAL_CX + Math.cos(angle) * r2).toFixed(2),
    y2: (DIAL_CY + Math.sin(angle) * r2).toFixed(2),
    major,
  };
});

/* Bàn phím máy tính: 4 cột × 5 hàng, hàng cuối có phím 0 dài. */
const CALC_ROWS = [257.5, 276, 294.5, 313, 331.5];
const CALC_COLS = [375.5, 390, 404.5, 419];
const CALC_KEYS = [
  { x: CALC_COLS[0], y: CALC_ROWS[0], fill: RED, label: 'C', text: CREAM, size: 8.4, dy: 2.9 },
  { x: CALC_COLS[1], y: CALC_ROWS[0], fill: CREAM, label: '±', size: 8.6, dy: 2.9 },
  { x: CALC_COLS[2], y: CALC_ROWS[0], fill: CREAM, label: '%', size: 8.0, dy: 2.8 },
  { x: CALC_COLS[3], y: CALC_ROWS[0], fill: YEL, label: '÷', size: 9.2, dy: 3.2 },
  { x: CALC_COLS[0], y: CALC_ROWS[1], fill: CREAM, label: '7' },
  { x: CALC_COLS[1], y: CALC_ROWS[1], fill: CREAM, label: '8' },
  { x: CALC_COLS[2], y: CALC_ROWS[1], fill: CREAM, label: '9' },
  { x: CALC_COLS[3], y: CALC_ROWS[1], fill: YEL, label: '×', size: 9.4, dy: 3.1 },
  { x: CALC_COLS[0], y: CALC_ROWS[2], fill: CREAM, label: '4' },
  { x: CALC_COLS[1], y: CALC_ROWS[2], fill: CREAM, label: '5' },
  { x: CALC_COLS[2], y: CALC_ROWS[2], fill: CREAM, label: '6' },
  { x: CALC_COLS[3], y: CALC_ROWS[2], fill: YEL, label: '−', size: 9.6, dy: 3.2 },
  { x: CALC_COLS[0], y: CALC_ROWS[3], fill: CREAM, label: '1' },
  { x: CALC_COLS[1], y: CALC_ROWS[3], fill: CREAM, label: '2' },
  { x: CALC_COLS[2], y: CALC_ROWS[3], fill: CREAM, label: '3' },
  { x: CALC_COLS[3], y: CALC_ROWS[3], fill: YEL, label: '+', size: 9.4, dy: 3.1 },
  { x: CALC_COLS[2], y: CALC_ROWS[4], fill: CREAM, label: '.', size: 9.0, dy: 3.2 },
  { x: CALC_COLS[3], y: CALC_ROWS[4], fill: GRN, label: '=', size: 9.2, dy: 3.1 },
];

/* Checklist giáo án: 4 dòng, mỗi dòng 1 ô vuông + 2 nét chữ. */
const PLAN_ROWS = [
  { c: 54, end: 79, sub: 61 },
  { c: 73, end: 72, sub: 58 },
  { c: 92, end: 78, sub: 63, highlight: true },
  { c: 111, end: 70, sub: 55 },
];

export default function GymScene({ pathRef, progressPathRef, pinRef }) {
  return (
    <svg viewBox="0 140 960 330" preserveAspectRatio="xMidYMid meet" aria-hidden="true" focusable="false" className="absolute inset-0 h-full w-full">
      {/* ===== 4 blob mau sau vat (nét tay, phẳng) ===== */}
      <path d="M77 250 C75 201 110 164 164 160 C216 156 257 185 269 233 C281 279 252 326 198 339 C145 351 95 327 81 285 C77 272 76 260 77 250 Z" fill={YEL} opacity="0.52" />
      <path d="M351 254 C350 205 386 171 438 168 C490 165 535 191 544 239 C553 287 522 334 470 340 C417 346 366 321 354 277 C352 269 350 262 351 254 Z" fill={PUR} opacity="0.4" />
      <path d="M567 254 C564 203 604 169 657 168 C707 166 748 191 757 238 C766 285 733 332 682 340 C631 348 582 323 569 276 C567 268 566 261 567 254 Z" fill={BLU} opacity="0.38" />
      <path d="M768 251 C766 202 802 168 854 166 C904 163 946 190 954 238 C963 286 932 332 881 341 C831 349 787 323 772 278 C769 269 767 260 768 251 Z" fill={GRN} opacity="0.46" />

      {/* Chấm halftone + dấu cộng nhỏ giữa các trạm */}
      <g fill={INK} opacity="0.24">
        <circle cx="55" cy="333" r="2" />
        <circle cx="63" cy="340" r="1.6" />
        <circle cx="56" cy="347" r="1.3" />
        <circle cx="322" cy="314" r="2" />
        <circle cx="330" cy="321" r="1.5" />
        <circle cx="323" cy="328" r="1.2" />
        <circle cx="757" cy="351" r="1.8" />
        <circle cx="763" cy="357" r="1.4" />
      </g>
      <path d="M313 203 V213 M308 208 H318" stroke={INK} strokeWidth="2.2" strokeLinecap="round" opacity="0.35" />

      {/* ===== Trạm 1: Đọc — sách mở dày + kính lúp + ghi chú ===== */}
      <g>
        <path d="M65 253 C59 205 98 172 151 169 C174 168 195 172 213 181" fill="none" stroke={INK} strokeWidth="2.2" strokeLinecap="round" strokeDasharray="1 8" opacity="0.32" />

        {/* Ghi chú nhỏ có ghim giấy, góc gấp */}
        <g transform="rotate(-8 101 219)">
          <g className="doodle-float" style={{ animationDelay: '-0.6s' }}>
            <rect x="80" y="197" width="49" height="45" rx="4" fill={INK} opacity="0.14" />
            <path d="M76 195 H123 V231 L112 243 H76 Z" fill={CREAM} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
            <path d="M112 243 V231 H123 Z" fill={YEL} stroke={INK} strokeWidth="2.1" strokeLinejoin="round" />
            <rect x="82" y="204" width="30" height="6.5" rx="2" fill={YEL} opacity="0.85" />
            <path d="M84 207.2 H109" stroke={INK} strokeWidth="2.2" strokeLinecap="round" />
            <path d="M84 217.5 H114 M84 225.5 H104 M84 233.5 H112" stroke={INK} strokeWidth="1.8" strokeLinecap="round" opacity="0.55" />
            <path d="M91 197 V190.5 C91 185 98 185 98 190.5 V202 C98 206 94 206 94 202 V192" fill="none" stroke={INK} strokeWidth="2" strokeLinecap="round" />
          </g>
        </g>

        {/* Sách mở: bìa cứng, gáy, chồng giấy, ribbon đỏ, góc gấp */}
        <g className="doodle-bob" style={{ animationDelay: '-0.4s' }}>
          <path d="M82 267 C100 259 131 260 154 268 C177 259 211 258 233 265 L236 345 C214 339 178 341 156 351 C132 342 101 341 81 349 Z" fill={INK} opacity="0.14" />
          <path d="M79 262 C97 251 131 252 153 261 C175 252 211 251 231 260 L233 344 C211 337 177 339 155 349 C131 340 100 339 79 347 Z" fill={PUR} stroke={INK} strokeWidth="3.2" strokeLinejoin="round" />
          <path d="M86 264 C104 256 132 257 152 266 C172 257 200 256 220 263 L221 339 C200 332 174 333 152 342 C130 334 106 333 86 341 Z" fill={CREAM} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
          <path d="M86 260 C104 252 132 253 152 262 L152 337 C132 329 106 329 86 337 Z" fill={CREAM} stroke={INK} strokeWidth="3" strokeLinejoin="round" />
          <path d="M152 262 C172 253 200 252 221 259 L221 318 L208 334 C188 329 169 329 152 337 Z" fill={CREAM} stroke={INK} strokeWidth="3" strokeLinejoin="round" />
          <path d="M221 318 L208 334 L203.5 321.5 Z" fill={YEL} stroke={INK} strokeWidth="2.1" strokeLinejoin="round" />
          <path d="M91 341 C110 335 132 335 147 341 M158 340 C176 334 198 334 215 340" fill="none" stroke={INK} strokeWidth="1.6" strokeLinecap="round" opacity="0.45" />
          <path d="M152 263 V335" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />
          <path d="M146 267 C144 286 144 312 147 332 M158 267 C156 287 156 312 159 331" fill="none" stroke={INK} strokeWidth="3" strokeLinecap="round" opacity="0.1" />

          {/* Nội dung trang trái: heading có highlight vàng + các dòng thân bài */}
          <circle cx="97" cy="270" r="2" fill={RED} />
          <path d="M103 270 H122" stroke={INK} strokeWidth="2.2" strokeLinecap="round" opacity="0.65" />
          <path d="M95 280 L139 278.5 L140 288 L95 289.5 Z" fill={YEL} opacity="0.9" />
          <path d="M99 285.5 H132 M99 293 H118" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />
          <path d="M96 303 H140 M96 312 H142 M96 321 H135 M96 330 H121" stroke={INK} strokeWidth="1.8" strokeLinecap="round" opacity="0.5" />

          {/* Nội dung trang phải (nhìn xuyên qua kính lúp) */}
          <rect x="174" y="266" width="33" height="8" rx="2" fill={BLU} opacity="0.55" />
          <path d="M177 270.5 H203 M177 278.5 H194" stroke={INK} strokeWidth="2.4" strokeLinecap="round" />
          <path d="M177 288 H214 M177 297 H211 M177 306 H214 M177 315 H204 M177 324 H199" stroke={INK} strokeWidth="1.8" strokeLinecap="round" opacity="0.5" />

          {/* Ribbon đỏ đánh dấu */}
          <path d="M154 262 C159 284 157 315 162 350 L167 339 L172 349 C168 315 167 286 162 263 Z" fill={RED} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
          <path d="M158 274 C160 290 160 308 162 324" fill="none" stroke={CREAM} strokeWidth="1.4" strokeLinecap="round" opacity="0.55" />
        </g>

        {/* Kính lúp: vành dày, ánh kính, tay cầm tím có khớp vàng */}
        <g className="doodle-wiggle">
          <path d="M226 301 L264 339" stroke={INK} strokeWidth="12" strokeLinecap="round" />
          <path d="M226 301 L264 339" stroke={PUR} strokeWidth="6.6" strokeLinecap="round" />
          <path d="M222 297 L233 308" stroke={INK} strokeWidth="12" strokeLinecap="round" />
          <path d="M222 297 L233 308" stroke={YEL} strokeWidth="6.6" strokeLinecap="round" />
          <path d="M237 309 L258 331" stroke={CREAM} strokeWidth="1.6" strokeLinecap="round" opacity="0.65" />
          <circle cx="203" cy="278" r="28" fill={BLU} opacity="0.36" />
          <circle cx="203" cy="278" r="28" fill="none" stroke={INK} strokeWidth="3.4" />
          <circle cx="203" cy="278" r="23" fill="none" stroke={CREAM} strokeWidth="2.2" opacity="0.8" />
          <path d="M183 275 C184 265 191 257 201 254.5" fill="none" stroke={CREAM} strokeWidth="3.4" strokeLinecap="round" />
          <circle cx="214" cy="264" r="2.2" fill={CREAM} opacity="0.85" />
        </g>

        {/* Bút chì xanh nằm trước gáy sách */}
        <g transform="translate(94 350) rotate(9)">
          <g className="doodle-float" style={{ animationDelay: '-1.1s' }}>
            <rect x="-25" y="-4.2" width="9" height="8.4" rx="2.2" fill={RED} stroke={INK} strokeWidth="2.2" />
            <rect x="-17" y="-4.2" width="35" height="8.4" rx="1.2" fill={BLU} stroke={INK} strokeWidth="2.2" />
            <path d="M18 -4.2 L29 0 L18 4.2 Z" fill={YEL} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
            <path d="M29 0 L24.6 -1.8 L24.6 1.8 Z" fill={INK} />
            <path d="M-13 -1.5 H13" stroke={CREAM} strokeWidth="1.4" strokeLinecap="round" opacity="0.65" />
            <path d="M-17 -4.2 V4.2" stroke={INK} strokeWidth="2.2" />
          </g>
        </g>

        {/* Sparkles */}
        <g className="doodle-pop" style={{ animationDelay: '0.3s' }}>
          <path d="M262 191 l2.8 7.2 7.2 2.8 -7.2 2.8 -2.8 7.2 -2.8 -7.2 -7.2 -2.8 7.2 -2.8 z" fill={CREAM} stroke={INK} strokeWidth="2.1" strokeLinejoin="round" />
          <circle cx="262" cy="201" r="1.6" fill={ORANGE} />
        </g>
        <path d="M283 216 l1.8 5.2 5.2 1.8 -5.2 1.8 -1.8 5.2 -1.8 -5.2 -5.2 -1.8 5.2 -1.8 z" fill={PUR} stroke={INK} strokeWidth="1.6" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '0.9s' }} />
      </g>

      {/* ===== Trạm 2: Tính — máy tính bỏ túi + thẻ biểu đồ ===== */}
      <g>
        <path d="M355 249 C347 214 373 184 419 179 C432 178 444 181 453 187" fill="none" stroke={INK} strokeWidth="2.2" strokeLinecap="round" strokeDasharray="1 8" opacity="0.3" />
        <path d="M446 198 V206 M442 202 H450" stroke={ORANGE} strokeWidth="2.4" strokeLinecap="round" opacity="0.85" />

        {/* Máy tính bỏ túi */}
        <g transform="rotate(-4 397 280)">
          <g className="doodle-float" style={{ animationDelay: '-1s' }}>
            <rect x="364" y="211" width="74" height="146" rx="12" fill={INK} opacity="0.15" />
            <rect x="360" y="207" width="74" height="146" rx="12" fill={CREAM} stroke={INK} strokeWidth="3.2" />
            <rect x="368" y="215" width="58" height="28" rx="5" fill={CYAN} opacity="0.28" stroke={INK} strokeWidth="2.2" />
            <path d="M372 221 H381" stroke={CREAM} strokeWidth="2.2" strokeLinecap="round" opacity="0.95" />
            <circle cx="420" cy="220" r="1.5" fill={RED} />
            <text x="397" y="235.5" textAnchor="middle" fontSize="12.5" fontWeight="900" fill={INK} style={{ fontFamily: MONO }}>1RM</text>
            {CALC_KEYS.map((key) => (
              <g key={key.label}>
                <circle cx={key.x} cy={key.y} r="5.9" fill={key.fill} stroke={INK} strokeWidth="2" />
                <text x={key.x} y={key.y + (key.dy ?? 2.75)} textAnchor="middle" fontSize={key.size ?? 7.8} fontWeight="800" fill={key.text ?? INK} style={{ fontFamily: MONO }}>{key.label}</text>
              </g>
            ))}
            <rect x="367.1" y="325.6" width="31.3" height="11.8" rx="5.9" fill={CREAM} stroke={INK} strokeWidth="2" />
            <text x="382.75" y="334.3" textAnchor="middle" fontSize="7.8" fontWeight="800" fill={INK} style={{ fontFamily: MONO }}>0</text>
            <path d="M386 345.5 H408" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.3" />
          </g>
        </g>

        {/* Thẻ biểu đồ TDEE: trục, lưới mờ, 3 cột màu, đường xu hướng mũi tên */}
        <g transform="translate(453 222) rotate(3 47 58)">
          <g className="doodle-float" style={{ animationDelay: '-1.8s' }}>
            <rect x="4" y="4" width="94" height="116" rx="10" fill={INK} opacity="0.14" />
            <rect x="0" y="0" width="94" height="116" rx="10" fill={CREAM} stroke={INK} strokeWidth="3" />
            <text x="11" y="15.5" fontSize="10.2" fontWeight="900" fill={INK} style={{ fontFamily: MONO, letterSpacing: '0.02em' }}>TDEE</text>
            <circle cx="70" cy="11.5" r="2" fill={RED} />
            <circle cx="76.5" cy="11.5" r="2" fill={YEL} />
            <circle cx="83" cy="11.5" r="2" fill={BLU} />

            <path d="M15 46 H83 M15 63 H83 M15 80 H83" fill="none" stroke={INK} strokeWidth="1.2" opacity="0.14" />
            <path d="M38 31 V97 M62 31 V97" fill="none" stroke={INK} strokeWidth="1.2" opacity="0.1" />
            <path d="M14 29 V97 H84" fill="none" stroke={INK} strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" />

            <rect x="23" y="76" width="13" height="21" rx="2.5" fill={RED} stroke={INK} strokeWidth="2.2" />
            <rect x="44" y="62" width="13" height="35" rx="2.5" fill={YEL} stroke={INK} strokeWidth="2.2" />
            <rect x="65" y="47" width="13" height="50" rx="2.5" fill={BLU} stroke={INK} strokeWidth="2.2" />
            <path d="M27 81 V92 M48 67 V92 M69 52 V92" fill="none" stroke={CREAM} strokeWidth="2" strokeLinecap="round" opacity="0.55" />

            <path d="M25 67 C38 61 49 53 60 54 C68 54.5 75 43 81.5 33" fill="none" stroke={ORANGE} strokeWidth="2.8" strokeLinecap="round" />
            <path d="M74 34.5 L81.5 32.5 L81.5 40.5" fill="none" stroke={ORANGE} strokeWidth="2.8" strokeLinecap="round" strokeLinejoin="round" />
            <circle cx="25" cy="67" r="2.5" fill={ORANGE} stroke={INK} strokeWidth="1.4" />
          </g>
        </g>

        {/* Bút chì vàng nằm dưới thẻ biểu đồ */}
        <g transform="translate(522 352) rotate(-11)">
          <g className="doodle-float" style={{ animationDelay: '-1.3s' }}>
            <rect x="-27" y="-4.2" width="9" height="8.4" rx="2.2" fill={RED} stroke={INK} strokeWidth="2.2" />
            <rect x="-19" y="-4.2" width="36" height="8.4" rx="1.5" fill={YEL} stroke={INK} strokeWidth="2.2" />
            <path d="M17 -4.2 L29 0 L17 4.2 Z" fill={ORANGE} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
            <path d="M29 0 L24.4 -1.8 L24.4 1.8 Z" fill={INK} />
            <path d="M-13 -1.5 H12" stroke={CREAM} strokeWidth="1.4" strokeLinecap="round" opacity="0.7" />
            <path d="M-19 -4.2 V4.2" stroke={INK} strokeWidth="2.2" />
          </g>
        </g>
      </g>

      {/* ===== Trạm 3: Đo — cân sức khỏe + tim đập + ECG + thước dây ===== */}
      <g>
        {/* Đường ECG chạy phía sau cân và tim, ló ra ở khoảng hở và đuôi bên phải */}
        <path d="M570 241 H583 L589 233 L596 250 L603 226 L610 241 H757" fill="none" stroke={INK} strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" opacity="0.9" />
        <circle cx="757" cy="241" r="2" fill={RED} />

        {/* Giọt nước nhỏ + bong bóng trên đỉnh trái */}
        <g className="doodle-float" style={{ animationDelay: '-1.5s' }}>
          <path d="M589 187 C583 196 581 199 581 201 C581 206 584.5 209 589 209 C593.5 209 597 206 597 201 C597 199 595 196 589 187 Z" fill={CYAN} stroke={INK} strokeWidth="2.4" strokeLinejoin="round" />
          <path d="M585 201 C585.5 203.5 587 205 589 205" fill="none" stroke={CREAM} strokeWidth="2" strokeLinecap="round" opacity="0.9" />
        </g>
        <circle cx="602" cy="191" r="3" fill={CREAM} stroke={INK} strokeWidth="2" />
        <circle cx="608" cy="183" r="1.9" fill={BLU} stroke={INK} strokeWidth="1.6" />

        {/* Cân sức khỏe */}
        <g className="doodle-bob" style={{ animationDelay: '-1.6s' }}>
          <path d="M605 307 C605 261 621 230 648 230 C677 230 695 261 695 307 L697 343 C697 353 681 359 648 359 C615 359 600 353 600 343 Z" fill={INK} opacity="0.13" />
          <path d="M601 303 C601 257 617 226 646 226 C675 226 693 257 693 303 L694 339 C694 349 679 355 646 355 C613 355 598 349 598 339 Z" fill={CREAM} stroke={INK} strokeWidth="3.2" strokeLinejoin="round" />
          <path d="M608 293 C609 268 620 244 638 235" fill="none" stroke={BLU} strokeWidth="3" strokeLinecap="round" opacity="0.65" />
          <path d="M646 250 L640 240 H652 Z" fill={YEL} stroke={INK} strokeWidth="2" strokeLinejoin="round" />

          {/* Mặt số */}
          <circle cx={DIAL_CX} cy={DIAL_CY} r="33" fill={CREAM} stroke={INK} strokeWidth="3" />
          <circle cx={DIAL_CX} cy={DIAL_CY} r="29.8" fill={BLU} opacity="0.24" />
          {DIAL_TICKS.map((tick, index) => (
            <line key={index} x1={tick.x1} y1={tick.y1} x2={tick.x2} y2={tick.y2} stroke={INK} strokeWidth={tick.major ? 2 : 1.5} strokeLinecap="round" opacity={tick.major ? 0.85 : 0.5} />
          ))}
          <text x={DIAL_CX} y="312.5" textAnchor="middle" fontSize="8.5" fontWeight="800" fill={INK} style={{ fontFamily: MONO }}>kg</text>
          <path d="M646 286 L660 265" stroke={RED} strokeWidth="3.8" strokeLinecap="round" className="idle-loop gym-needle" style={{ transformBox: 'view-box', transformOrigin: '646px 286px' }} />
          <circle cx="646" cy="286" r="5" fill={INK} />
          <circle cx="646" cy="286" r="1.8" fill={YEL} />
          <path d="M627.5 277 A20.5 20.5 0 0 1 640.5 265.8" fill="none" stroke={CREAM} strokeWidth="3" strokeLinecap="round" opacity="0.95" />
          <path d="M663.5 299.5 A20 20 0 0 0 666 293.5" fill="none" stroke={CREAM} strokeWidth="2" strokeLinecap="round" opacity="0.6" />

          {/* Bàn đạp chân */}
          <rect x="611" y="336" width="70" height="14" rx="7" fill={BLU} opacity="0.45" stroke={INK} strokeWidth="2.4" />
          <path d="M622 340.5 C636 343.5 656 343.5 670 340.5 M625 345.5 C638 348 654 348 667 345.5" fill="none" stroke={INK} strokeWidth="1.6" strokeLinecap="round" opacity="0.35" />
        </g>

        {/* Trái tim đỏ: highlight + nhịp tim bên trong */}
        <g transform="rotate(5 720 243)">
          <g className="idle-loop gym-heart">
            <path d="M720 267 C704 254 692 243 692 231 C692 220 700 213 710 213 C716 213 720 217 720 222 C720 217 724 213 730 213 C740 213 748 220 748 231 C748 243 736 254 720 267 Z" fill={RED} stroke={INK} strokeWidth="3.2" strokeLinejoin="round" />
            <path d="M701.5 230 C702.5 223.5 707.5 219.5 713.5 219" fill="none" stroke={CREAM} strokeWidth="3" strokeLinecap="round" opacity="0.9" />
            <path d="M704 244 H712.5 L717.5 235 L724 253.5 L729 241.5 L733 245.5 H738" fill="none" stroke={CREAM} strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" />
          </g>
        </g>

        {/* Thước dây mềm quấn quanh đáy cân, cuộn tròn bên phải */}
        <path d="M579 346 C590 354 610 354 633 353 C663 352 683 350 698 339 C703 335 706 330 707 325 L716 328 C714 335 709 342 702 347 C685 359 662 361 633 362 C606 363 585 361 570 351 Z" fill={YEL} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
        <path d="M585 350.2 V356.2 M596 352.4 V358.8 M607 353.3 V360.1 M618 353.3 V360.2 M629 353.1 V360.1 M640 352.7 V359.6 M651 352.3 V359.3 M662 351.7 V358.8 M673 350.4 V357.8 M684 348.2 V355.7 M694 344.1 V352.3" fill="none" stroke={INK} strokeWidth="1.7" strokeLinecap="round" opacity="0.8" />
        <path d="M640 352.7 V359.6" stroke={RED} strokeWidth="2.2" strokeLinecap="round" />
        <circle cx="716" cy="334" r="10" fill={YEL} stroke={INK} strokeWidth="2.6" />
        <circle cx="716" cy="334" r="6" fill={CREAM} stroke={INK} strokeWidth="2" />
        <circle cx="716" cy="334" r="2.2" fill={INK} />

        {/* Sparkle nhỏ trên đỉnh phải */}
        <path d="M748 191 l2.2 5.8 5.8 2.2 -5.8 2.2 -2.2 5.8 -2.2 -5.8 -5.8 -2.2 5.8 -2.2 z" fill={YEL} stroke={INK} strokeWidth="1.8" strokeLinejoin="round" className="doodle-pop" style={{ animationDelay: '1.1s' }} />
      </g>

      {/* ===== Trạm 4: Lên plan — bảng kẹp + checklist + sticky note + tạ đơn ===== */}
      <g>
        <path d="M775 258 C768 219 792 190 831 184" fill="none" stroke={INK} strokeWidth="2.2" strokeLinecap="round" strokeDasharray="1 8" opacity="0.3" />

        {/* Bảng kẹp */}
        <g transform="translate(808 206) rotate(-3 49 72)">
          <g className="doodle-bob" style={{ animationDelay: '-2.2s' }}>
            <rect x="4" y="4" width="98" height="142" rx="11" fill={INK} opacity="0.15" />
            <rect x="0" y="0" width="98" height="142" rx="11" fill={YEL} stroke={INK} strokeWidth="3.2" />
            <path d="M8.5 22 V120" fill="none" stroke={CREAM} strokeWidth="2.4" strokeLinecap="round" opacity="0.55" />

            {/* Tờ giấy lót + tờ chính có góc gấp */}
            <rect x="13" y="30" width="80" height="103" rx="5" fill={CREAM} stroke={INK} strokeWidth="2.2" />
            <path d="M15 27 H89 V124 C89 127.5 86.5 130 83 130 H15 C11.5 130 9 127.5 9 124 V33 C9 29.5 11.5 27 15 27 Z" fill={CREAM} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
            <path d="M75 27 H89 V41 Z" fill={ORANGE} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />

            {/* Checklist: ô vuông + tick xanh + dòng kế hoạch */}
            {PLAN_ROWS.map((row, index) => (
              <g key={row.c}>
                {row.highlight && <rect x="35" y={row.c - 5} width="29" height="7.4" rx="2" fill={YEL} opacity="0.65" />}
                <rect x="17" y={row.c - 6} width="12" height="12" rx="3" fill={CREAM} stroke={INK} strokeWidth="2.2" />
                <g className="idle-loop gym-tick" style={{ animationDelay: (index * 0.14) + 's' }}>
                  <path d={'M20.5 ' + (row.c + 0.3) + ' l3.2 3.5 l6.2 -7.8'} fill="none" stroke={INK} strokeWidth="4.6" strokeLinecap="round" strokeLinejoin="round" />
                  <path d={'M20.5 ' + (row.c + 0.3) + ' l3.2 3.5 l6.2 -7.8'} fill="none" stroke={GRN} strokeWidth="2.8" strokeLinecap="round" strokeLinejoin="round" />
                </g>
                <path d={'M37 ' + (row.c - 2.2) + ' H' + row.end} stroke={INK} strokeWidth="2.4" strokeLinecap="round" />
                <path d={'M37 ' + (row.c + 4.2) + ' H' + row.sub} stroke={INK} strokeWidth="1.8" strokeLinecap="round" opacity="0.42" />
              </g>
            ))}

            {/* Kẹp kim loại màu xanh với lỗ tròn + highlight */}
            <path d="M39 10 C39 -3 59 -3 59 10 Z" fill={CREAM} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
            <path d="M31 15 C31 8 39 6 49 6 C59 6 67 8 67 15 L68 23 C68 28 62 31 56 31 H42 C36 31 30 28 30 23 Z" fill={BLU} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
            <ellipse cx="49" cy="14.8" rx="4.4" ry="3" fill={INK} />
            <path d="M34.5 21 C34.5 16 37 12.5 41 11" fill="none" stroke={CREAM} strokeWidth="2.4" strokeLinecap="round" opacity="0.85" />
            <path d="M35 26 C41 28.5 57 28.5 63 26" fill="none" stroke={INK} strokeWidth="1.6" strokeLinecap="round" opacity="0.3" />
          </g>
        </g>

        {/* Sticky note tím "3×8" dán lệch bên trái bảng kẹp */}
        <g transform="translate(772 279) rotate(-9 21 21)">
          <g className="doodle-float" style={{ animationDelay: '-0.5s' }}>
            <rect x="3.5" y="3.5" width="42" height="42" rx="4" fill={INK} opacity="0.15" />
            <path d="M4 0 H42 V32 L32 42 H4 C1.8 42 0 40.2 0 38 V4 C0 1.8 1.8 0 4 0 Z" fill={PUR} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
            <path d="M42 32 L32 42 L32 32 Z" fill={CREAM} stroke={INK} strokeWidth="2" strokeLinejoin="round" />
            <text x="20.5" y="23.5" textAnchor="middle" fontSize="13" fontWeight="800" fill={INK} style={{ fontFamily: MONO }}>3×8</text>
            <path d="M12.5 29 H28.5" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.7" />
            <g transform="rotate(-5 21 1)">
              <rect x="12" y="-4" width="18" height="7.5" rx="1.5" fill={CREAM} stroke={INK} strokeWidth="1.8" />
            </g>
          </g>
        </g>

        {/* Bút chì cam nằm dưới bảng kẹp */}
        <g transform="translate(812 354) rotate(-7)">
          <g className="doodle-float" style={{ animationDelay: '-1.4s' }}>
            <rect x="-27" y="-4.2" width="9" height="8.4" rx="2.2" fill={RED} stroke={INK} strokeWidth="2.2" />
            <rect x="-19" y="-4.2" width="36" height="8.4" rx="1.5" fill={ORANGE} stroke={INK} strokeWidth="2.2" />
            <path d="M17 -4.2 L29 0 L17 4.2 Z" fill={YEL} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
            <path d="M29 0 L24.4 -1.8 L24.4 1.8 Z" fill={INK} />
            <path d="M-13 -1.5 H12" stroke={CREAM} strokeWidth="1.4" strokeLinecap="round" opacity="0.65" />
            <path d="M-19 -4.2 V4.2" stroke={INK} strokeWidth="2.2" />
          </g>
        </g>

        {/* Tạ đơn nhỏ: tay cầm, collar, đĩa đỏ + đĩa vàng, highlight */}
        <g transform="translate(918 342) rotate(11) scale(0.72)">
          <g className="doodle-float" style={{ animationDelay: '-0.9s' }}>
            <line x1="-25" y1="0" x2="25" y2="0" stroke={INK} strokeWidth="7.8" strokeLinecap="round" />
            <line x1="-25" y1="0" x2="25" y2="0" stroke={CYAN} strokeWidth="3.4" strokeLinecap="round" />
            <path d="M-11 -1.3 H5" fill="none" stroke={CREAM} strokeWidth="1.2" strokeLinecap="round" opacity="0.7" />

            <rect x="-27" y="-8.5" width="7" height="17" rx="2.5" fill={BLU} stroke={INK} strokeWidth="2.3" />
            <rect x="20" y="-8.5" width="7" height="17" rx="2.5" fill={BLU} stroke={INK} strokeWidth="2.3" />

            <rect x="-40" y="-15" width="13" height="30" rx="4" fill={RED} stroke={INK} strokeWidth="2.6" />
            <rect x="27" y="-15" width="13" height="30" rx="4" fill={RED} stroke={INK} strokeWidth="2.6" />
            <path d="M-35.5 -8 V-1 M31.5 -8 V-1" fill="none" stroke={CREAM} strokeWidth="2.1" strokeLinecap="round" opacity="0.85" />

            <rect x="-48" y="-10.5" width="8" height="21" rx="3.5" fill={YEL} stroke={INK} strokeWidth="2.4" />
            <rect x="40" y="-10.5" width="8" height="21" rx="3.5" fill={YEL} stroke={INK} strokeWidth="2.4" />
            <path d="M-44.5 -5 V2 M43.5 -5 V2" fill="none" stroke={CREAM} strokeWidth="1.9" strokeLinecap="round" opacity="0.8" />
          </g>
        </g>

        {/* Sparkles góc trên phải */}
        <g className="doodle-pop" style={{ animationDelay: '0.6s' }}>
          <path d="M941 189 l2.6 8 8 2.6 -8 2.6 -2.6 8 -2.6 -8 -8 -2.6 8 -2.6 z" fill={PUR} stroke={INK} strokeWidth="2.2" strokeLinejoin="round" />
          <circle cx="941" cy="201" r="1.8" fill={YEL} />
        </g>
        <circle cx="949" cy="226" r="2.6" fill={YEL} stroke={INK} strokeWidth="1.7" />
      </g>

      {/* ===== Đường hành trình doodle (giữ nguyên d + refs) ===== */}
      <path d="M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438" fill="none" stroke={INK} strokeWidth="2.6" strokeLinecap="round" strokeDasharray="3 11" opacity="0.55" className="doodle-dash" />
      <path ref={progressPathRef} d="M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438" fill="none" stroke={RED} strokeWidth="5" strokeLinecap="round" />
      <path ref={pathRef} d="M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438" fill="none" stroke="none" />

      {/* ===== Pin kettlebell vàng có mặt cười (gốc tọa độ quanh 0,0) ===== */}
      <g ref={pinRef}>
        <g className="doodle-bob">
          <path d="M-10.5 -3 C-10.5 -19 10.5 -19 10.5 -3" fill="none" stroke={INK} strokeWidth="7.2" strokeLinecap="round" />
          <path d="M-10.5 -3 C-10.5 -19 10.5 -19 10.5 -3" fill="none" stroke={RED} strokeWidth="3.6" strokeLinecap="round" />
          <path d="M-16.5 -3.5 C-16.5 12.5 16.5 12.5 16.5 -3.5 C9 -6.5 -9 -6.5 -16.5 -3.5 Z" fill={YEL} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
          <path d="M-12.2 -2.3 C-11.7 -4.2 -8.9 -5 -6.4 -4.8" fill="none" stroke={CREAM} strokeWidth="1.5" strokeLinecap="round" opacity="0.85" />
          <circle cx="-9" cy="1.8" r="2.1" fill={ORANGE} opacity="0.55" />
          <circle cx="9" cy="1.8" r="2.1" fill={ORANGE} opacity="0.55" />
          <circle cx="-5" cy="-0.8" r="1.5" fill={INK} />
          <circle cx="5" cy="-0.8" r="1.5" fill={INK} />
          <path d="M-4.5 3.6 Q0 7.4 4.5 3.6" fill="none" stroke={INK} strokeWidth="1.8" strokeLinecap="round" />
        </g>
      </g>

      {/* Doodads rìa dưới */}
      <path d="M48 421 q7 -8 14 0 t14 0" fill="none" stroke={PUR} strokeWidth="2.6" strokeLinecap="round" opacity="0.8" />
      <g fill={INK} opacity="0.28">
        <circle cx="928" cy="427" r="2.2" />
        <circle cx="936" cy="421" r="1.6" />
        <circle cx="942" cy="430" r="1.4" />
      </g>
    </svg>
  );
}
