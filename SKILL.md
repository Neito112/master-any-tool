---
name: master-any-tool
description: Học bất cứ thứ gì theo cách dùng được ngay — biến yêu cầu học của Tiến thành mạng lưới suy luận tracker/action/verifier nuôi bằng nguồn lý thuyết, gắn vào bất kì công cụ nào (tạo ảnh, phần mềm vẽ, code, game, văn phòng, nghiên cứu), kiểm bằng việc thật trước khi báo đã học. Kích hoạt mặc định mỗi khi Tiến bảo học, nghiên cứu, tìm hiểu, hoặc giao việc thuộc lĩnh vực đội chưa có mạng suy luận đã proof.
---

# Master Any Tool — học là để dùng bất kì công cụ nào

Tiến lệnh 13/12/2026 22:24: tạo skill này để mọi yêu cầu học biến thành
cách đội sử dụng bất kì công cụ nào. Học không phải đọc tài liệu rồi cất
kho. Học là dựng mạng lưới suy luận chạy được mỗi lần làm việc thật,
như cơ chế tracker của Paimon nhưng dataset là lý thuyết của lĩnh vực.

## Nguyên lý

```text
Nguồn dạy kiến thức (sách, tài liệu, khóa học, chuẩn ngành, việc thật đã duyệt)
  → chưng cất thành tracker: câu hỏi quan sát được + tiêu chí đo được
  → mỗi tracker sinh action then/else gắn thao tác công cụ cụ thể
  → verifier kiểm trạng thái sau action bằng bằng chứng thật
  → fail thì cấm đường đó, chuyển fallback, ghi lỗi vào mạng
  → đạt trên việc thật thì lưu episode để lần sau đi đường đã proof
```

- Tracker đọc trạng thái thật của việc đang làm, không đọc trí nhớ ngữ cảnh.
- Chưa biết là trạng thái hợp lệ: tracker `unknown` bắt tra nguồn hoặc hỏi
  Tiến một câu duy nhất chỉ Tiến quyết được. Đoán thay tra cứu là lỗi.
- Quy mô hàng vạn nằm ở tổ hợp tracker/action sinh lười theo ngữ cảnh,
  không viết tay hàng vạn quy tắc cố định, không đếm khả năng lý thuyết
  thành đã học.
- Công cụ là lớp thực thi dưới action: tạo ảnh, Photoshop/Illustrator/
  Blender/3ds Max, code/terminal, trình duyệt, game, bảng tính, bất cứ gì.
  Đổi công cụ không đổi mạng suy luận; chỉ thay action executor + verifier
  của công cụ đó.

## Kích hoạt mặc định

- Tiến bảo học / nghiên cứu / tìm hiểu bất cứ thứ gì.
- Việc mới thuộc lĩnh vực chưa có mạng tracker đã proof trong bộ nhớ đội.
- Việc cũ fail lặp lại đúng điều đã học: mạng thiếu tracker hoặc verifier,
  phải bổ sung mạng trước khi làm lại, không vá sản phẩm trước.

Brief giao đội con thuộc các trường hợp trên bắt buộc kèm skill này +
đoạn ký ức chuẩn của nhánh + skill obsidian-memory. Báo cáo thiếu phán
quyết cổng của skill này bị trả lại.

## Quy trình bắt buộc

1. **Tra bộ nhớ trước.** `brain.py --chat <đội> search <từ khóa>` +
   `impact.py <mục> --chat <đội>`. Đã có mạng/episode đã proof thì dùng
   lại, chỉ bổ sung phần thiếu. Nêu ghi chú đã đọc trong báo cáo.
2. **Đọc nguồn dạy kiến thức thật.** Ưu tiên nguồn gốc/chuẩn ngành/tài liệu
   dạy bài bản hơn bài tóm tắt. Ghi nguồn vào ghi chú chuẩn của nhánh:
   nguồn nào dạy tracker nào. Không nguồn là chưa học.
