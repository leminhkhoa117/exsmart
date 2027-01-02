// Local Vite preview only. Populate the reader cache from the curriculum files.
import React, { useState } from 'react';
import { createRoot } from 'react-dom/client';
import { MemoryRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { CURRICULUM_MODULES } from '../shared/curriculum/index.js';
import BookReader from './src/pages/learn/books/BookReader.jsx';
import BookShelf from './src/pages/learn/books/BookShelf.jsx';
import './src/index.css';

const cache = new QueryClient({ defaultOptions: { queries: { enabled: false, gcTime: Infinity } } });
const files = import.meta.glob('../shared/curriculum/lessons/*-*-*.js', { eager: true, import: 'default' });
const modules = CURRICULUM_MODULES.map(mod => {
  const all = Object.values(files).filter(l => l.module === mod.key)
    .sort((a, b) => a.chapter - b.chapter || a.order - b.order);
  const chapters = [];
  for (const lesson of all) {
    const progress = { status: 'reading' };
    cache.setQueryData(['curriculum-lesson', lesson.slug, ''], { lesson, progress });
    if (chapters.at(-1)?.no !== lesson.chapter) {
      chapters.push({ no: lesson.chapter, title: lesson.chapterTitle, lessons: [] });
    }
    chapters.at(-1).lessons.push({ ...lesson, ...progress });
  }
  return { ...mod, chapters, completed: 0, lessonCount: all.length, minutesTotal: all.reduce((n, l) => n + l.minutes, 0) };
});
cache.setQueryData(['curriculum'], { modules });

function Preview() {
  const [book, setBook] = useState('');
  return (
    <main style={{ width: 'min(92%, 1080px)', margin: '0 auto', paddingBlock: '32px' }}>
      <p className="mb-6 font-mono text-xs uppercase">Exsmart · Bản xem thử · Không lưu tiến độ</p>
      <BookShelf modules={modules} onOpenBook={setBook} />
      {book && <BookReader bookKey={book} onNavigatePage={() => {}} onOpenBook={setBook} onCloseBook={() => setBook('')} />}
    </main>
  );
}

createRoot(document.getElementById('root')).render(
  <React.StrictMode><MemoryRouter><QueryClientProvider client={cache}><Preview /></QueryClientProvider></MemoryRouter></React.StrictMode>,
);
