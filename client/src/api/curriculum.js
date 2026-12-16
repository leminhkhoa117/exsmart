import { AI_TIMEOUT_MS, api, unwrap } from './client.js';
import { streamSseJson } from './sse.js';

export const getCurriculum = () => api.get('/curriculum').then(unwrap);

export const getLesson = (slug, surface) =>
  api.get(`/curriculum/lessons/${slug}`, { params: surface ? { surface } : {} }).then(unwrap);

export const markLessonProgress = (slug, status) =>
  api.put(`/curriculum/progress/${slug}`, { status }).then(unwrap);

export const submitLessonQuiz = (slug, answers) =>
  api.post(`/curriculum/lessons/${slug}/quiz`, { answers }).then(unwrap);

export const generateLessonQuizAi = (slug, count = 5) =>
  api
    .post(`/curriculum/lessons/${slug}/quiz-ai`, { count }, { timeout: AI_TIMEOUT_MS })
    .then(unwrap);

/** Quiz AI từ nội dung giáo trình theo chương hoặc cả cuốn (module). */
export const generateModuleQuizAi = (moduleKey, { count = 5, chapter } = {}) =>
  api
    .post(
      `/curriculum/modules/${moduleKey}/quiz-ai`,
      chapter ? { count, chapter } : { count },
      { timeout: AI_TIMEOUT_MS },
    )
    .then(unwrap);

/** Chat gia sư của cả cuốn sách (module), dạng stream; kèm bài/chương đang đọc để ưu tiên ngữ cảnh. */
export const askModuleCoachStream = ({ moduleKey, message, history, lesson, chapter, onDelta, signal }) =>
  streamSseJson(`/curriculum/modules/${moduleKey}/ask/stream`, {
    body: {
      message,
      history,
      ...(lesson ? { lesson } : {}),
      ...(chapter ? { chapter } : {}),
    },
    signal,
    onDelta,
  });

/** Chat hỏi đáp theo bài học, dạng stream như chat cơ bắp. */
export const askLessonCoachStream = ({ slug, message, history, onDelta, signal }) =>
  streamSseJson(`/curriculum/lessons/${slug}/ask/stream`, {
    body: { message, history },
    signal,
    onDelta,
  });

export const askLessonCoach = (payload) =>
  api
    .post(`/curriculum/lessons/${payload.slug}/ask`, payload, { timeout: AI_TIMEOUT_MS })
    .then(unwrap);
