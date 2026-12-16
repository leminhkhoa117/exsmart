import { useEffect, useMemo, useState } from 'react';
import { useSearchParams } from 'react-router-dom';
import { useMutation, useQuery } from '@tanstack/react-query';
import clsx from 'clsx';
import { Alert, Badge, Card, Field, Icon, PageHeader, Segmented, Spinner } from '../../components/ui.jsx';
import { generateLessonQuizAi, generateModuleQuizAi, getCurriculum } from '../../api/curriculum.js';
import { getErrorMessage } from '../../api/client.js';
import { bookMeta } from './books/bookMeta.js';
import QuizRunner from './books/QuizRunner.jsx';

const SCOPES = [
  { value: 'lesson', label: 'Một bài học' },
  { value: 'chapter', label: 'Một chương' },
  { value: 'book', label: 'Cả cuốn sách' },
];

function scopeLabel(scope) {
  if (scope === 'chapter') return 'chương đã chọn';
  if (scope === 'book') return 'toàn bộ cuốn sách';
  return 'bài học đã chọn';
}

/**
 * Tạo quiz AI từ nội dung giáo trình: chọn cuốn (module) rồi phạm vi
 * một bài / một chương / cả cuốn. Không còn nguồn "bài nghiên cứu đã tóm tắt".
 */
