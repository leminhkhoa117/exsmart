import { useState } from 'react';
import { useMutation } from '@tanstack/react-query';
import { Alert, Icon, Spinner } from '../../../components/ui.jsx';
import { generateModuleQuizAi } from '../../../api/curriculum.js';
import { getErrorMessage } from '../../../api/client.js';
import QuizRunner from './QuizRunner.jsx';

/** Trang cuối cuốn: quiz AI ôn toàn bộ cuốn (mọi chương) từ nội dung giáo trình. */
export default function BookFinalQuiz({ mod }) {
  const [count, setCount] = useState(5);
  const [quiz, setQuiz] = useState(null);
  const [sourceTitle, setSourceTitle] = useState('');
  const [error, setError] = useState(null);

  const createQuiz = useMutation({
    mutationFn: () => generateModuleQuizAi(mod.key, { count }),
    onSuccess: (data) => {
      setQuiz(data.quiz);
      setSourceTitle(data.scopeTitle || mod.vi);
      setError(null);
    },
    onError: (err) => setError(getErrorMessage(err)),
  });

  if (quiz) {
    return (
      <QuizRunner
        quiz={quiz}
        sourceTitle={sourceTitle}
        regenerating={createQuiz.isPending}
        onRegenerate={() => createQuiz.mutate()}
      />
    );
  }

  return (
    <div className="mx-auto max-w-xl py-8 text-center">
      <span className="mx-auto grid h-16 w-16 place-items-center rounded-full border-2 border-[#1e1d1b] bg-[#ffd84d] text-[#1e1d1b] dark:border-[#f3ecdb]">
        <Icon name="cards" className="h-8 w-8" />
      </span>
      <p className="mt-5 font-mono text-[10px] font-bold uppercase tracking-[0.18em] text-slate-500 dark:text-slate-400">Trang cuối cuốn</p>
      <h2 className="mt-2 font-display text-[26px] font-black uppercase leading-tight text-slate-900 dark:text-white">Quiz cuối cuốn</h2>
      <p className="mx-auto mt-3 max-w-md text-[13.5px] leading-relaxed text-slate-600 dark:text-slate-300">
        AI tạo câu hỏi chỉ từ kiến thức của <strong>{mod.vi}</strong> — phủ {mod.lessonCount} bài trong {mod.chapters.length} chương. Làm xong hãy lật lại mục lục để ôn đúng phần còn yếu.
      </p>

      {error && (<Alert tone="danger" className="mt-4 text-left">{error}</Alert>)}

      <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
        <label className="flex items-center gap-2 text-[12px] font-semibold text-slate-600 dark:text-slate-300">
          Số câu
          <select className="select !w-28" value={count} disabled={createQuiz.isPending} onChange={(e) => setCount(Number(e.target.value))} aria-label="Số câu quiz">
            {[3, 5, 8, 10].map((n) => (<option key={n} value={n}>{n} câu</option>))}
          </select>
        </label>
        <button type="button" className="btn-primary" disabled={createQuiz.isPending} onClick={() => createQuiz.mutate()}>
          {createQuiz.isPending ? <Spinner className="h-4 w-4 text-white" /> : <Icon name="cards" className="h-4 w-4" />}
          {createQuiz.isPending ? 'AI đang đọc cả cuốn...' : 'Bắt đầu làm quiz'}
        </button>
      </div>
      {createQuiz.isPending && (
        <p className="mt-3 text-xs text-slate-500 dark:text-slate-400">Thường mất 15-40 giây. Câu hỏi chỉ dựa trên giáo trình của cuốn này.</p>
      )}
    </div>
  );
}
