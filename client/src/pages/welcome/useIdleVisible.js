import { useEffect, useState } from 'react';

/**
 * Idle-visible gate cho illustration loop + autoplay (Task B muc 2.4, Task D muc 2.2).
 * Tra true chi khi phan tu dang trong viewport (IntersectionObserver) va tab
 * dang hien (document.hidden). Component tieu thu dat data-idle="run|pause"
 * len wrapper; CSS [data-idle="pause"] .idle-loop { animation-play-state: paused }
 * se dung moi vong lap CSS. JS autoplay/tween phai tu dung khi false —
 * khong chi dat velocity = 0 nhu InfiniteSpiral cu (rAF van chay).
 */
export function useIdleVisible(ref, { threshold = 0.12, rootMargin = '80px 0px 80px 0px' } = {}) {
  const [intersecting, setIntersecting] = useState(true);
  const [documentVisible, setDocumentVisible] = useState(
    typeof document === 'undefined' ? true : !document.hidden,
  );

  useEffect(() => {
    const el = ref.current;
    if (!el || typeof IntersectionObserver === 'undefined') return undefined;

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) setIntersecting(entry.isIntersecting);
      },
      { threshold, rootMargin },
    );
    observer.observe(el);

    const onVisibility = () => setDocumentVisible(!document.hidden);
    document.addEventListener('visibilitychange', onVisibility);
    return () => {
      observer.disconnect();
      document.removeEventListener('visibilitychange', onVisibility);
    };
  }, [ref, threshold, rootMargin]);

  return intersecting && documentVisible;
}
