import { useSearchParams } from 'react-router-dom';
import { PageHeader, Segmented } from '../components/ui.jsx';
import KeepAliveTabs from '../components/KeepAliveTabs.jsx';
import GlossaryPage from './learn/GlossaryPage.jsx';
import FlashcardsPage from './learn/FlashcardsPage.jsx';
import NotesPage from './learn/NotesPage.jsx';
import QuizPage from './learn/QuizPage.jsx';
import CurriculumPage from './learn/CurriculumPage.jsx';
import BookReader from './learn/books/BookReader.jsx';

const TABS = [
  { value: 'curriculum', label: 'Giáo trình', icon: 'notebook' },
  { value: 'glossary', label: 'Từ điển' },
  { value: 'flashcards', label: 'Flashcard' },
  { value: 'quiz', label: 'Quiz' },
  { value: 'notes', label: 'Sổ tay' },
];

export default function Learn() {
  const [params, setParams] = useSearchParams();
  const raw = params.get('tab');
  const tab = ['glossary', 'flashcards', 'quiz', 'notes', 'curriculum'].includes(raw)
    ? raw
    : 'curriculum';
  const lessonSlug = params.get('lesson');
  const bookKey = params.get('book');
  const pageParam = params.get('page');
  const focusParam = params.get('focus') || '';

  const change = (value) => {
    const next = new URLSearchParams(params);
    if (value === 'curriculum') next.delete('tab');
    else next.set('tab', value);
    next.delete('lesson');
    next.delete('book');
    next.delete('page');
    next.delete('focus');
    setParams(next);
  };

  const openLesson = (slug, { focus = '', book = '' } = {}) => {
    const next = new URLSearchParams(params);
    next.set('lesson', slug);
    next.delete('page');
    if (book) next.set('book', book);
    if (focus) next.set('focus', focus);
    else next.delete('focus');
    if (tab !== 'curriculum') next.set('tab', 'curriculum');
    setParams(next);
  };

  const closeLesson = () => {
    const next = new URLSearchParams(params);
    next.delete('lesson');
    next.delete('book');
    next.delete('page');
    next.delete('focus');
    setParams(next);
  };

  const openBook = (key) => {
    const next = new URLSearchParams(params);
    next.set('book', key);
    next.delete('lesson');
    next.delete('page');
    next.delete('focus');
    next.delete('tab');
    setParams(next);
  };

  // Điều hướng trong cuốn: ?page=toc|chapter-N|quiz hoặc ?lesson=<slug>.
  const navigateBookPage = ({ book = '', lesson = '', page = '' } = {}) => {
    const next = new URLSearchParams(params);
    if (book) next.set('book', book);
    if (lesson) next.set('lesson', lesson);
    else next.delete('lesson');
    if (page) next.set('page', page);
    else next.delete('page');
    next.delete('focus');
    next.delete('tab');
    setParams(next);
  };

  // Đang mở một cuốn sách (?book=, ?lesson= hoặc ?page=): hiện BookReader thay tab.
  // Tab vẫn mounted ẩn bên dưới để quay lại kệ giữ đúng vị trí cuộn của kệ sách.
  const lessonOpen = tab === 'curriculum' && Boolean(lessonSlug || bookKey || pageParam);

  const panes = [
    { value: 'curriculum', children: <CurriculumPage onSelectLesson={openLesson} onOpenBook={openBook} /> },
    { value: 'glossary', children: <GlossaryPage /> },
    { value: 'flashcards', children: <FlashcardsPage /> },
    { value: 'quiz', children: <QuizPage /> },
    { value: 'notes', children: <NotesPage /> },
  ];

  return (
    <div>
      {/* Sách mở dạng popup phủ lên trên kệ (tab vẫn mounted bên dưới,
          đóng popup quay lại đúng vị trí cuộn/state của kệ). */}
      <div>
        <PageHeader title={TABS.find((t) => t.value === tab)?.label} />
        <div className="mb-4 overflow-x-auto">
          <Segmented options={TABS} value={tab} onChange={change} />
        </div>
        <KeepAliveTabs active={tab} items={panes} />
      </div>
      {lessonOpen && (
        <BookReader
          bookKey={bookKey}
          slug={lessonSlug}
          page={pageParam}
          focus={focusParam}
          onNavigatePage={navigateBookPage}
          onOpenBook={openBook}
          onCloseBook={closeLesson}
        />
      )}
    </div>
  );
}
