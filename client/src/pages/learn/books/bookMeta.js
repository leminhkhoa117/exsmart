// Metadata hiển thị cho 6 cuốn sách giáo trình (1 cuốn = 1 module).
// cover: ảnh bìa thật 4:5 (nguồn book-covers/, WebP 1200×1500 trong public/curriculum/covers).
// Màu/icon vẫn dùng cho nội trang, fallback và các thành phần khác của trình đọc.

export const BOOK_META = {
  anat: { color: '#7fc8f8', soft: '#e0f2fd', icon: 'body', cover: '/curriculum/covers/anat.webp' },
  phys: { color: '#9bd770', soft: '#e9f6dc', icon: 'activity', cover: '/curriculum/covers/phys.webp' },
  nutr: { color: '#ffd84d', soft: '#fff3c4', icon: 'utensils', cover: '/curriculum/covers/nutr.webp' },
  fit: { color: '#ff6b5a', soft: '#ffe1db', icon: 'target', cover: '/curriculum/covers/fit.webp' },
  rehab: { color: '#b79cff', soft: '#eae2ff', icon: 'checkCircle', cover: '/curriculum/covers/rehab.webp' },
  case: { color: '#63d2c6', soft: '#d3f4ee', icon: 'notebook', cover: '/curriculum/covers/case.webp' },
};

const FALLBACK = { color: '#ffd84d', soft: '#fff3c4', icon: 'book' };

export function bookMeta(key) {
  return BOOK_META[key] || FALLBACK;
}

// Gia sư AI riêng của từng cuốn: tên gọi, lời chào và câu hỏi gợi ý sát nội dung
// cuốn đó (nút AI nổi cạnh sách mở ra khung chat này).
export const BOOK_AI = {
  anat: {
    tagline: 'Gia sư giải phẫu',
    intro:
      'Hỏi mình về thuật ngữ, cơ, xương, khớp hay cách gắn giải phẫu vào buổi tập — mình trả lời từ cả cuốn và chỉ đúng bài để bạn lật tới.',
    suggestions: [
      'Phân biệt mặt phẳng sagittal, frontal và transverse thế nào?',
      'Cơ nào hay bị gọi nhầm tên nhất trong cuốn này?',
      'Gắn thuật ngữ giải phẫu vào buổi tập squat thế nào?',
      'Mới bắt đầu nên đọc chương nào trước?',
    ],
  },
  phys: {
    tagline: 'Gia sư sinh lý',
    intro:
      'Hỏi mình về cơ chế co cơ, hệ năng lượng, tim mạch, thích ứng và phục hồi — mình nối kiến thức cả cuốn với giáo án thật.',
    suggestions: [
      'Hệ năng lượng nào chi phối set 5RM so với set 15 rep?',
      'Vì sao volume cao hơn chưa chắc tăng cơ nhanh hơn?',
      'DOMS khác chấn thương ở điểm nào?',
      'Tim mạch thích ứng ra sao khi tập sức bền?',
    ],
  },
  nutr: {
    tagline: 'Gia sư dinh dưỡng',
    intro:
      'Hỏi mình về năng lượng, macro, nước, supplement hay chiến lược giảm mỡ – tăng cơ; mình trả lời theo bằng chứng trong cuốn.',
    suggestions: [
      'Ước tính protein mục tiêu cho người 70 kg đang giảm mỡ?',
      'Creatine dùng liều bao nhiêu, có cần giai đoạn nạp không?',
      'Vì sao cân nặng tăng vọt sau ngày ăn nhiều carb?',
      'Refeed khác cheat day thế nào?',
    ],
  },
  fit: {
    tagline: 'Gia sư thể chất',
    intro:
      'Hỏi mình về sức mạnh, sức bền, mobility, thăng bằng và cách test thể chất khách hàng bằng dụng cụ đơn giản.',
    suggestions: [
      'Phân biệt sức mạnh tối đa và sức bền cơ?',
      'Test nào đánh giá sức bền tim mạch dễ dùng ở phòng tập?',
      'Mobility khác stretching ở điểm nào?',
      'Nên đo thăng bằng bằng test nào?',
    ],
  },
  rehab: {
    tagline: 'Gia sư phục hồi',
    intro:
      'Hỏi mình về lành thương, chấn thương thường gặp, khoa học về đau và ranh giới chuyển khách sang chuyên gia y tế.',
    suggestions: [
      'Red flags nào cần chuyển khách sang bác sĩ ngay?',
      'Tendinopathy nên tập tải thế nào cho đúng?',
      'Phân biệt đau lưng cơ học với dấu hiệu rễ thần kinh?',
      'Khi nào khách đau khớp gối nên tạm ngừng tập?',
    ],
  },
  case: {
    tagline: 'Gia sư ca thực tế',
    intro:
      'Hỏi mình cách ghép kiến thức 5 phần thành giáo án và kế hoạch ăn cho từng ca khách — từ buổi đầu tới lúc re-test.',
    suggestions: [
      'Quy trình cá nhân hoá giáo án cho khách mới gồm mấy bước?',
      'Khách mới tập nên khởi đầu với volume bao nhiêu?',
      'Điều chỉnh calo cho khách giảm mỡ qua từng tuần thế nào?',
      'Khi nào nên re-test và chỉnh giáo án?',
    ],
  },
};

