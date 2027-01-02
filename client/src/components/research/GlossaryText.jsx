import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react';
import { createPortal } from 'react-dom';
import { createMatcher } from './summary/glossary.js';

export const GlossaryActionsContext = createContext(null);
export const GlossaryMatcherContext = createContext(null);

export function Definition({ term, descriptionId }) {
  const actions = useContext(GlossaryActionsContext);
  const saved = actions?.savedTerms?.has(term.en);
  const saving = actions?.savingTerm === term.en;
  return (
    <div className="space-y-2 text-sm leading-relaxed [overflow-wrap:anywhere]">
      <div id={descriptionId}>
        <div className="pr-7 font-mono text-xs font-bold uppercase tracking-wide">{term.en}</div>
        <div className="mt-1 text-base font-extrabold">{term.vi}</div>
        <p className="mt-2">{term.explanation}</p>
      </div>
      {term.example && (
        <p className="rounded-xl bg-[#b79cff]/20 px-3 py-2 text-[13px] italic">
          Ví dụ: {term.example}
        </p>
      )}
      {actions?.onSaveTerm && (
        <div className="flex flex-wrap items-center gap-2 pt-1" aria-live="polite">
          {saved ? (
            <>
              <strong className="rounded-full bg-[#9bd770] px-3 py-1 text-xs text-[#1e1d1b]">
                Đã lưu
              </strong>
              {actions.onMakeFlashcard && (
                <button
                  type="button"
                  className="btn-secondary !text-xs"
                  onClick={() => actions.onMakeFlashcard(term)}
                >
                  Tạo flashcard
                </button>
              )}
            </>
          ) : (
            <button
              type="button"
              className="btn-primary !text-xs"
              disabled={saving}
              onClick={() => actions.onSaveTerm(term)}
            >
              {saving ? 'Đang lưu...' : '+ Lưu vào từ điển'}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

function TermHint({ term, label }) {
  const id = useId();
  const trigger = useRef(null);
  const panel = useRef(null);
  const timer = useRef();
  const returning = useRef(false);
  const [open, setOpen] = useState(false);
  const cancel = () => clearTimeout(timer.current);
  const close = useCallback(() => {
    clearTimeout(timer.current);
    setOpen(false);
  }, []);
  const show = () => {
    cancel();
    if (open || returning.current) return;
    document.dispatchEvent(new Event('glossary:open'));
    setOpen(true);
  };
  const restore = useCallback(() => {
    returning.current = true;
    trigger.current.focus({ preventScroll: true });
    returning.current = false;
    close();
  }, [close]);
  const leave = () => {
    cancel();
    if (!panel.current?.contains(document.activeElement)) timer.current = setTimeout(close, 130);
  };

  useEffect(() => () => clearTimeout(timer.current), []);
  useLayoutEffect(() => {
    if (!open) return;
    const box = panel.current;
    const anchor = trigger.current;
    const position = () => {
      const rect = anchor.getBoundingClientRect();
      const width = document.documentElement.clientWidth;
      const above = rect.top - 22;
      const below = window.innerHeight - rect.bottom - 22;
      const height = box.scrollHeight + 4;
      const mobile = width < 768;
      const up = height > below - (mobile ? 145 : 0) && (height <= above || above > below);
      box.style.maxHeight = `${Math.max(0, up ? above : below)}px`;
      box.style.top = `${up ? rect.top - box.offsetHeight - 10 : rect.bottom + 10}px`;
      box.style.left = `${Math.max(12, Math.min(rect.left + (rect.width - box.offsetWidth) / 2, width - box.offsetWidth - 12))}px`;
    };
    position();
    const observer = new ResizeObserver(position);
    observer.observe(box.firstElementChild);
    observer.observe(anchor);
    const outside = (e) => {
      if (!anchor.contains(e.target) && !box.contains(e.target)) close();
    };
    const escape = (e) => {
      if (e.key === 'Escape') {
        if (box.contains(document.activeElement)) restore();
        else close();
      }
    };
    const scroll = (e) => {
      if (!box.contains(e.target) && (e.target === document || e.target.contains(anchor))) close();
    };
    document.addEventListener('glossary:open', close);
    document.addEventListener('pointerdown', outside);
    document.addEventListener('focusin', outside);
    document.addEventListener('keydown', escape);
    document.addEventListener('scroll', scroll, true);
    window.addEventListener('resize', position);
    return () => {
      observer.disconnect();
      document.removeEventListener('glossary:open', close);
      document.removeEventListener('pointerdown', outside);
      document.removeEventListener('focusin', outside);
      document.removeEventListener('keydown', escape);
      document.removeEventListener('scroll', scroll, true);
      window.removeEventListener('resize', position);
    };
  }, [open, close, restore]);

  return (
    <>
      <span
        role="button"
        tabIndex={0}
        ref={trigger}
        aria-expanded={open}
        aria-haspopup="dialog"
        aria-describedby={open ? id : undefined}
        className="cursor-help scroll-my-40 rounded-sm underline decoration-dashed decoration-1 underline-offset-4 hover:bg-[#b79cff]/30 focus-visible:bg-[#b79cff]/30 focus-visible:outline focus-visible:outline-[3px] focus-visible:outline-offset-2 aria-expanded:bg-[#b79cff]/30"
        onPointerEnter={(e) => {
          cancel();
          if (!open && e.pointerType === 'mouse') timer.current = setTimeout(show, 120);
        }}
        onPointerLeave={(e) => {
          if (e.pointerType === 'mouse') leave();
        }}
        onFocus={show}
        onClick={(e) => {
          e.preventDefault();
          show();
        }}
        onKeyDown={(e) => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            show();
          } else if (open && e.key === 'Tab' && !e.shiftKey) {
            e.preventDefault();
            panel.current.querySelector('button').focus({ preventScroll: true });
          }
        }}
      >
        {label}
      </span>
      {open &&
        createPortal(
          <div
            ref={panel}
            role="dialog"
            aria-label={`Giải thích thuật ngữ ${term.en}`}
            className="fixed z-[100] w-[min(22rem,calc(100vw-24px))] overflow-y-auto overscroll-contain rounded-[16px] border-2 border-[#1e1d1b] bg-[#fffdf6] p-4 text-[#1e1d1b] shadow-[4px_4px_0_#1e1d1b] dark:border-[#f3ecdb] dark:bg-[#23201a] dark:text-[#f3ecdb] dark:shadow-black"
            onPointerEnter={cancel}
            onPointerLeave={(e) => {
              if (e.pointerType === 'mouse') leave();
            }}
            onFocus={cancel}
            onKeyDown={(e) => {
              if (e.key !== 'Tab') return;
              const buttons = panel.current.querySelectorAll('button:enabled');
              if (e.shiftKey && e.target === buttons[0]) {
                e.preventDefault();
                restore();
              } else if (!e.shiftKey && e.target === buttons[buttons.length - 1]) restore();
            }}
          >
            <div>
              <button
                type="button"
                aria-label="Đóng giải thích"
                className="absolute right-1 top-1 size-9 rounded-full text-xl hover:bg-[#ffd84d]/30"
                onClick={restore}
              >
                ×
              </button>
              <Definition term={term} descriptionId={id} />
            </div>
          </div>,
          document.body,
        )}
    </>
  );
}

export default function GlossaryText({ text = '', glossary, className = '' }) {
  const shared = useContext(GlossaryMatcherContext);
  const match = useMemo(() => (glossary ? createMatcher(glossary) : shared), [glossary, shared]);
  const source = String(text || '');
  return (
    <span className={className}>
      {match
        ? match(source).map((part, i) =>
            typeof part === 'string' ? part : <TermHint key={`${i}-${part.term.en}`} {...part} />,
          )
        : source}
    </span>
  );
}
