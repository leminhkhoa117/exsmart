import { useMemo } from 'react';
import { Link } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { Alert, Icon, LoadingBlock, PageHeader } from '../../components/ui.jsx';
import { getCurriculum } from '../../api/curriculum.js';
import { getErrorMessage } from '../../api/client.js';
import { useAuth } from '../../hooks/useAuth.jsx';
import { useLearningSummary } from '../../learning/useLearning.js';
import ContextLessonCard from '../../learning/ContextLessonCard.jsx';
import MasteryRing from '../../learning/MasteryRing.jsx';
import BookShelf from './books/BookShelf.jsx';

export default function CurriculumPage({ onSelectLesson, onOpenBook }) {
  const { user } = useAuth();
  const learningSummary = useLearningSummary();
  const curriculumQuery = useQuery({
    queryKey: ['curriculum'],
    queryFn: getCurriculum,
  });

  const data = curriculumQuery.data;

  const continueLesson = useMemo(() => {
    if (!data?.continueLesson) return null;
    for (const mod of data.modules) {
      for (const chapter of mod.chapters) {
        const found = chapter.lessons.find((l) => l.slug === data.continueLesson);
        if (found) return { lesson: found, module: mod };
      }
    }
    return null;
  }, [data]);

  if (curriculumQuery.isLoading) {
    return <LoadingBlock label="Đang tải giáo trình..." />;
  }

  if (curriculumQuery.isError) {
    return <Alert tone="danger">{getErrorMessage(curriculumQuery.error)}</Alert>;
  }

  const { modules, overall } = data;

  return (
    <div className="space-y-5">
      <PageHeader
        subtitle={`${modules.length} cuốn sách · ${overall.totalLessons} bài — mỗi phần học là một cuốn có mục lục riêng, bấm bìa sách để mở và lật tới từng chương.`}
      />

      {/* Băng hành động: tiếp tục đúng chỗ đã dừng */}
      {continueLesson && (
        <button
          type="button"
          onClick={() => onSelectLesson(continueLesson.lesson.slug)}
          className="group flex w-full items-center gap-4 rounded-lg bg-pine-600 px-4 py-3.5 text-left text-white transition-colors hover:bg-pine-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-pine-600 sm:px-5 dark:bg-pine-500 dark:text-[color:var(--ts-on-accent-500)] dark:hover:bg-pine-400"
        >
          <span className="grid h-10 w-10 shrink-0 place-items-center rounded-md bg-white/15 dark:bg-black/15">
            <Icon name="play" className="h-4 w-4" />
          </span>
          <span className="min-w-0 flex-1">
            <span className="block font-mono text-[11px] uppercase tracking-[0.12em] text-white/75 dark:text-[color:var(--ts-on-accent-500)] dark:opacity-70">
              Tiếp tục học · {continueLesson.module.vi} · {continueLesson.lesson.minutes}′
            </span>
            <span className="block truncate font-display text-[17px] font-semibold leading-snug">
              {continueLesson.lesson.title}
            </span>
          </span>
          <Icon
            name="arrowUpRight"
            className="h-5 w-5 shrink-0 transition-transform group-hover:translate-x-0.5 group-hover:-translate-y-0.5"
          />
        </button>
      )}

      {/* Lộ trình cá nhân hoá + ôn tập: học đi kèm dữ liệu thật của user */}
      <section className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_320px]">
        <ContextLessonCard
          surface="learn.home"
          context={{
            goal: user?.profile?.goal,
            experience: user?.profile?.experience,
            conditions: user?.profile?.healthConditions || [],
          }}
          limit={1}
          title="Lộ trình của tôi"
        />
        <div className="panel !p-3.5">
          <div className="flex items-center justify-between gap-2">
            <div>
              <p className="font-mono text-[11px] font-semibold uppercase tracking-[0.13em] text-slate-500 dark:text-slate-400">
                Ôn tập hôm nay
              </p>
              <p className="mt-0.5 text-[11px] text-slate-500 dark:text-slate-400">
                {learningSummary.data
                  ? `${learningSummary.data.totals.completed}/${learningSummary.data.totals.total} bài · ${learningSummary.data.week.applies} áp dụng tuần này`
                  : 'Đang tổng hợp tiến độ…'}
              </p>
            </div>
            {learningSummary.data && (
              <MasteryRing value={learningSummary.data.totals.masteryAvg} label="Mastery" size={46} />
            )}
          </div>
          <div className="mt-2 space-y-1">
            {(learningSummary.data?.reviewDue || []).slice(0, 3).map((item) => (
              <button
                key={item.slug}
                type="button"
                onClick={() => onSelectLesson(item.slug, { focus: 'quiz' })}
                className="flex w-full items-center gap-2 rounded-lg px-1.5 py-1.5 text-left text-[12px] text-slate-600 hover:bg-paper-2 dark:text-slate-300 dark:hover:bg-white/[0.05]"
              >
                <Icon name="refresh" className="h-3.5 w-3.5 shrink-0 text-ochre-600 dark:text-ochre-300" />
                <span className="min-w-0 flex-1 truncate">{item.title}</span>
                <span className="shrink-0 font-mono text-[11px] text-slate-500 dark:text-slate-400">{item.quizBest}%</span>
              </button>
            ))}
            {learningSummary.data && !learningSummary.data.reviewDue.length && (
              <p className="py-1 text-[11.5px] text-slate-500 dark:text-slate-400">
                Chưa có bài nào cần ôn. Làm quiz sau mỗi bài để hệ thống nhắc đúng lúc.
              </p>
            )}
          </div>
          <Link
            to="/learn?tab=flashcards"
            className="-ml-1 mt-2 inline-flex min-h-9 items-center gap-1 px-1 text-[11px] font-semibold text-pine-700 hover:underline dark:text-pine-300"
          >
            <Icon name="cards" className="h-3 w-3" />
            Ôn bằng flashcard
          </Link>
        </div>
      </section>

      {/* Kệ sách: 6 cuốn, mỗi cuốn một phần học. */}
      <BookShelf modules={modules} onOpenBook={onOpenBook} />

      <p className="border-t border-line pt-3 text-[12px] leading-relaxed text-slate-500 dark:border-white/[0.08] dark:text-slate-400">
        Nội dung giáo dục cho huấn luyện viên, biên soạn từ nguồn uy tín liệt kê cuối mỗi
        bài — không thay thế đào tạo chứng chỉ hành nghề hay tư vấn y tế.
      </p>
    </div>
  );
}
