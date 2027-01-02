import { lazy, Suspense, useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { createPortal } from 'react-dom';
import { MUSCLES } from '@shared/muscles/index.js';
import { findAnatomyByName, getAnatomyStructure } from '@shared/anatomy/index.js';
import { readStored, writeStored } from '../lib/persist.js';
import { Icon } from '../components/ui.jsx';
import MuscleChat from './muscles/MuscleChat.jsx';
import StudioViewer from './muscles/StudioViewer.jsx';
import { readStudioRoute, studioParams, studioTabs } from './muscles/studioRoute.js';
import './muscles/studio.css';

const HumanAtlasExplorer = lazy(() => import('./atlas/HumanAtlasExplorer.jsx'));
const STORAGE_KEY = 'exsmart:muscle:last';
const PANEL_POS_KEY = 'exsmart:muscle:chat-pos';

function restoreStructure() {
  const { slug, id, name } = readStored(STORAGE_KEY, {}) || {};
  if (slug && MUSCLES[slug]) return { kind: 'muscle', slug, ...MUSCLES[slug] };
  return (id && getAnatomyStructure(id)) || (name && findAnatomyByName(name)) || null;
}

function AtlasChat({ structure, open, onOpen, onClose }) {
  const panel = useRef(null);
  const trigger = useRef(null);
  const drag = useRef(null);
  const moved = useRef(false);
  const place = useCallback((x, y) => {
    const node = panel.current;
    const right = window.innerWidth - node.offsetWidth - (window.innerWidth < 768 ? 12 : 40);
    const bottom = window.innerHeight - node.offsetHeight - (window.innerWidth < 768 ? 84 : 24);
    node.style.left = `${Math.max(12, Math.min(right, x ?? right))}px`;
    node.style.top = `${Math.max(12, Math.min(bottom, y ?? bottom))}px`;
    trigger.current.style.right = `${window.innerWidth - node.offsetLeft - node.offsetWidth}px`;
    trigger.current.style.bottom = `${window.innerHeight - node.offsetTop - node.offsetHeight}px`;
  }, []);

  useLayoutEffect(() => {
    const position = () => {
      const pos = readStored(PANEL_POS_KEY, null);
      place(pos?.x, pos?.y);
    };
    position();
    window.addEventListener('resize', position);
    return () => window.removeEventListener('resize', position);
  }, [place]);

  useLayoutEffect(() => {
    if (!open) return undefined;
    const previous = document.activeElement;
    const escape = (event) => {
      if (event.key !== 'Escape') return;
      event.stopPropagation();
      onClose();
    };
    panel.current.querySelector('textarea')?.focus();
    window.addEventListener('keydown', escape, true);
    return () => {
      window.removeEventListener('keydown', escape, true);
      previous?.focus({ preventScroll: true });
    };
  }, [open, onClose]);

  function start(event) {
    if (event.button !== 0 || (open && event.target.closest('button,a,input,textarea'))) return;
    const node = panel.current;
    (open ? node : trigger.current).setPointerCapture(event.pointerId);
    moved.current = false;
    drag.current = {
      x: event.clientX,
      y: event.clientY,
      left: node.offsetLeft,
      top: node.offsetTop,
    };
  }
  function move(event) {
    if (!drag.current) return;
    const { x, y, left, top } = drag.current;
    const dx = event.clientX - x;
    const dy = event.clientY - y;
    if (!moved.current && Math.hypot(dx, dy) < 5) return;
    moved.current = true;
    place(left + dx, top + dy);
  }
  function stop() {
    if (!drag.current) return;
    drag.current = null;
    if (moved.current)
      writeStored(PANEL_POS_KEY, { x: panel.current.offsetLeft, y: panel.current.offsetTop });
  }

  return createPortal(
    <>
      <button
        ref={trigger}
        type="button"
        title="Bấm để hỏi AI · Giữ và kéo để di chuyển"
        aria-expanded={open}
        className="studio-chat-trigger fixed z-[48] touch-none select-none items-center gap-2 rounded-xl border border-line bg-surface px-3 py-2 text-xs font-bold text-slate-800 dark:text-slate-100"
        onClick={(event) => {
          if (!event.detail || !moved.current) onOpen();
        }}
        onPointerDown={start}
        onPointerMove={move}
        onLostPointerCapture={stop}
      >
        <Icon name="chat" className="h-4 w-4" /> Hỏi AI
      </button>
      <section
        ref={panel}
        style={{ visibility: open ? 'visible' : 'hidden' }}
        role="dialog"
        aria-label="Hỏi HLV AI về cơ đang chọn"
        className="fixed z-[100] flex h-[min(540px,70dvh)] w-[min(400px,calc(100vw-24px))] flex-col overflow-hidden rounded-2xl border border-line bg-paper shadow-overlay"
        onPointerMove={move}
        onLostPointerCapture={stop}
      >
        <MuscleChat
          structure={structure}
          onClose={onClose}
          onHeaderPointerDown={start}
          active={open}
        />
      </section>
    </>,
    document.body,
  );
}

export default function MusclePage() {
  const [params, setParams] = useSearchParams();
  const { tab, id } = readStudioRoute(params);
  const [structure, setStructure] = useState(restoreStructure);
  const [chatOpen, setChatOpen] = useState(false);
  const [focusRequest, setFocusRequest] = useState(null);
  const studio = useRef(null);
  const lastIds = useRef({});
  const closeChat = useCallback(() => setChatOpen(false), []);
  const clearFocus = useCallback(() => setFocusRequest(null), []);

  useEffect(() => {
    lastIds.current[tab] = id;
    if (tab !== 'atlas') {
      closeChat();
      clearFocus();
    }
  }, [tab, id, clearFocus, closeChat]);

  // Measure the actual header, including any offline banner and wrapped tabs.
  useLayoutEffect(() => {
    const node = studio.current;
    const measure = () => {
      const top = node.firstElementChild.getBoundingClientRect().bottom + window.scrollY;
      const gap = window.innerWidth < 768 ? 86 : 16;
      node.style.setProperty(
        '--studio-height',
        `max(450px, calc(100dvh - ${Math.ceil(top + gap)}px))`,
      );
    };
    const observer = new ResizeObserver(measure);
    observer.observe(node.firstElementChild);
    observer.observe(document.body);
    window.addEventListener('resize', measure);
    measure();
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', measure);
    };
  }, []);

  const remember = useCallback((next) => {
    if (!next?.vi) return;
    setStructure(next);
    writeStored(STORAGE_KEY, { kind: next.kind, slug: next.slug, id: next.id, name: next.en });
  }, []);
  const select = useCallback(
    (kind, itemId) => {
      const target = kind === 'movement' ? 'movements' : 'exercises';
      setParams(studioParams(target, itemId), { replace: target === tab });
    },
    [setParams, tab],
  );
  const showInAtlas = useCallback(
    (request) => {
      setFocusRequest({ ...request, nonce: Date.now() });
      setParams(studioParams('atlas', '', request.slug));
    },
    [setParams],
  );

  return (
    <div className="muscle-studio" ref={studio}>
      <header className="studio-header">
        <h1>Cơ bắp 3D</h1>
        <nav aria-label="Chế độ xem 3D">
          {studioTabs.map(({ value, label }) => (
            <button
              key={value}
              type="button"
              aria-current={tab === value ? 'page' : undefined}
              onClick={() => {
                if (tab !== value) setParams(studioParams(value, lastIds.current[value]));
              }}
            >
              {label}
            </button>
          ))}
        </nav>
      </header>
      {tab === 'atlas' ? (
        <Suspense fallback={<p role="status">Đang tải Atlas 3D…</p>}>
          <HumanAtlasExplorer
            initialSlug={params.get('muscle') || ''}
            onMuscleChange={remember}
            onAsk={() => setChatOpen(true)}
            focusRequest={focusRequest}
            onFocusApplied={clearFocus}
            onOpenMovement={(movement) => select('movement', movement)}
          />
        </Suspense>
      ) : (
        <StudioViewer tab={tab} id={id} onSelect={select} onShowInAtlas={showInAtlas} />
      )}
      {tab === 'atlas' && (
        <AtlasChat
          structure={structure}
          open={chatOpen}
          onOpen={() => setChatOpen(true)}
          onClose={closeChat}
        />
      )}
    </div>
  );
}
