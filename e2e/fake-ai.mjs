// Fake AI server toi gian cho E2E UI test (OpenAI-compatible, dispatch theo marker nhu tests/common).
import http from 'node:http';

const facts = {
  metadata: {
    title: { value: 'Bài báo giả lập E2E', page: 1, quote: 'tăng 12%' },
    authors: [{ value: 'Nguyễn A', page: 1, quote: 'Nguyễn A' }],
    year: { value: '2024', page: 1, quote: '2024' },
    journal: { value: 'Tạp chí Thể thao', page: 1, quote: 'Tạp chí Thể thao' },
    volume: { value: '1', page: 1, quote: '' },
    issue: { value: '2', page: 1, quote: '' },
    pages: { value: '10-20', page: 1, quote: '' },
    doi: { value: '10.1000/e2e.1', page: 1, quote: '10.1000/e2e.1' },
  },
  study: {
    design: { value: 'Thử nghiệm ngẫu nhiên có đối chứng', page: 1, quote: 'Thử nghiệm ngẫu nhiên' },
    participants: { n: 24, description: { value: '24 người tập lâu năm', page: 1, quote: '24 người' } },
    intervention: { value: 'Tăng tải dần', page: 1, quote: 'tăng tải dần' },
    device: { value: '', page: 0, quote: '' },
    comparator: { value: 'Nhóm đối chứng', page: 1, quote: 'đối chứng' },
    outcomes: [{ value: 'Sức mạnh 1RM', page: 1, quote: '1RM' }],
    measurement: { value: 'Đo 1RM', page: 1, quote: '1RM' },
    setting: { value: 'Phòng tập', page: 1, quote: 'Phòng tập' },
    duration: { value: '8 tuần', page: 1, quote: '8 tuần' },
    failureCriteria: { value: '', page: 0, quote: '' },
  },
  results: [
    { id: 'r1', outcome: 'Sức mạnh', arms: [{ name: 'Nhóm tăng tải', value: 'tăng 12%', n: 12 }], p: '0,03', d: '', ci: '', note: 'Tăng 12% sức mạnh', page: 1, quote: 'tăng 12%' },
  ],
  authors: {
    conclusion: { value: 'Tăng tải dần giúp cải thiện sức mạnh', page: 2, quote: 'cải thiện sức mạnh' },
    interpretations: [],
    applications: [],
    limitations: [{ value: 'Mẫu còn nhỏ', page: 2, quote: 'mẫu còn nhỏ' }],
    benefitSignals: [],
  },
  sections: { introduction: true, methods: true, results: true, conclusion: true, limitations: true },
  glossaryCandidates: [],
};

const writer = {
  metadata: { title: 'Bài báo giả lập E2E', authors: ['Nguyễn A'], year: 2024, journal: 'Tạp chí Thể thao', volume: '1', issue: '2', pages: '10-20', doi: '10.1000/e2e.1' },
  tldr: 'Đây là thử nghiệm ngẫu nhiên có đối chứng trên 24 người tập lâu năm, đánh giá liệu tăng tải dần mỗi tuần có hiệu quả hơn giữ nguyên tải hay không. Sau tám tuần, nhóm tăng tải dần tăng 12% sức mạnh so với nhóm đối chứng. Kết quả này có ý nghĩa thống kê với p = 0.03, nhưng cỡ mẫu còn nhỏ nên độ chắc chắn ở mức vừa phải. Giới hạn chính là thời gian theo dõi ngắn và mẫu chưa đủ lớn để khẳng định chắc chắn. Trong thực hành, có thể áp dụng tăng tải dần mỗi tuần cho người tập lâu năm và theo dõi kỹ thuật.',
  researchQuestion: 'Tăng tải dần có hiệu quả hơn giữ nguyên tải không?',
  studyType: 'Thử nghiệm ngẫu nhiên có đối chứng',
  evidenceLevel: { level: 2, explanation: 'RCT' },
  evidenceAxes: {
    design: { rating: 'cao', reason: 'Thử nghiệm ngẫu nhiên' },
    certainty: { rating: 'vừa', reason: 'Mẫu nhỏ' },
    relevance: { rating: 'cao', reason: 'Người tập lâu năm' },
  },
  participants: { n: 24, description: '24 người tập lâu năm' },
  design: 'RCT hai nhóm song song',
  intervention: 'Tăng tải dần mỗi tuần',
  outcomes: 'Sức mạnh 1RM',
  measurementNote: 'Đo 1RM trước và sau can thiệp',
  resultsOverview: 'Nhóm tăng tải tốt hơn đối chứng',
  mainResults: [
    { finding: 'Tăng 12% sức mạnh ở nhóm tăng tải', numbers: 'tăng 12%, p=0,03', plainMeaning: 'Thêm tạ từ từ mỗi tuần hiệu quả hơn giữ nguyên', certainty: { rating: 'vừa', reason: 'Mẫu nhỏ' }, claimType: 'data', page: 1, quote: 'tăng 12%' },
  ],
  secondaryResults: [],
  figures: [],
  quickRead: { lines: ['Tăng 12% sức mạnh', 'Mẫu gồm 24 người'], readyForPt: 'Dùng được với người tập lâu năm' },
  whyStudy: 'Chưa rõ tăng tải dần có vượt giữ nguyên tải không',
  mechanism: { summary: 'Cơ thích ứng khi tải tăng dần', steps: ['Tăng tải nhỏ mỗi tuần'], whyWeightStaysStill: '', analogy: '' },
  authorsConclusion: 'Tăng tải dần giúp cải thiện sức mạnh',
  authorsView: { conclusion: 'Tăng tải dần giúp cải thiện sức mạnh', interpretations: [], applications: [] },
  conclusion: { summary: 'Tăng tải dần hiệu quả hơn giữ nguyên tải', points: ['Tăng 12% sức mạnh', 'Theo dõi kỹ thuật khi tăng tải'] },
  limitations: ['Mẫu còn nhỏ'],
  limitationsStructured: { authors: ['Mẫu còn nhỏ'], ai: [] },
  conflictOfInterest: 'Không nêu trong bài',
  benefitSignals: { statement: 'Không nêu trong bài', flags: [] },
  practicalTakeaways: ['Tăng tải dần mỗi tuần và theo dõi kỹ thuật'],
  application: { supported: ['Tăng tải dần cho người tập lâu năm'], hypothesis: [], notYet: [], unanswered: [], notApplicableTo: '' },
  whoItDoesNotApplyTo: 'Người mới tập chưa thành thạo kỹ thuật',
  selfCheck: [{ question: 'Tăng bao nhiêu phần trăm?', answer: '12%' }],
  glossary: [{ en: 'Progressive overload', vi: 'Tăng tải dần', explanation: 'Tăng tải nhỏ theo thời gian', example: '', aliases: [] }],
  confidence: { basedOn: 'fulltext', missingInfo: [] },
};

