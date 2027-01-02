export default {
  slug: "phys-3-1",
  module: "phys",
  chapter: 3,
  chapterTitle: "Tim mạch & hô hấp",
  order: 1,
  title: "Tim mạch khi vận động: tính và sử dụng năm vùng nhịp tim",
  subtitle: "Tính cung lượng tim, so cách chia năm vùng theo nhịp tối đa với phương pháp dự trữ và đối chiếu số đo trên đồng hồ với khả năng nói.",
  minutes: 18,
  objectives: [
    "Giải thích vai trò của thể tích nhát bóp và cung lượng tim trong tình huống của bài.",
    "Dùng đúng hai thuật ngữ: nhịp tim tối đa và nhịp tim nghỉ.",
    "Liên hệ dự trữ nhịp tim với phương pháp Karvonen qua một ví dụ cụ thể.",
    "Nêu ý nghĩa thực hành của vùng nhịp tim và hồi phục nhịp tim.",
    "Thiết kế phép so sánh để kiểm tra độ phù hợp của vùng nhịp tim."
  ],
  sections: [
    {
      heading: "Tim đáp ứng thế nào khi chân bắt đầu làm việc?",
      body: "Đồng hồ báo vùng nhẹ nhưng khách phải ngắt câu liên tục khi lên dốc. Nhịp tối đa ước tính có sai số và nhịp tim không đổi tức thì theo tải.\n\nNgay khi chuẩn bị vận động, điều hòa thần kinh tự chủ thay đổi. Ảnh hưởng làm chậm tim của dây phế vị giảm, rồi kích thích giao cảm góp phần tăng nhịp và sức co. Cơ chân co bóp hỗ trợ dòng máu tĩnh mạch trở về. Tim có thể đưa thêm máu tới mô bằng cả số lần bơm lẫn lượng bơm mỗi lần.\n\n**Stroke volume (thể tích nhát bóp)**. Lượng máu một tâm thất tống ra trong một nhịp, bằng thể tích cuối tâm trương trừ thể tích cuối tâm thu. Nó thay đổi theo lượng máu về tim và sức co. Một thất chứa 120 mL trước co và còn 50 mL sau co đã tống ra 70 mL.\n\n**Cardiac output (cung lượng tim)**. Thể tích máu một tâm thất bơm trong một phút, bằng nhịp tim nhân thể tích nhát bóp. Hai người cùng nhịp có thể bơm lượng máu khác nhau. Ví dụ 100 nhịp mỗi phút nhân 80 mL mỗi nhịp cho 8 lít mỗi phút.\n\nHệ dẫn truyền trong hình giúp các buồng tim co theo trình tự. Nút xoang khởi phát nhịp, còn điều hòa thần kinh thay đổi tốc độ phát nhịp.",
      image: "phys-3-1-conduction.webp"
    },
    {
      heading: "Từ tuổi tới một mốc tham khảo",
      body: "Trong công thức Tanaka, lấy 208 trừ 0,7 lần tuổi theo năm. Với người 30 tuổi, kết quả là 187 nhịp mỗi phút. Đây là quan hệ trung bình rút ra từ dữ liệu nhiều người. Hai khách cùng sinh năm có thể có nhịp cao nhất thực tế khác nhau dù cả hai đều khỏe và gắng hết sức.\n\n**HRmax (nhịp tim tối đa)**. Nhịp cao nhất có thể đạt trong gắng sức tối đa ở điều kiện xác định. Giá trị dự báo theo tuổi khác với kết quả đo trong nghiệm pháp phù hợp. Bạn nên ghi rõ 187 là số ước tính nếu chỉ biết khách 30 tuổi.\n\n**Resting heart rate (nhịp tim nghỉ)**. Số nhịp mỗi phút khi cơ thể đang nghỉ yên trong điều kiện xác định. Tư thế, thời điểm và hoạt động vừa diễn ra đều có thể ảnh hưởng. Nhịp đo khi còn ngồi yên buổi sáng khó so trực tiếp với nhịp ngay sau leo cầu thang.\n\nThuốc như thuốc chẹn beta có thể làm nhịp tăng ít hơn khi gắng sức. Ưu tiên hướng dẫn cá nhân của bác sĩ khi khách đang điều trị."
    },
    {
      heading: "Hai cách tính cùng ghi 70% nhưng khác đáp án",
      body: "Giả sử nhịp tối đa ước tính là 187, nhịp nghỉ 67. Lấy 70% của 187 cho khoảng 131 nhịp mỗi phút. Nếu lấy 70% của phần chênh giữa 187 và 67 rồi cộng trả 67, bạn được 151. Hai số lệch 20 nhịp dù người tính không hề sai phép nhân. Hãy xem mẫu số trước khi sao chép vùng từ thiết bị khác.\n\n**Heart rate reserve (dự trữ nhịp tim)**. Hiệu giữa nhịp tối đa và nhịp nghỉ, biểu thị khoảng nhịp còn có thể tăng so với nền. Sai số của hai đầu vào đều đi vào kết quả. Với các mốc 187 và 67, dự trữ là 120 nhịp mỗi phút.\n\n**Karvonen method (phương pháp Karvonen)**. Cách tính nhịp mục tiêu bằng nhịp nghỉ cộng tỷ lệ lựa chọn nhân dự trữ nhịp tim. Phải phân biệt với lấy tỷ lệ trực tiếp của nhịp tối đa. Ở mức 50% dự trữ trong ví dụ trên, nhịp mục tiêu bằng 67 cộng 60 tức 127.\n\nMốc dự trữ bằng không ứng với nhịp nghỉ. Đây là cách tự kiểm tra phép tính nếu bạn quên có cần cộng trả nhịp nghỉ hay không."
    },
    {
      heading: "Đặt năm vùng cạnh phản hồi thực tế",
      body: "Một quy ước chia theo phần trăm nhịp tối đa lấy các khoảng 50–60, 60–70, 70–80, 80–90 và 90–100%. Với mốc 187, các ranh giới làm tròn lần lượt là 94, 112, 131, 150, 168 và 187 nhịp mỗi phút. Việc làm tròn khiến hai khoảng có thể chung một số biên. Đó là quy ước ghi nhật ký, không phải năm công tắc chuyển hóa.\n\n**Heart rate zone (vùng nhịp tim)**. Khoảng nhịp được định nghĩa theo một hệ quy chiếu để tổ chức vận động. Tên và ranh giới vùng có thể khác giữa các phương pháp. Nhịp 140 nằm trong vùng thứ ba của ví dụ chia theo nhịp tối đa trên.\n\n**Heart rate recovery (hồi phục nhịp tim)**. Mức giảm nhịp từ cuối gắng sức tới một thời điểm xác định sau đó. Đi chậm hay đứng yên lúc đo có thể tạo ra kết quả khác nhau. Nếu cuối đoạn là 150 và sau một phút đi nhẹ là 128, mức giảm quan sát được là 22 nhịp.\n\nVùng thứ ba không mặc nhiên là vùng lãng phí. Lựa chọn phụ thuộc mục tiêu và khả năng phục hồi, không chỉ tên màu trên thiết bị.\n\nNếu khách có thể nói được vài từ rồi phải lấy hơi, đoạn đi ấy có thể đã tương đối mạnh với họ dù thiết bị ghi vùng nhẹ. Hãy giảm tốc nếu mục tiêu là đi dễ. Trường hợp khó thở dữ dội hoặc kèm nặng ngực cần xử lý theo dấu hiệu cấp cứu."
    },
    {
      heading: "Thực hành đổi hệ vùng mà không đổi bài tập",
      body: "Khách 30 tuổi trong ví dụ đi nhanh với nhịp 140 mỗi phút. Chia 140 cho nhịp tối đa dự báo 187, ta được khoảng 75%. Nếu thiết bị đặt vùng theo dự trữ, hãy lấy 140 trừ nhịp nghỉ 67 rồi chia cho khoảng dự trữ 120. Kết quả chỉ khoảng 61%. Cùng một nhịp, cùng một đoạn đường nhưng hai tỷ lệ lệch nhau đáng kể.\n\nBây giờ giả sử khách đang nói chuyện thoải mái, vừa đổi thiết bị và bất ngờ thấy màu vùng khác. Việc đầu tiên là mở phần cài đặt để xem các mốc dùng tuổi, dự trữ hay một ngưỡng riêng. Kiểm tra cả nguồn nhịp nghỉ: có thiết bị cập nhật ước tính thường xuyên trong khi ứng dụng khác giữ con số nhập tay từ nhiều tháng trước. Đừng vội tăng tốc để lấy lại màu cũ.\n\nVới đoạn tăng tốc ngắn, nhịp có thể còn đang tăng khi chân đã bắt đầu giảm việc. Nếu chỉ nhìn số tức thời, khách dễ tăng quá nhanh lúc đầu rồi phải giảm mạnh khi số đuổi kịp. Hãy ghi thêm tốc độ hoặc công suất và cảm giác gắng ở cuối đoạn. Không dùng việc chưa chạm một vùng cao theo tuổi làm lý do yêu cầu khách gắng tối đa trong buổi tập thông thường."
    },
    {
      heading: "Một bảng theo dõi phân biệt ba thời điểm đo",
      body: "Hãy tạo ba dòng riêng: lúc nghỉ trước vận động, trong đoạn làm việc đều và sau khi kết thúc. Dòng đầu phụ thuộc tư thế, thời điểm trong ngày và trạng thái của khách trước buổi. Dòng giữa chỉ có ý nghĩa khi kèm tốc độ, độ dốc hoặc công suất. Dòng cuối phải ghi rõ đã qua bao lâu và khách còn đi lại hay đã ngồi xuống. Trộn cả ba dòng thành một số trung bình sẽ làm mất ý nghĩa sinh lý của từng thời điểm.\n\nGiả sử tuần trước ở đoạn giữa khách đi cùng tốc độ với nhịp 135, tuần này là 128 nhịp mỗi phút. Trước khi mừng vì chênh lệch bảy nhịp, hãy kiểm tra độ dốc máy, thời gian khởi động và việc có bám tay vịn hay không. Bám tay vịn có thể giảm phần công mà chân phải thực hiện dù màn hình vẫn chỉ cùng tốc độ. Nếu máy đổi số đột ngột trong khi nhịp thở không đổi, kiểm tra độ tiếp xúc cảm biến.\n\nTiếp tục theo dõi ở một số buổi tương tự. Nếu cùng công việc trở nên dễ hơn và nhịp cũng thấp hơn một cách lặp lại, đó là bằng chứng thực hành hữu ích về khả năng chịu nhiệm vụ. Ngược lại, nếu nhịp thấp nhưng khách bất thường mệt, đừng thúc họ tăng tốc để đạt con số dự định. Hãy hỏi về thay đổi sức khỏe và thuốc rồi chọn cách xử lý phù hợp."
    }
  ],
  applyBox: "**Kiểm tra độ phù hợp của vùng nhịp tim**\n\n1. **Chuẩn bị dữ liệu.** Lấy ví dụ khách 30 tuổi có nhịp nghỉ 67. Ghi 187 là mốc dự báo rồi tính riêng 70% nhịp tối đa và 70% dự trữ. Mở cài đặt vùng trước khi dùng một trong hai con số để diễn giải dữ liệu buổi đi.\n2. **Đối chiếu.** Giảm tốc, kiểm tra cảm biến và xem cách thiết bị tính vùng. Câu hỏi cần trả lời là: khả năng nói có trở lại khi độ dốc và tốc độ giảm không? Đối chiếu kết quả với 131 và 151 nhịp mỗi phút. Nếu hai cách cho cùng một số, hãy kiểm tra mình đã trừ và cộng lại nhịp nghỉ ở đúng bước chưa.\n3. **Trao đổi với khách.** “Em đi chậm lại, khi thoải mái mình hãy nói tiếp.” Mời khách giải thích lại cách họ hiểu kết quả bằng lời của mình. Nếu họ cho rằng con số vùng trên đồng hồ chính xác cho mọi người, hãy quay lại bước so sánh và chỉ rõ thông tin còn thiếu trước khi quyết định.",
  safetyBox: "Nếu khách khó thở dữ dội đến mức không nói được, ngực nặng tức, da hoặc môi tái xanh hay đột ngột lú lẫn, dừng tập và gọi cấp cứu. Đừng chờ đồng hồ báo bất thường. Với khó thở mới xuất hiện khi làm việc quen thuộc, hoãn tăng tải và khuyên khách đi khám.",
  terms: [
    {
      en: "Stroke volume",
      vi: "Thể tích nhát bóp",
      def: "Lượng máu một tâm thất tống ra trong một nhịp, bằng thể tích cuối tâm trương trừ thể tích cuối tâm thu. Nó thay đổi theo lượng máu về tim và sức co.",
      example: "Một thất chứa 120 mL trước co và còn 50 mL sau co đã tống ra 70 mL.",
      aliases: [
        "thể tích nhát bóp"
      ]
    },
    {
      en: "Cardiac output",
      vi: "Cung lượng tim",
      def: "Thể tích máu một tâm thất bơm trong một phút, bằng nhịp tim nhân thể tích nhát bóp. Hai người cùng nhịp có thể bơm lượng máu khác nhau.",
      example: "Ví dụ 100 nhịp mỗi phút nhân 80 mL mỗi nhịp cho 8 lít mỗi phút.",
      aliases: [
        "cung lượng tim"
      ]
    },
    {
      en: "HRmax",
      vi: "Nhịp tim tối đa",
      def: "Nhịp cao nhất có thể đạt trong gắng sức tối đa ở điều kiện xác định. Giá trị dự báo theo tuổi khác với kết quả đo trong nghiệm pháp phù hợp.",
      example: "Bạn nên ghi rõ 187 là số ước tính nếu chỉ biết khách 30 tuổi.",
      aliases: [
        "nhịp tim tối đa"
      ]
    },
    {
      en: "Resting heart rate",
      vi: "Nhịp tim nghỉ",
      def: "Số nhịp mỗi phút khi cơ thể đang nghỉ yên trong điều kiện xác định. Tư thế, thời điểm và hoạt động vừa diễn ra đều có thể ảnh hưởng.",
      example: "Nhịp đo khi còn ngồi yên buổi sáng khó so trực tiếp với nhịp ngay sau leo cầu thang.",
      aliases: [
        "nhịp tim nghỉ"
      ]
    },
    {
      en: "Heart rate reserve",
      vi: "Dự trữ nhịp tim",
      def: "Hiệu giữa nhịp tối đa và nhịp nghỉ, biểu thị khoảng nhịp còn có thể tăng so với nền. Sai số của hai đầu vào đều đi vào kết quả.",
      example: "Với các mốc 187 và 67, dự trữ là 120 nhịp mỗi phút.",
      aliases: [
        "dự trữ nhịp tim"
      ]
    },
    {
      en: "Karvonen method",
      vi: "Phương pháp Karvonen",
      def: "Cách tính nhịp mục tiêu bằng nhịp nghỉ cộng tỷ lệ lựa chọn nhân dự trữ nhịp tim. Phải phân biệt với lấy tỷ lệ trực tiếp của nhịp tối đa.",
      example: "Ở mức 50% dự trữ trong ví dụ trên, nhịp mục tiêu bằng 67 cộng 60 tức 127.",
      aliases: [
        "phương pháp Karvonen"
      ]
    },
    {
      en: "Heart rate zone",
      vi: "Vùng nhịp tim",
      def: "Khoảng nhịp được định nghĩa theo một hệ quy chiếu để tổ chức vận động. Tên và ranh giới vùng có thể khác giữa các phương pháp.",
      example: "Nhịp 140 nằm trong vùng thứ ba của ví dụ chia theo nhịp tối đa trên.",
      aliases: [
        "vùng nhịp tim"
      ]
    },
    {
      en: "Heart rate recovery",
      vi: "Hồi phục nhịp tim",
      def: "Mức giảm nhịp từ cuối gắng sức tới một thời điểm xác định sau đó. Đi chậm hay đứng yên lúc đo có thể tạo ra kết quả khác nhau.",
      example: "Nếu cuối đoạn là 150 và sau một phút đi nhẹ là 128, mức giảm quan sát được là 22 nhịp.",
      aliases: [
        "hồi phục nhịp tim"
      ]
    }
  ],
  images: [
    {
      file: "phys-3-1-conduction.webp",
      caption: "Hệ dẫn truyền tim: nút xoang phát nhịp, lan qua tâm nhĩ xuống nút AV và các nhánh tới tâm thất.",
      source: "Cypressvine / Wikimedia Commons (dựa trên Gray’s Anatomy)",
      sourceUrl: "https://commons.wikimedia.org/wiki/File:Cardiac_Conduction_System.jpg",
      license: "CC BY-SA 4.0"
    }
  ],
  quiz: [
    {
      q: "Theo Tanaka, nhịp tối đa dự báo ở tuổi 30 là bao nhiêu?",
      choices: [
        "187 nhịp/phút",
        "190 nhịp/phút",
        "178 nhịp/phút",
        "208 nhịp/phút"
      ],
      answer: 0,
      explain: "Lấy 208 trừ 0,7 nhân 30 được 187. Kết quả 190 thuộc cách lấy 220 trừ tuổi, không phải công thức đang dùng."
    },
    {
      q: "“Số nhịp mỗi phút khi cơ thể đang nghỉ yên trong điều kiện xác định.” Mô tả này ứng với thuật ngữ nào?",
      choices: [
        "Nhịp tim nghỉ",
        "Dự trữ nhịp tim",
        "Phương pháp Karvonen",
        "Thể tích nhát bóp"
      ],
      answer: 0,
      explain: "Tư thế, thời điểm và hoạt động vừa diễn ra đều có thể ảnh hưởng. Nhịp đo khi còn ngồi yên buổi sáng khó so trực tiếp với nhịp ngay sau leo cầu thang."
    },
    {
      q: "Đồng hồ báo vùng nhẹ nhưng khách phải ngắt câu liên tục khi lên dốc. Để kiểm tra độ phù hợp của vùng nhịp tim, bạn nên thử cách nào trước?",
      answer: 1,
      choices: [
        "Mặc định rằng con số vùng trên đồng hồ chính xác cho mọi người",
        "Giảm tốc, kiểm tra cảm biến và xem cách thiết bị tính vùng",
        "Đổi đồng thời nhiều yếu tố rồi quy kết cho thể tích nhát bóp",
        "Chỉ giữ kết quả tốt nhất, bỏ qua chênh lệch giữa các lượt"
      ],
      explain: "Theo dõi xem khả năng nói có trở lại khi độ dốc và tốc độ giảm không. Nhịp tối đa ước tính có sai số và nhịp tim không đổi tức thì theo tải."
    },
    {
      q: "Trong sổ tay, mục nào nên có lời giải thích “Hiệu giữa nhịp tối đa và nhịp nghỉ, biểu thị khoảng nhịp còn có thể tăng so với nền”?",
      choices: [
        "Phương pháp Karvonen",
        "Dự trữ nhịp tim",
        "Vùng nhịp tim",
        "Cung lượng tim"
      ],
      answer: 1,
      explain: "Sai số của hai đầu vào đều đi vào kết quả. Với các mốc 187 và 67, dự trữ là 120 nhịp mỗi phút."
    },
    {
      q: "Nhịp nghỉ 67, nhịp tối đa 187. Mục tiêu 70% dự trữ theo Karvonen là bao nhiêu?",
      choices: [
        "131 nhịp/phút",
        "84 nhịp/phút",
        "151 nhịp/phút",
        "120 nhịp/phút"
      ],
      answer: 2,
      explain: "Dự trữ là 120 và 70% của 120 là 84, sau đó cộng 67. Mốc 131 dùng phần trăm trực tiếp của nhịp tối đa."
    }
  ],
  related: {
    muscles: [],
    exercises: [],
    calculators: [
      "hr-zones",
      "tdee"
    ],
    conditions: [
      "hypertension"
    ],
    evidence: []
  },
  sources: [
    {
      label: "NHS · Shortness of breath",
      url: "https://www.nhs.uk/symptoms/shortness-of-breath/",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    },
    {
      label: "OpenStax · Anatomy and Physiology 2e — 19.4 · cardiac physiology",
      url: "https://openstax.org/books/anatomy-and-physiology-2e/pages/19-4-cardiac-physiology",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    },
    {
      label: "Tanaka và cộng sự · Age-predicted maximal heart rate revisited",
      url: "https://doi.org/10.1016/S0735-1097(00)01054-8",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    },
    {
      label: "CDC · How to measure physical activity intensity",
      url: "https://www.cdc.gov/physical-activity-basics/measuring/index.html",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    },
    {
      label: "American Heart Association · Target heart rates",
      url: "https://www.heart.org/en/healthy-living/fitness/fitness-basics/target-heart-rates",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    },
    {
      label: "Consensus recommendations on training and competing in the heat",
      url: "https://doi.org/10.1136/bjsports-2015-094915",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    },
    {
      label: "Karvonen and heart rate reserve formulas — nghiên cứu trên người lọc máu, chỉ tham chiếu cách tính",
      url: "https://doi.org/10.1111/1744-9987.13628",
      license: "Trích dẫn tham khảo — không sao chép nội dung"
    }
  ]
};
