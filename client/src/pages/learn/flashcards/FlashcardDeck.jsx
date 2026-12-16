import { useEffect, useRef, useState } from 'react';
import clsx from 'clsx';
import { Icon } from '../../../components/ui.jsx';
import { QUALITY_LABELS } from '@shared/learning/sm2.js';

const TONE_CLASSES = {
  danger: 'bg-[#ffe1db] text-[#a02c1c] dark:bg-[#ff6b5a]/20 dark:text-[#ffb4a2]',
  warning: 'bg-[#fff3c4] text-[#7a5200] dark:bg-[#ffd84d]/20 dark:text-[#ffe08a]',
  info: 'bg-[#e0f2fd] text-slate-700 dark:bg-[#7fc8f8]/20 dark:text-[#bfe6fd]',
  success: 'bg-[#e9f6dc] text-[#2c6a43] dark:bg-[#9bd770]/20 dark:text-[#a9dcb9]',
};

function prefersReducedMotion() {
  return typeof window !== 'undefined' && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/**
 * Chồng thẻ thật: thẻ sau xếp lệch phía dưới, thẻ trên lật 3D khi bấm/Space,
 * nghiêng theo con trỏ, kéo sang phải = nhớ tốt / trái = quên khi đã lật,
 * phím 1-5 chấm theo QUALITY_LABELS, thẻ bay ra khi chấm.
 */
export default function FlashcardDeck({ queue, current, onReview, reviewPending }) {
  const [flipped, setFlipped] = useState(false);
  const [tilt, setTilt] = useState({ x: 0, y: 0 });
  const [dragDx, setDragDx] = useState(0);
  const [exiting, setExiting] = useState(null);
  const dragStartRef = useRef(null);
  const dragMovedRef = useRef(false);
  const gradeTimerRef = useRef(null);
  const resetTimerRef = useRef(null);

  const currentId = current?._id;

  useEffect(() => {
    setFlipped(false);
    setTilt({ x: 0, y: 0 });
    setDragDx(0);
    setExiting(null);
    dragStartRef.current = null;
    dragMovedRef.current = false;
  }, [currentId]);

  useEffect(() => {
    return () => {
      window.clearTimeout(gradeTimerRef.current);
      window.clearTimeout(resetTimerRef.current);
    };
  }, []);

  if (!current) return null;

  const grade = (quality) => {
    if (reviewPending || exiting) return;
    if (prefersReducedMotion()) {
      onReview(quality);
      return;
    }
    setExiting(quality >= 3 ? 'right' : 'left');
    gradeTimerRef.current = window.setTimeout(() => onReview(quality), 300);
    // Lỗi mạng/chậm: thẻ tự quay lại vị trí để thử lại thay vì kẹt ngoài màn hình.
    resetTimerRef.current = window.setTimeout(() => setExiting(null), 1200);
  };

  const toggleFlip = () => {
    if (dragMovedRef.current) {
      dragMovedRef.current = false;
      return;
    }
    if (!exiting) setFlipped((v) => !v);
  };

  const onPointerDown = (event) => {
    if (exiting) return;
    dragStartRef.current = { x: event.clientX, id: event.pointerId };
    dragMovedRef.current = false;
    event.currentTarget.setPointerCapture?.(event.pointerId);
  };

  const onPointerMove = (event) => {
    const start = dragStartRef.current;
    const rect = event.currentTarget.getBoundingClientRect();
    if (!start) {
      if (prefersReducedMotion()) return;
      setTilt({
        x: ((event.clientX - rect.left) / rect.width - 0.5) * 2,
        y: ((event.clientY - rect.top) / rect.height - 0.5) * 2,
      });
      return;
    }
    const dx = event.clientX - start.x;
    if (Math.abs(dx) > 8) dragMovedRef.current = true;
    setDragDx(dx);
  };

  const endDrag = () => {
    const dx = dragDx;
    dragStartRef.current = null;
    setDragDx(0);
    if (!dragMovedRef.current) return;
    if (flipped && Math.abs(dx) > 90) grade(dx > 0 ? 4 : 0);
  };

  const onKeyDown = (event) => {
    if (event.key === ' ' || event.key === 'Enter') {
      event.preventDefault();
      toggleFlip();
      return;
    }
    if (!flipped) return;
    const num = Number.parseInt(event.key, 10);
    if (num >= 1 && num <= QUALITY_LABELS.length) {
      grade(QUALITY_LABELS[num - 1].value);
    } else if (event.key === 'ArrowRight') grade(4);
    else if (event.key === 'ArrowLeft') grade(0);
  };

  const tiltTransform =
    'translateX(' + dragDx + 'px) rotate(' + dragDx * 0.045 + 'deg) rotateX(' + tilt.y * -4 + 'deg) rotateY(' + tilt.x * 5 + 'deg)';
  const behind = queue.slice(1, 3);

  return (
    <div>
      <div
        className="fc-scene relative mx-auto h-[330px] max-w-xl select-none sm:h-[360px]"
        tabIndex={0}
        role="button"
        aria-label={flipped ? 'Mặt sau thẻ. Nhấn Space để lật lại, phím 1 đến 5 để chấm mức nhớ.' : 'Mặt trước thẻ. Nhấn Space hoặc bấm để lật xem đáp án.'}
        onKeyDown={onKeyDown}
        onPointerLeave={() => { if (!dragStartRef.current) setTilt({ x: 0, y: 0 }); }}
      >
        {behind.map((card, i) => (
          <div
            key={card._id}
            aria-hidden="true"
            className="book-paper absolute inset-0 rounded-[20px] border-2 border-[#1e1d1b] dark:border-[#f3ecdb]"
            style={{ transform: 'translateY(' + (10 + i * 9) + 'px) rotate(' + (i === 0 ? 1.4 : -1.2) + 'deg) scale(' + (0.975 - i * 0.02) + ')', opacity: 1 - i * 0.25 }}
          >
            <p className="truncate px-6 pt-6 text-center text-sm font-bold text-slate-400 dark:text-slate-500">{card.front}</p>
          </div>
        ))}

        <div
          className={clsx('fc-tilt fc-enter absolute inset-0 cursor-pointer', exiting === 'right' && 'fc-exit-right', exiting === 'left' && 'fc-exit-left')}
          style={{ transform: tiltTransform, ['--fc-dx']: dragDx + 'px', ['--fc-rot']: dragDx * 0.045 + 'deg' }}
          onClick={toggleFlip}
          onPointerDown={onPointerDown}
          onPointerMove={onPointerMove}
          onPointerUp={endDrag}
          onPointerCancel={endDrag}
        >
          {dragDx > 45 && flipped && (
            <span className="pointer-events-none absolute right-4 top-4 z-10 rotate-6 rounded border-2 border-[#2c6a43] bg-[#e9f6dc] px-2 py-0.5 font-mono text-[11px] font-black uppercase text-[#2c6a43] dark:border-[#a9dcb9] dark:bg-[#9bd770]/20 dark:text-[#a9dcb9]">Nhớ tốt</span>
          )}
          {dragDx < -45 && flipped && (
            <span className="pointer-events-none absolute left-4 top-4 z-10 -rotate-6 rounded border-2 border-[#a02c1c] bg-[#ffe1db] px-2 py-0.5 font-mono text-[11px] font-black uppercase text-[#a02c1c] dark:border-[#ffb4a2] dark:bg-[#ff6b5a]/20 dark:text-[#ffb4a2]">Quên</span>
          )}
          <div className="fc-flip relative h-full w-full" style={{ transform: flipped ? 'rotateY(180deg)' : 'rotateY(0deg)' }}>
            <div className="fc-face fc-shadow-edge book-paper absolute inset-0 flex flex-col rounded-[20px] border-2 border-[#1e1d1b] px-6 py-5 text-center dark:border-[#f3ecdb]">
              <div className="flex items-center justify-between gap-2">
                <span className="badge">Thẻ đến hạn · còn {queue.length}</span>
                <span className="font-mono text-[10px] uppercase tracking-wide text-slate-500 dark:text-slate-400">Mặt trước</span>
              </div>
              <div className="flex min-h-0 flex-1 items-center justify-center overflow-y-auto py-4">
                <p className="whitespace-pre-wrap break-words text-[20px] font-extrabold leading-snug text-slate-900 dark:text-white sm:text-[24px]">{current.front}</p>
              </div>
              <p className="text-[11px] text-slate-500 dark:text-slate-400">Bấm thẻ hoặc Space để lật · Ease {current.ease} · {current.intervalDays} ngày · reps {current.reps}</p>
            </div>
            <div className="fc-face fc-face-back fc-shadow-edge book-paper absolute inset-0 flex flex-col rounded-[20px] border-2 border-[#1e1d1b] px-6 py-5 text-center dark:border-[#f3ecdb]">
              <div className="flex items-center justify-between gap-2">
                <span className="badge badge-success">Đáp án</span>
                <span className="font-mono text-[10px] uppercase tracking-wide text-slate-500 dark:text-slate-400">Mặt sau</span>
              </div>
              <div className="flex min-h-0 flex-1 items-center justify-center overflow-y-auto py-4">
                <p className="whitespace-pre-wrap break-words text-[16px] leading-relaxed text-slate-700 dark:text-slate-200">{current.back}</p>
              </div>
              <p className="text-[11px] text-slate-500 dark:text-slate-400">Kéo thẻ sang phải nếu nhớ tốt, sang trái nếu quên — hoặc bấm nút/phím 1-5 bên dưới.</p>
            </div>
          </div>
        </div>
      </div>

      {flipped ? (
        <div className="mx-auto mt-6 max-w-xl text-center">
          <p className="text-xs text-slate-500 dark:text-slate-400">Bạn nhớ thẻ này ở mức nào?</p>
          <div className="mt-2 flex flex-wrap justify-center gap-2">
            {QUALITY_LABELS.map((item, i) => (
              <button
                key={item.value}
                type="button"
                className={clsx('btn-secondary !px-3 !py-1.5 text-xs', TONE_CLASSES[item.tone])}
                disabled={reviewPending || Boolean(exiting)}
                onClick={() => grade(item.value)}
              >
                <span className="font-mono opacity-60">{i + 1}</span> {item.label}
              </button>
            ))}
          </div>
        </div>
      ) : (
        <p className="mt-6 flex items-center justify-center gap-1.5 text-center text-[11px] text-slate-500 dark:text-slate-400">
          <Icon name="refresh" className="h-3.5 w-3.5" />
          Bấm thẻ (hoặc Space) để lật · sau đó kéo/phím 1-5 để chấm theo SM-2
        </p>
      )}
    </div>
  );
}