const AI_FALLBACK = {
  tagline: 'Gia sư cuốn sách',
  intro: 'Hỏi mình bất cứ điều gì trong cuốn sách này — mình trả lời từ toàn bộ nội dung cuốn.',
  suggestions: ['Tóm tắt cuốn này trong 5 ý chính?', 'Bài nào quan trọng nhất nên đọc trước?'],
};

export function bookAi(key) {
  return BOOK_AI[key] || AI_FALLBACK;
}

export function bookPercent(mod) {
  if (!mod?.lessonCount) return 0;
  return Math.round((mod.completed / mod.lessonCount) * 100);
}

/** Danh sách bài phẳng theo thứ tự đọc trong cuốn. */
export function flattenLessons(mod) {
  if (!mod) return [];
  return mod.chapters.flatMap((chapter) =>
    chapter.lessons.map((lesson) => ({ ...lesson, chapterNo: chapter.no, chapterTitle: chapter.title })),
  );
}

/**
 * Cấu trúc "unit" của một cuốn sách theo thứ tự lật trang:
 * Mục lục → (mở đầu chương → từng bài → ôn tập cuối chương) × N → Quiz cuối cuốn → Hết cuốn.
 * Mỗi unit là một dòng nội dung (flow) được chia thành các trang vật lý khi đo;
 * riêng 'end' là trang tĩnh 1 trang. id của unit bài học chính là slug (khớp ?lesson=).
 */
export function buildBookUnits(mod) {
  if (!mod) return [];
  const units = [
    {
      id: 'toc',
      type: 'toc',
      label: 'Mục lục',
      runningHead: mod.en,
    },
  ];
  for (const chapter of mod.chapters) {
    const count = chapter.lessons.length;
    const minutes = chapter.lessons.reduce((sum, l) => sum + (l.minutes || 0), 0);
    units.push({
      id: 'chapter-' + chapter.no,
      type: 'opener',
      chapterNo: chapter.no,
      chapter,
      label: 'Chương ' + chapter.no + ': ' + chapter.title,
      runningHead: 'Chương ' + chapter.no + ' · ' + mod.vi,
      minutes,
    });
    chapter.lessons.forEach((lesson, index) => {
      units.push({
        id: lesson.slug,
        type: 'lesson',
        chapterNo: chapter.no,
        chapter,
        lessonSlug: lesson.slug,
        lesson,
        orderInChapter: index + 1,
        countInChapter: count,
        label: lesson.title,
        runningHead: 'Chương ' + chapter.no + ' · ' + chapter.title,
      });
    });
    units.push({
      id: 'review-' + chapter.no,
      type: 'review',
      chapterNo: chapter.no,
      chapter,
      moments: minutes,
      label: 'Ôn tập chương ' + chapter.no,
      runningHead: 'Ôn tập chương ' + chapter.no,
    });
  }
  units.push({
    id: 'quiz',
    type: 'final-quiz',
    label: 'Quiz cuối cuốn',
    runningHead: mod.vi,
  });
  units.push({
    id: 'end',
    type: 'end',
    label: 'Hết cuốn',
    runningHead: '',
    static: true,
  });
  return units;
}

/**
 * Unit đích suy ra từ URL (?lesson=, ?page=, ?focus=quiz).
 * focus=quiz (bấm "ôn tập" một bài) mở thẳng trang ôn tập cuối chương của bài đó,
 * vì quiz đã dời về cuối mỗi chương.
 */
export function resolveTargetUnitId({ slug, pageParam, focus = '' }, unitById) {
  if (pageParam && unitById.has(pageParam)) return pageParam;
  if (focus === 'quiz') {
    const lessonUnit = slug ? unitById.get(slug) : null;
    if (lessonUnit?.chapterNo && unitById.has('review-' + lessonUnit.chapterNo)) {
      return 'review-' + lessonUnit.chapterNo;
    }
    if (unitById.has('quiz')) return 'quiz';
  }
  if (slug && unitById.has(slug)) return slug;
  return 'toc';
}

export function lessonStatusLabel(status) {
  if (status === 'completed') return 'Đã học xong';
  if (status === 'reading') return 'Đang học';
  return 'Chưa học';
}
