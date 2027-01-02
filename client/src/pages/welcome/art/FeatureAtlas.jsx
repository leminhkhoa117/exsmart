import { INK, YEL, RED, ORANGE, GRN, PUR, BLU, CYAN, VOLT, CREAM } from './palette.js';

// One uninterrupted contour from the neck to the fingertips, then down to the arch.
const contour = `M80 13H76.8L76.4 16Q74 18 69 18.9
  C64 19 62.1 22.2 61.3 26Q58.7 28 56.8 33.7
  C52.4 35.9 51.6 40.9 48.2 44.3L43.2 46
  Q41.6 47.7 45.3 47.4L41.2 51Q40.7 52.4 42.9 52.2
  Q44.6 54.8 47.5 52.6Q49.5 51.6 51 46.9
  C54.7 44.3 58.6 42 60.4 37.6Q66.1 33.7 68.1 28.7
  C69.2 33 71.9 35.6 71.1 40.7C69.4 46 67.2 52.7 68.2 60
  Q68.8 64 67.7 68C65 74.1 66.9 78.1 66.4 85.3
  Q66.4 87 61.6 88.9Q59.1 91.2 62.6 91.5L69.3 91.3
  Q71.6 91 70.5 88C69.9 82.5 75.9 77.6 74.3 70.5
  Q74 68.4 75.6 65C78 60.8 78.2 55.2 80 50.8`;

function AnatomyHalf() {
  return (
    <g strokeWidth="1.1">
      <path d={contour} fill={CREAM} stroke="none" />
      {/* Shoulder and arm: carry the same shadow across the elbow. */}
      <g stroke="none">
        <path fill={PUR} d="M69 19Q62 19 61.3 26Q59 28 57 34Q52 37 49 45L51 46.9Q59 42 60.4 37.6Q66 33 68.1 28.7L69 30Z" />
        <path fill={BLU} d="M67 25C66 31 62 35.5 58 36Q59 28 67 25M58 35Q57 40 49 45Q52 37 58 35" />
        <path fill={ORANGE} d="M76.6 14L76.4 16L68 19L70 29L72 41L70 45Q76 46 80 51V15Z" />
        <path fill={RED} d="M68.1 28L75 30Q74 39 78 48L70.5 43L71.6 37Z" />
      </g>
      <path d="M67.6 26.4Q64.4 34.7 58.4 36.2M58.5 33.9Q57.2 40 51.3 43.7" />
      <path d="M42.8 52.3L46 49.5M45.1 53L47.7 50.5" strokeWidth=".72" />
      <path fill={RED} d="M71 19C66.6 17.8 62 21 61.4 27.7Q65.4 27 68.2 24.4Z" />
      {/* Pectoral fan, serratus and abdominal wall */}
      <path fill={YEL} stroke="none" d="M80 28L75 30Q73.5 41 80 50Z" />
      <path d="M75.5 30C73.6 36.8 75.3 43.7 78.5 47.7M69 31L73 33M70 34.2L73.2 36.2M75 35Q77 33.6 80 34M75.2 39.3Q77.4 38 80 38.4M76.5 43Q78 42 80 42.5" />
      <path fill={ORANGE} d="M80 22C77 20 72.2 19.8 70 20.6L66.8 26C70.6 26.3 71.5 33.6 80 29.5Z" />
      <path fill={YEL} stroke="none" d="M79.4 22.5Q76 20.6 70.5 21.1L68.3 25Q74 23 79.4 26Z" />
      <path d="M76.5 16.2L78.7 19.7M70.5 43.5Q77 47 80 51" />
      {/* Long quadriceps taper into a light tendon at the knee. */}
      <path fill={PUR} stroke="none" d="M70.7 44Q66 54 69.2 65L73.7 67Q78 62 80 51Z" />
      <path fill={BLU} d="M71 44.2C68 53 69 60.3 71.9 65.7Q76.4 60 75.8 48Z" />
      <path fill={CYAN} stroke="none" d="M71.5 46Q69 55 72 62Q74.4 53 71.5 46" />
      <path fill={PUR} stroke="none" d="M68 68Q65 74 67 86L69 86Q74.8 75 74 69Z" />
      <path fill={BLU} d="M68 68Q73 70 68 83Q65 75 68 68Z" />
      <path d="M70.9 67Q72 68.5 73.6 68M63.3 89.7L64 91" />
      <path d="M67.4 85.2Q68.8 88.9 65.8 90.2H69.7L69.4 85Z" fill={BLU} stroke="none" />
      <path d="M65 23Q66 21.5 67.5 21.3M71 23Q73 22.5 74.7 22.8M71.6 50L71.2 55" stroke={CREAM} />
      <path d={contour} strokeWidth="2" />
    </g>
  );
}