3. **Chưng cất mạng tracker.** Mỗi tracker bắt buộc có:
   - câu hỏi quan sát được trên việc thật;
   - tiêu chí đo được để phân known / unknown / fail;
   - action then (đạt) và action else (chưa đạt) gắn thao tác công cụ;
   - verifier: bằng chứng nào chứng minh action đã đổi trạng thái đúng;
   - fallback/ban: fail thì cấm đường nào, chuyển đường nào;
   - tracker kế tiếp.
   Gốc ngang hàng tối thiểu: mục tiêu/ngữ cảnh dùng, nguồn/chuẩn khóa,
   quan sát trạng thái, quyết định chuyên môn của lĩnh vực, thực thi công
   cụ, kiểm chứng, lỗi/fallback, episode. Lĩnh vực tự thêm gốc chuyên môn.
4. **Khởi tạo và kiểm mạng bằng tool.**
   `master-any-tool init --topic <chủ đề> --team <đội> --tool <công cụ> --out <thư mục>`
   rồi điền `network.json` từ nguồn đã đọc.
   `master-any-tool check --network <network.json>` — thiếu nguồn, tiêu
   chí, verifier, fallback hoặc việc thật đầu tiên là BLOCK (exit 2).
5. **Chạy mạng trên việc thật đầu tiên.** Dùng
   `master-any-tool plan --network <network.json> --request "<yêu cầu>"`
   lấy đường tracker phải đi, thực thi bằng công cụ thật, verifier từng
   bước bằng mắt/tai/tay trên bản thật như Tiến sẽ xem, so cạnh gốc/mẫu.
   Chưa qua việc thật thì chưa báo đã học.
6. **Lưu episode và ghi bộ nhớ.** Đường đã proof, lỗi đã mắc, đường bị cấm
   ghi vào ghi chú chuẩn của nhánh ngay trong vòng; brain search gọi lại
   được; nén ngữ cảnh sau khi ghi.
7. **Báo cáo** nêu: nguồn đã đọc, số tracker/action/verifier đã dựng thật
   (không tính lý thuyết), đường đi trên việc thật, bằng chứng verifier,
   phán quyết cổng, còn unknown/nợ gì.

## Cổng kiểm trước khi báo đã học

- [ ] Nguồn dạy kiến thức thật đã đọc, gắn từng tracker
- [ ] Mọi tracker có tiêu chí đo được, action then/else, verifier, fallback
- [ ] `master-any-tool check` PASS
- [ ] Đã chạy mạng trên một việc thật, verifier bằng bản thật
- [ ] Episode/lỗi/đường cấm đã ghi ghi chú chuẩn, brain search gọi lại được
- [ ] Brief việc sau thuộc lĩnh vực này kèm mạng + skill này mặc định

Thiếu một mục là chưa học xong, không báo đã học, không trình sản phẩm
bằng đường đoán.

## Học từ repo learn-anything (so sánh 13/12/2026)

Repo ChenChenyaqi/learn-anything dạy người học bằng Socratic đệ quy,
bài tập TDD, quiz, spaced repetition, knowledge map/heatmap. Skill này
dạy agent vận hành công cụ bằng tracker/action/verifier trên việc thật.
Mượn ba cơ chế, đổi mục đích:
- Đệ quy khi unknown: tracker chưa biết thì đào sâu nguồn tới khi có
  tiêu chí đo được, như explain đệ quy của repo.
- Ôn điểm yếu: tracker fail/unknown lâu ngày được rà lại định kỳ như
  spaced repetition, ưu tiên tracker hay fail trên việc thật.
- Heatmap độ thạo: mỗi tracker ghi mức proof (chưa học / đã đọc nguồn /
  đã chạy việc thật / đã proof nhiều lần), nhìn ra vùng yếu của mạng.
Quiz của repo thành verifier lý thuyết khi chưa có việc thật; nhưng
verifier cuối vẫn là bằng chứng trên sản phẩm thật, không phải trả lời đúng.

## Công nghệ

Tool viết bằng Rust (Cargo, clap, serde), không Python. Luật chung của
Tiến 13/12/2026: Rust được thì Rust hết; chỉ khi bị ép Python bởi thư
viện/hệ sinh thái mới phối hợp, Rust giữ lõi quyết định/kiểm chứng,
Python chỉ làm cầu nối mỏng tới thư viện đó.
