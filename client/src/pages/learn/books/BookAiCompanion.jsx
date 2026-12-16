import { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import clsx from 'clsx';
import { Alert, Icon, Spinner } from '../../../components/ui.jsx';
import MarkdownText from '../../../components/MarkdownText.jsx';
import { askModuleCoachStream } from '../../../api/curriculum.js';
import { getErrorMessage } from '../../../api/client.js';
import { readStored, removeStored, writeStored } from '../../../lib/persist.js';
import { bookAi, bookMeta } from './bookMeta.js';

const POS_KEY = 'ptbrain:book-ai:pos';
const PANEL_W = 404;
const PANEL_H = 572;
const EDGE = 12;
const MAX_SAVED = 40;

const chatKey = (key) => `ptbrain:book-chat:${key}`;

function clamp(value, min, max) {
  return Math.min(Math.max(value, min), Math.max(min, max));
}

/**
 * Gia sư AI riêng của từng cuốn sách: nút nổi nằm kế bên cuốn sách (như tab
 * bookmark) và khung chat kéo được giống bên mô hình 3D. Lịch sử chat lưu
 * riêng theo từng cuốn; mỗi câu hỏi gửi kèm bài đang đọc để AI ưu tiên ngữ cảnh.
 */
export default function BookAiCompanion({
  mod,
  modIndex,
  open,
  onOpenChange,
  context,
  isMobile,
  fabLeft,
}) {
  const meta = bookMeta(mod.key);
  const ai = bookAi(mod.key);
  const [messages, setMessages] = useState(() => readStored(chatKey(mod.key), []));
  const [input, setInput] = useState('');
  const [error, setError] = useState(null);
  const [streaming, setStreaming] = useState(false);
  const [storedPos, setStoredPos] = useState(() => readStored(POS_KEY, null));
  const [dragging, setDragging] = useState(false);
  const [viewport, setViewport] = useState(() => ({
    w: typeof window === 'undefined' ? 1280 : window.innerWidth,
    h: typeof window === 'undefined' ? 800 : window.innerHeight,
  }));
  const panelRef = useRef(null);
  const dragRef = useRef(null);
  const abortRef = useRef(null);
  const scrollRef = useRef(null);
  const aliveRef = useRef(true);
  const bookKeyRef = useRef(mod.key);
  const contextRef = useRef(context);
  contextRef.current = context;
  bookKeyRef.current = mod.key;

  // Đổi cuốn: nạp lịch sử riêng của cuốn mới, huỷ stream dở của cuốn cũ.
  useEffect(() => {
    abortRef.current?.abort();
    abortRef.current = null;
    setMessages(readStored(chatKey(mod.key), []));
    setInput('');
    setError(null);
    setStreaming(false);
  }, [mod.key]);

  useEffect(() => {
    aliveRef.current = true;
    return () => {
      aliveRef.current = false;
      abortRef.current?.abort();
    };
  }, []);

  // Lưu lịch sử theo từng cuốn.
  useEffect(() => {
    writeStored(chatKey(mod.key), messages.slice(-MAX_SAVED));
  }, [messages, mod.key]);

  // Cuộn xuống tin mới nhất khi có tin nhắn mới hoặc khi mở lại khung.
  useEffect(() => {
    const node = scrollRef.current;
    if (node) node.scrollTop = node.scrollHeight;
  }, [messages, streaming, open]);

  // Mở khung: đưa con trỏ vào ô hỏi.
  useEffect(() => {
    if (!open) return undefined;
    const timer = window.setTimeout(() => {
      document.querySelector('#book-ai textarea')?.focus();
    }, 200);
    return () => window.clearTimeout(timer);
  }, [open]);

  // Esc thu gọn khung chat (chặn để không đóng luôn cuốn sách).
  useEffect(() => {
    if (!open) return undefined;
    const onKey = (event) => {
      if (event.key !== 'Escape') return;
      event.stopPropagation();
      onOpenChange(false);
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [open, onOpenChange]);

  useEffect(() => {
    const onResize = () => setViewport({ w: window.innerWidth, h: window.innerHeight });
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  const narrow = viewport.w < 640;
  const panelWidth = narrow ? Math.max(280, viewport.w - EDGE * 2) : PANEL_W;
  const panelHeight = narrow
    ? Math.min(Math.round(viewport.h * 0.72), 580)
    : Math.min(PANEL_H, viewport.h - 120);

  const bounds = useMemo(
    () => ({
      minX: EDGE,
      maxX: Math.max(EDGE, viewport.w - panelWidth - EDGE),
      minY: EDGE,
      maxY: Math.max(EDGE, viewport.h - panelHeight - EDGE),
    }),
    [panelHeight, panelWidth, viewport.h, viewport.w],
  );

  const position = useMemo(() => {
    const fallback = {
      x: Math.max(EDGE, viewport.w - panelWidth - EDGE * 2),
      y: Math.max(EDGE, viewport.h - panelHeight - (narrow ? 88 : EDGE * 2)),
    };
    const base = storedPos && Number.isFinite(storedPos.x) ? storedPos : fallback;
    return {
      x: clamp(base.x, bounds.minX, bounds.maxX),
      y: clamp(base.y, bounds.minY, bounds.maxY),
    };
  }, [bounds, narrow, panelHeight, panelWidth, storedPos, viewport.h, viewport.w]);

  const startDrag = (event) => {
    if (event.button !== 0) return;
    if (event.target.closest('button, a, input, textarea')) return;
    const rect = panelRef.current?.getBoundingClientRect();
    if (!rect) return;
    dragRef.current = {
      dx: event.clientX - rect.left,
      dy: event.clientY - rect.top,
      origin: { x: rect.left, y: rect.top },
      startX: event.clientX,
      startY: event.clientY,
      moved: false,
      latest: { x: rect.left, y: rect.top },
    };
    setDragging(true);
    event.preventDefault();
  };

  // Kéo bằng pointer events trên window; lúc kéo chỉ dịch bằng transform.
  useEffect(() => {
    if (!dragging) return undefined;
    const move = (event) => {
      const drag = dragRef.current;
      const node = panelRef.current;
      if (!drag || !node) return;
      if (Math.hypot(event.clientX - drag.startX, event.clientY - drag.startY) > 5) drag.moved = true;
      const x = clamp(event.clientX - drag.dx, bounds.minX, bounds.maxX);
      const y = clamp(event.clientY - drag.dy, bounds.minY, bounds.maxY);
      drag.latest = { x, y };
      node.style.transform = `translate3d(${x - drag.origin.x}px, ${y - drag.origin.y}px, 0)`;
    };
    const stop = () => {
      const drag = dragRef.current;
      dragRef.current = null;
      setDragging(false);
      if (!drag) return;
      const node = panelRef.current;
      if (node) {
        node.style.left = `${drag.latest.x}px`;
        node.style.top = `${drag.latest.y}px`;
        node.style.transform = '';
      }
      if (drag.moved) {
        setStoredPos(drag.latest);
        writeStored(POS_KEY, drag.latest);
      }
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', stop);
    window.addEventListener('pointercancel', stop);
    window.addEventListener('blur', stop);
    const previousSelect = document.body.style.userSelect;
    document.body.style.userSelect = 'none';
    return () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', stop);
      window.removeEventListener('pointercancel', stop);
      window.removeEventListener('blur', stop);
      document.body.style.userSelect = previousSelect;
    };
  }, [bounds, dragging]);

  const history = useMemo(
    () =>
      messages
        .filter((item) => (item.role === 'user' || item.role === 'assistant') && item.content)
        .map((item) => ({ role: item.role, content: item.content.slice(0, 3000) }))
        .slice(-8),
    [messages],
  );

  const clearChat = () => {
    abortRef.current?.abort();
    abortRef.current = null;
    setMessages([]);
    setError(null);
    setStreaming(false);
    removeStored(chatKey(mod.key));
  };

  const send = async (text) => {
    const message = String(text || '').trim();
    if (!message || streaming) return;
    const bookKey = mod.key;
    const past = history;
    const ctx = contextRef.current || {};
    setMessages((prev) => [
      ...prev,
      { role: 'user', content: message },
      { role: 'assistant', content: '', streaming: true },
    ]);
    setInput('');
    setError(null);
    setStreaming(true);

    const controller = new AbortController();
    abortRef.current = controller;
    try {
      const result = await askModuleCoachStream({
        moduleKey: bookKey,
        message,
        history: past,
        lesson: ctx.lesson || undefined,
        chapter: ctx.chapter || undefined,
        signal: controller.signal,
        onDelta: (delta) => {
          if (!aliveRef.current || bookKeyRef.current !== bookKey) return;
          setMessages((prev) => {
            const next = [...prev];
            const last = next.length - 1;
            if (last >= 0 && next[last].role === 'assistant') {
              next[last] = { ...next[last], content: next[last].content + delta };
            }
            return next;
          });
        },
      });
      if (!aliveRef.current || bookKeyRef.current !== bookKey) return;
      setMessages((prev) => {
        const next = [...prev];
        const last = next.length - 1;
        if (last >= 0 && next[last].role === 'assistant') {
          next[last] = {
            role: 'assistant',
            content: result.answer || next[last].content,
          };
        }
        return next;
      });
    } catch (err) {
      if (err?.name === 'AbortError' || !aliveRef.current || bookKeyRef.current !== bookKey) return;
      setError(err?.response ? getErrorMessage(err) : err?.message || 'Không trả lời được câu hỏi này. Vui lòng thử lại.');
      setMessages((prev) => {
        const next = [...prev];
        const last = next.length - 1;
        if (last >= 0 && next[last].role === 'assistant' && !next[last].content) next.pop();
        else if (last >= 0 && next[last].role === 'assistant') next[last] = { ...next[last], streaming: false };
        return next;
      });
    } finally {
      if (aliveRef.current && bookKeyRef.current === bookKey) setStreaming(false);
      if (abortRef.current === controller) abortRef.current = null;
    }
  };

  const fab = (
    <button
      type="button"
      onClick={() => onOpenChange(true)}
      aria-expanded={open}
      aria-label={`Mở ${ai.tagline} — hỏi AI về cuốn ${mod.vi}`}
      title="Hỏi AI về cuốn sách này"
      className={clsx(
        'book-ai-fab',
        isMobile ? 'book-ai-fab--mobile' : 'book-ai-fab--tab',
        open && 'is-hidden',
      )}
      style={{
        backgroundColor: meta.color,
        ...(isMobile ? {} : { left: fabLeft }),
      }}
    >
      <Icon name="sparkles" className="h-[18px] w-[18px] shrink-0" />
      <span className={isMobile ? '' : 'book-ai-fab-vertical'}>Hỏi AI</span>
      {isMobile ? null : <span className="book-ai-fab-count">{String(modIndex + 1).padStart(2, '0')}</span>}
    </button>
  );

  const widget = (
    <>
      {fab}
      <div
        ref={panelRef}
        aria-hidden={open ? undefined : true}
        inert={open ? undefined : ''}
        style={{ left: position.x, top: position.y, width: panelWidth, height: panelHeight }}
        className={clsx('fixed z-[80]', !open && 'pointer-events-none')}
      >
        <div
          className={clsx(
            'h-full w-full origin-bottom-right transition-[opacity,transform] motion-reduce:transition-none',
            open ? 'translate-y-0 opacity-100' : 'translate-y-3 opacity-0',
          )}
          style={{
            transitionDuration: open ? '230ms' : '160ms',
            transitionTimingFunction: open ? 'cubic-bezier(0.16, 1, 0.3, 1)' : 'cubic-bezier(0.4, 0, 1, 1)',
          }}
        >
          <section
            id="book-ai"
            role="dialog"
            aria-label={`${ai.tagline} — ${mod.vi}`}
            className={clsx(
              'flex h-full flex-col overflow-hidden rounded-2xl border-2 border-[#1e1d1b] bg-[#fffdf6] text-[#1e1d1b] dark:border-[#f3ecdb] dark:bg-[#23201a] dark:text-[#f3ecdb]',
              dragging ? 'shadow-[0_32px_80px_-24px_rgba(15,23,42,0.6)]' : 'shadow-[8px_10px_0_rgba(30,29,27,.75)] dark:shadow-[8px_10px_0_rgba(0,0,0,.7)]',
            )}
          >
            <div className="h-1.5 shrink-0" style={{ backgroundColor: meta.color }} aria-hidden="true" />

            <div
              onPointerDown={startDrag}
              title="Giữ và kéo để di chuyển khung chat"
              className="flex cursor-grab touch-none select-none items-start justify-between gap-2 px-3 pb-2 pt-2.5 active:cursor-grabbing"
            >
              <div className="flex min-w-0 items-start gap-2.5">
                <span
                  aria-hidden="true"
                  className="book-ai-grip"
                >
                  <span /><span /><span /><span /><span /><span />
                </span>
                <span
                  className="grid h-9 w-9 shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] text-[#1e1d1b]"
                  style={{ backgroundColor: meta.color }}
                >
                  <Icon name={meta.icon} className="h-[18px] w-[18px]" />
                </span>
                <div className="min-w-0">
                  <h3 className="truncate font-display text-[14.5px] font-extrabold leading-snug text-slate-900 dark:text-white">
                    {ai.tagline}
                  </h3>
                  <p className="truncate font-mono text-[10px] uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400">
                    Tập {String(modIndex + 1).padStart(2, '0')} · {mod.lessonCount} bài · {mod.chapters.length} chương
                  </p>
                </div>
              </div>
              <div className="flex shrink-0 items-center gap-0.5">
                {messages.length > 0 && (
                  <button
                    type="button"
                    onClick={clearChat}
                    disabled={streaming}
                    className="rounded-md px-1.5 py-1 text-[11px] font-semibold text-slate-500 hover:bg-black/5 hover:text-rose-600 disabled:opacity-50 dark:text-slate-400 dark:hover:bg-white/10"
                  >
                    Xoá chat
                  </button>
                )}
                <button
                  type="button"
                  onClick={() => onOpenChange(false)}
                  aria-label="Thu gọn khung chat"
                  title="Thu gọn khung chat (Esc)"
                  className="grid h-9 w-9 place-items-center rounded-md text-slate-500 hover:bg-black/5 hover:text-slate-800 dark:text-slate-400 dark:hover:bg-white/10 dark:hover:text-white"
                >
                  <Icon name="chevronDown" className="h-4 w-4" />
                </button>
              </div>
            </div>

            {context?.label && (
              <div className="mx-3 mb-2 flex items-center gap-1.5 rounded-lg border border-dashed border-[#1e1d1b]/25 bg-[#f4edd9]/70 px-2.5 py-1.5 text-[11px] leading-snug text-slate-600 dark:border-white/20 dark:bg-white/[0.05] dark:text-slate-300">
                <Icon name="bookmarkFill" className="h-3 w-3 shrink-0 text-[#1e1d1b] dark:text-[#f3ecdb]" />
                <span className="truncate">
                  Đang đọc: <strong className="font-bold">{context.label}</strong>
                </span>
              </div>
            )}

            {error && (
              <div className="mx-3 mb-2">
                <Alert tone="danger">{error}</Alert>
              </div>
            )}

            <div
              ref={scrollRef}
              className="mx-3 mb-2 min-h-0 flex-1 space-y-2 overflow-y-auto overscroll-contain rounded-xl border border-[#1e1d1b]/12 bg-[#f4edd9]/45 p-3 dark:border-white/10 dark:bg-white/[0.03]"
            >
              {!messages.length && !streaming && (
                <div className="space-y-2.5">
                  <div className="mr-2 rounded-xl rounded-tl-md border-2 border-[#1e1d1b]/15 bg-[#fffdf6] px-3 py-2.5 dark:border-white/10 dark:bg-white/[0.05]">
                    <p className="text-[12.5px] font-semibold leading-relaxed text-slate-800 dark:text-slate-100">
                      {ai.intro}
                    </p>
                    <p className="mt-1.5 text-[11.5px] leading-relaxed text-slate-500 dark:text-slate-400">
                      Mình đã đọc trọn cuốn và trả lời bằng nội dung trong sách; câu hỏi gửi kèm trang bạn đang đọc để ưu tiên đúng ngữ cảnh.
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-1.5">
                    {ai.suggestions.map((item) => (
                      <button
                        key={item}
                        type="button"
                        onClick={() => send(item)}
                        className="rounded-full border-2 border-[#1e1d1b]/15 bg-[#fffdf6] px-2.5 py-1 text-left text-[11.5px] font-semibold leading-snug text-slate-700 transition hover:-translate-y-px hover:border-[#1e1d1b] hover:shadow-[2px_2px_0_rgba(30,29,27,.8)] dark:border-white/15 dark:bg-white/[0.05] dark:text-slate-200 dark:hover:border-white/60"
                      >
                        {item}
                      </button>
                    ))}
                  </div>
                </div>
              )}

              {messages.map((item, index) => (
                <div key={`${item.role}-${index}`} className={item.role === 'user' ? 'flex justify-end' : 'flex justify-start'}>
                  {item.role === 'user' ? (
                    <div className="max-w-[86%] whitespace-pre-wrap rounded-xl rounded-br-md border-2 border-[#1e1d1b] bg-[#ffd84d] px-3 py-2 text-[12.5px] font-medium leading-relaxed text-[#1e1d1b] dark:border-[#f3ecdb]">
                      {item.content}
                    </div>
                  ) : (
                    <div className="max-w-[94%] rounded-xl rounded-bl-md border border-[#1e1d1b]/12 bg-[#fffdf6] px-3 py-2 text-slate-700 shadow-[2px_2px_0_rgba(30,29,27,.08)] dark:border-white/10 dark:bg-white/[0.05] dark:text-slate-200">
                      {item.content ? (
                        <>
                          <MarkdownText compact>{item.content}</MarkdownText>
                          {item.streaming && (
                            <span className="ml-0.5 inline-block h-3 w-1.5 animate-pulse rounded-sm bg-[#1e1d1b] align-middle dark:bg-[#f3ecdb]" />
                          )}
                        </>
                      ) : (
                        <span className="flex items-center gap-2 text-[12px] text-slate-500 dark:text-slate-400">
                          <Spinner className="h-3.5 w-3.5" /> Gia sư đang soạn câu trả lời…
                        </span>
                      )}
                    </div>
                  )}
                </div>
              ))}

              {streaming && messages[messages.length - 1]?.role === 'user' && (
                <div className="flex items-center gap-2 text-[12px] text-slate-500 dark:text-slate-400">
                  <Spinner className="h-4 w-4" /> Gia sư đang soạn câu trả lời…
                </div>
              )}
            </div>

            <form
              className="mx-3 flex items-end gap-2"
              onSubmit={(event) => {
                event.preventDefault();
                send(input);
              }}
            >
              <textarea
                rows={2}
                className="input min-h-[44px] flex-1 resize-none !py-2 text-[13px]"
                maxLength={1500}
                placeholder={context?.lesson ? 'Hỏi về bài đang đọc hoặc cả cuốn…' : 'Hỏi bất cứ điều gì trong cuốn…'}
                value={input}
                disabled={streaming}
                onChange={(event) => setInput(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === 'Enter' && !event.shiftKey) {
                    event.preventDefault();
                    send(input);
                  }
                }}
              />
              <button
                type="submit"
                className="btn-primary !h-10 !px-3"
                disabled={!input.trim() || streaming}
                aria-label="Gửi câu hỏi"
              >
                {streaming ? <Spinner className="h-4 w-4" /> : <Icon name="send" className="h-4 w-4" />}
              </button>
            </form>
            <p className="mx-3 mb-2.5 mt-1.5 text-[10.5px] leading-relaxed text-slate-500 dark:text-slate-400">
              AI trả lời từ nội dung cuốn sách, không thay thế tư vấn y tế · tốn 1 lượt quota mỗi câu hỏi.
            </p>
          </section>
        </div>
      </div>
    </>
  );

  return createPortal(widget, document.body);
}
