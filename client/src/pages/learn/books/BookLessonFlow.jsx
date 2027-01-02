import { useEffect, useMemo, useState } from 'react';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import clsx from 'clsx';
import { Alert, Icon, Spinner } from '../../../components/ui.jsx';
import BookMarkdown from './BookMarkdown.jsx';
import LessonImage from '../../../learning/LessonImage.jsx';
import ApplyActionButton from '../../../learning/ApplyActionButton.jsx';
import { lessonLearningMeta } from '@shared/learning/contexts.js';
import { markLessonProgress } from '../../../api/curriculum.js';
import { createFlashcard } from '../../../api/learning.js';
import { createTerm } from '../../../api/summaries.js';
import { getErrorMessage } from '../../../api/client.js';
import GlossaryText from '../../../components/research/GlossaryText.jsx';
import { bookMeta } from './bookMeta.js';
import { buildBookGlossary } from './bookGlossary.js';

function CompleteButton({ slug, completed }) {
  const queryClient = useQueryClient();
  const mark = useMutation({
    mutationFn: (status) => markLessonProgress(slug, status),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['curriculum'] });
      queryClient.invalidateQueries({ queryKey: ['curriculum-lesson', slug, ''] });
    },
  });
  return (
    <button
      type="button"
      className={clsx(completed ? 'btn-secondary' : 'btn-primary', '!h-8 shrink-0 !px-3 !text-[12px]')}
      disabled={mark.isPending}
      onClick={() => {
        mark.mutate(completed ? 'reading' : 'completed');
      }}
    >
      {mark.isPending ? <Spinner className="h-3.5 w-3.5" /> : completed ? <Icon name="check" className="h-3.5 w-3.5" /> : null}
      {completed ? 'Đã học xong' : 'Đánh dấu hoàn thành'}
    </button>
  );
}

function BookTerms({ terms, color }) {
  const queryClient = useQueryClient();
  const [notice, setNotice] = useState(null);
  const [error, setError] = useState(null);

  useEffect(() => {
    if (!notice && !error) return undefined;
    const timer = window.setTimeout(() => {
      setNotice(null);
      setError(null);
    }, 4000);
    return () => window.clearTimeout(timer);
  }, [notice, error]);

  const addFlashcards = useMutation({
    mutationFn: async () => {
      let created = 0;
      let skipped = 0;
      for (const term of terms) {
        try {
          await createFlashcard({
            front: `${term.en} — ${term.vi}`,
            back: term.example ? `${term.def}\nVí dụ: ${term.example}` : term.def,
          });
          created += 1;
        } catch (err) {
          if (err?.response?.status === 409) skipped += 1;
          else throw err;
        }
      }
      return { created, skipped };
    },
    onSuccess: ({ created, skipped }) => {
      queryClient.invalidateQueries({ queryKey: ['flashcards'] });
      setNotice(
        skipped
          ? `Đã thêm ${created} flashcard (${skipped} thẻ đã tồn tại).`
          : `Đã thêm ${created} flashcard từ thuật ngữ của bài.`,
      );
      setError(null);
    },
    onError: (err) => {
      setError(getErrorMessage(err));
      setNotice(null);
    },
  });

  const addTerm = useMutation({
    mutationFn: (term) => createTerm({ en: term.en, vi: term.vi, explanation: term.def }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['terms'] });
      setNotice('Đã lưu vào từ điển cá nhân.');
      setError(null);
    },
    onError: (err) => {
      setError(getErrorMessage(err));
      setNotice(null);
    },
  });

  return (
    <>
      <div className="book-keep book-terms-head">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="book-h3 flex items-center gap-2">
            <span className="book-disk-sm shrink-0" style={{ backgroundColor: color }}>
              <Icon name="book" className="h-3.5 w-3.5" />
            </span>
            Thuật ngữ của bài ({terms.length})
          </h2>
          <button
            type="button"
            className="btn-secondary !h-7 !px-2.5 !text-[11.5px]"
            disabled={addFlashcards.isPending}
            onClick={() => addFlashcards.mutate()}
          >
            {addFlashcards.isPending ? <Spinner className="h-3 w-3" /> : <Icon name="cards" className="h-3 w-3" />}
            Tạo flashcard ({terms.length})
          </button>
        </div>
        {notice && (
          <Alert tone="success" className="mt-2">
            {notice}
          </Alert>
        )}
        {error && (
          <Alert tone="danger" className="mt-2">
            {error}
          </Alert>
        )}
        <p className="book-text-muted mt-1.5 text-[12px] leading-relaxed">
          Rê chuột hoặc chạm vào từ gạch chân trong bài để mở giải thích nhanh, ví dụ và lưu vào từ điển.
        </p>
      </div>
      {terms.map((term) => (
        <div key={term.en} className="book-keep book-term-row group">
          <div className="flex flex-wrap items-baseline gap-x-2 gap-y-0.5">
            <span className="font-mono text-[10px] font-bold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
              {term.en}
            </span>
            <span className="font-display text-[13.5px] font-extrabold leading-snug text-slate-900 dark:text-white">
              {term.vi}
            </span>
            <button
              type="button"
              className="ml-auto rounded-md px-1.5 py-0.5 text-[10.5px] font-semibold text-slate-500 opacity-70 transition hover:bg-black/5 hover:text-slate-900 group-hover:opacity-100 dark:text-slate-400 dark:hover:bg-white/10 dark:hover:text-white"
              disabled={addTerm.isPending}
              onClick={() => addTerm.mutate(term)}
            >
              + Từ điển
            </button>
          </div>
          <p className="mt-0.5 text-[12.5px] leading-relaxed text-slate-600 dark:text-slate-300">{term.def}</p>
          {term.example && (
            <p className="mt-1 rounded-lg bg-[#b79cff]/15 px-2.5 py-1.5 text-[12px] italic leading-relaxed text-slate-600 dark:text-slate-300">
              Ví dụ: {term.example}
            </p>
          )}
        </div>
      ))}
    </>
  );
}