function Scanner() {
  return (
    <>
      <ellipse cx="80" cy="48" rx="50" ry="41" fill={GRN} fillOpacity=".31" stroke="none" />
      <path d="M10 21V10H21M139 10H150V21M10 79V90H21M139 90H150V79" strokeWidth="2" />
      <g transform="rotate(-14 80 49)">
        <g className="doodle-wiggle" style={{ animationDuration: '3.4s' }}>
          <ellipse cx="80" cy="49" rx="65" ry="21" strokeWidth="1.35" strokeOpacity=".55" />
          <circle cx="15" cy="49" r="3" fill={VOLT} strokeWidth="1.6" />
          <circle cx="145" cy="49" r="3" fill={CYAN} strokeWidth="1.6" />
        </g>
      </g>
      <ellipse cx="80" cy="90" rx="35" ry="6.7" fill={CREAM} strokeWidth="1.6" />
      <ellipse cx="80" cy="90" rx="29" ry="4.2" fill={CYAN} fillOpacity=".4" strokeOpacity=".6" />
      <path d="M46 90H49M50 87L52 88M50 93L52 92M114 90H111M110 87L108 88M110 93L108 92M80 95V96" />
      <ellipse cx="80" cy="91" rx="21" ry="2.1" fill={INK} stroke="none" opacity=".28" />
      <path className="doodle-pop" style={{ animationDuration: '3.4s' }} d="M31 76Q32 81 37 82Q32 83 31 88Q30 83 25 82Q30 81 31 76Z" fill={YEL} strokeWidth="1.6" />
      <path className="doodle-pop" style={{ animationDuration: '3.4s', animationDelay: '-2.3s' }} d="M116 9Q117 14 122 15Q117 16 116 21Q115 16 110 15Q115 14 116 9Z" fill={YEL} strokeWidth="1.6" />
    </>
  );
}

function Details() {
  return (
    <g strokeWidth="1.4">
      <path d="M65 24L54 16H39M89 56L103 70H121" />
      <g fill={CREAM}>
        <circle cx="65" cy="24" r="2.1" />
        <circle cx="89" cy="56" r="2.1" />
      </g>
      {/* Pivot on the leader at (49, 16), relative to the callout's fill box. */}
      <g className="doodle-wiggle" style={{ transformOrigin: '32px 5px', animationDuration: '3.4s', animationDelay: '-0.8s' }}>
        <circle cx="29" cy="23" r="12" strokeWidth="2" fill={CREAM} />
        <g transform="translate(29 23) rotate(-40) scale(.87)">
          <path d="M-10 -1.5C-5 -1 -5 -5 0 -5S5 -1 10 -1.5V1.5C5 1 5 5 0 5S-5 1 -10 1.5Z" fill={RED} />
          <path d="M-6 0H6M-4 -1.4Q0 -3.5 4 -1.4M-4 1.4Q0 3.5 4 1.4" strokeWidth=".8" />
        </g>
      </g>
      <g className="doodle-float" style={{ animationDelay: '-2s' }}>
        <circle cx="131" cy="70" r="12" strokeWidth="2" fill={CREAM} />
        <g transform="translate(131 70) rotate(-40) scale(.87)">
          <path fill={BLU} d="M-5 -2Q-6 -7 -9 -4Q-11 -2 -9 0Q-11 3 -8 4.5Q-6 5 -5 2H5Q6 6 9 4Q11 2 9 0Q11 -3 8 -4.5Q6 -5 5 -2Z" />
        </g>
      </g>
      <g className="idle-loop gym-pulse" stroke="none" fill={INK}>
        <circle cx="65" cy="24" r=".9" />
        <circle cx="89" cy="56" r=".9" />
      </g>
    </g>
  );
}

export default function FeatureAtlas() {
  return (
    <svg viewBox="0 0 160 100" className="h-full w-full" fill="none" aria-hidden="true">
      <g stroke={INK} strokeLinecap="round" strokeLinejoin="round">
        <Scanner />
        <AnatomyHalf />
        <g transform="translate(160 0) scale(-1 1)">
          <AnatomyHalf />
        </g>
        <path d="M80 22V45" strokeWidth="1.2" />
        {/* Slight turn of the head towards the viewer's right. */}
        <path fill={CREAM} strokeWidth="1.9" d="M75 9Q75 4 80 4Q85 4 85 9L86 11.6L85 12L84.4 15Q82 17 78 14.8Q75 13 75 9Z" />
        <path fill={INK} d="M75.6 12C72 7 76 2 81 3.8Q84 4.6 86 3.8Q86.8 8 79.5 8L78 11Q76 9 75.6 12Z" />
        <circle cx="82.6" cy="10.4" r=".85" fill={INK} stroke="none" />
        <path d="M81.6 12.9Q82.6 13.7 83.6 13.1" strokeWidth=".8" />
        <Details />
      </g>
    </svg>
  );
}
