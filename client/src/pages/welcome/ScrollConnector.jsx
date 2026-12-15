import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useIdleVisible } from './useIdleVisible.js';

/**
 * ScrollConnector — duong cham noi giua cac section, ve dan khi vao viewport
 * (Task D muc 3: IO + CSS transition, khong dung GSAP ScrollTrigger scrub).
 * Dot-march idle-loop chi chay khi on-screen (data-idle), drawing mot lan
 * roi dung o trang thai hoan chinh. Reduced-motion: CSS ep ve duong day du.
 */

const CONNECTOR_D = 'M24 2 C36 22 12 34 24 48 C36 62 12 74 24 94';

export default function ScrollConnector() {
  const rootRef = useRef(null);
  const pathRef = useRef(null);
  const [length, setLength] = useState(0);
  const [drawn, setDrawn] = useState(false);
  const idle = useIdleVisible(rootRef, { threshold: 0.35, rootMargin: '0px 0px -10% 0px' });

  useLayoutEffect(() => {
    if (pathRef.current) setLength(pathRef.current.getTotalLength());
  }, []);

  useEffect(() => {
    if (idle) setDrawn(true);
  }, [idle]);

  return (
    <div ref={rootRef} data-idle={idle ? 'run' : 'pause'} aria-hidden="true" className="flex justify-center py-1">
      <svg viewBox="0 0 48 96" className="h-10 w-5 sm:h-14 sm:w-7" fill="none">
        <path d={CONNECTOR_D} stroke="#1e1d1b" strokeOpacity="0.45" strokeWidth="1.5" strokeLinecap="round" strokeDasharray="0.1 7" className="idle-loop protocol-dash" style={{ animationDuration: '6s' }} />
        <path
          ref={pathRef}
          d={CONNECTOR_D}
          style={{ stroke: '#ff6b5a', strokeDasharray: length || undefined, strokeDashoffset: drawn ? 0 : length }}
          strokeWidth="2"
          strokeLinecap="round"
          className="connector-progress"
        />
      </svg>
    </div>
  );
}
