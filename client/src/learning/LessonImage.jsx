import { useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../components/ui.jsx';

/** Ảnh minh hoạ bài học: bấm để mở lightbox — cuộn để zoom, kéo để pan, Esc để đóng. */
export default function LessonImage({ image, eager = false }) {
  const [expanded, setExpanded] = useState(false);
  if (!image?.url) return null;

  return (
    <>
      <figure className="my-4">
        <button
          type="button"
          aria-haspopup="dialog"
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
          <span className="mt-1.5 flex items-center justify-center gap-1 text-[11px] font-medium uppercase tracking-wide text-slate-500 dark:text-slate-400">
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

      {expanded && createPortal(
        <ImageViewer image={image} close={() => setExpanded(false)} />,
        document.body,
      )}
    </>
  );
}

const fit = { scale: 1, x: 0, y: 0 };

function zoom(view, factor) {
  const scale = Math.max(1, Math.min(6, view.scale * factor));
  if (scale === 1) return fit;
  return { scale, x: view.x * scale / view.scale, y: view.y * scale / view.scale };
}

// Keep the modal outside the book's translated, clipped CSS columns.
function ImageViewer({ image, close }) {
  const dialog = useRef(null);
  const pointers = useRef(new Map());
  const [view, setView] = useState(fit);

  useLayoutEffect(() => {
    const el = dialog.current;
    el.showModal();
    function wheel(event) {
      event.preventDefault();
      if (event.deltaY) setView(v => zoom(v, event.deltaY < 0 ? 1.15 : 1 / 1.15));
    }
    el.addEventListener('wheel', wheel, { passive: false });
    return () => {
      el.removeEventListener('wheel', wheel);
      el.close();
    };
  }, []);

  function handleKey(event) {
    // Don't let the reader close the book or turn the page behind the image.
    event.stopPropagation();
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.key === '+' || event.key === '=') setView(v => zoom(v, 1.25));
    if (event.key === '-') setView(v => zoom(v, 1 / 1.25));
    if (event.key === '0') setView(fit);
  }

  function move(event) {
    const points = pointers.current;
    const old = points.get(event.pointerId);
    if (!old) return;
    const x = event.clientX;
    const y = event.clientY;
    points.set(event.pointerId, { x, y });
    if (points.size === 2) {
      const other = points.get([...points.keys()].find(id => id !== event.pointerId));
      const distance = Math.hypot(old.x - other.x, old.y - other.y);
      if (distance) setView(v => zoom(v, Math.hypot(x - other.x, y - other.y) / distance));
    } else if (points.size === 1 && view.scale > 1) {
      const { width, height } = event.currentTarget.getBoundingClientRect();
      const clamp = (n, limit) => Math.min(limit, Math.max(-limit, n));
      setView(v => ({
        scale: v.scale,
        x: clamp(v.x + x - old.x, width / 2),
        y: clamp(v.y + y - old.y, height / 2),
      }));
    }
  }

  const button = 'grid h-11 min-w-11 place-items-center rounded-full px-2 text-lg hover:bg-white/15 disabled:opacity-40';
  return (
    <dialog
      ref={dialog}
      className="fixed inset-0 m-0 h-[100dvh] max-h-none w-full max-w-none overflow-hidden bg-black/90 p-0 text-white backdrop:bg-transparent"
      aria-label={image.caption || 'Ảnh minh hoạ phóng to'}
      onKeyDown={handleKey}
      onCancel={event => { event.preventDefault(); close(); }}
      onClick={event => { if (event.target === event.currentTarget) close(); }}
    >
      <div className="absolute inset-x-0 bottom-16 top-20 flex items-center justify-center overflow-hidden" onClick={event => {
        if (event.target === event.currentTarget) close();
      }}>
        <img
          src={image.url}
          alt={image.caption || 'Minh hoạ bài học'}
          draggable={false}
          className="max-h-full max-w-full touch-none select-none rounded-lg bg-white"
          style={{
            transform: `translate(${view.x}px, ${view.y}px) scale(${view.scale})`,
            cursor: view.scale > 1 ? 'grab' : 'zoom-in',
          }}
          onPointerDown={event => {
            event.currentTarget.setPointerCapture(event.pointerId);
            pointers.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
          }}
          onPointerMove={move}
          onLostPointerCapture={event => pointers.current.delete(event.pointerId)}
          onDoubleClick={() => setView(view.scale > 1 ? fit : zoom(fit, 2))}
        />
      </div>
      <div className="absolute left-1/2 top-3 flex -translate-x-1/2 items-center gap-1 rounded-full border border-white/20 bg-black/60 p-1">
        <button type="button" className={button} disabled={view.scale === 1} onClick={() => setView(v => zoom(v, 1 / 1.25))} title="Thu nhỏ (−)" aria-label="Thu nhỏ">−</button>
        <span className="min-w-12 text-center font-mono text-sm tabular-nums">{Math.round(view.scale * 100)}%</span>
        <button type="button" className={button} disabled={view.scale === 6} onClick={() => setView(v => zoom(v, 1.25))} title="Phóng to (+)" aria-label="Phóng to">+</button>
        <button type="button" className={button} onClick={() => setView(fit)} title="Vừa màn hình (0)">
          <span className="whitespace-nowrap text-xs">Vừa màn hình</span>
        </button>
        <button type="button" className={button} onClick={close} title="Đóng (Esc)" aria-label="Đóng ảnh">
          <Icon name="close" className="h-5 w-5" />
        </button>
      </div>
      <p className="pointer-events-none absolute inset-x-4 bottom-3 line-clamp-2 text-center text-sm leading-5 text-white/90">{image.caption}</p>
    </dialog>
  );
}
