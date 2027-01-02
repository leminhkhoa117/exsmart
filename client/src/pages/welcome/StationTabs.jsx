import { useEffect, useRef } from 'react';
import { STATIONS } from './journeyData.js';
import './StationTabs.css';

const icons = {
  doc: 'M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14',
  tinh: 'M6 2h12q2 0 2 2v16q0 2-2 2H6q-2 0-2-2V4q0-2 2-2ZM8 6h8v3H8ZM8 13h.2m3.8 0h.2m3.8 0h.2M8 17h.2m3.8 0h.2m3.8 0h.2',
  do: 'M2 13h5l3-10 4 18 3-12 2 4h3',
  plan: 'M8 5H5v17h14V5h-3M8 3h8v4H8ZM8.5 14l2.5 2.5 5-5',
};

export default function StationTabs({ station, onSelect }) {
  const timer = useRef(null);
  const cancelHover = () => clearTimeout(timer.current);
  useEffect(() => () => clearTimeout(timer.current), []);

  function navigate(event, index) {
    cancelHover();
    const count = STATIONS.length;
    const next = {
      ArrowLeft: (index + count - 1) % count,
      ArrowUp: (index + count - 1) % count,
      ArrowRight: (index + 1) % count,
      ArrowDown: (index + 1) % count,
      Home: 0,
      End: count - 1,
    }[event.key];
    if (!Number.isInteger(next)) return;
    event.preventDefault();
    event.currentTarget.parentElement.children[next].focus();
    onSelect(next);
  }

  return (
    <div className="station-tabs" role="radiogroup" aria-label="Chọn chương">
      {STATIONS.map(({ id, short }, index) => (
        <button
          key={id}
          className={`station-tab station-tab--${id}`}
          type="button"
          role="radio"
          aria-checked={station === index}
          tabIndex={station === index ? 0 : -1}
          onKeyDown={event => navigate(event, index)}
          onClick={() => {
            cancelHover();
            onSelect(index);
          }}
          onPointerEnter={event => {
            if (event.pointerType !== 'mouse') return;
            cancelHover();
            timer.current = setTimeout(() => onSelect(index), 150);
          }}
          onPointerLeave={cancelHover}
          onPointerCancel={cancelHover}
        >
          <span className="station-tab__mark" aria-hidden="true">
            {String(index + 1).padStart(2, '0')}
            <svg viewBox="0 0 24 24" width="20" height="20">
              <path d={icons[id]} />
            </svg>
          </span>
          <span className="station-tab__label">
            {short}
            {station === index && (
              <svg aria-hidden="true" viewBox="0 0 80 8" preserveAspectRatio="none">
                <path pathLength="1" d="M2 5Q33 0 78 3Q46 4 20 7" />
              </svg>
            )}
          </span>
        </button>
      ))}
    </div>
  );
}