/**
 * Nội dung một bài học dưới dạng các khối chảy theo cột sách:
 * tiêu đề + mục tiêu + thân bài + áp dụng + thuật ngữ + nguồn.
 * Quiz và "Kết nối với app" đã dời về cuối chương; chat AI tách ra nút nổi riêng.
 */
export default function BookLessonFlow({ mod, unit, detail, treeLesson }) {
  const meta = bookMeta(mod.key);
  const lesson = detail.lesson;
  const status = detail.progress?.status || treeLesson?.status || 'new';
  const completed = status === 'completed';

  const imageByFile = useMemo(() => {
    const map = new Map();
    (lesson.images || []).forEach((image) => map.set(image.file, image));
    return map;
  }, [lesson]);

  const learningMeta = useMemo(() => lessonLearningMeta(lesson), [lesson]);
  const glossary = useMemo(() => buildBookGlossary(lesson.slug, lesson.terms), [lesson.slug, lesson.terms]);

  return (
    <>
      <header className="book-keep book-lesson-head">
        <p className="book-kicker">
          Chương {unit.chapterNo} · {unit.chapter.title}
          <span className="opacity-60"> · Bài {unit.orderInChapter}/{unit.countInChapter}</span>
        </p>
        <h1 className="book-title mt-2">{lesson.title}</h1>
        {lesson.subtitle && (
          <p className="book-lede mt-2.5">
            <GlossaryText text={lesson.subtitle} glossary={glossary} />
          </p>
        )}
        <div className="book-lesson-meta mt-3.5">
          <span className="inline-flex items-center gap-1">
            <Icon name="clock" className="h-3.5 w-3.5" />
            {lesson.minutes} phút đọc
          </span>
          <span aria-hidden="true">·</span>
          <span>{lesson.objectives.length} mục tiêu</span>
          <span aria-hidden="true">·</span>
          <span>{lesson.terms.length} thuật ngữ</span>
          <span aria-hidden="true">·</span>
          <span>{lesson.sections.length} phần</span>
          <CompleteButton slug={lesson.slug} completed={completed} />
        </div>
        <div className="book-rule mt-4" aria-hidden="true" />
      </header>

      <section className="book-keep book-objectives book-tint" style={{ backgroundColor: meta.soft }}>
        <h2 className="book-h3 flex items-center gap-2">
          <span className="book-disk-sm" style={{ backgroundColor: meta.color }}>
            <Icon name="target" className="h-3.5 w-3.5" />
          </span>
          Mục tiêu — sau bài này bạn sẽ
        </h2>
        <ol className="mt-2.5 space-y-1.5">
          {lesson.objectives.map((objective, index) => (
            <li key={objective} className="flex items-start gap-2.5">
              <span className="mt-[3px] shrink-0 font-mono text-[10.5px] font-bold tabular-nums text-slate-500 dark:text-slate-400">
                {String(index + 1).padStart(2, '0')}
              </span>
              <span className="text-[13.5px] leading-relaxed text-slate-700 dark:text-slate-200">
                <GlossaryText text={objective} glossary={glossary} />
              </span>
            </li>
          ))}
        </ol>
      </section>

      {lesson.sections.map((section, index) => (
        <section key={section.heading} className="book-section">
          <div className="book-keep book-section-head">
            <span className="book-section-no" style={{ backgroundColor: meta.soft, borderColor: 'rgba(30,29,27,.55)' }}>
              {String(index + 1).padStart(2, '0')}
            </span>
            <h2 className="book-h2">{section.heading}</h2>
          </div>
          <div className={clsx('book-section-body', index === 0 && 'book-dropcap')}>
            <BookMarkdown className="book-md" glossary={glossary}>
              {section.body}
            </BookMarkdown>
            {section.imageUrl && (
              <LessonImage eager image={imageByFile.get(section.image) || { url: section.imageUrl }} />
            )}
          </div>
        </section>
      ))}

      {lesson.applyBox && (
        <section className="book-keep book-apply book-tint" style={{ backgroundColor: meta.soft }}>
          <div className="flex items-center gap-2.5">
            <span className="book-disk-sm shrink-0" style={{ backgroundColor: meta.color }}>
              <Icon name="dumbbell" className="h-4 w-4" />
            </span>
            <h2 className="book-h2">Áp dụng vào phòng tập</h2>
          </div>
          <div className="mt-2.5">
            <BookMarkdown className="book-md" glossary={glossary}>
              {lesson.applyBox}
            </BookMarkdown>
          </div>
        </section>
      )}

      {lesson.safetyBox && (
        <aside className="book-keep book-safety">
          <h2 className="book-h3 flex items-center gap-2">
            <Icon name="alert" className="h-4 w-4 shrink-0" />
            Lưu ý an toàn &amp; ranh giới chuyên môn
          </h2>
          <div className="mt-2">
            <BookMarkdown compact glossary={glossary}>
              {lesson.safetyBox}
            </BookMarkdown>
          </div>
        </aside>
      )}

      {learningMeta?.actions?.length > 0 && (
        <section className="book-keep book-actions">
          <h2 className="book-h3">Làm ngay trong app</h2>
          <p className="book-text-muted mt-1 text-[12.5px] leading-relaxed">
            Áp dụng bài này vào giáo án, chỉ số hoặc buổi tập thật — hệ thống ghi nhận vào mastery.
          </p>
          <div className="mt-2.5 flex flex-wrap gap-2">
            {learningMeta.actions.map((action) => (
              <ApplyActionButton
                key={`${action.type}-${action.key || action.muscle || action.tab || ''}`}
                action={action}
                lessonSlug={lesson.slug}
                surface="learn.home"
                variant="secondary"
              />
            ))}
          </div>
        </section>
      )}

      <BookTerms terms={lesson.terms} color={meta.color} />

      <section className="book-keep book-sources">
        <h2 className="book-h3">Nguồn tham khảo</h2>
        <ol className="mt-2 list-decimal space-y-1.5 pl-5 text-[12px] leading-relaxed text-slate-500 marker:text-slate-400 dark:text-slate-400">
          {lesson.sources.map((source) => (
            <li key={source.url}>
              <a
                href={source.url}
                target="_blank"
                rel="noreferrer"
                className="font-medium text-slate-700 underline underline-offset-2 hover:text-slate-950 dark:text-slate-300 dark:hover:text-white"
              >
                {source.label}
              </a>{' '}
              — {source.license}
            </li>
          ))}
        </ol>
      </section>
    </>
  );
}