export default function QuizPage() {
  const [params] = useSearchParams();
  const paramBook = params.get('book') || '';
  const paramScope = ['lesson', 'chapter', 'book'].includes(params.get('scope')) ? params.get('scope') : '';

  const curriculumQuery = useQuery({ queryKey: ['curriculum'], queryFn: getCurriculum });
  const modules = useMemo(() => curriculumQuery.data?.modules || [], [curriculumQuery.data]);

  const [bookKey, setBookKey] = useState('');
  const [scope, setScope] = useState('lesson');
  const [chapterNo, setChapterNo] = useState(1);
  const [lessonSlug, setLessonSlug] = useState('');
  const [count, setCount] = useState(5);
  const [quiz, setQuiz] = useState(null);
  const [quizSource, setQuizSource] = useState('');
  const [error, setError] = useState(null);

  const resetQuiz = () => {
    setQuiz(null);
    setQuizSource('');
    setError(null);
  };

  const pickDefaultsForBook = (key, preferredLessonSlug = '') => {
    const mod = modules.find((m) => m.key === key);
    if (!mod) return;
    const firstChapter = mod.chapters[0];
    setChapterNo(firstChapter?.no || 1);
    const lessons = mod.chapters.flatMap((c) => c.lessons);
    setLessonSlug(lessons.some((l) => l.slug === preferredLessonSlug) ? preferredLessonSlug : lessons[0]?.slug || '');
  };

  // Mặc định lần đầu: ưu tiên ?book=&scope= (từ nút "Quiz từ cuốn này" trong sách),
  // rồi tới bài đang học dở (continueLesson), cuối cùng là cuốn đầu tiên.
  useEffect(() => {
    if (!modules.length || bookKey) return;
    let mod = modules.find((m) => m.key === paramBook) || null;
    let preferred = '';
    const continueSlug = curriculumQuery.data?.continueLesson || '';
    if (!mod && continueSlug) {
      mod = modules.find((m) => m.chapters.some((c) => c.lessons.some((l) => l.slug === continueSlug))) || null;
      preferred = continueSlug;
    }
    const target = mod || modules[0];
    setBookKey(target.key);
    if (paramScope) setScope(paramScope);
    pickDefaultsForBook(target.key, preferred);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modules, bookKey]);

  const book = modules.find((m) => m.key === bookKey) || null;
  const selectedLesson = useMemo(() => {
    if (!book) return null;
    for (const chapter of book.chapters) {
      const found = chapter.lessons.find((l) => l.slug === lessonSlug);
      if (found) return { ...found, chapterNo: chapter.no, chapterTitle: chapter.title };
    }
    return null;
  }, [book, lessonSlug]);

  const selectBook = (key) => {
    setBookKey(key);
    resetQuiz();
    pickDefaultsForBook(key);
  };

  const selectScope = (value) => {
    setScope(value);
    resetQuiz();
    if (value === 'lesson' && count > 8) setCount(5);
  };

  const countOptions = scope === 'lesson' ? [3, 5, 8] : [3, 5, 8, 10];

  const createQuiz = useMutation({
    mutationFn: async () => {
      if (scope === 'lesson') {
        const data = await generateLessonQuizAi(lessonSlug, count);
        return { quiz: data.quiz, source: selectedLesson ? selectedLesson.title : data.lessonSlug };
      }
      const data = await generateModuleQuizAi(bookKey, {
        count,
        chapter: scope === 'chapter' ? chapterNo : undefined,
      });
      return { quiz: data.quiz, source: data.scopeTitle || book?.vi || '' };
    },
    onSuccess: (data) => {
      setQuiz(data.quiz);
      setQuizSource(data.source);
      setError(null);
      window.scrollTo({ top: 0, behavior: 'smooth' });
    },
    onError: (err) => setError(getErrorMessage(err)),
  });

  const canGenerate = scope === 'lesson' ? Boolean(lessonSlug) : Boolean(bookKey);

  if (curriculumQuery.isLoading) {
    return (<Card><Spinner /></Card>);
  }
  if (curriculumQuery.isError) {
    return <Alert tone="danger">{getErrorMessage(curriculumQuery.error)}</Alert>;
  }

  return (
    <div>
      <PageHeader
        subtitle="AI tạo câu trắc nghiệm chỉ từ kiến thức giáo trình bạn chọn — một bài, một chương hoặc cả cuốn sách. Không dùng bài nghiên cứu."
        actions={<Badge tone="success"><Icon name="notebook" className="mr-1 h-3 w-3" />Từ giáo trình</Badge>}
      />

      {error && (<Alert tone="danger" className="mb-4">{error}</Alert>)}

      <Card className="mb-4 space-y-4">
        <div>
          <p className="label">1 · Chọn cuốn sách</p>
          <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3" role="radiogroup" aria-label="Chọn cuốn sách">
            {modules.map((mod) => {
              const meta = bookMeta(mod.key);
              const selected = mod.key === bookKey;
              return (
                <button
                  key={mod.key}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  onClick={() => selectBook(mod.key)}
                  disabled={createQuiz.isPending}
                  className={clsx('flex items-center gap-2.5 rounded-xl border-2 px-3 py-2.5 text-left transition', selected ? 'border-[#1e1d1b] bg-[#fffdf6] shadow-[3px_3px_0_#1e1d1b] dark:border-[#f3ecdb] dark:bg-[#2c2820]' : 'border-line hover:border-[#1e1d1b] dark:border-white/15 dark:hover:border-[#f3ecdb]')}
                >
                  <span className="h-9 w-3.5 shrink-0 rounded-sm border border-[#1e1d1b]/60" style={{ backgroundColor: meta.color }} aria-hidden="true" />
                  <span className="min-w-0">
                    <span className="block truncate text-[13px] font-extrabold text-slate-800 dark:text-slate-100">{mod.vi}</span>
                    <span className="block font-mono text-[10px] uppercase tracking-wide text-slate-500 dark:text-slate-400">{mod.lessonCount} bài · {mod.completed} đã xong</span>
                  </span>
                </button>
              );
            })}
          </div>
        </div>

        <div className="flex flex-col gap-3 lg:flex-row lg:items-end">
          <Field label="2 · Phạm vi kiến thức" className="shrink-0">
            <Segmented options={SCOPES} value={scope} onChange={selectScope} />
          </Field>
          {scope !== 'book' && (
            <Field label="Chương" className="flex-1">
              <select className="select" value={chapterNo} disabled={createQuiz.isPending || !book} onChange={(e) => { setChapterNo(Number(e.target.value)); resetQuiz(); }}> 
                {(book?.chapters || []).map((chapter) => (
                  <option key={chapter.no} value={chapter.no}>Chương {chapter.no}: {chapter.title}</option>
                ))}
              </select>
            </Field>
          )}
          {scope === 'lesson' && (
            <Field label="Bài học" className="flex-1">
              <select className="select" value={lessonSlug} disabled={createQuiz.isPending || !book} onChange={(e) => { setLessonSlug(e.target.value); resetQuiz(); }}> 
                {(book?.chapters || []).map((chapter) => (
                  <optgroup key={chapter.no} label={'Chương ' + chapter.no + ': ' + chapter.title}>
                    {chapter.lessons.map((lesson) => (
                      <option key={lesson.slug} value={lesson.slug}>{lesson.title}</option>
                    ))}
                  </optgroup>
                ))}
              </select>
            </Field>
          )}
          <Field label="Số câu" className="w-full shrink-0 lg:w-28">
            <select className="select" value={count} disabled={createQuiz.isPending} onChange={(e) => setCount(Number(e.target.value))}>
              {countOptions.map((n) => (<option key={n} value={n}>{n} câu</option>))}
            </select>
          </Field>
          <button type="button" className="btn-primary shrink-0" disabled={!canGenerate || createQuiz.isPending} onClick={() => createQuiz.mutate()}>
            {createQuiz.isPending ? <Spinner className="h-4 w-4 text-white" /> : <Icon name="cards" className="h-4 w-4" />}
            {createQuiz.isPending ? 'AI đang đọc giáo trình...' : quiz ? 'Tạo quiz mới' : 'Tạo quiz ' + count + ' câu'}
          </button>
        </div>

        <p className="text-xs text-slate-500 dark:text-slate-400">
          {createQuiz.isPending
            ? 'AI đang tạo câu hỏi từ ' + scopeLabel(scope) + '. Thường mất 15-40 giây; câu hỏi chỉ dựa trên giáo trình đã chọn.'
            : scope === 'book'
              ? 'Phạm vi cả cuốn: câu hỏi phủ nhiều chương trong cuốn đã chọn.'
              : scope === 'chapter'
                ? 'Phạm vi một chương: câu hỏi chỉ từ các bài trong chương đã chọn.'
                : 'Phạm vi một bài: câu hỏi bám sát mục tiêu và nội dung của bài đã chọn.'}
        </p>
      </Card>

      {quiz && (
        <QuizRunner quiz={quiz} sourceTitle={quizSource} regenerating={createQuiz.isPending} onRegenerate={() => createQuiz.mutate()} />
      )}
    </div>
  );
}
