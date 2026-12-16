import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { STATIONS } from './journeyData.js';
import { useIdleVisible } from './useIdleVisible.js';
import { usePrefersReducedMotion } from './usePrefersReducedMotion.js';
import { GymScene } from './gymArt.jsx';
import { CalculatorMock, PlanMock, ResearchMock, TrackingMock } from './mocks.jsx';

/**
 * JourneyMap ban "so tay": khung giay + muc den + doodle. Logic giu nguyen
 * (radio + slider dong bo, marker tween bang rAF, autoplay dung sau tuong tac,
 * pause off-screen, reduced-motion snap).
 */

const MOCKS = [ResearchMock, CalculatorMock, TrackingMock, PlanMock];

function easeInOutCubic(t) {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
}

export default function JourneyMap() {
  const [station, setStation] = useState(0);
  const [autoOn, setAutoOn] = useState(true);
  const [hovered, setHovered] = useState(false);
  const [focused, setFocused] = useState(false);
  const reduced = usePrefersReducedMotion();

  const rootRef = useRef(null);
  const pathRef = useRef(null);
  const progressPathRef = useRef(null);
  const pinRef = useRef(null);
  const rafRef = useRef(0);
  const progressRef = useRef(0);
  const lengthRef = useRef(0);
  const directionRef = useRef(1);
  const stationLensRef = useRef([0, 0, 0, 0]);

  const idle = useIdleVisible(rootRef);

  const updateMarker = useCallback((p) => {
    const path = pathRef.current;
    const pin = pinRef.current;
    if (!path || !pin) return;
    const total = lengthRef.current || path.getTotalLength();
    lengthRef.current = total;
    const clamped = Math.min(3, Math.max(0, p));
    const lens = stationLensRef.current;
    const aligned = lens.length === 4 && lens[3] > lens[0];
    const lo = Math.min(2, Math.floor(clamped));
    const frac = clamped - lo;
    const dist = aligned ? lens[lo] + (lens[lo + 1] - lens[lo]) * frac : (clamped / 3) * total;
    const point = path.getPointAtLength(dist);
    pin.setAttribute('transform', 'translate(' + point.x.toFixed(2) + ' ' + point.y.toFixed(2) + ')');
    const progressPath = progressPathRef.current;
    if (progressPath) {
      progressPath.style.strokeDasharray = String(total);
      progressPath.style.strokeDashoffset = String(total - dist);
    }
  }, []);

  const cancelTween = useCallback(() => {
    if (rafRef.current) cancelAnimationFrame(rafRef.current);
    rafRef.current = 0;
  }, []);

  const goToStation = useCallback(
    (next, fromUser) => {
      const target = Math.min(3, Math.max(0, next));
      if (fromUser) setAutoOn(false);
      cancelTween();
      setStation(target);
      if (reduced) {
        progressRef.current = target;
        updateMarker(target);
        return;
      }
      const from = progressRef.current;
      const delta = target - from;
      if (Math.abs(delta) < 0.001) {
        updateMarker(target);
        return;
      }
      const duration = 260 * Math.abs(delta);
      const startedAt = performance.now();
      const step = (now) => {
        const t = Math.min(1, (now - startedAt) / duration);
        progressRef.current = from + delta * easeInOutCubic(t);
        updateMarker(progressRef.current);
        if (t < 1) rafRef.current = requestAnimationFrame(step);
      };
      rafRef.current = requestAnimationFrame(step);
    },
    [cancelTween, reduced, updateMarker],
  );

  useLayoutEffect(() => {
    const path = pathRef.current;
    if (path) {
      const total = path.getTotalLength();
      lengthRef.current = total;
      // Do do dai tren path tai vi tri x cua tung tram: marker luon nam ngay duoi chip tram.
      const samples = 160;
      const pts = [];
      for (let i = 0; i <= samples; i += 1) {
        const len = (i / samples) * total;
        const pt = path.getPointAtLength(len);
        pts.push({ len, x: pt.x });
      }
      const lens = STATIONS.map((st) => {
        const targetX = (parseFloat(st.left) / 100) * 960;
        let best = pts[0];
        let bestD = Infinity;
        for (const s of pts) {
          const d = Math.abs(s.x - targetX);
          if (d < bestD) { bestD = d; best = s; }
        }
        return best.len;
      });
      lens[0] = 0;
      lens[3] = total;
      stationLensRef.current = lens;
    }
    updateMarker(progressRef.current);
  }, [updateMarker]);

  useEffect(() => cancelTween, [cancelTween]);

  useEffect(() => {
    if (idle) return;
    cancelTween();
    progressRef.current = station;
    updateMarker(station);
  }, [idle, station, cancelTween, updateMarker]);

  const shouldAutoplay = autoOn && idle && !hovered && !focused && !reduced;
  useEffect(() => {
    if (!shouldAutoplay) return undefined;
    const timer = setTimeout(() => {
      let next = station + directionRef.current;
      if (next > 3) {
        directionRef.current = -1;
        next = station - 1;
      } else if (next < 0) {
        directionRef.current = 1;
        next = station + 1;
      }
      goToStation(next, false);
    }, 3400);
    return () => clearTimeout(timer);
  }, [shouldAutoplay, station, goToStation]);

  const current = STATIONS[station];
  const autoplayPressed = autoOn && !reduced;

  return (
    <section
      ref={rootRef}
      data-idle={idle ? 'run' : 'pause'}
      aria-label="Hành trình huấn luyện: Đọc, Tính, Đo, Lên plan"
      onPointerEnter={() => setHovered(true)}
      onPointerLeave={() => setHovered(false)}
      onFocus={() => setFocused(true)}
      onBlur={() => setFocused(false)}
      className="sketch-card min-w-0 p-4 text-[#1e1d1b] sm:p-5"
    >
      <div className="flex flex-wrap items-center justify-between gap-2 px-1 pb-2">
        <p className="font-mono text-[11px] font-bold uppercase tracking-[0.16em] text-[#1e1d1b]">
          Gym × Lab — sổ tay 4 trạm
        </p>
        <p aria-hidden="true" className="font-mono text-[11px] font-bold uppercase tracking-[0.16em] text-[#1e1d1b]/60">
          {'0' + (station + 1)} / 04
        </p>
      </div>

      <div className="relative w-full" style={{ aspectRatio: '960 / 330' }}>
        <GymScene pathRef={pathRef} progressPathRef={progressPathRef} pinRef={pinRef} />
        <fieldset className="absolute inset-0 m-0 border-0 p-0">
          <legend className="sr-only">Hành trình: chọn bước</legend>
          {STATIONS.map((s, index) => {
            const active = station === index;
            return (
              <label
                key={s.id}
                style={{ left: 'clamp(32px, ' + s.left + ', calc(100% - 32px))', top: s.top, transform: 'translate(-50%, -50%)' }}
                className="absolute flex min-h-11 min-w-11 cursor-pointer items-center justify-center"
              >
                <input
                  type="radio"
                  name="welcome-journey"
                  className="peer sr-only"
                  checked={active}
                  onChange={() => goToStation(index, true)}
                  aria-label={'Bước ' + (index + 1) + ' trong 4: ' + s.title}
                />
                <span
                  aria-hidden="true"
                  className={
                    'grid h-11 min-w-11 place-items-center whitespace-nowrap rounded-full border-2 border-[#1e1d1b] px-2 font-mono text-[12px] font-bold uppercase tracking-[0.06em] shadow-[2px_2px_0_#1e1d1b] transition-transform peer-focus-visible:outline peer-focus-visible:outline-[3px] peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[#1e1d1b] sm:h-auto sm:px-3 sm:py-1.5 sm:text-[11px] ' +
                    (active ? 'scale-105 bg-[#ffd84d] text-[#1e1d1b]' : 'bg-[#fffdf6] text-[#1e1d1b]/75')
                  }
                >
                  <span className="sm:hidden">{index + 1}</span>
                  <span className="hidden sm:inline">{index + 1} · {s.short}</span>
                </span>
              </label>
            );
          })}
        </fieldset>
      </div>

      <div className="mt-4 grid gap-5 lg:grid-cols-[0.85fr_1.15fr] lg:items-start">
        <div className="min-w-0">
          <p aria-hidden="true" className="sketch-hand text-[26px] leading-[1.15] text-[#ff6b5a]">
            {current.mono}
          </p>
          <span className="sr-only" aria-live="polite" aria-atomic="true">
            {'Trạm ' + (station + 1) + ' trong 4: ' + current.title}
          </span>
          <h3 className="mt-1 text-[24px] font-black uppercase leading-[1.12] tracking-[-0.01em] text-[#1e1d1b] sm:text-[28px]">
            {current.title}
          </h3>
          <p className="mt-2 max-w-[46ch] text-[13.5px] leading-relaxed text-[#1e1d1b]/75">{current.text}</p>
          <p className="mt-2 font-mono text-[11px] font-bold uppercase tracking-[0.08em] text-[#1e1d1b]/60">{current.chips}</p>

          <div className="mt-4 flex items-center gap-3">
            <label className="sr-only" htmlFor="journey-range">Hành trình huấn luyện</label>
            <input
              id="journey-range"
              type="range"
              min={0}
              max={3}
              step={1}
              value={station}
              onChange={(event) => goToStation(Number(event.target.value), true)}
              aria-label="Hành trình huấn luyện"
              aria-valuetext={'Bước ' + (station + 1) + ' trong 4: ' + current.title}
              className="doodle-range min-h-11 min-w-0 flex-1"
              style={{ '--p': station / 3 }}
            />
            <button
              type="button"
              className="sketch-btn min-h-11 shrink-0 bg-[#ffd84d] px-4 py-2 text-[12px] font-black uppercase tracking-wide text-[#1e1d1b] disabled:cursor-not-allowed disabled:opacity-50"
              aria-pressed={autoplayPressed}
              disabled={reduced}
              onClick={() => setAutoOn((value) => !value)}
            >
              {autoplayPressed ? 'Tạm dừng' : 'Tự chạy'}
            </button>
          </div>
          <p className="mt-1 font-mono text-[10.5px] uppercase tracking-[0.1em] text-[#1e1d1b]/60">
            Kéo hoặc dùng phím ← → để đổi trạm
          </p>

          <div className="mt-5 inline-block max-w-[250px] -rotate-2 rounded-lg border-2 border-[#1e1d1b] bg-[#fffdf6] px-3.5 py-2.5 shadow-[3px_3px_0_rgba(30,29,27,0.9)]">
            <p className="sketch-hand text-[22px] leading-tight text-[#1e1d1b]">
              “Đo lại sau 2 tuần — đừng đổi 3 thứ cùng lúc.”
            </p>
            <div className="mt-1 flex items-center gap-1.5">
              <span className="h-2 w-2 rounded-full bg-[#ff6b5a]" />
              <span className="h-2 w-2 rounded-full bg-[#ffd84d]" />
              <span className="h-2 w-2 rounded-full bg-[#9bd770]" />
            </div>
          </div>
        </div>

        <div className="relative grid min-w-0" aria-label={'Chi tiết trạm: ' + current.title}>
          {MOCKS.map((Mock, index) => (
            <div
              key={STATIONS[index].id}
              aria-hidden={index === station ? undefined : true}
              className={'station-detail col-start-1 row-start-1 ' + (index === station ? 'is-active' : '')}
            >
              <Mock />
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
