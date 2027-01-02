const BASE_GLOSSARY = [
  [
    '95% CI',
    'Khoảng tin cậy 95%',
    ['KTC 95%', 'KTC95%', '95% confidence interval', 'CI 95%'],
    'Khoảng ước lượng cho biết độ chính xác của kết quả. Nếu lặp lại nghiên cứu nhiều lần với cùng phương pháp, khoảng 95% các khoảng tính được sẽ chứa giá trị thật.',
    'Chênh lệch 2 kg với KTC 95% từ −1 đến 5 kg vẫn phù hợp với khả năng không có chênh lệch.',
  ],
  [
    'p-value',
    'Giá trị p',
    ['p value', 'p‑value'],
    'Nếu giả thuyết không và các giả định phân tích đều đúng, đây là xác suất quan sát thấy kết quả ít nhất cũng cực đoan như kết quả đã đo.',
    'p = 0,03 chưa cho biết mức tăng sức mạnh có đáng kể trong phòng tập hay không.',
  ],
  [
    'I²',
    'Độ không đồng nhất',
    ['I-squared', 'I^2'],
    'Ước tính tỷ lệ biến thiên giữa các kết quả nghiên cứu do khác biệt thực sự giữa nghiên cứu, ngoài sai số lấy mẫu.',
    'I² cao là lý do để xem lại sự khác nhau về đối tượng và chương trình tập.',
  ],
  [
    'MD',
    'Chênh lệch trung bình',
    ['mean difference', 'khác biệt trung bình'],
    'Lấy trung bình của nhóm này trừ trung bình của nhóm kia. Kết quả giữ nguyên đơn vị đo.',
    'Nhóm A tăng 4 kg và nhóm B tăng 3 kg thì MD của A so với B là 1 kg.',
  ],
  [
    'SMD',
    'Chênh lệch trung bình chuẩn hoá',
    ['standardized mean difference', 'chênh lệch trung bình chuẩn hóa'],
    'Chênh lệch trung bình được chia cho độ lệch chuẩn để có thể so sánh kết quả dùng các thang đo khác nhau.',
    'SMD = 0,4 nghĩa là hai nhóm cách nhau 0,4 độ lệch chuẩn.',
  ],
  [
    'DEXA',
    'Đo hấp thụ tia X năng lượng kép',
    ['DXA', 'dual-energy X-ray absorptiometry'],
    'Kỹ thuật dùng tia X ở hai mức năng lượng để ước tính lượng mỡ, mô nạc và khoáng xương.',
    'Đo DEXA trước và sau chương trình tập giúp theo dõi thay đổi thành phần cơ thể.',
  ],
  [
    'LBM',
    'Khối lượng nạc',
    ['lean body mass', 'khối lượng cơ thể nạc', 'khối nạc'],
    'Phần khối lượng cơ thể gồm cơ, nước, xương và các mô nạc khác. Nước thay đổi cũng có thể làm chỉ số này thay đổi.',
    'LBM tăng 1 kg chưa đủ để kết luận đã tăng 1 kg cơ.',
  ],
  [
    'BFM',
    'Khối lượng mỡ cơ thể',
    ['body fat mass', 'khối lượng mỡ'],
    'Tổng lượng mỡ trong cơ thể, thường tính bằng kg. Tỷ lệ phần trăm mỡ còn phụ thuộc vào cân nặng.',
    'Người nặng 70 kg có 20% mỡ thì BFM khoảng 14 kg.',
  ],
  [
    'RCT',
    'Thử nghiệm ngẫu nhiên có đối chứng',
    ['randomized controlled trial', 'RCTs', 'thử nghiệm đối chứng ngẫu nhiên'],
    'Người tham gia được phân nhóm ngẫu nhiên để so sánh can thiệp với nhóm đối chứng. Cách này giúp giảm khác biệt có hệ thống giữa các nhóm.',
    'Chia ngẫu nhiên người tập vào nhóm dùng whey và nhóm dùng giả dược.',
  ],
  [
    'Meta-analysis',
    'Phân tích gộp',
    ['meta analysis', 'phân tích tổng hợp'],
    'Phương pháp thống kê kết hợp kết quả từ nhiều nghiên cứu để ước tính hiệu quả chung. Cần xem các nghiên cứu có đủ tương đồng để gộp hay không.',
    'Gộp năm thử nghiệm để ước tính chênh lệch sức mạnh giữa hai chế độ ăn.',
  ],
  [
    'Systematic review',
    'Tổng quan hệ thống',
    ['tổng quan có hệ thống'],
    'Nhóm tác giả tìm kiếm, chọn và đánh giá nghiên cứu theo tiêu chí định trước để trả lời một câu hỏi cụ thể.',
    'Chỉ chọn các thử nghiệm kéo dài ít nhất sáu tuần ở người mới tập.',
  ],
  [
    'Risk of bias',
    'Nguy cơ sai lệch',
    ['RoB 2', 'RoB2', 'nguy cơ thiên lệch'],
    'Khả năng thiết kế, cách thực hiện hoặc báo cáo khiến kết quả lệch có hệ thống. RoB 2 là công cụ đánh giá nguy cơ này trong thử nghiệm ngẫu nhiên.',
    'Nếu nhiều người bỏ tập vì đau và bị loại khỏi phân tích, lợi ích có thể bị đánh giá quá cao.',
  ],
  [
    'Publication bias',
    'Thiên lệch công bố',
    ['sai lệch công bố'],
    'Kết quả nghiên cứu có thể ảnh hưởng đến khả năng bài được xuất bản, khiến bằng chứng công khai thiếu cân đối.',
    'Các thử nghiệm không thấy lợi ích ít được đăng có thể khiến hiệu quả gộp trông lớn hơn.',
  ],
  [
    'Sample size',
    'Cỡ mẫu',
    ['kích thước mẫu'],
    'Số đơn vị được nghiên cứu, thường là số người tham gia. Khi các yếu tố khác như nhau, mẫu lớn hơn thường cho ước lượng chính xác hơn.',
    'Hai nhóm gồm 20 người mỗi nhóm có tổng cỡ mẫu là 40.',
  ],
  [
    'Placebo',
    'Hiệu ứng giả dược',
    ['giả dược', 'placebo effect'],
    'Giả dược mô phỏng can thiệp nhưng thiếu thành phần đang được thử. Kỳ vọng và bối cảnh điều trị vẫn có thể ảnh hưởng tới cảm nhận.',
    'Người uống nước không chứa caffeine vẫn có thể thấy tỉnh táo nếu nghĩ mình vừa dùng caffeine.',
  ],
].map(([en, vi, aliases, explanation, example]) => ({ en, vi, aliases, explanation, example }));

