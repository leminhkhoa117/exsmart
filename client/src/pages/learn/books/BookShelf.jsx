import { useEffect, useRef, useState } from 'react';
import { Icon } from '../../../components/ui.jsx';
import { bookMeta, bookPercent } from './bookMeta.js';

function BookCover({ mod, index, opening = false }) {
  const meta = bookMeta(mod.key);
  const percent = bookPercent(mod);
  const done = mod.lessonCount > 0 && mod.completed === mod.lessonCount;

  if (meta.cover) {
    return (
      <div className="book-scene">
        <div
          className="book-cover3d fc-deal-in relative aspect-[4/5] overflow-hidden rounded-r-[14px] rounded-l-[4px] border-2 border-[#1e1d1b] dark:border-[#f3ecdb]"
          style={{
            backgroundColor: meta.color,
            animationDelay: index * 70 + 'ms',
            boxShadow: '7px 8px 0 rgba(30,29,27,.9)',
            transform: opening ? 'translateY(-16px) scale(1.06) rotateY(-14deg)' : undefined,
          }}
        >
          <img
            src={meta.cover}
            alt=""
            draggable="false"
            loading="lazy"
            decoding="async"
            className="pointer-events-none absolute inset-0 h-full w-full select-none object-cover"
          />
          <div className="pointer-events-none absolute inset-y-0 left-0 w-9 bg-gradient-to-r from-black/30 via-black/10 to-transparent sm:w-11" aria-hidden="true" />
          <div className="pointer-events-none absolute inset-y-0 left-9 w-px bg-white/40 sm:left-11" aria-hidden="true" />
          <div className="book-pages-edge pointer-events-none absolute inset-y-1.5 right-0 w-2.5 border-l border-black/25 bg-[#fffdf6]" aria-hidden="true" />
        </div>
        <div className="mx-1 mt-3 flex items-center gap-2.5">
          <div
            className="h-2.5 flex-1 overflow-hidden rounded-full border-2 border-[#1e1d1b] bg-[#fffdf6] dark:border-[#f3ecdb] dark:bg-[#23201a]"
            role="progressbar"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={percent}
            aria-label={'Tiến độ cuốn ' + mod.vi + ': ' + percent + '%'}
          >
            <div className="h-full rounded-full bg-[#1e1d1b] dark:bg-[#f3ecdb]" style={{ width: percent + '%' }} />
          </div>
          <span className="shrink-0 font-mono text-[10px] font-bold uppercase tracking-[0.05em] text-[#1e1d1b] dark:text-[#f3ecdb]">
            {done ? 'Đã đọc hết' : mod.completed + '/' + mod.lessonCount + ' bài · ' + percent + '%'}
          </span>
        </div>
      </div>
    );
  }

  const chaptersCount = mod.chapters?.length || 0;

  return (
    <div className="book-scene">
      <div
        className="book-cover3d fc-deal-in relative aspect-[4/5] overflow-hidden rounded-r-[14px] rounded-l-[4px] border-2 border-[#1e1d1b] dark:border-[#f3ecdb]"
        style={{
          backgroundColor: meta.color,
          animationDelay: index * 70 + 'ms',
          boxShadow: '7px 8px 0 rgba(30,29,27,.9)',
          transform: opening ? 'translateY(-16px) scale(1.06) rotateY(-14deg)' : undefined,
        }}
      >
        <div className="absolute inset-y-0 left-0 w-9 bg-gradient-to-r from-black/30 via-black/10 to-transparent sm:w-11" aria-hidden="true" />
        <div className="absolute inset-y-0 left-9 w-px bg-white/40 sm:left-11" aria-hidden="true" />
        <div className="book-pages-edge absolute inset-y-1.5 right-0 w-2.5 border-l border-black/25 bg-[#fffdf6]" aria-hidden="true" />

        {percent > 0 && (
          <div className="absolute right-5 top-0 flex flex-col items-center" aria-hidden="true">
            <div className="relative h-24 w-6 overflow-hidden border-2 border-t-0 border-[#1e1d1b] bg-[#fffdf6]/70 dark:border-[#f3ecdb]">
              <div
                className="absolute bottom-0 left-0 right-0 bg-[#1e1d1b]"
                style={{ height: percent + '%' }}
              />
            </div>
            <div className="h-3 w-6 border-2 border-t-0 border-[#1e1d1b] bg-[#fffdf6]/70 [clip-path:polygon(0_0,100%_0,100%_100%,50%_55%,0_100%)] dark:border-[#f3ecdb]" />
          </div>
        )}

        <div className="relative flex h-full flex-col py-5 pl-14 pr-5 sm:py-6 sm:pl-16 sm:pr-6">
          <p className="font-mono text-[10px] font-bold uppercase tracking-[0.18em] text-[#1e1d1b]/70">
            Tập {String(index + 1).padStart(2, '0')} · {mod.en}
          </p>
          <h3 className="mt-2 font-display text-[22px] font-black uppercase leading-[1.12] text-[#1e1d1b] sm:text-[25px]">
            {mod.vi}
          </h3>
          <span className="mt-3 grid h-11 w-11 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#fffdf6] text-[#1e1d1b]">
            <Icon name={meta.icon} className="h-5 w-5" />
          </span>
          <p className="mt-3 line-clamp-4 text-[12.5px] font-medium leading-relaxed text-[#1e1d1b]/80">
            {mod.blurb}
          </p>
          <ul className="mt-4 space-y-1.5" aria-hidden="true">
            {mod.chapters.slice(0, 4).map((chapter) => (
              <li key={chapter.no} className="flex items-baseline gap-2 text-[11px] font-bold text-[#1e1d1b]/75">
                <span className="font-mono">{String(chapter.no).padStart(2, '0')}</span>
                <span className="min-w-0 flex-1 border-b border-dotted border-[#1e1d1b]/40 pb-0.5 truncate">{chapter.title}</span>
              </li>
            ))}
          </ul>

          <div className="mt-auto">
            <div className="flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[10.5px] font-bold uppercase tracking-[0.08em] text-[#1e1d1b]/75">
              <span>{mod.lessonCount} bài</span>
              <span aria-hidden="true">·</span>
              <span>{chaptersCount} chương</span>
              <span aria-hidden="true">·</span>
              <span>{mod.minutesTotal} phút đọc</span>
            </div>
            <div className="mt-2.5 h-2.5 overflow-hidden rounded-full border border-[#1e1d1b]/60 bg-[#fffdf6]/60" role="progressbar" aria-valuenow={percent} aria-label={'Tiến độ cuốn ' + mod.vi + ': ' + percent + '%'}>
              <div className="h-full bg-[#1e1d1b]" style={{ width: percent + '%' }} />
            </div>
            <p className="mt-2 flex items-center justify-between text-[11px] font-bold text-[#1e1d1b]">
              <span>{done ? 'Đã đọc hết cuốn' : mod.completed + '/' + mod.lessonCount + ' bài · ' + percent + '%'}</span>
              <span className="inline-flex items-center gap-1 font-mono uppercase tracking-wide">
                Mở sách
                <Icon name="arrowRight" className="h-3.5 w-3.5" />
              </span>
            </p>
          </div>
        </div>
      </div>
      <div className="mx-2 mt-3 h-2 rounded-full bg-[#1e1d1b] shadow-[0_6px_0_rgba(30,29,27,.18)] dark:bg-[#f3ecdb]" aria-hidden="true" />
    </div>
  );
}

