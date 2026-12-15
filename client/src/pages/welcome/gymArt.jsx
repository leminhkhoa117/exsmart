/**
 * Doodle art cho landing "sổ tay huấn luyện": muc den run tay, to mau phang,
 * sticker giay, sparkles. Moi chuyen dong idle mang lop idle-loop / doodle-*
 * -> pause off-screen qua [data-idle="pause"].
 */

import { memo } from 'react';

const INK = '#1e1d1b';
const YEL = '#ffd84d';
const RED = '#ff6b5a';
const ORANGE = '#ff8a3d';
const GRN = '#9bd770';
const PUR = '#b79cff';
const BLU = '#7fc8f8';
const CYAN = '#38e1ff';
const VOLT = '#c8ff2e';
const CREAM = '#fffdf6';

function GymSceneBase({ pathRef, progressPathRef, pinRef }) {
  return (
    <svg viewBox="0 140 960 330" preserveAspectRatio="xMidYMid meet" aria-hidden="true" focusable="false" className="absolute inset-0 h-full w-full">
      {/* blob mau sau vat */}
      <ellipse cx="168" cy="250" rx="104" ry="92" fill={YEL} opacity="0.5" />
      <ellipse cx="448" cy="255" rx="98" ry="88" fill={PUR} opacity="0.35" />
      <ellipse cx="662" cy="255" rx="98" ry="88" fill={BLU} opacity="0.35" />
      <ellipse cx="860" cy="255" rx="96" ry="90" fill={GRN} opacity="0.45" />

      {/* ===== Tram 1: sach + kinh lup ===== */}
      <g className="doodle-bob" style={{ animationDelay: '-0.4s' }}>
        <path d="M112 284 C132 272 154 272 172 282 L172 344 C152 334 132 334 112 344 Z" fill={CREAM} stroke={INK} strokeWidth="3" strokeLinejoin="round" />
        <path d="M172 282 C190 272 212 272 232 282 L232 344 C212 334 190 334 172 344 Z" fill={CREAM} stroke={INK} strokeWidth="3" strokeLinejoin="round" />
        <path d="M172 286 V340" stroke={INK} strokeWidth="2.4" />
        <path d="M124 300 H158 M124 312 H150 M188 300 H222 M188 312 H214" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.55" />
        <path d="M196 272 L206 292 L196 288 L186 292 Z" fill={RED} stroke={INK} strokeWidth="2" strokeLinejoin="round" className="doodle-pop" />
      </g>
      <g className="doodle-wiggle">
        <circle cx="228" cy="300" r="22" fill={BLU} fillOpacity="0.45" stroke={INK} strokeWidth="3.4" />
        <path d="M244 316 L266 338" stroke={PUR} strokeWidth="9" strokeLinecap="round" />
        <path d="M244 316 L266 338" stroke={INK} strokeWidth="2.4" strokeLinecap="round" opacity="0.35" />
      </g>
      <path d="M262 258 l3 8 8 3 -8 3 -3 8 -3 -8 -8 -3 8 -3 z" fill={YEL} stroke={INK} strokeWidth="1.6" className="doodle-pop" style={{ animationDelay: '0.8s' }} />
      <path d="M104 356 c6 -4 10 4 16 0" stroke={INK} strokeWidth="2.2" fill="none" strokeLinecap="round" opacity="0.6" />

      {/* ===== Tram 2: may tinh + bieu do ===== */}
      <g transform="rotate(-4 420 250)" className="doodle-float" style={{ animationDelay: '-1s' }}>
        <rect x="366" y="210" width="72" height="92" rx="10" fill={CREAM} stroke={INK} strokeWidth="3" />
        <rect x="376" y="222" width="52" height="20" rx="5" fill={YEL} stroke={INK} strokeWidth="2.2" />
        <path d="M384 233 h20" stroke={INK} strokeWidth="2.4" strokeLinecap="round" />
        {[0, 1, 2].map((r) => [0, 1, 2].map((c) => (
          <circle key={r + '-' + c} cx={384 + c * 16} cy={256 + r * 14} r="4" fill={CREAM} stroke={INK} strokeWidth="2" />
        )))}
      </g>
      <g transform="translate(470 214) rotate(3)">
        <rect x="0" y="0" width="92" height="86" rx="10" fill={CREAM} stroke={INK} strokeWidth="3" />
        <path d="M12 70 H80" stroke={INK} strokeWidth="2.2" strokeLinecap="round" />
        <rect x="16" y="48" width="14" height="22" rx="3" fill={RED} className="doodle-float" style={{ animationDelay: '-0.2s' }} />
        <rect x="38" y="36" width="14" height="34" rx="3" fill={YEL} className="doodle-float" style={{ animationDelay: '-0.7s' }} />
        <rect x="60" y="26" width="14" height="44" rx="3" fill={BLU} className="doodle-float" style={{ animationDelay: '-1.2s' }} />
        <path d="M16 26 q6 -8 14 -2" stroke={INK} strokeWidth="2" fill="none" strokeLinecap="round" />
      </g>

      {/* ===== Tram 3: can do + tim ===== */}
      <g className="doodle-bob" style={{ animationDelay: '-1.6s' }}>
        <path d="M604 300 C604 272 624 258 650 258 C676 258 696 272 696 300 L696 336 C696 348 684 354 650 354 C616 354 604 348 604 336 Z" fill={CREAM} stroke={INK} strokeWidth="3.2" strokeLinejoin="round" />
        <circle cx="650" cy="302" r="26" fill={CREAM} stroke={INK} strokeWidth="2.4" />
        <path d="M650 302 L662 286" stroke={RED} strokeWidth="3" strokeLinecap="round" className="idle-loop gym-needle" style={{ transformBox: 'view-box', transformOrigin: '650px 302px' }} />
        <circle cx="650" cy="302" r="3" fill={INK} />
        <path d="M630 330 h40" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.5" />
      </g>
      <path d="M714 250 C706 236 690 244 690 258 C690 272 704 282 714 290 C724 282 738 272 738 258 C738 244 722 236 714 250 Z" fill={RED} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" className="idle-loop gym-heart" />
      <path d="M580 250 q10 -10 20 0 t20 0" stroke={BLU} strokeWidth="3" fill="none" strokeLinecap="round" className="idle-loop gym-ecg" />
      <path d="M700 356 c12 6 24 -6 34 0" stroke={INK} strokeWidth="2.2" fill="none" strokeLinecap="round" opacity="0.55" />

      {/* ===== Tram 4: ke hoach + ta don ===== */}
      <g transform="rotate(-3 856 260)" className="doodle-bob" style={{ animationDelay: '-2.2s' }}>
        <rect x="806" y="204" width="96" height="120" rx="10" fill={CREAM} stroke={INK} strokeWidth="3.2" />
        <rect x="832" y="196" width="40" height="16" rx="5" fill={YEL} stroke={INK} strokeWidth="2.4" />
        <path d="M826 236 H880 M826 256 H872 M826 276 H866 M826 296 H876" stroke={INK} strokeWidth="2.2" strokeLinecap="round" opacity="0.5" />
        {[0, 1, 2, 3].map((i) => (
          <path key={i} d={'M884 ' + (234 + i * 20) + ' l4 4 7 -8'} stroke={GRN} strokeWidth="3" fill="none" strokeLinecap="round" strokeLinejoin="round" className="idle-loop gym-tick" style={{ animationDelay: (i * 0.5) + 's' }} />
        ))}
      </g>
      <g transform="translate(906 334) scale(0.86) rotate(8)">
        <line x1="-26" y1="0" x2="26" y2="0" stroke={INK} strokeWidth="4" strokeLinecap="round" />
        <rect x="-36" y="-14" width="14" height="28" rx="6" fill={RED} stroke={INK} strokeWidth="2.6" />
        <rect x="22" y="-14" width="14" height="28" rx="6" fill={RED} stroke={INK} strokeWidth="2.6" />
        <rect x="-46" y="-8" width="8" height="16" rx="4" fill={YEL} stroke={INK} strokeWidth="2.2" />
        <rect x="38" y="-8" width="8" height="16" rx="4" fill={YEL} stroke={INK} strokeWidth="2.2" />
      </g>
      <path d="M794 190 l2.4 6.4 6.4 2.4 -6.4 2.4 -2.4 6.4 -2.4 -6.4 -6.4 -2.4 6.4 -2.4 z" fill={PUR} stroke={INK} strokeWidth="1.5" className="doodle-pop" style={{ animationDelay: '1.4s' }} />

      {/* Duong hanh trinh doodle */}
      <path d="M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438" fill="none" stroke={INK} strokeWidth="2.6" strokeLinecap="round" strokeDasharray="3 11" opacity="0.55" className="doodle-dash" />
      <path ref={progressPathRef} d="M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438" fill="none" stroke={RED} strokeWidth="5" strokeLinecap="round" />
      <path ref={pathRef} d="M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438" fill="none" stroke="none" />
      <g ref={pinRef}>
        <g className="doodle-bob">
          <path d="M-12 -8 C-12 -20 12 -20 12 -8" fill="none" stroke={RED} strokeWidth="5" strokeLinecap="round" />
          <path d="M-16 -4 C-16 12 16 12 16 -4 Z" fill={YEL} stroke={INK} strokeWidth="2.8" strokeLinejoin="round" />
          <circle cx="-6" cy="-1" r="1.6" fill={INK} />
          <circle cx="6" cy="-1" r="1.6" fill={INK} />
          <path d="M-5 5 q5 4 10 0" stroke={INK} strokeWidth="1.8" fill="none" strokeLinecap="round" />
        </g>
      </g>

      {/* Doodads */}
      <path d="M60 420 q8 -8 16 0 t16 0" stroke={PUR} strokeWidth="2.6" fill="none" strokeLinecap="round" opacity="0.8" />
      <path d="M896 214 q6 6 12 0" stroke={INK} strokeWidth="2" fill="none" strokeLinecap="round" opacity="0.45" />
      <circle cx="330" cy="196" r="2.2" fill={INK} opacity="0.35" />
      <circle cx="752" cy="200" r="2" fill={INK} opacity="0.3" />
    </svg>
  );
}

