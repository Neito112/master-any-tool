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

- Tracker là kiến thức kèm hình ảnh thật khi đang học: mỗi tracker gắn
  bằng chứng hình ảnh thật của trạng thái nó đo (frame, ảnh mẫu, ảnh sản
  phẩm, sơ đồ thật), không chỉ chữ mô tả. Tracker không có hình thật đi
  kèm là tracker chưa học xong.
- Đồng kiểm: việc phân tích input được bóc tách thành các tracker thành
  phần, mỗi tracker thành phần đo một khía cạnh riêng của input. Kết quả
  kiểm chỉ đạt khi mọi tracker thành phần đạt đồng loạt các tiêu chí của
  chúng; một tracker thành phần fail là toàn bộ kết quả fail, không lấy
  trung bình, không bù trừ giữa các tracker.
- Kiểm chứng chéo: mỗi khi một tracker cho giá trị fail, bắt buộc tìm
  nguyên nhân gốc của fail đó, từ nguyên nhân tìm và học lại kiến thức
  liên quan, bổ sung hoặc sửa tracker trước khi làm lại. Fail không được
  xử lí bằng vá sản phẩm.
- Tái kiểm chứng: kết quả đã đạt được kiểm lại bằng cả kiến thức đã học
  lẫn xác suất sai lệch của từng tracker (mức proof, lịch sử fail, độ
  tin cậy của bằng chứng). Tracker proof thấp hoặc hay fail thì kết quả
  của nó phải qua kiểm chứng độc lập thứ hai mới được tin.
- Tracker lớn chứa tracker nhỏ (bổ sung từ Paimon 14/12/2026): tracker
  composite khai `children` là các tracker thành phần lồng nhau, kết quả
  nở theo tổ hợp của thành phần (2^n phán quyết), đồng kiểm chạy trên
  thành phần lồng nhau — phán quyết của tracker cha không thay thế kết
  quả từng thành phần con, thiếu một thành phần là BLOCK.
- Độ tin cậy thật từng tracker và từng trường dữ liệu (Paimon §382):
  `confidence` cho tracker, `field_confidence` cho từng trường
  (question/criteria/action/verifier/fallback/evidence/source). Trường
  yếu nhất chặn độ tin của cả tracker; confidence hiệu dụng dưới 0,80
  bắt kiểm độc lập thứ hai như tracker proof thấp.
- Watchdog tiến triển cho việc học (quy tắc 10 phút của Paimon): quá
  ngưỡng thời gian không tiến triển đo được là fail cứng — dừng, sửa
  tracker/action/hệ thống, mở cửa sổ mới. Đổi vị trí vòng vòng, đọc
  thêm tài liệu không sinh tracker/proof, không tính là tiến triển.
- Sổ ban bền qua các lần chạy (Ledger của Paimon): đường/action bị cấm
  ghi vào `ban_ledger` trong chính network.json kèm lí do, thời điểm
  cấm và hạn hết cấm; ban còn hiệu lực mà vẫn đi đường đó là BLOCK ở
  đồng kiểm. Ban chỉ gỡ khi đã học lại kiến thức liên quan.
- Tracker đọc trạng thái thật của việc đang làm, không đọc trí nhớ ngữ cảnh.
- Chưa biết là trạng thái hợp lệ: tracker `unknown` bắt tra nguồn hoặc hỏi
  Tiến một câu duy nhất chỉ Tiến quyết được. Đoán thay tra cứu là lỗi.
- Quy mô hàng vạn nằm ở tổ hợp tracker/action sinh lười theo ngữ cảnh,
  không viết tay hàng vạn quy tắc cố định, không đếm khả năng lý thuyết
  thành đã học.
- Sau khi học hoàn tất, kiến thức không cất kho: tracker dính kèm
  kiến thức đã học như một tool luôn mang theo. Mỗi yêu cầu mới, trước
  khi làm, đội bóc yêu cầu thành thành phần, nhận diện thành phần nào
  liên quan nội dung kiến thức đã học, thành phần đó kích hoạt đúng
  tracker/action/verifier tương ứng. Không nhận diện được thành phần
  liên quan thì đó là unknown: tra nguồn hoặc bổ sung tracker, không
  làm bằng trí nhớ mơ hồ. Học xong mà yêu cầu tới không gọi lại kiến
  thức thì coi như chưa học.