function dispatch(bodyStr) {
  if (bodyStr.includes('EXTRACT_FACTS')) return JSON.stringify(facts);
  if (bodyStr.includes('WRITE_SUMMARY')) return JSON.stringify(writer);
  if (bodyStr.includes('METRICS:')) {
    return JSON.stringify({
      headline: 'Giáo án khá cân bằng',
      summary: 'Volume phù hợp mục tiêu.',
      strengths: ['Cân bằng push/pull'],
      issues: [{ point: 'Một số nhóm cơ hơi ít volume', severity: 'low', evidenceIds: ['E1'] }],
      recommendations: [{ action: 'Thêm một buổi cho nhóm còn thiếu', priority: 'medium', rationale: 'Cân bằng volume', evidenceIds: ['E2'] }],
      caveats: [],
    });
  }
  if (bodyStr.includes('correctIndex')) {
    return JSON.stringify({
      title: 'Quiz mẫu',
      questions: [0, 1, 2, 3, 4].map((i) => ({
        question: 'Câu hỏi mẫu ' + (i + 1) + '?',
        options: ['A', 'B', 'C', 'D'],
        correctIndex: 0,
        explanation: 'Đáp án A đúng theo tài liệu.',
      })),
    });
  }
  if (bodyStr.includes('image_url')) {
    if (bodyStr.includes('phân tích ảnh cơ thể')) {
      return JSON.stringify({
        overall: 'Cơ thể cân đối, vai và ngực phát triển tốt. Tư thế nhìn chung ổn định khi đứng thẳng.',
        estimatedBodyFat: { rangeMin: 15, rangeMax: 20, confidence: 'low', caveat: 'Ước lượng từ ảnh, sai số lớn' },
        physique: { summary: 'Khung người cân đối', muscleBalance: ['Ngực và vai cân đối'] },
        posture: [],
        goalFit: { assessment: 'Phù hợp mục tiêu duy trì', gaps: [] },
        priorities: ['Duy trì volume hiện tại'],
        trainingAdjustments: [],
        nutritionAdjustments: [],
        progressTracking: ['Chụp ảnh đều đặn mỗi tháng'],
        limitations: ['Ánh sáng hạn chế'],
        disclaimer: 'Chỉ là ước lượng từ ảnh, không thay thế đánh giá y tế.',
      });
    }
    return JSON.stringify({
      items: [{ name: 'Cơm', portion: '1 bát', calories: 400, proteinG: 10, carbsG: 60, fatG: 8, confidence: 'high' }],
      confidence: 'high',
      assumptions: ['Giả định cơm nấu thường'],
      caveats: [],
      disclaimer: 'Đây là ước lượng từ ảnh.',
    });
  }
  if (bodyStr.includes('ESTIMATE_MEAL')) {
    return JSON.stringify({
      items: [{ name: 'Cơm', calories: 400, proteinG: 20, carbsG: 60, fatG: 10, confidence: 'medium' }],
      confidence: 'medium',
      assumptions: ['Ước tính theo khối lượng'],
      caveats: [],
      disclaimer: 'Đây là ước lượng.',
    });
  }
  return 'Mình nghĩ tăng tải dần giúp cải thiện sức mạnh, bạn nên áp dụng từ từ và giữ kỹ thuật đúng.';
}

const server = http.createServer((req, res) => {
  if (req.method !== 'POST' || !req.url.startsWith('/chat/completions')) {
    res.writeHead(404, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ error: { message: 'not found' } }));
    return;
  }
  let raw = '';
  req.on('data', (chunk) => { raw += chunk; });
  req.on('end', () => {
    let body = {};
    try { body = JSON.parse(raw || '{}'); } catch { body = {}; }
    const bodyStr = JSON.stringify(body);
    if (body.stream === true) {
            res.writeHead(200, { 'Content-Type': 'text/event-stream' });
      const nl = String.fromCharCode(10);
      res.write('data: {"choices":[{"delta":{"content":"Trả lời "}}]}' + nl + nl);
      res.write('data: {"choices":[{"delta":{"content":"mẫu từ hệ thống."}}],"usage":{"prompt_tokens":10,"completion_tokens":5,"cost":0.001}}' + nl + nl);
      res.write('data: [DONE]' + nl + nl);
      res.end();
      return;
    }
    const content = dispatch(bodyStr);
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({
      choices: [{ message: { content }, finish_reason: 'stop' }],
      model: 'fake-model',
      usage: { prompt_tokens: 10, completion_tokens: 5, cost: 0.001 },
    }));
  });
});

server.listen(4111, '0.0.0.0', () => {
  console.log('fake-ai listening on 4111');
});
