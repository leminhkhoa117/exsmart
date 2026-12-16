import { useEffect, useRef } from 'react';
import clsx from 'clsx';
import { Icon } from '../../../components/ui.jsx';
import { bookMeta, lessonStatusLabel } from './bookMeta.js';

export function LessonStatusDot({ status }) {
  if (status === 'completed') {
    return (
      <span className="grid h-5 w-5 shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#9bd770] text-[#1e1d1b] dark:border-[#f3ecdb]" title={lessonStatusLabel(status)}>
        <Icon name="check" className="h-3 w-3" strokeWidth={2.4} />
      </span>
    );
  }
  if (status === 'reading') {
    return (
      <span className="grid h-5 w-5 shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#ffd84d] dark:border-[#f3ecdb]" title={lessonStatusLabel(status)}>
        <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-[#1e1d1b] motion-reduce:animate-none" />
      </span>
    );
  }
  return <span className="grid h-5 w-5 shrink-0 place-items-center rounded-full border-2 border-dashed border-slate-400 dark:border-slate-500" title={lessonStatusLabel(status)} />;
}

/**
 * Mục lục của một cuốn: bấm tiêu đề chương = lật tới trang mở đầu chương
 * (hoặc bài đầu chương nếu không có onSelectChapter);
 * bấm một bài = lật tới bài đó (BookReader xử lý hiệu ứng lật trang).
 */
export default function BookToc({ mod, activeSlug, onSelectLesson, onSelectChapter }) {
  const meta = bookMeta(mod.key);
  const scrollRef = useRef(null);
  const activeRef = useRef(null);

  useEffect(() => {
    const container = scrollRef.current;
    const active = activeRef.current;
    if (!container || !active) return;
    const delta =
      active.getBoundingClientRect().top -
      container.getBoundingClientRect().top -
      container.clientHeight / 2 +
      active.clientHeight / 2;
    container.scrollTo({ top: container.scrollTop + delta, behavior: 'smooth' });
  }, [activeSlug, mod.key]);

  return (
    <div ref={scrollRef} className="min-h-0 flex-1 overflow-y-auto overscroll-contain px-3 py-3 sm:px-4">
      <p className="px-2 pb-2 font-mono text-[10px] font-bold uppercase tracking-[0.16em] text-slate-500 dark:text-slate-400">
        Mục lục · {mod.chapters.length} chương · {mod.lessonCount} bài
      </p>
      <ol className="space-y-4 pb-2">
        {mod.chapters.map((chapter) => {
          const doneInChapter = chapter.lessons.filter((l) => l.status === 'completed').length;
          const firstSlug = chapter.lessons[0]?.slug;
          return (
            <li key={chapter.no}>
              <button
                type="button"
                onClick={() => (onSelectChapter ? onSelectChapter(chapter.no) : firstSlug && onSelectLesson(firstSlug))}
                className="group flex w-full items-center gap-2.5 rounded-lg px-2 py-1.5 text-left transition-colors hover:bg-[#f4edd9] focus-visible:bg-[#f4edd9] dark:hover:bg-white/[0.06] dark:focus-visible:bg-white/[0.06]"
                aria-label={'Lật tới chương ' + chapter.no + ': ' + chapter.title}
              >
                <span className="grid h-7 w-7 shrink-0 place-items-center rounded-md border-2 border-[#1e1d1b] font-mono text-[11px] font-black text-[#1e1d1b] dark:border-[#f3ecdb]" style={{ backgroundColor: meta.soft }}>
                  {chapter.no}
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-[13px] font-extrabold text-slate-800 group-hover:text-slate-950 dark:text-slate-100 dark:group-hover:text-white">
                    Chương {chapter.no}: {chapter.title}
                  </span>
                  <span className="block font-mono text-[10px] uppercase tracking-wide text-slate-500 dark:text-slate-400">
                    {chapter.lessons.length} bài · xong {doneInChapter}
                  </span>
                </span>
                <Icon name="chevronRight" className="h-4 w-4 shrink-0 text-slate-400 transition-transform group-hover:translate-x-0.5" />
              </button>

              <div className="mt-1 flex flex-col">
                {chapter.lessons.map((lesson) => {
                  const active = lesson.slug === activeSlug;
                  return (
                    <button
                      key={lesson.slug}
                      ref={active ? activeRef : undefined}
                      type="button"
                      data-active={active || undefined}
                      onClick={() => onSelectLesson(lesson.slug)}
                      aria-current={active ? 'page' : undefined}
                      className={clsx(
                        'group flex w-full items-center gap-2.5 rounded-md border-2 px-2.5 py-2 text-left transition-colors',
                        active
                          ? 'border-[#1e1d1b] bg-[#ffd84d] dark:border-[#f3ecdb]'
                          : 'border-transparent hover:bg-[#f4edd9] dark:hover:bg-white/[0.05]',
                      )}
                    >
                      <LessonStatusDot status={lesson.status} />
                      <span className="min-w-0 flex-1">
                        <span className={clsx('block truncate text-[13px]', active ? 'font-extrabold text-[#1e1d1b]' : lesson.status === 'completed' ? 'font-medium text-slate-500 dark:text-slate-400' : 'font-medium text-slate-700 group-hover:text-slate-900 dark:text-slate-200 dark:group-hover:text-white')}>
                          {lesson.title}
                        </span>
                      </span>
                      <span className="flex shrink-0 items-center gap-1.5">
                        {lesson.quizBest > 0 && (
                          <span className={clsx('rounded border px-1.5 py-0.5 font-mono text-[10px] font-bold tabular-nums', active ? 'border-[#1e1d1b]/50 bg-white/60 text-[#1e1d1b]' : 'border-line bg-paper-2 text-slate-500 dark:border-white/15 dark:bg-white/[0.06] dark:text-slate-300')}>
                            {lesson.quizBest}%
                          </span>
                        )}
                        <span className={clsx('font-mono text-[11px] tabular-nums', active ? 'text-[#1e1d1b]/70' : 'text-slate-500 dark:text-slate-400')}>
                          {lesson.minutes}′
                        </span>
                      </span>
                    </button>
                  );
                })}
              </div>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