function keys(term) {
  return [term.en, term.vi, ...(Array.isArray(term.aliases) ? term.aliases : [])]
    .map((key) =>
      String(key || '')
        .trim()
        .toLowerCase(),
    )
    .filter(Boolean);
}

export function mergeGlossary(terms) {
  const result = Array.isArray(terms) ? terms.filter((term) => term?.en) : [];
  const known = new Map();
  result.forEach((term) => keys(term).forEach((key) => known.set(key, term)));
  for (const base of BASE_GLOSSARY) {
    const match = keys(base)
      .map((key) => known.get(key))
      .find(Boolean);
    if (!match) result.push(base);
    else {
      // Keep the article definition even when matching an alternate spelling.
      const index = result.indexOf(match);
      const merged = { ...match, aliases: [...new Set([...keys(match), ...keys(base)])] };
      result[index] = merged;
      keys(merged).forEach((key) => known.set(key, merged));
    }
  }
  return result;
}

export function createMatcher(terms) {
  const lookup = new Map();
  for (const term of terms || []) {
    for (const key of keys(term)) {
      // Recognised statistical notation is useful even at two characters.
      if ((key.length >= 3 || key === 'i²' || key === 'md') && !lookup.has(key))
        lookup.set(key, term);
    }
  }
  const alternatives = [...lookup.keys()]
    .sort((a, b) => b.length - a.length)
    .map((key) => key.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
    .join('|');
  const word = '[\\p{L}\\p{M}\\p{N}_]';
  const pattern = alternatives && new RegExp(`(?<!${word})(${alternatives})(?!${word})`, 'giu');
  return (text) => {
    if (!pattern) return [text];
    const used = new Set();
    return text.split(pattern).map((part, index) => {
      const term = index % 2 && lookup.get(part.toLowerCase());
      if (!term || used.has(term.en)) return part;
      used.add(term.en);
      return { term, label: part };
    });
  };
}
