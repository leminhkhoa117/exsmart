// Corrections for the technique described in each guide. Applied before building
// the model, library and reverse movement links. Roles are not EMG rankings.
// Deadlift variants: https://pmc.ncbi.nlm.nih.gov/articles/PMC7046193/
// Romanian / stiff-legged deadlifts: https://pmc.ncbi.nlm.nih.gov/articles/PMC8835508/
const erectors = ['Longissimus thoracis muscle', 'Iliocostalis lumborum muscle'];
const vasti = ['Vastus lateralis muscle', 'Vastus medialis muscle', 'Vastus intermedius muscle'];
const grip = [
  'Flexor digitorum profundus',
  'Flexor carpi radialis',
  'Extensor carpi radialis longus',
];
const adductor = 'Adductor magnus';
const glute = 'Gluteus maximus muscle';
const hamstrings = [
  'Long head of biceps femoris',
  'Semitendinosus muscle',
  'Semimembranosus muscle',
];

// A muscle has one display role. Isometric action is an independent attribute.
function assign(item, group, muscles) {
  for (const role of ['chinh', 'phu', 'doi', 'on']) {
    if (role === group) item[role] = [...new Set([...item[role], ...muscles])];
    else item[role] = item[role].filter((key) => !muscles.includes(key));
  }
}

export function reviewExerciseRoles(items) {
  const byId = new Map(items.map((item) => [item.id, item]));
  function each(ids, update) {
    for (const id of ids) {
      const item = byId.get(id);
      if (!item) throw new Error(`Không tìm thấy bài tập: ${id}`);
      update(item);
    }
  }

  function brace(item, group, note) {
    assign(item, group, erectors);
    item.coTinh = erectors;
    item.ghiChuCo = note;
  }

  each(
    [
      'deadlift',
      'deadlift-romania',
      'deadlift-smith',
      'deadlift-ta-am',
      'deadlift-mot-chan',
      'deadlift-xach-ben',
      'gap-hong-gay',
      'vung-ta-am',
      'keo-ta-len-vai',
      'keo-cao-ta-am',
      'duoi-lung-ghe',
    ],
    (item) => {
      assign(item, 'phu', [adductor]);
      brace(
        item,
        'phu',
        'Nhóm dựng sống ở lưng dưới chủ yếu co tĩnh để chống gập cột sống khi hông gập và duỗi.',
      );
    },
  );
  // Vasti act at the knee, not across the hip. These guides keep the knee angle nearly fixed.
  each(['deadlift-romania', 'deadlift-smith', 'deadlift-mot-chan'], (item) => {
    assign(item, 'on', vasti);
  });
  each(['deadlift-mot-chan'], (item) => assign(item, 'on', grip));
  each(['deadlift-xach-ben'], (item) => {
    item.ghiChuCo += ' Cơ vuông thắt lưng và cơ chéo bụng giúp thân không nghiêng về phía tạ.';
  });
  each(['duoi-lung-ghe'], (item) => {
    assign(item, 'chinh', [glute, ...hamstrings]);
    item.ghiChuCo =
      'Ở biến thể gập tại hông, mông và đùi sau nâng thân. Nhóm dựng sống ở lưng dưới chủ yếu co tĩnh để giữ cột sống ổn định.';
  });

  each(['day-hong-ta-don', 'day-hong-may', 'nam-nang-hong', 'nam-nang-hong-mot-chan'], (item) => {
    brace(
      item,
      'on',
      'Nhóm dựng sống ở lưng dưới và cơ bụng giúp ổn định thân. Siết mông để duỗi hông, tránh ưỡn lưng khi lên cao.',
    );
  });
  each(
    [
      'keo-ta-don-cui-nguoi',
      'keo-hai-ta-cui-nguoi',
      'keo-ta-chu-t',
      'keo-ta-don-pendlay',
      'keo-smith-cui-nguoi',
      'keo-landmine',
    ],
    (item) => {
      assign(item, 'on', [glute]);
      brace(
        item,
        'on',
        'Nhóm dựng sống ở lưng dưới chủ yếu co tĩnh để giữ thân ở góc nghiêng khi kéo tạ.',
      );
    },
  );

  each(['cuon-chan-nam'], (item) => {
    assign(item, 'chinh', ['Short head of biceps femoris']);
    assign(item, 'phu', ['Gracilis muscle', 'Sartorius muscle']);
  });
  each(['duoi-tay-qua-dau-cap'], (item) => {
    assign(item, 'phu', ['Lateral head of triceps brachii', 'Medial head of triceps brachii']);
  });
  each(['cuon-tay-ta-don', 'cuon-tay-kieu-bua'], (item) => assign(item, 'on', grip));
  // Oblique roles switch with the direction of rotation; the model has no side-specific roles.
  each(['chat-go-cap'], (item) => assign(item, 'chinh', item.chinh));
}
