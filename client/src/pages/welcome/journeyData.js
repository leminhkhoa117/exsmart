/**
 * Dữ liệu hành trình hero: 4 trạm Đọc → Tính → Đo → Lên plan.
 * Copy lấy nguyên từ STEPS cũ của Welcome.jsx (không thêm khẳng định mới).
 * Tọa độ trạm tính theo % của viewBox 640x340 (anchor / viewBox, Task D muc 1.3).
 */

export const STEPS = [
  {
    number: '01',
    title: 'Tìm & đọc nghiên cứu',
    text: 'Dán DOI, link PubMed/PMC hoặc PDF. AI tóm tắt tiếng Việt, giữ nguyên số liệu và chỉ rõ chỗ chỉ dựa trên abstract.',
    icon: 'book',
    art: 'research',
  },
  {
    number: '02',
    title: 'Tính chỉ số',
    text: '1RM, BMR, TDEE, macro, % mỡ US Navy, FFMI và vùng nhịp tim — tất cả dùng cùng một hồ sơ.',
    icon: 'calculator',
    art: 'calculator',
  },
  {
    number: '03',
    title: 'Theo dõi cơ thể',
    text: 'Cân nặng, số đo, giấc ngủ, calo và cardio. Biểu đồ MA7 giúp bạn đọc xu hướng thay vì dao động từng ngày.',
    icon: 'activity',
    art: 'tracking',
  },
  {
    number: '04',
    title: 'Lên giáo án & ôn tập',
    text: 'Tạo giáo án theo quy tắc hoặc AI, log buổi tập, đọc volume theo nhóm cơ và biến kiến thức thành flashcard.',
    icon: 'dumbbell',
    art: 'plan',
  },
];

export const JOURNEY_PATH_D =
  'M176 444 C 252 456 360 458 452 450 C 530 442 592 456 664 446 C 742 436 800 430 868 438';

export const STATIONS = [
  {
    id: 'doc',
    mono: '01 — Đọc',
    short: 'Đọc',
    title: 'Tìm & đọc nghiên cứu',
    text: 'Dán DOI, link PubMed/PMC hoặc PDF. AI tóm tắt tiếng Việt, giữ nguyên số liệu và chỉ rõ chỗ chỉ dựa trên abstract.',
    chips: 'DOI · PubMed/PMC · PDF',
    icon: 'book',
    left: '18%',
    top: '76%',
  },
  {
    id: 'tinh',
    mono: '02 — Tính',
    short: 'Tính',
    title: 'Tính chỉ số',
    text: '1RM, BMR, TDEE, macro, % mỡ US Navy, FFMI và vùng nhịp tim — tất cả dùng cùng một hồ sơ.',
    chips: '1RM · BMR · TDEE · Navy · FFMI',
    icon: 'calculator',
    left: '47.1%',
    top: '76%',
  },
  {
    id: 'do',
    mono: '03 — Đo',
    short: 'Đo',
    title: 'Theo dõi cơ thể',
    text: 'Cân nặng, số đo, giấc ngủ, calo và cardio. Biểu đồ MA7 giúp bạn đọc xu hướng thay vì dao động từng ngày.',
    icon: 'activity',
    chips: 'MA7 · cân nặng · số đo · giấc ngủ · cardio',
    left: '69.2%',
    top: '76%',
  },
  {
    id: 'plan',
    mono: '04 — Lên plan',
    short: 'Lên plan',
    title: 'Lên giáo án & ôn tập',
    text: 'Tạo giáo án theo quy tắc hoặc AI, log buổi tập, đọc volume theo nhóm cơ và biến kiến thức thành flashcard.',
    chips: 'Giáo án · Nutrition · Flashcard SM-2',
    icon: 'dumbbell',
    left: '90.2%',
    top: '76%',
  },
];
