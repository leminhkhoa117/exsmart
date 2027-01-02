import { useRef, useState } from 'react';
import { STATIONS } from './journeyData.js';
import { useIdleVisible } from './useIdleVisible.js';
import { usePrefersReducedMotion } from './usePrefersReducedMotion.js';
import { CalculatorMock, PlanMock, ResearchMock, TrackingMock } from './mocks.jsx';
import StationArt from './StationArt.jsx';
import StationTabs from './StationTabs.jsx';
import './JourneyMap.css';

const examples = [ResearchMock, CalculatorMock, TrackingMock, PlanMock];
const notes = ['Tìm bài gốc', 'Theo hồ sơ', 'Xem xu hướng', 'Lịch tuần'];

function Arrow({ back = false }) {
  return (
    <svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor"
      strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round">
      <path transform={back ? 'rotate(180 12 12)' : undefined} d="M4 12h16m-7-7 7 7-7 7" />
    </svg>
  );
}

export default function JourneyMap() {
  const root = useRef(null);
  const dialog = useRef(null);
  const touch = useRef(null);
  const visible = useIdleVisible(root, { rootMargin: '0px' });
  const reduced = usePrefersReducedMotion();
  const [auto, setAuto] = useState(true);
  const [station, setStation] = useState(0);
  const [direction, setDirection] = useState(1);
  const current = STATIONS[station];
  const Example = examples[station];
  const playing = auto && !reduced;

  function select(index, sign = Math.sign(index - station)) {
    setAuto(false);
    if (station === index) return;
    setDirection(sign);
    setStation(index);
  }

  function step(delta) {
    select((station + delta + STATIONS.length) % STATIONS.length, delta);
  }

  function swipe(event) {
    const start = touch.current;
    touch.current = null;
    if (!start) return;
    const dx = event.clientX - start.x;
    if (Math.abs(dx) > Math.max(42, Math.abs(event.clientY - start.y) * 1.5)) step(dx < 0 ? 1 : -1);
  }

  return (
    <section ref={root} aria-label="Hành trình huấn luyện" className="journey"
      data-idle={visible ? 'run' : 'pause'} style={{ '--direction': direction }}>
      <StationTabs station={station} onSelect={select} />
      <div className="journey-sheet"
        onPointerDown={event => {
          if (event.pointerType === 'mouse' || !event.isPrimary) return;
          touch.current = { x: event.clientX, y: event.clientY };
          event.currentTarget.setPointerCapture(event.pointerId);
        }}
        onPointerCancel={() => { touch.current = null; }}
        onPointerUp={swipe}>
        <div className="journey-scene" key={station}>
          <StationArt station={station} />
          <div className="journey-note" aria-hidden="true">
            {notes[station]}
            <svg viewBox="0 0 92 52" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round">
              <path pathLength="1" d="M86 4Q78 42 7 39m10-10L5 39l13 9" />
            </svg>
          </div>
        </div>
      </div>
      <div className="journey-bottom">
        <div className="journey-pages" aria-live={playing ? 'off' : 'polite'} aria-atomic="true">
          {STATIONS.map((page, i) => (
            <div className="journey-caption" key={page.id} aria-hidden={i !== station}>
              <h2>{page.title}</h2>
              <p>{page.text}</p>
            </div>
          ))}
        </div>
        <div className="journey-controls">
          <button className="journey-example" type="button" aria-haspopup="dialog" onClick={() => {
            setAuto(false);
            dialog.current.showModal();
          }}>
            Xem ví dụ <Arrow />
          </button>
          {!reduced && (
            <button type="button" className="journey-play" aria-label={playing ? 'Tạm dừng tự chạy' : 'Tự chạy'}
              onClick={() => setAuto(!auto)}>
              <svg viewBox="0 0 20 20" width="18" height="18" aria-hidden="true">
                <path fill="currentColor" d={playing ? 'M5 3h3.5v14H5zM12 3h3.5v14H12z' : 'M5 2 18 10 5 18Z'} />
              </svg>
            </button>
          )}
          <span className="journey-count">0{station + 1} / 04</span>
          <button className="journey-round" type="button" aria-label="Trạm trước" onClick={() => step(-1)}><Arrow back /></button>
          <button className="journey-round" type="button" aria-label="Trạm tiếp theo" onClick={() => step(1)}><Arrow /></button>
        </div>
      </div>
      {playing && (
        <div key={station} className="journey-timer" onAnimationEnd={() => {
          setDirection(1);
          setStation((station + 1) % STATIONS.length);
        }} />
      )}
      <dialog ref={dialog} aria-label={`Ví dụ: ${current.title}`} className="journey-dialog"
        onClick={event => { if (event.target === event.currentTarget) dialog.current.close(); }}>
        <Example />
        <button className="journey-round" type="button" aria-label="Đóng ví dụ" onClick={() => dialog.current.close()}>×</button>
      </dialog>
    </section>
  );
}