function StationArtBase({ type }) {
  const common = 'h-full w-full';
  const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };
  if (type === 'doc') {
    return (
      <svg viewBox="0 0 240 120" className={common} fill="none" aria-hidden="true">
        <ellipse cx="100" cy="62" rx="72" ry="44" fill={YEL} opacity="0.45" />
        <path d="M56 52 C70 44 88 44 102 52 L102 94 C88 86 70 86 56 94 Z" fill={CREAM} {...frame} />
        <path d="M102 52 C116 44 134 44 148 52 L148 94 C134 86 116 86 102 94 Z" fill={CREAM} {...frame} />
        <path d="M102 56 V90" stroke={INK} strokeWidth="2.2" />
        <path d="M64 64 H94 M64 74 H88 M112 64 H140 M112 74 H132" stroke={INK} strokeWidth="2" opacity="0.5" />
        <g className="doodle-wiggle">
          <circle cx="170" cy="58" r="16" fill={BLU} fillOpacity="0.4" stroke={INK} strokeWidth="3" />
          <path d="M182 70 L196 84" stroke={PUR} strokeWidth="7" strokeLinecap="round" />
        </g>
        <path d="M178 34 l2 5 5 2 -5 2 -2 5 -2 -5 -5 -2 5 -2 z" fill={RED} className="doodle-pop" />
      </svg>
    );
  }
  if (type === 'tinh') {
    return (
      <svg viewBox="0 0 240 120" className={common} fill="none" aria-hidden="true">
        <ellipse cx="108" cy="66" rx="76" ry="44" fill={PUR} opacity="0.35" />
        <g transform="rotate(-5 84 66)">
          <rect x="48" y="26" width="64" height="76" rx="10" fill={CREAM} {...frame} />
          <rect x="58" y="36" width="44" height="20" rx="5" fill={YEL} {...frame} strokeWidth="2.2" />
          <text x="80" y="50" textAnchor="middle" fontSize="10" fontWeight="700" fill={INK} style={{ fontFamily: "'Roboto Mono', monospace" }}>1RM</text>
          {[0, 1, 2].map((r) => [0, 1, 2].map((c) => (
            <circle key={r + '-' + c} cx={66 + c * 14} cy={68 + r * 12} r="3.4" fill={CREAM} stroke={INK} strokeWidth="1.8" />
          )))}
        </g>
        <g transform="translate(140 34) rotate(3)">
          <rect x="0" y="0" width="72" height="70" rx="9" fill={CREAM} {...frame} strokeWidth="2.8" />
          <path d="M10 58 H62" stroke={INK} strokeWidth="2" />
          <rect x="14" y="40" width="11" height="18" rx="2.5" fill={RED} />
          <rect x="30" y="30" width="11" height="28" rx="2.5" fill={YEL} className="doodle-float" />
          <rect x="46" y="22" width="11" height="36" rx="2.5" fill={BLU} className="doodle-float" style={{ animationDelay: '-0.8s' }} />
        </g>
      </svg>
    );
  }
  if (type === 'do') {
    return (
      <svg viewBox="0 0 240 120" className={common} fill="none" aria-hidden="true">
        <ellipse cx="112" cy="64" rx="78" ry="42" fill={BLU} opacity="0.32" />
        <path d="M62 78 C62 54 82 40 112 40 C142 40 162 54 162 78 L162 94 C162 102 148 106 112 106 C76 106 62 102 62 94 Z" fill={CREAM} {...frame} />
        <circle cx="112" cy="72" r="22" fill={CREAM} stroke={INK} strokeWidth="2.4" />
        <path d="M112 72 L122 58" stroke={RED} strokeWidth="2.8" strokeLinecap="round" className="idle-loop gym-needle" style={{ transformBox: 'view-box', transformOrigin: '112px 72px' }} />
        <circle cx="112" cy="72" r="2.6" fill={INK} />
        <path d="M186 40 C180 30 168 36 168 46 C168 56 179 64 186 70 C193 64 204 56 204 46 C204 36 192 30 186 40 Z" fill={RED} stroke={INK} strokeWidth="2.4" className="idle-loop gym-heart" />
        <path d="M36 50 q8 -8 16 0 t16 0" stroke={PUR} strokeWidth="2.6" fill="none" strokeLinecap="round" className="idle-loop gym-ecg" />
      </svg>
    );
  }
  return (
    <svg viewBox="0 0 240 120" className={common} fill="none" aria-hidden="true">
      <ellipse cx="112" cy="64" rx="80" ry="44" fill={GRN} opacity="0.42" />
      <g transform="rotate(-4 96 64)">
        <rect x="52" y="20" width="88" height="86" rx="9" fill={CREAM} {...frame} />
        <rect x="76" y="14" width="40" height="14" rx="5" fill={YEL} {...frame} strokeWidth="2.2" />
        <path d="M66 46 H126 M66 62 H118 M66 78 H112 M66 92 H122" stroke={INK} strokeWidth="2.2" opacity="0.5" />
        {[0, 1, 2, 3].map((i) => (
          <path key={i} d={'M128 ' + (44 + i * 16) + ' l4 4 7 -8'} stroke={GRN} strokeWidth="3" fill="none" strokeLinecap="round" strokeLinejoin="round" className="idle-loop gym-tick" style={{ animationDelay: (i * 0.5) + 's' }} />
        ))}
      </g>
      <g transform="translate(184 92) rotate(6)">
        <line x1="-20" y1="0" x2="20" y2="0" stroke={INK} strokeWidth="3.4" strokeLinecap="round" />
        <rect x="-28" y="-11" width="11" height="22" rx="5" fill={RED} stroke={INK} strokeWidth="2.2" />
        <rect x="17" y="-11" width="11" height="22" rx="5" fill={RED} stroke={INK} strokeWidth="2.2" />
      </g>
      <path d="M188 40 l2 5 5 2 -5 2 -2 5 -2 -5 -5 -2 5 -2 z" fill={PUR} className="doodle-pop" style={{ animationDelay: '0.6s' }} />
    </svg>
  );
}

