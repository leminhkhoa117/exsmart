import StationDoc from './art/StationDoc.jsx';
import StationTinh from './art/StationTinh.jsx';
import StationDo from './art/StationDo.jsx';
import StationPlan from './art/StationPlan.jsx';
import { INK } from './art/palette.js';
import './StationArt.css';

const scenes = [
  [StationDoc, '#ffe58b'],
  [StationTinh, '#dacaff'],
  [StationDo, '#bce5ff'],
  [StationPlan, '#b8edc8'],
];

export default function StationArt({ station }) {
  const [Sketch, wash] = scenes[station] ?? scenes[0];
  return (
    <div className="station-art" aria-hidden="true">
      <svg viewBox="0 0 240 120" fill="none">
        <path
          fill={wash}
          fillOpacity=".86"
          transform={station % 2 ? 'translate(240 0) scale(-1 1)' : undefined}
          d="M4 65C1 37 30 23 64 21C94 19 110 0 144 4C173 8 169 21 203 24C241 28 248 73 216 90C180 110 159 97 130 108C97 121 74 116 56 105C39 95 8 98 4 65Z"
        />
        <path className="station-rays" stroke={INK} strokeWidth="2.2" strokeLinecap="round"
          d="M11 47l-8 -3 M14 40l-5 -7 M13 54l-6 2 M230 80l7 -3 M230 86l5 2" />
      </svg>
      <Sketch />
    </div>
  );
}
