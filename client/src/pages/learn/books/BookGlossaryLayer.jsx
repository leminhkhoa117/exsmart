import { useCallback, useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { Definition, GlossaryActionsContext } from '../../../components/research/GlossaryText.jsx';
import { createTerm } from '../../../api/summaries.js';
import { createFlashcard } from '../../../api/learning.js';
import { getErrorMessage } from '../../../api/client.js';

const TERM_SELECTOR = '[data-glossary-term]';
const SHOW_DELAY_MS = 110;
const HIDE_DELAY_MS = 170;

/** Span thuật ngữ đang được trỏ tới (bỏ qua lớp đo ẩn .book-probe). */
function termTrigger(target) {
  if (!target || typeof target.closest !== 'function') return null;
  const el = target.closest(TERM_SELECTOR);
  if (!el || !el.isConnected) return null;
  if (el.closest('.book-probe')) return null;
  return el;
}

/**
 * Lớp nổi giải thích thuật ngữ cho trình đọc sách.
 * HTML bài học được render tĩnh từ BookMarkdown (có cache) nên không thể gắn React
 * handler trực tiếp vào từng span; component này dùng event delegation trên document:
 * rê chuột / chạm / focus vào span[data-glossary-term] → mở popover giải thích
 * cùng kiểu với phần Tóm tắt nghiên cứu (GlossaryText/Definition), kèm nút lưu
 * từ điển và tạo flashcard.
 */
export default function BookGlossaryLayer({ glossary }) {
  const [active, setActive] = useState(null); // { key, anchor }
  const [savedTerms, setSavedTerms] = useState(() => new Set());
  const [notice, setNotice] = useState('');
  const activeRef = useRef(null);
  activeRef.current = active;
  const panelRef = useRef(null);
  const hideTimer = useRef(null);
  const showTimer = useRef(null);
  const descriptionId = useId();
  const queryClient = useQueryClient();

  const term = active && glossary?.get ? glossary.get(active.key) : null;

  const cancelHide = useCallback(() => {
    clearTimeout(hideTimer.current);
    hideTimer.current = null;
  }, []);

  const close = useCallback((refocus = false) => {
    clearTimeout(hideTimer.current);
    clearTimeout(showTimer.current);
    const anchor = activeRef.current?.anchor;
    setActive(null);
    setNotice('');
    if (refocus && anchor?.isConnected) anchor.focus({ preventScroll: true });
  }, []);

  const openTerm = useCallback(
    (anchor, key) => {
      clearTimeout(showTimer.current);
      clearTimeout(hideTimer.current);
      if (!key || !glossary?.get?.(key)) return;
      const current = activeRef.current;
      if (current && current.key === key && current.anchor === anchor) return;
      // Đóng popover của GlossaryText (mục tiêu bài học) nếu đang mở.
      document.dispatchEvent(new Event('glossary:open'));
      setNotice('');
      setActive({ key, anchor });
    },
    [glossary],
  );

  const scheduleHide = useCallback(() => {
    clearTimeout(hideTimer.current);
    hideTimer.current = setTimeout(() => {
      const panel = panelRef.current;
      if (panel && panel.contains(document.activeElement)) return;
      close(false);
    }, HIDE_DELAY_MS);
  }, [close]);

  const saveTerm = useMutation({
    mutationFn: (item) =>
      createTerm({
        en: item.en,
        vi: item.vi,
        explanation: item.explanation,
        example: item.example || '',
      }),
    onSuccess: (data, item) => {
      setSavedTerms((prev) => new Set(prev).add(item.en));
      setNotice(data?.existed ? 'Đã có trong từ điển — đã cập nhật nghĩa mới.' : 'Đã lưu vào từ điển cá nhân.');
      queryClient.invalidateQueries({ queryKey: ['terms'] });
    },
    onError: (err) => setNotice(getErrorMessage(err)),
  });

  const makeCard = useMutation({
    mutationFn: (item) =>
      createFlashcard({
        front: `${item.en} — ${item.vi}`,
        back: item.example ? `${item.explanation}\nVí dụ: ${item.example}` : item.explanation,
      }),
    onSuccess: () => {
      setNotice('Đã tạo flashcard từ thuật ngữ.');
      queryClient.invalidateQueries({ queryKey: ['flashcards'] });
    },
    onError: (err) => {
      if (err?.response?.status === 409) setNotice('Flashcard này đã có trong bộ thẻ.');
      else setNotice(getErrorMessage(err));
    },
  });

  // Event delegation trên document (chỉ gắn 1 lần cho cả cuốn sách).
  useEffect(() => {
    const onPointerOver = (event) => {
      if (event.pointerType && event.pointerType !== 'mouse' && event.pointerType !== 'pen') return;
      const trigger = termTrigger(event.target);
      if (!trigger) return;
      cancelHide();
      clearTimeout(showTimer.current);
      const key = trigger.getAttribute('data-glossary-term');
      showTimer.current = setTimeout(() => {
        if (trigger.isConnected) openTerm(trigger, key);
      }, SHOW_DELAY_MS);
    };

    const onPointerOut = (event) => {
      if (event.pointerType && event.pointerType !== 'mouse' && event.pointerType !== 'pen') return;
      const trigger = termTrigger(event.target);
      if (!trigger) return;
      const to = event.relatedTarget;
      if (to && (trigger.contains(to) || panelRef.current?.contains(to))) return;
      clearTimeout(showTimer.current);
      scheduleHide();
    };

    const onClick = (event) => {
      const trigger = termTrigger(event.target);
      if (!trigger) return;
      event.preventDefault();
      clearTimeout(showTimer.current);
      // Không toggle theo click: cú click chuột thường kèm focusin (đã mở popover)
      // ngay trước đó, toggle sẽ làm popover mở rồi đóng ngay. Đóng bằng chạm ra
      // ngoài, Esc, nút ×, hoặc rê chuột ra khỏi thuật ngữ.
      openTerm(trigger, trigger.getAttribute('data-glossary-term'));
    };

    const onFocusIn = (event) => {
      const trigger = termTrigger(event.target);
      if (trigger) {
        cancelHide();
        openTerm(trigger, trigger.getAttribute('data-glossary-term'));
        return;
      }
      if (panelRef.current?.contains(event.target)) cancelHide();
    };

    const onFocusOut = (event) => {
      const panel = panelRef.current;
      const to = event.relatedTarget;
      if (panel && to && panel.contains(to)) return;
      const trigger = termTrigger(event.target);
      if (trigger && to && panel && panel.contains(to)) return;
      if (activeRef.current && (trigger || panel?.contains(event.target))) scheduleHide();
    };

    const onPointerDown = (event) => {
      const panel = panelRef.current;
      if (panel && panel.contains(event.target)) return;
      if (termTrigger(event.target)) return; // click handler sẽ mở/đóng thuật ngữ
      if (activeRef.current) close(false);
    };

    const onKeyDown = (event) => {
      const panel = panelRef.current;
      const current = activeRef.current;
      const trigger = termTrigger(event.target);
      if (trigger && (event.key === 'Enter' || event.key === ' ')) {
        event.preventDefault();
        openTerm(trigger, trigger.getAttribute('data-glossary-term'));
        return;
      }
      if (!current) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        close(true);
        return;
      }
      if (event.key !== 'Tab' || !panel) return;
      const focusables = panel.querySelectorAll(
        'button:enabled, a[href], input:enabled, [tabindex]:not([tabindex="-1"])',
      );
      if (!focusables.length) return;
      const first = focusables[0];
      const last = focusables[focusables.length - 1];
      if (!event.shiftKey && document.activeElement === current.anchor) {
        event.preventDefault();
        first.focus({ preventScroll: true });
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault();
        close(true);
      } else if (event.shiftKey && document.activeElement === first) {
        event.preventDefault();
        close(true);
      }
    };

    const onOutsideScroll = (event) => {
      const panel = panelRef.current;
      if (activeRef.current && !(panel && panel.contains(event.target))) close(false);
    };

    const onOtherOpen = () => close(false);

    document.addEventListener('pointerover', onPointerOver);
    document.addEventListener('pointerout', onPointerOut);
    document.addEventListener('click', onClick);
    document.addEventListener('focusin', onFocusIn);
    document.addEventListener('focusout', onFocusOut);
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKeyDown);
    document.addEventListener('scroll', onOutsideScroll, true);
    document.addEventListener('wheel', onOutsideScroll, true);
    document.addEventListener('glossary:open', onOtherOpen);
    return () => {
      clearTimeout(hideTimer.current);
      clearTimeout(showTimer.current);
      document.removeEventListener('pointerover', onPointerOver);
      document.removeEventListener('pointerout', onPointerOut);
      document.removeEventListener('click', onClick);
      document.removeEventListener('focusin', onFocusIn);
      document.removeEventListener('focusout', onFocusOut);
      document.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('keydown', onKeyDown);
      document.removeEventListener('scroll', onOutsideScroll, true);
      document.removeEventListener('wheel', onOutsideScroll, true);
      document.removeEventListener('glossary:open', onOtherOpen);
    };
  }, [cancelHide, close, openTerm, scheduleHide]);

  // Đồng bộ aria cho span đang mở.
  useEffect(() => {
    const anchor = active?.anchor;
    if (!anchor || !anchor.isConnected) return undefined;
    anchor.setAttribute('aria-expanded', 'true');
    anchor.setAttribute('aria-describedby', descriptionId);
    return () => {
      anchor.removeAttribute('aria-expanded');
      anchor.removeAttribute('aria-describedby');
    };
  }, [active, descriptionId]);

  // Nếu glossary đổi (đổi cuốn) mà key cũ không còn → đóng.
  useEffect(() => {
    if (active && glossary?.get && !glossary.get(active.key)) close(false);
  }, [active, glossary, close]);

  // Định vị popover cạnh span, tự né mép màn hình và lật lên trên nếu thiếu chỗ.
  const anchorEl = active?.anchor || null;
  useLayoutEffect(() => {
    if (!term || !anchorEl) return undefined;
    const box = panelRef.current;
    const anchor = anchorEl;
    if (!box || !anchor) return undefined;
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
      box.style.left = `${Math.max(
        12,
        Math.min(rect.left + (rect.width - box.offsetWidth) / 2, width - box.offsetWidth - 12),
      )}px`;
    };
    position();
    const observer = new ResizeObserver(position);
    if (box.firstElementChild) observer.observe(box.firstElementChild);
    observer.observe(anchor);
    window.addEventListener('resize', position);
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', position);
    };
  }, [term, anchorEl, descriptionId, notice]);

  if (!term || !active?.anchor) return null;

  const actions = {
    savedTerms,
    savingTerm: saveTerm.isPending ? saveTerm.variables?.en || '' : '',
    onSaveTerm: (item) => {
      setNotice('');
      saveTerm.mutate(item);
    },
    onMakeFlashcard: (item) => {
      setNotice('');
      makeCard.mutate(item);
    },
  };

  return createPortal(
    <div
      ref={panelRef}
      role="dialog"
      aria-label={`Giải thích thuật ngữ ${term.en}`}
      className="fixed z-[130] w-[min(22rem,calc(100vw-24px))] overflow-y-auto overscroll-contain rounded-[16px] border-2 border-[#1e1d1b] bg-[#fffdf6] p-4 text-[#1e1d1b] shadow-[4px_4px_0_#1e1d1b] dark:border-[#f3ecdb] dark:bg-[#23201a] dark:text-[#f3ecdb] dark:shadow-black"
      onPointerEnter={cancelHide}
      onPointerLeave={(event) => {
        if (!event.pointerType || event.pointerType === 'mouse' || event.pointerType === 'pen') scheduleHide();
      }}
    >
      <div>
        <button
          type="button"
          aria-label="Đóng giải thích"
          className="absolute right-1 top-1 size-9 rounded-full text-xl hover:bg-[#ffd84d]/30"
          onClick={() => close(true)}
        >
          ×
        </button>
        <GlossaryActionsContext.Provider value={actions}>
          <Definition term={term} descriptionId={descriptionId} />
        </GlossaryActionsContext.Provider>
        {notice && (
          <p
            role="status"
            aria-live="polite"
            className="mt-2 rounded-lg bg-[#9bd770]/25 px-2.5 py-1.5 text-[12px] font-medium"
          >
            {notice}
          </p>
        )}
      </div>
    </div>,
    document.body,
  );
}