function CurlArmDoodle() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <ellipse cx="82" cy="54" rx="56" ry="40" fill={YEL} opacity="0.5" />
      <ellipse cx="86" cy="95" rx="30" ry="3.6" fill={INK} opacity="0.1" />

      {/* Canh tay tren dung yen: vai (92,16) -> khuyu (92,50). Bap tay o MAT TRUOC (ben trai), cung phia cang tay gap len. */}
      <path d="M92 18 L92 50" stroke={INK} strokeWidth="30" strokeLinecap="round" />
      <ellipse className="doodle-bicep" cx="81" cy="31" rx="15" ry="19" fill={INK} />
      <path d="M92 18 L92 50" stroke={CREAM} strokeWidth="23" strokeLinecap="round" />
      <ellipse className="doodle-bicep" cx="81" cy="31" rx="11.5" ry="15.5" fill={CREAM} />
      <path d="M77 44 Q71 36 74 26" stroke={INK} strokeWidth="1.8" strokeLinecap="round" opacity="0.34" />
      <circle cx="92" cy="16" r="14.5" fill={INK} />
      <circle cx="92" cy="16" r="11.5" fill={CREAM} />
      <circle cx="92" cy="16" r="4.4" stroke={INK} strokeWidth="2.8" />
      <circle cx="92" cy="50" r="12" fill={CREAM} stroke={INK} strokeWidth="3.6" />
      <circle cx="92" cy="50" r="3.8" fill={INK} />

      {/* Cang tay xoay quanh khuyu: 0 do = duoi thang, 96 do = gap len ngang phia truoc */}
      <g className="doodle-curl-fore">
        <path d="M92 50 L92 84" stroke={INK} strokeWidth="26" strokeLinecap="round" />
        <ellipse cx="92" cy="64.5" rx="13" ry="16.5" fill={INK} />
        <path d="M92 50 L92 84" stroke={CREAM} strokeWidth="19.5" strokeLinecap="round" />
        <ellipse cx="92" cy="64.5" rx="10" ry="13.5" fill={CREAM} />
        <path d="M88 66 Q91 60 88 56" stroke={INK} strokeWidth="1.8" strokeLinecap="round" opacity="0.32" />
        <circle cx="92" cy="84" r="11.5" fill={INK} />
        <circle cx="92" cy="84" r="8.2" fill={CREAM} />
        <g className="doodle-curl-db">
          <line x1="70" y1="84" x2="114" y2="84" stroke={INK} strokeWidth="5.5" strokeLinecap="round" />
          <rect x="64.5" y="72.5" width="11" height="23" rx="4.5" fill={ORANGE} stroke={INK} strokeWidth="3.2" />
          <rect x="69" y="76.5" width="2.4" height="15" rx="1.2" fill={CREAM} opacity="0.55" />
          <rect x="108.5" y="72.5" width="11" height="23" rx="4.5" fill={ORANGE} stroke={INK} strokeWidth="3.2" />
          <rect x="113" y="76.5" width="2.4" height="15" rx="1.2" fill={CREAM} opacity="0.55" />
        </g>
      </g>

      <path d="M140 24 l2.2 5 5 2.2 -5 2.2 -2.2 5 -2.2 -5 -5 -2.2 5 -2.2 z" fill={RED} className="doodle-pop" />
      <path d="M30 58 l1.8 4 4 1.8 -4 1.8 -1.8 4 -1.8 -4 -4 -1.8 4 -1.8 z" fill={YEL} stroke={INK} strokeWidth="1.3" className="doodle-pop" style={{ animationDelay: '0.7s' }} />
      <path d="M126 64 q5 4 3 9 M119 69 q4 4 2 8" stroke={INK} strokeWidth="2.2" strokeLinecap="round" opacity="0.35" className="doodle-pop" style={{ animationDelay: '0.3s' }} />
    </svg>
  );
}

