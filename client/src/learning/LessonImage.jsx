import { useEffect, useRef, useState } from 'react';
import { Icon } from '../components/ui.jsx';

/** Ảnh minh hoạ bài học: bấm để mở lightbox — cuộn để zoom, kéo để pan, Esc để đóng. */
export default function LessonImage({ image, eager = false }) {
  const [expanded, setExpanded] = useState(false);
  const [scale, setScale] = useState(1);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const dragRef = useRef(null);

  const resetZoom = () => {
    setScale(1);
    setOffset({ x: 0, y: 0 });
  };

  const close = () => {
    setExpanded(false);
    resetZoom();
  };

  useEffect(() => {
    if (!expanded) return undefined;
    const onKey = (event) => {
      if (event.key === 'Escape') close();
      if (event.key === '+' || event.key === '=') setScale((s) => Math.min(6, s * 1.25));
      if (event.key === '-') setScale((s) => Math.max(0.3, s / 1.25));
      if (event.key === '0') resetZoom();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [expanded]);

  useEffect(() => {
    if (!expanded) {
      resetZoom();
    }
  }, [expanded]);

  if (!image?.url) return null;

  const onWheel = (event) => {
    event.preventDefault();
    event.stopPropagation();
    const factor = event.deltaY < 0 ? 1.15 : 1 / 1.15;
    setScale((s) => Math.min(6, Math.max(0.3, s * factor)));
  };

  const onPointerDown = (event) => {
    if (scale <= 1) return;
    dragRef.current = {
      startX: event.clientX,
      startY: event.clientY,
      startOffsetX: offset.x,
      startOffsetY: offset.y,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event) => {
    if (!dragRef.current) return;
    const dx = event.clientX - dragRef.current.startX;
    const dy = event.clientY - dragRef.current.startY;
    setOffset({
      x: dragRef.current.startOffsetX + dx,
      y: dragRef.current.startOffsetY + dy,
    });
  };

  const onPointerUp = () => {
    dragRef.current = null;
  };

  const zoomPercent = Math.round(scale * 100);

  return (
    <>
      <figure className="my-4">
        <button
          type="button"
          onClick={() => setExpanded(true)}
          className="group block mx-auto w-full max-w-full sm:max-w-[480px] rounded-lg border border-line bg-paper-2/50 p-2 transition-colors hover:border-line-strong dark:border-white/10 dark:bg-white/[0.03] dark:hover:border-white/20"
          title="Bấm để phóng to"
        >
          <img
            src={image.url}
            alt={image.caption || 'Minh hoạ bài học'}
            loading={eager ? "eager" : "lazy"}
            className="mx-auto max-h-[300px] sm:max-h-[380px] lg:max-h-[420px] w-auto max-w-full rounded-md object-contain"
          />
          <span className="mt-1.5 flex items-center justify-center gap-1 text-[11px] font-medium uppercase tracking-wide text-slate-500 opacity-0 transition-opacity group-hover:opacity-100 dark:text-slate-400">
            <Icon name="search" className="h-3 w-3" />
            Bấm để phóng to
          </span>
        </button>
        <figcaption className="mx-auto mt-1.5 max-w-[480px] text-center text-[11px] leading-relaxed text-slate-500 dark:text-slate-400">
          <span className="font-medium text-slate-500 dark:text-slate-400">{image.caption}</span>
          {image.source && (
            <>
              {' · '}
              <span>
                Nguồn: {image.source}
                {image.sourceUrl && (
                  <>
                    {' '}
                    (
                    <a
                      href={image.sourceUrl}
                      target="_blank"
                      rel="noreferrer"
                      className="underline underline-offset-2"
                    >
                      xem
                    </a>
                    )
                  </>
                )}{' '}
                — {image.license}
              </span>
            </>
          )}
        </figcaption>
      </figure>

      {/* Lightbox zoomable: cuộn để zoom, kéo để pan, Esc để đóng */}
      {expanded && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/90"
          role="dialog"
          aria-modal="true"
          aria-label={image.caption || 'Ảnh minh hoạ phóng to'}
          onClick={close}
          onWheel={onWheel}
        >
          {/* Thanh công cụ zoom */}
          <div
            className="absolute top-4 right-4 z-10 flex items-center gap-1 rounded-lg border border-white/15 bg-black/60 px-2 py-1 backdrop-blur-sm"
            onClick={(e) => e.stopPropagation()}
          >
            <button
              type="button"
              className="grid h-7 w-7 place-items-center rounded text-white/70 transition hover:bg-white/15 hover:text-white"
              onClick={() => setScale((s) => Math.max(0.3, s / 1.25))}
              title="Thu nhỏ (−)"
            >
              −
            </button>
            <span className="min-w-[48px] text-center font-mono text-xs font-semibold tabular-nums text-white/80">
              {zoomPercent}%
            </span>
            <button
              type="button"
              className="grid h-7 w-7 place-items-center rounded text-white/70 transition hover:bg-white/15 hover:text-white"
              onClick={() => setScale((s) => Math.min(6, s * 1.25))}
              title="Phóng to (+)"
            >
              +
            </button>
            <span className="mx-1 h-4 w-px bg-white/15" />
            <button
              type="button"
              className="grid h-7 w-7 place-items-center rounded text-[11px] font-bold text-white/70 transition hover:bg-white/15 hover:text-white"
              onClick={resetZoom}
              title="Vừa màn hình (0)"
            >
              FIT
            </button>
            <span className="mx-1 h-4 w-px bg-white/15" />
            <button
              type="button"
              className="grid h-7 w-7 place-items-center rounded text-white/70 transition hover:bg-white/15 hover:text-white"
              onClick={close}
              title="Đóng (Esc)"
            >
              <Icon name="lock" className="h-3.5 w-3.5 rotate-45" />
            </button>
          </div>

          {/* Vùng ảnh: kéo để pan khi zoom > 1 */}
          <div
            className="flex max-h-full max-w-full items-center justify-center overflow-hidden"
            style={{ cursor: scale > 1 ? 'grab' : 'default' }}
            onClick={(e) => e.stopPropagation()}
            onPointerDown={onPointerDown}
            onPointerMove={onPointerMove}
            onPointerUp={onPointerUp}
            onPointerLeave={onPointerUp}
          >
            <img
              src={image.url}
              alt={image.caption || 'Minh hoạ bài học'}
              draggable={false}
              className="max-h-[85vh] max-w-full select-none rounded-lg transition-transform duration-150 ease-out"
              style={{
                transform: `scale(${scale}) translate(${offset.x / scale}px, ${offset.y / scale}px)`,
                cursor: scale > 1 ? (dragRef.current ? 'grabbing' : 'grab') : 'default',
              }}
            />
          </div>

          {/* Hint + caption */}
          <div
            className="pointer-events-none absolute bottom-4 left-1/2 w-full max-w-[480px] -translate-x-1/2 px-4 text-center"
            onClick={(e) => e.stopPropagation()}
          >
            <p className="text-[11px] leading-relaxed text-white/50">
              {image.caption}
              <br />
              <span className="text-[11px] text-white/30">
                Cuộn chuột để zoom · Kéo để di chuyển · Esc để đóng
              </span>
            </p>
          </div>
        </div>
      )}
    </>
  );
}
