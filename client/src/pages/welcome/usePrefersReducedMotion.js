import { useEffect, useState } from 'react';

/**
 * matchMedia dang hook. Tu viet thay vi import useReducedMotion tu
 * motion/react de chunk Welcome khong keo runtime motion (TiltDeck/Stack
 * da bi loai bo khoi trang nay). Hanh vi theo Task B muc 2.3: reduced-motion
 * nghia la luong chuyen dong = 0 (snap tuc thi), khong giam bien do.
 */
const QUERY = '(prefers-reduced-motion: reduce)';

export function usePrefersReducedMotion() {
  const [reduced, setReduced] = useState(
    () => typeof window !== 'undefined' && window.matchMedia(QUERY).matches,
  );

  useEffect(() => {
    const media = window.matchMedia(QUERY);
    const onChange = (event) => setReduced(event.matches);
    setReduced(media.matches);
    media.addEventListener('change', onChange);
    return () => media.removeEventListener('change', onChange);
  }, []);

  return reduced;
}