function StepShoeDoodle() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <ellipse cx="84" cy="54" rx="46" ry="35" fill={BLU} opacity="0.35" />
      <ellipse className="doodle-shadow" cx="82" cy="86" rx="34" ry="5.5" fill={PUR} opacity="0.45" />
      <g className="doodle-step">
        <path d="M40 74 C44 82 56 86 70 86 L112 82 C124 81 126 74 118 70 L54 66 Z" fill={PUR} stroke={INK} strokeWidth="3.2" strokeLinejoin="round" />
        <path d="M44 66 C46 54 54 47 62 45 C70 43 74 51 82 53 C92 56 106 59 116 65 C123 68 121 75 114 75 L56 73 C48 73 44 71 44 66 Z" fill={CREAM} stroke={INK} strokeWidth="3.4" strokeLinejoin="round" />
        <path d="M106 58 C114 60 123 65 123 71 L112 75 L100 66 Z" fill={YEL} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
        <path d="M44 66 C40 60 40 54 44 50 L53 52 L51 66 Z" fill={GRN} stroke={INK} strokeWidth="2.6" strokeLinejoin="round" />
        <path d="M57 45 C62 40 70 42 75 47" stroke={INK} strokeWidth="2.6" strokeLinecap="round" />
        <path d="M63 44 L61 24 M77 48 L81 28" stroke={INK} strokeWidth="3.2" strokeLinecap="round" />
        <circle cx="79" cy="50" r="4.4" fill={CREAM} stroke={INK} strokeWidth="2.4" />
        <circle cx="79" cy="50" r="1.4" fill={INK} />
        <path d="M67 58 l9 3 M63 64 l9 3 M59 70 l9 3" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.65" />
        <path d="M88 62 q10 4 20 2" stroke={INK} strokeWidth="2" strokeLinecap="round" opacity="0.3" />
      </g>
      <path d="M24 50 h-11 M28 63 h-13" stroke={INK} strokeWidth="2.8" strokeLinecap="round" className="doodle-pop" />
      <path d="M24 38 l2 4.4 4.4 2 -4.4 2 -2 4.4 -2 -4.4 -4.4 -2 4.4 -2 z" fill={YEL} stroke={INK} strokeWidth="1.3" className="doodle-pop" style={{ animationDelay: '0.7s' }} />
    </svg>
  );
}

