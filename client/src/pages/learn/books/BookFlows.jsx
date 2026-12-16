import { memo } from 'react';
import clsx from 'clsx';
import { Icon } from '../../../components/ui.jsx';
import { bookMeta, bookPercent, lessonStatusLabel } from './bookMeta.js';
import BookLessonFlow from './BookLessonFlow.jsx';
import { ChapterReviewFlow, BookFinalQuizFlow } from './BookReviewFlow.jsx';

export function LessonStatusDot({ status, size = 'md' }) {
  const box = size === 'sm' ? 'h-[18px] w-[18px]' : 'h-5 w-5';
  if (status === 'completed') {
    return (
      <span
        className={clsx('grid shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#9bd770] text-[#1e1d1b] dark:border-[#f3ecdb]', box)}
        title={lessonStatusLabel(status)}
      >
        <Icon name="check" className={size === 'sm' ? 'h-2.5 w-2.5' : 'h-3 w-3'} strokeWidth={2.4} />
      </span>
    );
  }
  if (status === 'reading') {
    return (
      <span
        className={clsx('grid shrink-0 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#ffd84d] dark:border-[#f3ecdb]', box)}
        title={lessonStatusLabel(status)}
      >
        <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-[#1e1d1b] motion-reduce:animate-none" />
      </span>
    );
  }
  return (
    <span
      className={clsx('grid shrink-0 place-items-center rounded-full border-2 border-dashed border-slate-400 dark:border-slate-500', box)}
      title={lessonStatusLabel(status)}
    />
  );
}

/** Trang Mục lục: giới thiệu cuốn + tiến độ + danh sách chương/bài/ôn tập. */
export const TocFlow = memo(function TocFlow({ mod, modIndex, ctx, activeUnitId, continueUnitId }) {
  const meta = bookMeta(mod.key);
  const percent = bookPercent(mod);
  const continueLesson = continueUnitId ? ctx.unitById.get(continueUnitId) : null;

  return (
    <>
      <header className="book-keep book-toc-head">
        <p className="book-kicker">
          Tập {String(modIndex + 1).padStart(2, '0')} · {mod.en}
        </p>
        <h1 className="book-title mt-2">{mod.vi}</h1>
        <p className="book-lede mt-2.5">{mod.blurb}</p>
        <div className="mt-3.5 max-w-sm">
          <div
            className="book-progress"
            role="progressbar"
            aria-valuenow={percent}
            aria-label={'Tiến độ cuốn ' + mod.vi + ': ' + percent + '%'}
          >
            <div style={{ width: percent + '%', backgroundColor: meta.color }} />
          </div>
          <p className="book-text-muted mt-1.5 font-mono text-[10.5px] uppercase tracking-[0.1em]">
            {mod.completed}/{mod.lessonCount} bài · {mod.chapters.length} chương · {mod.minutesTotal} phút đọc
          </p>
        </div>
        <div className="mt-4 flex flex-wrap items-center gap-2">
          {continueLesson && (
            <button
              type="button"
              className="btn-primary !h-9 !max-w-full !px-4 !text-[12.5px]"
              onClick={() => ctx.goToUnit(continueLesson.id)}
            >
              <Icon name="play" className="h-3.5 w-3.5 shrink-0" />
              <span className="min-w-0 truncate">Đọc tiếp: {continueLesson.label}</span>
            </button>
          )}
          <button type="button" className="btn-secondary !h-9 !max-w-full !px-4 !text-[12.5px]" onClick={() => ctx.goToUnit('quiz')}>
            <Icon name="cards" className="h-3.5 w-3.5 shrink-0" />
            Quiz cuối cuốn
          </button>
        </div>
        <div className="book-rule mt-4" aria-hidden="true" />
      </header>

      <div className="book-keep book-toc-label">
        <h2 className="book-h2">Mục lục</h2>
        <p className="book-text-muted mt-0.5 text-[11.5px]">
          Bấm chương, bài hoặc phần ôn tập để lật thẳng tới trang đó.
        </p>
      </div>

      {mod.chapters.map((chapter) => {
        const doneInChapter = chapter.lessons.filter((l) => l.status === 'completed').length;
        return (
          <div key={chapter.no} className="book-toc-chapter-group">
            <button
              type="button"
              onClick={() => ctx.goToUnit('chapter-' + chapter.no)}
              className={clsx(
                'book-keep book-toc-chapter',
                activeUnitId === 'chapter-' + chapter.no && 'is-active',
              )}
              aria-label={'Lật tới chương ' + chapter.no + ': ' + chapter.title}
            >
              <span className="book-chapter-chip border-[#1e1d1b] dark:border-[#f3ecdb]" style={{ backgroundColor: meta.color }}>
                {chapter.no}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block font-display text-[13.5px] font-extrabold leading-snug text-slate-900 dark:text-white">
                  Chương {chapter.no}: {chapter.title}
                </span>
                <span className="block font-mono text-[10px] uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400">
                  {chapter.lessons.length} bài · xong {doneInChapter}
                </span>
              </span>
              <Icon name="chevronRight" className="h-4 w-4 shrink-0 text-slate-400" />
            </button>

            {chapter.lessons.map((lesson, index) => {
              const active = activeUnitId === lesson.slug;
              return (
                <button
                  key={lesson.slug}
                  type="button"
                  onClick={() => ctx.goToUnit(lesson.slug)}
                  aria-current={active ? 'page' : undefined}
                  className={clsx('book-keep book-toc-row', active && 'is-active')}
                >
                  <span className="w-4 shrink-0 text-right font-mono text-[10px] tabular-nums text-slate-400">
                    {index + 1}
                  </span>
                  <LessonStatusDot status={lesson.status} size="sm" />
                  <span
                    className={clsx(
                      'min-w-0 flex-1 truncate text-[13px]',
                      active
                        ? 'font-extrabold text-[#1e1d1b] dark:text-[#1e1d1b]'
                        : lesson.status === 'completed'
                          ? 'font-medium text-slate-500 dark:text-slate-400'
                          : 'font-semibold text-slate-700 dark:text-slate-200',
                    )}
                  >
                    {lesson.title}
                  </span>
                  <span className="flex shrink-0 items-center gap-1.5">
                    {lesson.quizBest > 0 && (
                      <span className={clsx('book-toc-score', active && 'is-active')}>{lesson.quizBest}%</span>
                    )}
                    <span className={clsx('font-mono text-[10.5px] tabular-nums', active ? 'text-[#1e1d1b]/70 dark:text-[#1e1d1b]/70' : 'text-slate-500 dark:text-slate-400')}>
                      {lesson.minutes}′
                    </span>
                  </span>
                </button>
              );
            })}

            <button
              type="button"
              onClick={() => ctx.goToUnit('review-' + chapter.no)}
              className={clsx('book-keep book-toc-row book-toc-review', activeUnitId === 'review-' + chapter.no && 'is-active')}
            >
              <span className="w-4 shrink-0" aria-hidden="true" />
              <span className="book-disk-xs" style={{ backgroundColor: meta.soft }}>
                <Icon name="cards" className="h-3 w-3" />
              </span>
              <span className="min-w-0 flex-1 truncate text-[12.5px] font-semibold text-slate-600 dark:text-slate-300">
                Ôn tập cuối chương · Quiz &amp; kết nối app
              </span>
              <Icon name="chevronRight" className="h-3.5 w-3.5 shrink-0 text-slate-400" />
            </button>
          </div>
        );
      })}
    </>
  );
});

/** Trang mở đầu chương: số chương, tiêu đề, danh sách bài và nút bắt đầu. */
export const OpenerFlow = memo(function OpenerFlow({ mod, unit, ctx }) {
  const meta = bookMeta(mod.key);
  const chapter = unit.chapter;
  const total = chapter.lessons.length;
  const done = chapter.lessons.filter((l) => l.status === 'completed').length;
  const minutes = chapter.lessons.reduce((sum, l) => sum + (l.minutes || 0), 0);
  const percent = total ? Math.round((done / total) * 100) : 0;
  const first = chapter.lessons[0];

  return (
    <>
      <header className="book-keep book-opener-head">
        <p className="book-kicker">
          Chương {String(chapter.no).padStart(2, '0')} / {String(mod.chapters.length).padStart(2, '0')} · {mod.vi}
        </p>
        <div className="mt-3 flex items-start gap-4">
          <span
            className="book-opener-num shrink-0 border-[#1e1d1b] font-display text-[30px] font-black leading-none text-[#1e1d1b] dark:border-[#f3ecdb]"
            style={{ backgroundColor: meta.color }}
          >
            {chapter.no}
          </span>
          <div className="min-w-0">
            <h1 className="book-title !text-[25px]">{chapter.title}</h1>
            <p className="book-lede mt-2">
              {total} bài · {minutes} phút đọc · đã xong {done}/{total} bài
            </p>
          </div>
        </div>
        <div className="mt-4 max-w-sm">
          <div
            className="book-progress"
            role="progressbar"
            aria-valuenow={percent}
            aria-label={'Tiến độ chương ' + chapter.no + ': ' + percent + '%'}
          >
            <div style={{ width: percent + '%', backgroundColor: meta.color }} />
          </div>
        </div>
        <p className="mt-3 font-hand text-[20px] leading-snug text-[#c2412f] dark:text-[#ff8f80]">
          {done === 0
            ? 'Bắt đầu từ bài đầu tiên, hoặc nhảy thẳng tới bài bạn cần.'
            : done === total
              ? 'Bạn đã đọc hết chương này — thử quiz cuối chương để chắc tay.'
              : 'Đọc tiếp bài còn dở, hoặc ôn lại bài đã xong.'}
        </p>
        <div className="book-rule mt-4" aria-hidden="true" />
      </header>

      {chapter.lessons.map((lesson, index) => (
        <button
          key={lesson.slug}
          type="button"
          onClick={() => ctx.goToUnit(lesson.slug)}
          className="book-keep book-opener-row group"
        >
          <span className="book-opener-index">{String(index + 1).padStart(2, '0')}</span>
          <LessonStatusDot status={lesson.status} />
          <span className="min-w-0 flex-1">
            <span className="block text-[13.5px] font-bold leading-snug text-slate-800 group-hover:text-slate-950 dark:text-slate-100 dark:group-hover:text-white">
              {lesson.title}
            </span>
            {lesson.subtitle && (
              <span className="mt-0.5 line-clamp-2 block text-[12px] leading-relaxed text-slate-500 dark:text-slate-400">
                {lesson.subtitle}
              </span>
            )}
          </span>
          <span className="shrink-0 font-mono text-[10.5px] tabular-nums text-slate-500 dark:text-slate-400">{lesson.minutes}′</span>
          <Icon name="chevronRight" className="h-4 w-4 shrink-0 text-slate-400 transition-transform group-hover:translate-x-0.5" />
        </button>
      ))}

      <div className="book-keep book-opener-actions">
        {first && (
          <button type="button" className="btn-primary !h-9 !px-4 !text-[12.5px]" onClick={() => ctx.goToUnit(first.slug)}>
            {done > 0 ? 'Đọc tiếp chương' : 'Bắt đầu chương'}
            <Icon name="chevronRight" className="h-3.5 w-3.5" />
          </button>
        )}
        <button
          type="button"
          className="btn-secondary !h-9 !px-4 !text-[12.5px]"
          onClick={() => ctx.goToUnit('review-' + chapter.no)}
        >
          <Icon name="cards" className="h-3.5 w-3.5" />
          Ôn tập &amp; kết nối cuối chương
        </button>
      </div>
    </>
  );
});

/** Trang tĩnh cuối sách: lời cảm ơn + mở cuốn kế tiếp. */
export function EndPage({ mod, modIndex, nextBook, ctx }) {
  const meta = bookMeta(mod.key);
  const percent = bookPercent(mod);
  return (
    <div className="flex h-full flex-col items-center justify-center px-2 text-center">
      <span
        className="grid h-16 w-16 place-items-center rounded-full border-2 border-[#1e1d1b] text-[#1e1d1b] dark:border-[#f3ecdb]"
        style={{ backgroundColor: meta.color }}
      >
        <Icon name={meta.icon} className="h-7 w-7" />
      </span>
      <p className="mt-4 font-mono text-[10px] font-bold uppercase tracking-[0.2em] text-slate-500 dark:text-slate-400">
        Hết cuốn · Tập {String(modIndex + 1).padStart(2, '0')} · {mod.en}
      </p>
      <h2 className="mt-2 font-display text-[25px] font-black uppercase leading-tight text-slate-900 dark:text-white">
        {mod.vi}
      </h2>
      <p className="mt-3 font-hand text-[22px] leading-snug text-[#c2412f] dark:text-[#ff8f80]">
        Cảm ơn bạn đã đọc hết cuốn này!
      </p>
      <p className="mt-2 text-[12.5px] text-slate-500 dark:text-slate-400">
        Đã học {mod.completed}/{mod.lessonCount} bài · {percent}% cuốn sách
      </p>
      <div className="mt-6 flex flex-wrap items-center justify-center gap-2">
        {nextBook ? (
          <button type="button" className="btn-primary !h-9 !px-4 !text-[12.5px]" onClick={() => ctx.openBook(nextBook.key)}>
            Mở cuốn tiếp: {nextBook.vi}
            <Icon name="chevronRight" className="h-3.5 w-3.5" />
          </button>
        ) : (
          <button type="button" className="btn-primary !h-9 !px-4 !text-[12.5px]" onClick={() => ctx.goToUnit('toc')}>
            <Icon name="notebook" className="h-3.5 w-3.5" />
            Về mục lục
          </button>
        )}
        <button type="button" className="btn-secondary !h-9 !px-4 !text-[12.5px]" onClick={() => ctx.goToUnit('toc')}>
          <Icon name="book" className="h-3.5 w-3.5" />
          Về mục lục
        </button>
        <button type="button" className="btn-ghost !h-9 !px-3.5 !text-[12.5px]" onClick={() => ctx.closeBook()}>
          <Icon name="close" className="h-3.5 w-3.5" />
          Đóng sách
        </button>
      </div>
    </div>
  );
}

/** Dựng phần tử nội dung cho từng unit (unit 'end' là trang tĩnh, trả null). */
export function buildFlowElements({ mod, modIndex, detailsBySlug, ctx, continueUnitId }) {
  const map = new Map();
  for (const unit of ctx.units) {
    if (unit.type === 'toc') {
      map.set(unit.id, <TocFlow key={unit.id} mod={mod} modIndex={modIndex} ctx={ctx} activeUnitId="" continueUnitId={continueUnitId} />);
    } else if (unit.type === 'opener') {
      map.set(unit.id, <OpenerFlow key={unit.id} mod={mod} unit={unit} ctx={ctx} />);
    } else if (unit.type === 'lesson') {
      const detail = detailsBySlug[unit.lessonSlug];
      if (detail?.lesson) {
        map.set(unit.id, <BookLessonFlow key={unit.id} mod={mod} unit={unit} detail={detail} treeLesson={unit.lesson} />);
      }
    } else if (unit.type === 'review') {
      map.set(unit.id, <ChapterReviewFlow key={unit.id} mod={mod} unit={unit} detailsBySlug={detailsBySlug} ctx={ctx} />);
    } else if (unit.type === 'final-quiz') {
      map.set(unit.id, <BookFinalQuizFlow key={unit.id} mod={mod} ctx={ctx} />);
    }
  }
  return map;
}