export default function BookShelf({ modules, onOpenBook }) {
  const [openingKey, setOpeningKey] = useState('');
  const timerRef = useRef(null);

  useEffect(() => () => window.clearTimeout(timerRef.current), []);

  // Bấm bìa: cuốn sách nổi lên + nghiêng mở trong nửa giây rồi mới vào trang đọc.
  const handleOpen = (key) => {
    if (openingKey) return;
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) {
      onOpenBook(key);
      return;
    }
    setOpeningKey(key);
    timerRef.current = window.setTimeout(() => {
      onOpenBook(key);
      // Popup đã nổi lên là bìa ở kệ hạ xuống (kệ vẫn hiện sau lớp mờ).
      timerRef.current = window.setTimeout(() => setOpeningKey(''), 1100);
    }, 560);
  };

  return (
    <section aria-label="Kệ sách giáo trình" className="space-y-3">
      <div className="flex flex-wrap items-baseline justify-between gap-2">
        <h2 className="font-display text-[18px] font-black uppercase tracking-tight text-slate-900 dark:text-white">
          Kệ sách
        </h2>
        <p className="text-[12px] text-slate-500 dark:text-slate-400">
          Mỗi phần học là một cuốn — bấm vào bìa để mở mục lục và đọc.
        </p>
      </div>
      <div className="grid gap-x-5 gap-y-8 sm:grid-cols-2 xl:grid-cols-3">
        {modules.map((mod, index) => (
          <button
            key={mod.key}
            type="button"
            onClick={() => handleOpen(mod.key)}
            disabled={openingKey === mod.key}
            className="group block w-full text-left"
            aria-label={'Mở cuốn ' + mod.vi + ': ' + mod.lessonCount + ' bài, đã học ' + mod.completed}
          >
            <BookCover mod={mod} index={index} opening={openingKey === mod.key} />
          </button>
        ))}
      </div>
    </section>
  );
}