function FeatureArtGymBase({ type }) {
  const common = 'h-full w-full';
  const frame = { stroke: INK, strokeWidth: 3, strokeLinejoin: 'round', strokeLinecap: 'round' };
  if (type === 'reader') {
    return (
      <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
        <ellipse cx="78" cy="54" rx="54" ry="34" fill={YEL} opacity="0.5" />
        <path d="M46 42 C58 34 72 34 82 42 L82 76 C72 68 58 68 46 76 Z" fill={CREAM} {...frame} />
        <path d="M82 42 C92 34 106 34 118 42 L118 76 C106 68 92 68 82 76 Z" fill={CREAM} {...frame} />
        <path d="M82 46 V72" stroke={INK} strokeWidth="2" />
        <path d="M54 52 H74 M54 60 H70 M92 52 H110 M92 60 H104" stroke={INK} strokeWidth="2" opacity="0.5" />
        <g className="doodle-wiggle">
          <circle cx="118" cy="58" r="15" fill={BLU} fillOpacity="0.4" stroke={INK} strokeWidth="3" />
          <path d="M129 69 L142 82" stroke={PUR} strokeWidth="7" strokeLinecap="round" />
        </g>
        <path d="M124 26 l2 5 5 2 -5 2 -2 5 -2 -5 -5 -2 5 -2 z" fill={RED} className="doodle-pop" />
      </svg>
    );
  }
  if (type === 'body') {
    return (
      <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
        <ellipse cx="80" cy="52" rx="46" ry="36" fill={BLU} opacity="0.3" />
        <g transform="rotate(-4 80 52)">
          <rect x="52" y="14" width="56" height="74" rx="8" fill={CREAM} {...frame} />
          <rect x="68" y="8" width="24" height="12" rx="5" fill={YEL} {...frame} strokeWidth="2.2" />
          <polyline points="62,64 72,50 82,56 94,36" stroke={RED} strokeWidth="3.2" strokeLinecap="round" strokeLinejoin="round" pathLength="100" strokeDasharray="100" className="idle-loop gym-drawline" />
          <circle cx="102" cy="74" r="11" fill={GRN} {...frame} strokeWidth="2.4" />
          <path d="M97 74 l4 4 8 -9" stroke={INK} strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round" />
        </g>
      </svg>
    );
  }
  if (type === 'training' || type === 'plan') {
    return (
      <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
        <ellipse cx="74" cy="52" rx="50" ry="36" fill={GRN} opacity="0.4" />
        <g transform="rotate(-3 70 50)">
          <rect x="34" y="16" width="72" height="70" rx="8" fill={CREAM} {...frame} />
          <rect x="52" y="10" width="34" height="12" rx="5" fill={YEL} {...frame} strokeWidth="2.2" />
          <path d="M46 40 H92 M46 54 H86 M46 68 H82 M46 82 H88" stroke={INK} strokeWidth="2" opacity="0.5" />
          {[0, 1, 2, 3].map((i) => (
            <path key={i} d={'M94 ' + (38 + i * 14) + ' l3.6 3.6 6.4 -7'} stroke={RED} strokeWidth="2.8" fill="none" strokeLinecap="round" strokeLinejoin="round" className="idle-loop gym-tick" style={{ animationDelay: (i * 0.55) + 's' }} />
          ))}
        </g>
        <g transform="translate(132 68) rotate(7)">
          <line x1="-18" y1="0" x2="18" y2="0" stroke={INK} strokeWidth="3.4" strokeLinecap="round" />
          <rect x="-26" y="-10" width="10" height="20" rx="4.5" fill={RED} stroke={INK} strokeWidth="2.2" />
          <rect x="16" y="-10" width="10" height="20" rx="4.5" fill={RED} stroke={INK} strokeWidth="2.2" />
        </g>
      </svg>
    );
  }
  if (type === 'nutrition') {
    return (
      <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
        <ellipse cx="82" cy="52" rx="52" ry="36" fill={YEL} opacity="0.42" />
        <path d="M46 30 L52 34 L58 30 L64 34 L70 30 L76 34" stroke={INK} strokeWidth="2" fill="none" opacity="0.35" />
        <path d="M48 36 C48 32 60 30 66 30 C72 30 84 32 84 36 L80 72 C80 78 52 78 52 72 Z" fill={CREAM} {...frame} />
        <path d="M52 44 L80 44 L78 70 C78 74 54 74 54 70 Z" fill={GRN} opacity="0.85" stroke={INK} strokeWidth="2.2" />
        <path d="M66 30 L72 8 L82 6" stroke={RED} strokeWidth="3.4" fill="none" strokeLinecap="round" strokeLinejoin="round" />
        <g className="doodle-float">
          <circle cx="116" cy="46" r="16" fill={RED} {...frame} strokeWidth="2.8" />
          <path d="M116 30 C118 24 122 21 127 21" stroke={GRN} strokeWidth="3" strokeLinecap="round" fill="none" />
          <path d="M127 21 C132 18 136 20 137 23 C132 27 127 26 127 21 Z" fill={GRN} />
          <circle cx="110" cy="42" r="2" fill={CREAM} opacity="0.7" />
        </g>
      </svg>
    );
  }
  if (type === 'calc') {
    return (
      <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
        <ellipse cx="80" cy="52" rx="46" ry="34" fill={PUR} opacity="0.32" />
        <g transform="rotate(-5 74 52)">
          <rect x="48" y="14" width="54" height="74" rx="10" fill={CREAM} {...frame} />
          <rect x="58" y="24" width="34" height="16" rx="4" fill={YEL} {...frame} strokeWidth="2.2" />
          <text x="75" y="36" textAnchor="middle" fontSize="9" fontWeight="700" fill={INK} style={{ fontFamily: "'Roboto Mono', monospace" }}>TDEE</text>
          {[0, 1, 2].map((r) => [0, 1, 2].map((c) => (
            <circle key={r + '-' + c} cx={64 + c * 12} cy={52 + r * 11} r="3.2" fill={CREAM} stroke={INK} strokeWidth="1.8" />
          )))}
        </g>
        <g transform="translate(108 40) rotate(4)">
          <rect x="0" y="0" width="46" height="44" rx="7" fill={CREAM} {...frame} strokeWidth="2.6" />
          <path d="M8 36 H38" stroke={INK} strokeWidth="1.8" />
          <rect x="10" y="24" width="7" height="10" rx="1.6" fill={RED} />
          <rect x="21" y="18" width="7" height="16" rx="1.6" fill={YEL} className="doodle-float" />
          <rect x="32" y="12" width="7" height="22" rx="1.6" fill={BLU} className="doodle-float" style={{ animationDelay: '-0.7s' }} />
        </g>
      </svg>
    );
  }
  if (type === 'atlas') {
    return (
      <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
        <ellipse cx="80" cy="52" rx="54" ry="42" fill={GRN} opacity="0.3" />
        <g className="idle-loop gym-orbit" style={{ transformBox: 'view-box', transformOrigin: '80px 52px', animationDuration: '26s' }}>
          <ellipse cx="80" cy="52" rx="60" ry="45" stroke={INK} strokeOpacity="0.28" strokeWidth="1.6" strokeDasharray="4 7" />
          <circle cx="140" cy="52" r="2.6" fill={VOLT} />
          <circle cx="20" cy="52" r="2.2" fill={CYAN} />
        </g>
        <g className="doodle-bob" style={{ animationDuration: '3.8s' }}>
          <g stroke={INK} strokeWidth="10.5" strokeLinecap="round"><path d="M73 58 L72 76 L72 90" /><path d="M87 58 L88 76 L88 90" /></g>
          <g stroke={CREAM} strokeWidth="6.6" strokeLinecap="round"><path d="M73 58 L72 76 L72 90" /><path d="M87 58 L88 76 L88 90" /></g>
          <rect x="65.5" y="89.5" width="13" height="7.5" rx="3.5" fill={YEL} stroke={INK} strokeWidth="2.4" />
          <rect x="81.5" y="89.5" width="13" height="7.5" rx="3.5" fill={YEL} stroke={INK} strokeWidth="2.4" />
          <g className="idle-loop gym-pulse" style={{ animationDelay: '0.15s' }}><ellipse cx="72.6" cy="66.5" rx="3.1" ry="5.6" fill={ORANGE} /><ellipse cx="87.4" cy="66.5" rx="3.1" ry="5.6" fill={ORANGE} /></g>
          <g className="idle-loop gym-pulse" style={{ animationDelay: '0.9s' }}><ellipse cx="72" cy="82" rx="2.4" ry="3.8" fill={CYAN} /><ellipse cx="88" cy="82" rx="2.4" ry="3.8" fill={CYAN} /></g>
          <g stroke={INK} strokeWidth="8.8" strokeLinecap="round" strokeLinejoin="round"><path d="M65 30 L59 45 L57 59" /><path d="M95 30 L101 45 L103 59" /></g>
          <g stroke={CREAM} strokeWidth="5.2" strokeLinecap="round" strokeLinejoin="round"><path d="M65 30 L59 45 L57 59" /><path d="M95 30 L101 45 L103 59" /></g>
          <circle cx="57" cy="61.5" r="4.4" fill={CREAM} stroke={INK} strokeWidth="2.4" />
          <circle cx="103" cy="61.5" r="4.4" fill={CREAM} stroke={INK} strokeWidth="2.4" />
          <g className="idle-loop gym-pulse" style={{ animationDelay: '0.5s' }}><ellipse cx="61.2" cy="38" rx="2.7" ry="4.6" transform="rotate(20 61.2 38)" fill={RED} /><ellipse cx="98.8" cy="38" rx="2.7" ry="4.6" transform="rotate(-20 98.8 38)" fill={RED} /></g>
          <rect x="76.6" y="21" width="6.8" height="6" rx="2" fill={CREAM} stroke={INK} strokeWidth="2.6" />
          <path d="M65 27.5 Q80 23 95 27.5 C98.5 35 95.5 44 89.5 51 L88.5 58 H71.5 L70.5 51 C64.5 44 61.5 35 65 27.5 Z" fill={CREAM} stroke={INK} strokeWidth="3" strokeLinejoin="round" />
          <g stroke={INK} strokeWidth="2"><circle cx="65.5" cy="30" r="5" fill={ORANGE} /><circle cx="94.5" cy="30" r="5" fill={ORANGE} /></g>
          <g className="idle-loop gym-pulse" style={{ animationDelay: '0.3s' }} stroke={INK} strokeWidth="1.7" strokeLinejoin="round"><path d="M68.5 31.5 Q74 29 79.4 32 L79.4 39.5 Q72.5 41.5 69 37.5 Z" fill={YEL} /><path d="M91.5 31.5 Q86 29 80.6 32 L80.6 39.5 Q87.5 41.5 91 37.5 Z" fill={YEL} /></g>
          <g className="idle-loop gym-pulse" style={{ animationDelay: '0.6s' }} fill={CYAN} stroke={INK} strokeWidth="1.3">
            {[[73.2, 42.6], [81.4, 42.6], [73.4, 47.2], [81.2, 47.2], [73.8, 51.8], [81, 51.8]].map(([x, y], idx) => (
              <rect key={idx} x={x} y={y} width={idx > 3 ? 5.2 : 5.4} height={idx > 3 ? 3.2 : 3.6} rx="1.4" />
            ))}
          </g>
          <circle cx="80" cy="13.5" r="9.2" fill={CREAM} stroke={INK} strokeWidth="3" />
          <circle cx="76.4" cy="12.6" r="1.3" fill={INK} />
          <circle cx="83.6" cy="12.6" r="1.3" fill={INK} />
          <path d="M76 16.2 Q80 19.4 84 16.2" stroke={INK} strokeWidth="2" strokeLinecap="round" />
        </g>
        <path d="M137 62 l2.4 5.4 5.4 2.4 -5.4 2.4 -2.4 5.4 -2.4 -5.4 -5.4 -2.4 5.4 -2.4 z" fill={YEL} stroke={INK} strokeWidth="1.6" className="doodle-pop" />
      </svg>
    );
  }

  if (type === 'curlArm') {
    return <div className="h-full w-full"><CurlArmDoodle /></div>;
  }
  if (type === 'stepShoe') {
    return <div className="h-full w-full"><StepShoeDoodle /></div>;
  }
  return (
    <svg viewBox="0 0 160 100" className={common} fill="none" aria-hidden="true">
      <ellipse cx="80" cy="52" rx="48" ry="34" fill={BLU} opacity="0.3" />
      <g transform="rotate(6 74 52)">
        <rect x="44" y="24" width="54" height="44" rx="8" fill={PUR} stroke={INK} strokeWidth="2.8" />
      </g>
      <g transform="rotate(-4 80 52)" className="doodle-float">
        <rect x="52" y="26" width="56" height="44" rx="8" fill={CREAM} {...frame} strokeWidth="2.8" />
        <rect x="62" y="36" width="34" height="5" rx="2.5" fill={INK} opacity="0.6" />
        <rect x="62" y="46" width="24" height="5" rx="2.5" fill={INK} opacity="0.35" />
        <text x="80" y="63" textAnchor="middle" fontSize="9" fontWeight="700" fontFamily="'Roboto Mono', monospace" fill={INK}>SM-2</text>
      </g>
      <path d="M118 26 l2 5 5 2 -5 2 -2 5 -2 -5 -5 -2 5 -2 z" fill={YEL} stroke={INK} strokeWidth="1.4" className="doodle-pop" />
    </svg>
  );
}

export const GymScene = memo(GymSceneBase);
export const StationArt = memo(StationArtBase);
export const FeatureArtGym = memo(FeatureArtGymBase);