- Vòng vận dụng lại sau học: nhận diện thành phần yêu cầu → gọi
  tracker theo `trigger_cues` (`master-any-tool apply --situation
  "<yêu cầu/thành phần>"`) → tự suy luận đúng sai theo tiêu chí đã học
  trước khi hành động → thực thi action → verifier kiểm chứng → rà
  lỗi cùng loại toàn bề mặt → ghi `record-application`. Fail thì
  `record-fail`, tìm nguyên nhân, học lại, bổ sung cue/tracker rồi mới
  làm lại.
- Công cụ là lớp thực thi dưới action: tạo ảnh, Photoshop/Illustrator/
  Blender/3ds Max, code/terminal, trình duyệt, game, bảng tính, bất cứ gì.
  Đổi công cụ không đổi mạng suy luận; chỉ thay action executor + verifier
  của công cụ đó.

## Lưu ý token và phân chia model vận hành

Agent khi học rất tập trung, dễ đọc lan, suy luận lặp và tiêu tốn rất
nhiều token. Vì vậy không giao cả vòng học cho một model suy luận mạnh.
Trước khi học, bóc việc thành từng việc con và chạy
`master-any-tool route` cho từng việc con. Ba tầng vận hành:

| Tầng | Model | Việc được làm | Ngân sách mặc định |
|---|---|---|---:|
| `scout` | model nhẹ/rẻ nhất, hoặc chỉ search/tool | tìm nguồn, tải, trích đoạn, phân loại, khử trùng, kiểm kê | 55% vòng học, mỗi gói tối đa 12k token vào / 1,5k ra |
| `standard` | model cân bằng | biến gói bằng chứng thành tracker ứng viên, code thường, bản nháp, chạy test | 25%, mỗi gói tối đa 32k vào / 4k ra |
| `deep` | model suy luận mạnh nhất | khóa tiêu chí, phân xử nguồn mâu thuẫn, tìm nguyên nhân gốc, phán quyết cuối | 20% dự trữ, mỗi gói tối đa 48k vào / 6k ra |

Luật cứng của cơ chế:

- Tìm kiếm/trích xuất/phân loại là việc nhẹ kể cả khi lĩnh vực mới. Chỉ
  nâng tầng khi chính việc con phải quyết tiêu chí/kiến trúc, hậu quả
  cao, nguồn mâu thuẫn, hoặc độ tin dưới 0,80.
- Các tầng chỉ trao nhau **gói bằng chứng gọn**: câu hỏi hẹp, nguồn,
  đoạn trích đúng chỗ, mã bằng chứng, độ tin, unknown/conflict. Không
  tầng nào nhận toàn bộ lịch sử chat hay kho tài liệu thô; model sâu
  càng không được dùng để đọc hàng loạt tài liệu.
- Scout không phán quyết cuối, không tự bịa tiêu chí; gặp mâu thuẫn thì
  ghi conflict và nâng đúng câu hỏi đó. Standard không tự đổi tiêu chí
  đã khóa, không tìm lại bằng chứng đã có trong gói.
- Deep xong phải trả quyết định + tiêu chí đo được + verifier +
  fallback + danh sách kiểm, rồi việc thực thi **hạ tầng** về
  scout/standard. Deep không làm tìm kiếm hàng loạt, định dạng hay việc
  thường.
- Chấm mỗi việc con 0–3 cho mơ hồ, mới lạ, hậu quả, mâu thuẫn. Tool
  `route` quyết tầng và trần token; hai lần thử không tiến triển đo
  được thì nâng tầng hoặc dừng sửa hệ thống, không mài tiếp cùng tầng.
- Nơi runtime chọn được model thì ánh xạ ba vai `scout-light`,
  `builder-standard`, `reasoner-deep` vào model thật. Nơi không chọn
  được model thì vẫn giữ nguyên phân chia việc, gói bằng chứng và trần
  token, đồng thời dùng search/tool/script cho phần scout thay vì bắt
  agent suy luận đọc thay.
- Báo cáo vòng học nêu phân bổ thật: việc nào scout/standard/deep, gói
  bằng chứng đã trao, chỗ nào nâng/hạ tầng. Không báo tiết kiệm token
  bằng cảm tính khi chưa đo được.

## Lời khuyên cho người dùng: bộ nhớ thứ hai riêng

Khuyên người dùng tự setup một bộ nhớ thứ hai riêng cho agent để tối ưu
khả năng vận dụng skill này. Sau nhiều vòng lặp học, tracker, bằng
chứng, tiêu chí, lỗi đã mắc và episode đã proof trở nên đồ sộ; giữ tất
cả trong context gây tràn ngữ cảnh, quên chuẩn cũ và tốn token đọc lại.
Bộ nhớ thứ hai giữ kiến thức bền ngoài context theo cấu trúc: mỗi đầu
việc một nhánh, mỗi chủ đề một ghi chú chuẩn duy nhất, quyết định ghi
thành tiêu chí đo được. Trước nhiệm vụ chỉ tra và nạp đúng đoạn ký ức
liên quan; sau nhiệm vụ ghi trạng thái, kết quả đã kiểm và việc còn nợ
vào đúng nhánh rồi giải phóng context phần đã ghi. Không lưu mật khẩu,
khóa API hay dữ liệu bí mật trong bộ nhớ này.

Phương án phù hợp để gợi ý, kèm tên và link:

- [Obsidian](https://obsidian.md/) — nên thử trước: vault Markdown
  local, liên kết hai chiều, agent đọc/ghi trực tiếp bằng file.
- [Logseq](https://logseq.com/) — local-first, block/backlink/truy vấn,
  hợp nhật ký và outliner.
- [Foam](https://github.com/foambubble/foam) — Markdown trong VS Code,
  hợp lập trình viên, quản lí bằng Git cạnh repo.
- [Joplin](https://joplinapp.org/) — mã nguồn mở, đồng bộ nhiều thiết
  bị, mã hóa đầu cuối.
- [Notion](https://www.notion.com/) — workspace cloud page/database cho
  đội; agent truy cập qua connector/API.
- [Letta](https://docs.letta.com/agent-sdk/memory) — bộ nhớ cho agent
  có trạng thái khi tự dựng runtime agent.

## Tự cập nhật từ repo gốc

Repo gốc: https://github.com/Neito112/master-any-tool. Mỗi lần đọc
skill này, trước khi dùng, kiểm repo gốc có bản mới hơn bản local
không (so commit/thời điểm sửa SKILL.md, README.md, src/main.rs).
Có bản mới thì tự cập nhật skill local về bản repo rồi đọc lại bản
mới trước khi làm; không dùng bản cũ khi repo đã mới hơn. Mất mạng
thì dùng bản local và ghi rõ chưa kiểm được repo. Sau khi sửa skill
local, đẩy lên repo gốc kèm bổ sung README giải thích tính năng đã
thêm để người dùng hiểu; update repo mà README không giải thích tính
năng mới là chưa xong.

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
2. **Phân chia model và ngân sách token.** Bóc vòng học thành việc con,
   chấm mơ hồ/mới lạ/hậu quả/mâu thuẫn 0–3, chạy
   `master-any-tool route --task <việc> --kind
   search|extract|classify|transform|execute|verify|reason ...` cho
   từng việc. Tìm/trích/phân loại đi scout; dựng tracker/code thường đi
   standard; chỉ quyết định khó, mâu thuẫn và phán quyết cuối đi deep.
3. **Đọc nguồn dạy kiến thức thật bằng tầng scout.** Ưu tiên nguồn
   gốc/chuẩn ngành/tài liệu dạy bài bản hơn bài tóm tắt. Scout trả gói
   bằng chứng gọn, không chuyển kho tài liệu thô lên tầng trên. Ghi nguồn
   vào ghi chú chuẩn của nhánh: nguồn nào dạy tracker nào. Không nguồn
   là chưa học.
4. **Chưng cất mạng tracker.** Mỗi tracker bắt buộc có:
   - câu hỏi quan sát được trên việc thật;
   - tiêu chí đo được để phân known / unknown / fail;
   - action then (đạt) và action else (chưa đạt) gắn thao tác công cụ;
   - verifier: bằng chứng nào chứng minh action đã đổi trạng thái đúng;
   - fallback/ban: fail thì cấm đường nào, chuyển đường nào;
   - tracker kế tiếp;
   - `evidence_images`: hình ảnh thật của trạng thái tracker đo;
   - `proof_level` 0–3 (chưa học / đã đọc nguồn / đã chạy việc thật /
     proof nhiều lần), `error_probability` (bỏ trống thì tool suy từ
     proof + lịch sử fail), `fail_history` gồm nguyên nhân và kiến thức
     học lại của từng lần fail;
   - `children` nếu là tracker lớn chứa tracker thành phần lồng nhau;
   - `confidence` và `field_confidence` độ tin cậy thật từng trường;
   - `trigger_cues`: dấu hiệu trong yêu cầu/tình huống thật kích hoạt
     tracker này sau khi học xong. Tracker proof từ 1 trở lên thiếu cue
     là BLOCK, vì kiến thức không có đường gọi lại khi yêu cầu tới;
   - `application_log`: mỗi lần vận dụng lại trên việc thật gồm tình
     huống, phán quyết đúng sai theo tiêu chí, bằng chứng, verdict và
     kết quả rà lỗi cùng loại. Proof 2 trở lên thiếu lần vận dụng PASS
     là BLOCK; đọc nguồn không tự nâng proof.
   - mạng khai `watchdog.stall_threshold_secs` (mặc định 600) và
     `ban_ledger` sổ ban bền.
   Gốc ngang hàng tối thiểu: mục tiêu/ngữ cảnh dùng, nguồn/chuẩn khóa,
   quan sát trạng thái, quyết định chuyên môn của lĩnh vực, thực thi công
   cụ, kiểm chứng, lỗi/fallback, episode. Lĩnh vực tự thêm gốc chuyên môn.
5. **Khởi tạo và kiểm mạng bằng tool.**
   `master-any-tool init --topic <chủ đề> --team <đội> --tool <công cụ> --out <thư mục>`
   rồi điền `network.json` từ nguồn đã đọc.
   `master-any-tool check --network <network.json>` — thiếu nguồn, tiêu
   chí, verifier, fallback, hình ảnh thật, proof, hoặc việc thật đầu tiên
   chưa PASS là BLOCK (exit 2). Id trùng và chu trình đồ thị cũng BLOCK.
6. **Nhận diện yêu cầu và vận dụng lại, rồi chạy việc thật.** Mỗi yêu
   cầu mới thuộc lĩnh vực đã học: bóc thành phần, chạy
   `master-any-tool apply --network <network.json> --situation
   "<yêu cầu>"` để tracker liên quan tự kích hoạt, phán đúng sai theo
   tiêu chí trước khi hành động. Không tracker nào kích hoạt mà yêu
   cầu rõ thuộc lĩnh vực đã học là lỗi mạng: bổ sung cue/tracker trước
   khi làm. Sau khi làm, ghi `record-application` kèm rà lỗi cùng
   loại; fail ghi `record-fail` và học lại.
   Việc thật đầu tiên chạy như sau. Dùng
   `master-any-tool plan --network <network.json> --request "<yêu cầu>"
   --state <tracker>=known|unknown|fail` duyệt đồ thị theo trạng thái:
   known đi nhánh then, unknown/fail dừng đúng tracker đó với nhánh else.
   Thực thi bằng công cụ thật, verifier từng bước bằng mắt/tai/tay trên
   bản thật như Tiến sẽ xem, so cạnh gốc/mẫu. Chưa qua việc thật thì
   chưa báo đã học.
   - Đồng kiểm một input: `master-any-tool co-check --network
     <network.json> --input <kết-quả.json> [--require-all]` — mọi tracker
     thành phần PASS đồng loạt mới PASS, một FAIL/UNKNOWN là BLOCK,
     không bù trừ; FAIL thiếu nguyên nhân hoặc kiến thức học lại cũng
     BLOCK; tracker proof thấp PASS mà thiếu kiểm độc lập thứ hai cũng
     BLOCK.
   - Tracker fail: `master-any-tool record-fail --network <network.json>
     --tracker <id> --cause "<nguyên nhân gốc>" --relearned "<kiến thức
     học lại>"` ghi vào lịch sử fail trước khi chạy lại.
   - Tái kiểm chứng: `master-any-tool reverify --network <network.json>
     --second-check <id>...` — tracker proof dưới 2, xác suất sai lệch
     trên 0,20 hoặc confidence hiệu dụng dưới 0,80 phải có kiểm độc lập
     thứ hai mới PASS.
   - Đồng kiểm tracker lồng nhau: kết quả phải có đủ mọi tracker thành
     phần con cháu của tracker composite được báo; action trong kết quả
     (`action`) đối chiếu sổ ban bền, đi đường bị cấm là BLOCK.
   - Sổ ban bền: `master-any-tool ban --network <network.json> --path
     <đường> --reason "<lí do>" [--tracker <id>] [--ttl-secs <n>]` ghi
     vào network.json; `master-any-tool bans --network <network.json>`
     liệt kê ban còn hiệu lực và đã hết hạn.
   - Watchdog tiến triển: `master-any-tool watchdog --network
     <network.json> --since-progress-secs <n>` — quá ngưỡng là HARD
     FAIL, dừng sửa hệ thống, không mài tiếp.
7. **Lưu episode và ghi bộ nhớ.** Đường đã proof, lỗi đã mắc, đường bị cấm
   ghi vào ghi chú chuẩn của nhánh ngay trong vòng; brain search gọi lại
   được; nén ngữ cảnh sau khi ghi.
8. **Báo cáo** nêu: phân bổ scout/standard/deep và chỗ nâng/hạ tầng,
   nguồn đã đọc, số tracker/action/verifier đã dựng thật (không tính lý
   thuyết), đường đi trên việc thật, bằng chứng verifier, phán quyết
   cổng, còn unknown/nợ gì.

## Cổng kiểm trước khi báo đã học

- [ ] Việc con đã route scout/standard/deep, trần token và gói bằng chứng đúng tầng
- [ ] Nguồn dạy kiến thức thật đã đọc, gắn từng tracker
- [ ] Mọi tracker có tiêu chí đo được, action then/else, verifier, fallback
- [ ] Mọi tracker kèm hình ảnh thật của trạng thái nó đo
- [ ] Đồng kiểm đạt đồng loạt mọi tracker thành phần, không bù trừ
- [ ] Tracker fail đã tìm nguyên nhân và học lại kiến thức liên quan
- [ ] Tái kiểm chứng bằng kiến thức đã học và xác suất sai lệch từng tracker
- [ ] Tracker composite đồng kiểm đủ thành phần lồng nhau, không lấy phán quyết cha thay con
- [ ] Confidence từng tracker/trường đã khai thật, trường yếu đã kiểm độc lập thứ hai
- [ ] Watchdog tiến triển không HARD FAIL trong vòng học
- [ ] Sổ ban bền không bị vi phạm, ban còn hiệu lực đã tránh hoặc học lại để gỡ
- [ ] Mọi tracker proof từ 1 có `trigger_cues` để yêu cầu sau gọi lại được
- [ ] Tracker proof từ 2 có `application_log` PASS kèm rà lỗi cùng loại
- [ ] Yêu cầu mẫu thuộc lĩnh vực chạy `apply` kích hoạt đúng tracker
- [ ] `master-any-tool check` PASS
- [ ] Đã chạy mạng trên một việc thật, verifier bằng bản thật
- [ ] Episode/lỗi/đường cấm đã ghi ghi chú chuẩn, brain search gọi lại được
- [ ] Brief việc sau thuộc lĩnh vực này kèm mạng + skill này mặc định
- [ ] Cây hệ thống dự án đủ nhánh hệ thống con + nhánh kiến thức chung, đầu việc nằm trong nhánh con
- [ ] Mọi cầu nối giữa nhánh là hai chiều, có điều kiện đọc và chuẩn chảy qua cầu
- [ ] Không ghi chú mồ côi, không liên kết gãy, không cầu một chiều
- [ ] Mật độ móc nối đo được và tăng qua các vòng, báo số thật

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

Cơ chế máy từ 14/12/2026 (v0.3.0), sáu lệnh `init`, `check`,
`co-check`, `record-fail`, `reverify`, `plan` đo thẳng các cơ chế trên:
tracker thiếu `evidence_images` thật hoặc `proof_level` 0 là BLOCK;
đồng kiểm đạt đồng loạt mọi tracker thành phần, một fail chặn toàn bộ;
kiểm chứng chéo bắt nguyên nhân và kiến thức học lại cho từng fail;
tái kiểm chứng theo `proof_level`, lịch sử fail và xác suất sai lệch
(suy mặc định: proof 0/1/2/3 → 0,50/0,30/0,15/0,05 cộng 0,05 mỗi lần
fail), proof dưới 2 hoặc xác suất trên 0,20 cần kiểm độc lập thứ hai;
`check` chỉ PASS khi việc thật đầu tiên verdict PASS; `plan` duyệt đồ
thị theo trạng thái known/unknown/fail, bắt chu trình và id trùng.
Test tự động trong `src/main.rs` phủ từng ca âm tính.

Bổ sung cho nhau với Paimon 14/12/2026 (v0.4.0, Tiến lệnh 01:09): thêm
ba lệnh `ban`, `bans`, `watchdog`. Tracker composite `children` lồng
nhau, `check` báo số tracker composite, độ sâu lồng và số tổ hợp kết
quả nở ra; đồng kiểm bắt đủ kết quả mọi thành phần con cháu. Confidence
thật từng tracker/trường, trường yếu nhất chặn độ tin, dưới 0,80 bắt
kiểm độc lập thứ hai. Watchdog tiến triển mặc định 600 giây không tiến
triển đo được là HARD FAIL. Sổ ban bền `ban_ledger` nằm trong
network.json qua các lần chạy, action bị cấm còn hiệu lực là BLOCK ở
đồng kiểm. Test tự động phủ composite lồng, confidence từng trường,
watchdog và sổ ban bền.

Phân chia model/token 14/12/2026 (v0.5.0, Tiến lệnh 08:09): thêm lệnh
`route`. Việc tìm/trích/phân loại hậu quả thấp đi scout kể cả lĩnh vực
mới; biến bằng chứng thành tracker/code thường đi standard; mâu thuẫn,
hậu quả cao và phán quyết cuối mới đi deep. Ngân sách mặc định
55/25/20, trần gói scout 12k/1,5k, standard 32k/4k, deep 48k/6k token
vào/ra. Test tự động phủ ba tầng, trần ngân sách deep và điểm ngoài
khoảng. Kiểm thật ba việc mẫu cho đúng scout/standard/deep.

## Vận dụng lại sau học (v0.6.0, Tiến đính chính 15/12/2026)

Skill trước đây mạnh kiểm chứng nhưng thiếu cơ chế nhắc vận dụng: học
xong kiến thức nằm trong mạng, yêu cầu mới tới đội không tự gọi lại,
nên sai đúng điều đã học. Cơ chế lồng vào ba vị trí: nguyên lý
(tracker dính kèm kiến thức, nhận diện thành phần yêu cầu thì kích
hoạt), trường dữ liệu tracker (`trigger_cues` + `application_log`,
cổng `check` BLOCK khi thiếu), và quy trình (bước nhận diện yêu cầu
bằng lệnh `apply` trước khi hành động, ghi `record-application` sau
khi làm). Lệnh mới: `apply` khớp yêu cầu/tình huống với cue, in phán
quyết phải đưa ra ngay theo tiêu chí/action/verifier và nhắc rà lỗi
cùng loại; không tracker nào kích hoạt thì exit 2 unknown, bắt tra
nguồn/bổ sung tracker. `record-application` ghi lần vận dụng thật,
PASS nâng proof 2, ba lần PASS nâng proof 3, FAIL bắt `record-fail`
học lại. Test tự động phủ thiếu cue BLOCK, proof 2 thiếu vận dụng
BLOCK, apply kích hoạt đúng tracker theo cue.

## Bố cục kiến thức theo hệ thống phân cấp và móc nối (Tiến lệnh 15/12/2026)

Tracker composite `children` mới chỉ lồng tracker trong một mạng. Kiến
thức của cả dự án phải có bố cục hệ thống phân cấp và móc nối chặt,
không chỉ ghi nhớ làm việc của đội mà là mạng lưới ghi nhớ cho chính
dự án đang tiếp quản.

### Cây hệ thống dự án

```text
Dự án
├── Kiến thức chung (nhánh riêng: chuẩn, thuật ngữ, nguồn, luật dùng chung)
├── Hệ thống con A (nhánh riêng)
│   ├── Ghi chú chuẩn hệ thống A
│   ├── Đầu việc A1 (nằm trong nhánh A, không nằm ngoài)
│   └── Đầu việc A2
├── Hệ thống con B (nhánh riêng)
│   └── Đầu việc B1
└── Cầu nối A ↔ B, A ↔ Kiến thức chung, B ↔ Kiến thức chung
```

- Mỗi hệ thống con của dự án một nhánh riêng; kiến thức chung một
  nhánh riêng; đầu việc nằm trong nhánh con của nó. Đầu việc nằm ngoài
  nhánh hệ thống, hoặc kiến thức chung trộn vào nhánh con, là sai bố cục.
- Mỗi nhánh có một ghi chú chuẩn duy nhất: trạng thái, tiêu chí đo
  được, quyết định, việc còn nợ, và danh sách cầu nối của nhánh.
- Tracker của một hệ thống con thuộc nhánh đó; tracker dùng chung
  nhiều hệ thống thuộc nhánh kiến thức chung và được các nhánh con
  móc tới, không chép trùng mỗi nhánh một bản.

### Cầu nối bắc cầu hai chiều

- Mọi móc nối giữa hai nhánh là cầu hai chiều: nhánh A liên kết tới B
  thì B phải liên kết ngược lại A. Cầu một chiều là lỗi bố cục.
- Mỗi cầu khai rõ hai thứ: điều kiện khi nào đọc nhánh kia (tình huống
  nào bắt buộc mở nhánh kia trước khi làm), và chuẩn nào chảy qua cầu
  (tiêu chí, định dạng, giới hạn, quyết định nào của nhánh kia ràng
  buộc nhánh này).
- Cầu chỉ ghi tên nhánh mà không có điều kiện đọc và chuẩn chảy qua
  là cầu trang trí, không tính là móc nối.

### Tiêu chí đo được

- Ghi chú mồ côi: ghi chú không có liên kết tới và không được liên
  kết từ ghi chú nào. Mục tiêu 0; còn mồ côi là chưa biên soạn xong.
- Liên kết gãy: liên kết trỏ tới ghi chú không tồn tại. Mục tiêu 0.
- Cầu một chiều: cặp nhánh chỉ liên kết một phía. Mục tiêu 0.
- Mật độ móc nối: tổng số móc nối chia số ghi chú, và số móc nối
  trung bình mỗi nhánh. Báo số thật mỗi vòng; mật độ không tăng sau
  vòng biên soạn là vòng chưa đạt. Chuẩn hướng tới: móc nối mỗi đội
  gấp ba lần mức khi mới biên soạn (Tiến 15/12/2026).
- Độ phủ nhánh: mọi hệ thống con của dự án có nhánh; hệ thống con
  không có nhánh là khoảng trống kiến thức, ghi rõ là nợ.

### Danh sách kiểm bố cục

- [ ] Liệt kê đủ hệ thống con của dự án, mỗi hệ thống một nhánh
- [ ] Kiến thức chung nằm nhánh riêng, không trộn vào nhánh con
- [ ] Mọi đầu việc nằm trong nhánh con của nó
- [ ] Mỗi nhánh một ghi chú chuẩn duy nhất, không trùng mâu thuẫn
- [ ] Mọi cầu giữa nhánh hai chiều, có điều kiện đọc + chuẩn chảy qua
- [ ] Đếm ghi chú mồ côi = 0, liên kết gãy = 0, cầu một chiều = 0
- [ ] Đo mật độ móc nối, so vòng trước, báo số thật
- [ ] Tra cứu theo yêu cầu gọi lại đúng nhánh và cầu liên quan

### Cổng trước khi trình

Chưa trình sản phẩm của dự án khi bố cục kiến thức của dự án còn ghi
chú mồ côi, liên kết gãy, cầu một chiều, hoặc hệ thống con chưa có
nhánh mà không ghi nợ rõ. Báo cáo sản phẩm nêu số đo bố cục: ghi chú,
móc nối, mồ côi, gãy, cầu một chiều, mật độ. Thiếu số đo là báo cáo
chưa đạt.

### Việc thật đầu tiên áp dụng

Ngay khi bổ sung chuẩn này: mỗi đội kiểm mạng lưới ghi nhớ của dự án
mình bằng số đo trên (đếm ghi chú, móc nối, mồ côi, gãy, cầu một
chiều), biên soạn lại theo cây hệ thống, rồi tiếp tục công việc đang
dở. Kiểm lại bằng chính mạng lưới hiển thị: đội làm bừa lộ ngay qua
số mồ côi và mật độ thấp.
