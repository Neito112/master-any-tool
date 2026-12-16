---
name: master-any-tool
description: Skill tự setup cho mọi agent học và dùng phần mềm thật — khi cài/kích hoạt, agent tự kiểm môi trường, phiên bản, quyền, đường state gốc (API/DOM/log/file/ảnh/YOLO), dựng tool sẵn hủy/thay được, verifier trên bản thật, dataset mẫu/ca khó/hard-negative/held-out, shadow/replay, cổng an toàn foreground/file-lock/undo, ghi nhớ theo nhánh và tự kiểm một việc thật đầu tiên, không cần người dùng cầm tay setup. Áp cho API-first, GUI automation, game/vision, web, mobile, robot/IoT và mọi lĩnh vực học-để-dùng. Kích hoạt mặc định khi được bảo học/nghiên cứu một công cụ/phần mềm/lĩnh vực, khi giao việc thuộc phần mềm agent chưa proof, hoặc khi việc cũ fail lặp đúng điều đã học.
---

# Master Any Tool — agent tự setup để học và dùng phần mềm thật

Skill này không huấn luyện một hệ riêng nào. Nó là quy trình chung để
**bất kì agent nào, khi cài skill, tự giác setup toàn bộ** những gì
cần để học và vận hành một phần mềm/công cụ/lĩnh vực thật: kiểm môi
trường, tìm đường state gốc, dựng tool, verifier, dataset, cổng an
toàn, bộ nhớ, và chứng minh bằng một việc thật đầu tiên. Người dùng
chỉ quyết việc chỉ họ quyết được (mục tiêu, phạm vi, quyền, tiền,
xóa dữ liệu, gửi ra ngoài); phần setup kĩ thuật agent tự làm hết,
không hỏi từng bước.

Nguyên lý cốt lõi giữ nguyên ở mọi loại phần mềm:

```text
Nguồn dạy thật (tài liệu gốc, chuẩn ngành, việc thật đã duyệt)
  → tracker: câu hỏi quan sát được trên state thật + tiêu chí đo được
  → action then/else = tool sẵn gắn thao tác phần mềm cụ thể
  → verifier: bằng chứng state/sản phẩm đã đổi đúng, trên bản thật
  → fail: tìm nguyên nhân gốc, ban đường đó, học lại, đổi fallback
  → đạt việc thật: lưu episode, lần sau đi đường đã proof
```

## 0. Khi cài/kích hoạt: agent tự setup tất cả

Ngay khi skill được cài hoặc kích hoạt cho một phần mềm/lĩnh vực mới,
agent tự chạy **setup tự giác** dưới đây trước khi nhận việc thật.
Không chờ người dùng chỉ từng bước, không hỏi câu mà tự kiểm được.
Chỉ dừng hỏi khi gặp quyết định thuộc người dùng: cấp quyền/tài khoản,
trả tiền, xóa/ghi đè dữ liệu thật, gửi công khai, chiếm foreground
khi người dùng đang dùng máy, hoặc chọn mục tiêu khi hai hướng đều hợp lí.

### 0.1 Kiểm môi trường và phần mềm

- Máy nào chạy việc (local/remote/VM/thiết bị), hệ điều hành, CPU/RAM/
  GPU/đĩa trống, việc nặng đang chạy tranh tài nguyên.
- Phần mềm đích: đã cài chưa, phiên bản, đường dẫn, giấy phép/tài khoản
  đăng nhập sẵn chưa, bản cập nhật có đổi UI/API không. Ghi phiên bản
  vào hồ sơ setup; mọi mẫu/dataset gắn phiên bản đã thu.
- Quyền: quyền đọc/ghi file, quyền admin/elevated nếu thao tác cần,
  quyền mạng, quyền thiết bị (camera, USB, cảm biến). Thiếu quyền thì
  ghi rõ quyền nào, vì sao cần, đường thay thế không cần quyền đó.
- Không bao giờ hỏi mật khẩu/OTP trong chat; dùng phiên đăng nhập sẵn
  hoặc luồng cấp quyền an toàn của hệ thống.

### 0.2 Phân loại phần mềm và chọn đường state gốc

State gốc là dữ kiện thật, tươi, máy đọc được về trạng thái hiện tại.
Ưu tiên đường nhanh và chắc nhất; chỉ hạ xuống ảnh/OCR khi không còn
đường nào khác, và OCR không bao giờ nằm trong vòng quyết định nhanh.

| Loại | Đường state gốc ưu tiên | Tool thực thi | Verifier điển hình | Điểm nghẽn phải canh |
|---|---|---|---|---|
| API-first / CLI / SDK | API, CLI output, file cấu hình, log, exit code | Lệnh/API có tham số, idempotent khi được | Đọc lại qua API/file, hash, test | Rate limit, auth hết hạn, API đổi phiên bản |
| Web app | DOM/accessibility tree, network response, URL/state | Playwright/browser tool, click theo selector bền | DOM sau thao tác, screenshot so mẫu | Selector vỡ khi UI đổi, modal/session hết hạn |
| GUI desktop (Blender, CAD, Photoshop, Office…) | API/script nội bộ (Python/COM/LISP), file dự án, log | Script/API trước; GUI automation chỉ khi API thiếu | File xuất ra, render/ảnh so mẫu, đọc lại thuộc tính | Foreground chiếm chuột/phím, modal, file lock, undo không đều |
| Game / vision thời gian thực | Sensor quét tần số cao (YOLO/detector) trả state gốc + timestamp | Tool sẵn lease/deadline, hủy/thay tức thì | Frame mới sau action, bộ đếm/tiến độ đổi đúng | Dataset class, tuổi state, không có API ngữ nghĩa |
| Mobile | Accessibility tree, UI hierarchy, logcat, screenshot | ADB/Appium/tap theo node | Hierarchy sau thao tác, ảnh màn hình | Quyền, pin/mạng, UI đổi theo máy/phiên bản |
| Robot / IoT | Telemetry cảm biến, trạng thái thiết bị, log firmware | Lệnh điều khiển có giới hạn an toàn + dừng khẩn | Telemetry sau lệnh, giới hạn vật lí | An toàn người/tài sản, độ trễ mạng, mất kết nối giữa lệnh |

Quy tắc chọn đường:

1. Có API/CLI/file state đọc được → dùng đó làm mắt chính, ảnh chỉ
   kiểm chứng cuối như người dùng nhìn.
2. Không API nhưng có DOM/accessibility/log → dùng cấu trúc đó.
3. Chỉ còn màn hình → sensor vision (template/detector/YOLO) trả
   state gốc; OCR chỉ offline gán nhãn/sinh tool.
4. Mọi đường đều phải khai: độ trễ đo được, tần số cập nhật, dấu
   thời gian, độ tin cậy, và hành vi khi state thiếu/cũ (unknown =
   không hành động, không đoán bù).

### 0.3 Dựng tool sẵn hủy/thay được

Mỗi thao tác lặp lại thành một **tool sẵn** có:

- Tên, mục đích, tham số, điều kiện tiên quyết (state nào mới chạy).
- Lease/deadline: chạy tối đa bao lâu, quá hạn tự dừng an toàn.
- Điều kiện hủy đột xuất (preempt): state đổi, tracker ưu tiên cao
  chen ngang, người dùng giành điều khiển, verifier fail.
- Điều kiện thay thế: hủy xong chạy tool nào, quay về mục tiêu gốc ra sao.
- Nhả tài nguyên khi hủy: nhả phím/chuột, đóng modal, giải phóng
  file lock, dừng tiến trình con, không để trạng thái dở dang.
- Tính idempotent hoặc điểm kiểm tra trước khi chạy lại: không lặp
  hành động không đảo ngược được (gửi, xóa, trả tiền, ghi đè) khi
  chưa rõ lần trước đã ăn chưa.
- Hard-negative chặn cứng ở tracker: hành động cấm (tiêu tiền thật,
  xóa dữ liệu, gửi công khai, quay banner, phá giới hạn an toàn)
  không phụ thuộc sensor/UI có hiện nút hay không.

Phần mềm không hủy giữa chừng được (render dài, build, xuất file,
lệnh robot vật lí) thì chia tool thành đoạn ngắn có điểm dừng an
toàn, checkpoint và khả năng tiếp tục; khai rõ đoạn nào không hủy được.

### 0.4 Verifier trên bản thật

- Mỗi tool có verifier đọc state/sản phẩm **sau** action bằng đường
  độc lập với đường gây action khi có thể (API đọc lại, file xuất,
  frame mới, telemetry mới). Phần mềm báo "xong" chưa phải verifier.
- Verifier cuối như người dùng xem: mở bản thật, nhìn/nghe/bấm thật,
  so cạnh gốc/mẫu đã khóa, liệt kê khác biệt. Log/grep/đếm id không
  thay kiểm bằng mắt trên bản thật.
- Fail verifier: ghi nguyên nhân gốc + bằng chứng, ban cạnh đó, đổi
  fallback, học lại kiến thức liên quan trước khi chạy lại. Không vá
  sản phẩm thay sửa tracker/tool.

### 0.5 Dataset mẫu, ca khó, hard-negative, held-out

Áp cho mọi loại phần mềm, không chỉ vision:

- **Mẫu chuẩn:** việc thật đã duyệt, file/frame/trang mẫu đúng phiên
  bản, kèm nhãn và tiêu chí đạt.
- **Ca khó:** biên, dữ liệu xấu, UI chồng/modal, mạng chập chờn,
  file lớn/hỏng, quyền thiếu, phiên bản khác, geometry/kích thước khác.
- **Hard-negative:** thứ giống đích mà không phải đích (nút cấm, UI
  cũ, màn chuyển cảnh, file mẫu sai chuẩn) — dương tính giả trên
  hard-negative là lỗi chặn cổng, sửa trước recall.
- **Held-out nguồn tươi:** chấm trên nguồn chưa dùng dạy (phiên khác,
  file khác, video khác, máy khác). Đạt ngưỡng khai trước (mặc định
  ≥95%, FP hard-negative 0, unknown không bị ép lớp) mới cấp quyền
  hành động cho tool/class đó; chưa đạt chỉ quan sát/shadow.
- **Shadow/replay trước live:** chạy song song hoặc phát lại dữ kiện
  thật mà chưa hành động thật, so quyết định với đáp án đúng, thu ca
  lệch làm dataset. Mỗi fail tự sinh việc dataset đúng chỗ sai, sửa
  xong replay lại chính ca fail đó.
- Gán nhãn bán tự động bằng công cụ offline (detector/template/OCR/
  script) rồi agent/người duyệt chỗ lệch; OCR mạnh ở khâu sinh tool
  này, không chạy trong vòng quyết định nhanh.

### 0.6 Cổng an toàn vận hành

- **Foreground:** thao tác chiếm chuột/phím/màn hình phải có slot rõ,
  kiểm trạng thái cửa sổ trước khi mở/bấm (không mở lại cái đã mở,
  không bấm tọa độ nhớ sẵn/taskbar cứng), người dùng giành điều khiển
  là dừng ngay. Việc nền chạy ẩn, không khung đen, không bảng tự mở.
- **File lock / ghi đè:** kiểm file đang mở bởi ai, sao lưu trước khi
  sửa file thật, ghi vào bản sao khi chưa proof, không ghi đè mẫu đã khóa.
- **Undo/rollback:** biết đường hoàn tác của từng tool trước khi chạy;
  không có undo thì checkpoint/sao lưu trước, hoặc xin quyết định.
- **Tài nguyên:** trước việc nặng kiểm CPU/RAM/GPU/đĩa và hàng đợi
  dùng chung; một lúc một việc nặng trên cùng máy khi tranh tài nguyên.
- **Watchdog:** quá ngưỡng không tiến triển đo được (mặc định 600s
  cho vòng học; ngắn hơn cho vòng phản xạ) là fail cứng: dừng, sửa
  hệ thống, không mài tiếp, không lặp hành động lần ba không đổi state.
- **Mạng chập chờn:** kết nối rỗng/timeout không kết luận máy/phần
  mềm hỏng; tự kiểm lại theo nhịp, thông lại thì kiểm state/khóa
  trước rồi tiếp việc đã giao, không thử lại lệnh chưa rõ đã chạy.

### 0.7 Bộ nhớ theo nhánh

- Mỗi phần mềm/lĩnh vực một nhánh bộ nhớ, mỗi đầu việc một nhánh con,
  kiến thức chung một nhánh riêng; mỗi nhánh một ghi chú chuẩn duy nhất.
- Ghi ngay trong vòng: quyết định thành tiêu chí đo được, hồ sơ setup,
  phiên bản, đường state, tool/verifier, dataset/held-out, lỗi đã mắc,
  đường bị cấm (ban ledger bền), episode đã proof, việc còn nợ.
- Trước việc mới tra đúng nhánh, nạp đúng đoạn liên quan; ghi xong
  giải phóng context. Không lưu mật khẩu/khóa/dữ liệu bí mật trong bộ nhớ.
- Cầu nối giữa nhánh hai chiều, khai điều kiện khi nào đọc nhánh kia
  và chuẩn nào chảy qua cầu. Mồ côi/liên kết gãy/cầu một chiều = 0.

### 0.8 Tự kiểm một việc thật đầu tiên

Setup chưa xong cho tới khi agent tự chạy **một việc thật đầu tiên**
đầu-cuối bằng đúng đường state/tool/verifier vừa dựng, trên dữ kiện
thật (hoặc bản sao an toàn của dữ kiện thật), và verifier đạt trên
bản thật. Việc đầu tiên chọn nhỏ nhưng trọn vòng: đọc state → quyết
→ tool → verifier → ghi episode. Chưa qua việc thật thì chưa báo
"đã học/đã setup xong", chỉ báo đang ở cổng nào, thiếu gì.

### Hồ sơ setup agent tự ghi (mẫu)

```markdown
# Setup: <phần mềm/lĩnh vực> — <ngày>
- Máy/môi trường: …  Phiên bản phần mềm: …  Quyền: …
- Loại: API-first | web | GUI | game/vision | mobile | robot/IoT
- Đường state gốc: … (độ trễ đo, tần số, TTL, hành vi khi unknown)
- Tool sẵn: <tên — tham số, lease/deadline, hủy/thay, nhả tài nguyên>
- Verifier: … (đường độc lập, kiểm bản thật thế nào)
- Dataset: mẫu chuẩn n, ca khó n, hard-negative n, held-out nguồn tươi kết quả …
- Shadow/replay: …  Cổng an toàn: foreground/file-lock/undo/watchdog …
- Việc thật đầu tiên: … verdict … bằng chứng …
- Còn nợ/unknown: …  Đường bị cấm: …
```

## 1. Mạng tracker/action/verifier

- Tracker là kiến thức kèm bằng chứng thật của trạng thái nó đo
  (frame, ảnh mẫu, file, log, telemetry), không chỉ chữ mô tả.
  Tracker không bằng chứng thật là chưa học xong.
- Mỗi tracker khai: câu hỏi quan sát được; tiêu chí đo được phân
  known/unknown/fail; action then/else gắn tool cụ thể; verifier;
  fallback/ban; tracker kế tiếp; `evidence_images`/bằng chứng;
  `proof_level` 0–3; `error_probability`; `fail_history` kèm nguyên
  nhân + kiến thức học lại; `children` nếu composite lồng nhau;
  `confidence` + `field_confidence` từng trường (trường yếu nhất chặn
  độ tin cả tracker, dưới 0,80 bắt kiểm độc lập thứ hai);
  `trigger_cues` dấu hiệu yêu cầu sau kích hoạt tracker;
  `application_log` mỗi lần vận dụng thật. Mạng khai
  `watchdog.stall_threshold_secs` và `ban_ledger` bền.
- **Đồng kiểm:** bóc input thành tracker thành phần; đạt chỉ khi mọi
  thành phần đạt đồng loạt, một fail/unknown là BLOCK, không bù trừ,
  không lấy phán quyết cha thay con.
- **Kiểm chứng chéo:** tracker fail bắt tìm nguyên nhân gốc và học
  lại kiến thức liên quan trước khi chạy lại.
- **Tái kiểm chứng:** kết quả kiểm lại bằng kiến thức đã học + xác
  suất sai lệch từng tracker; proof thấp/hay fail phải kiểm độc lập thứ hai.
- **Unknown là hợp lệ:** bắt tra nguồn hoặc hỏi một câu chỉ người
  dùng quyết được. Đoán thay tra cứu là lỗi.
- Quy mô nằm ở tổ hợp tracker/action sinh lười theo ngữ cảnh; không
  viết tay hàng vạn quy tắc, không đếm khả năng lý thuyết thành đã học.
- Đổi phần mềm không đổi mạng suy luận chuyên môn; thay đường state,
  tool executor và verifier của phần mềm đó, rồi proof lại việc thật.

## 2. Chế độ reflex loop cho môi trường thời gian thực

Áp khi môi trường đổi nhanh hơn nhịp suy luận: game, GUI trực tiếp,
camera/robot, thao tác thời gian thực. Suy luận nặng chuyển hết về
lúc học/sinh tool offline; lúc vận hành chỉ còn vòng phản xạ đo được.

```text
Sensor tần số cao (YOLO/detector/API stream/telemetry) — không suy luận
  → state gốc ngay lập tức: giá trị/class, vị trí, confidence, timestamp
  → tracker đọc state tươi còn TTL → chọn tool sẵn
  → tool lease/deadline, hủy đột xuất + thay thế tức thì khi state đổi
  → verifier chỉ dùng state/frame MỚI sau action
  → state cũ/thiếu = unknown = 0 action; fail ban cạnh, đổi dự phòng
```

- Sensor không quyết định. Mọi quyết định đội nghĩ lúc làm tay/học
  offline phải mã hóa thành tracker đo được + tool sẵn + verifier.
- OCR/đọc chậm không nằm trong đường vận hành; chỉ offline gán nhãn/
  sinh tool. Số/chữ cần quyết định nhanh thành class sensor hoặc
  field API/stream.
- Đo nhịp thật: tần số quét, tuổi state p95, độ trễ state→quyết→
  hủy/thay p95, tỉ lệ action từ state stale/unknown (mục tiêu 0),
  verifier rõ trên replay stream liên tục. Chưa đo là chưa có reflex loop.
- Dataset sensor đóng bằng mẫu video/frame fail thật, gán nhãn bán
  tự động, class số/trạng thái, hard-negative mining, shadow mode
  thu ca khó, active learning theo fail, held-out nguồn tươi trước
  khi cấp quyền hành động cho class.

Ví dụ (chỉ là ví dụ, không phải trung tâm skill): một hệ chơi game
bằng vision từng đan OCR vào live nên mỗi mục tiêu chờ đọc chữ,
tracker phình xử lí field chậm/thiếu/cũ rồi tưởng hệ không gánh được
nhiều mục tiêu. Sửa đúng là sensor quét trả state gốc liên tục, tool
sẵn hủy/thay tức thì, OCR ra khỏi live, dataset đóng bằng frame fail
+ shadow + held-out. Bài học chung cho mọi phần mềm: **đường state
chậm nằm trong vòng quyết định sẽ làm cả hệ trông như thiếu năng lực,
dù tracker đúng.**

## 3. Phân chia model và token

Không giao cả vòng học cho model suy luận mạnh. Bóc việc con, route
từng việc: scout (tìm/trích/phân loại/kiểm kê, model nhẹ hoặc
search/tool, 55% ngân sách), standard (dựng tracker/code thường/bản
nháp/test, 25%), deep (khóa tiêu chí, phân xử mâu thuẫn, nguyên nhân
gốc, phán quyết cuối, 20% dự trữ). Các tầng chỉ trao gói bằng chứng
gọn: câu hỏi hẹp, nguồn, đoạn trích đúng chỗ, mã bằng chứng, độ tin,
unknown/conflict. Deep xong trả quyết định + tiêu chí + verifier +
fallback rồi hạ tầng thực thi. Hai lần thử không tiến triển đo được
thì nâng tầng hoặc dừng sửa hệ thống. Báo cáo nêu phân bổ thật, không
báo tiết kiệm token bằng cảm tính.

## 4. Quy trình học và vận dụng

1. **Tra bộ nhớ** đúng nhánh; đã có mạng/episode proof thì dùng lại,
   bổ sung phần thiếu. Nêu ghi chú đã đọc.
2. **Tự setup** theo mục 0 nếu phần mềm/lĩnh vực chưa có hồ sơ setup đạt.
3. **Route việc con** scout/standard/deep, trần token từng gói.
4. **Đọc nguồn dạy thật** bằng scout; ghi nguồn nào dạy tracker nào.
   Không nguồn là chưa học.
5. **Chưng cất mạng tracker** đủ trường ở mục 1; gốc ngang hàng tối
   thiểu: mục tiêu/ngữ cảnh, nguồn/chuẩn khóa, quan sát state, quyết
   định chuyên môn, thực thi tool, kiểm chứng, lỗi/fallback, episode.
6. **Kiểm mạng bằng tool:** `master-any-tool init/check/plan/co-check/
   record-fail/reverify/ban/bans/watchdog/route/apply/record-application`
   (Rust; xem README). `check` BLOCK khi thiếu nguồn/tiêu chí/verifier/
   fallback/bằng chứng thật/cue/vận dụng PASS hoặc việc thật đầu tiên chưa PASS.
7. **Vận dụng lại mỗi yêu cầu mới:** bóc thành phần → `apply` kích
   hoạt tracker theo `trigger_cues` → phán đúng sai theo tiêu chí
   trước khi hành động → thực thi tool → verifier bản thật → rà lỗi
   cùng loại toàn bề mặt → `record-application`; fail `record-fail`
   học lại. Không tracker nào kích hoạt trong lĩnh vực đã học là lỗi
   mạng: bổ sung cue/tracker trước khi làm.
8. **Lưu episode + bộ nhớ** ngay trong vòng; brain/tra cứu gọi lại được.
9. **Báo cáo:** setup đã tự làm gì, phân bổ model, nguồn, số tracker/
   tool/verifier thật, việc thật đầu tiên + bằng chứng, phán quyết
   cổng, unknown/nợ còn lại. Không báo kế hoạch đứng một mình.

## 5. Cổng kiểm trước khi báo đã học / setup xong

- [ ] Hồ sơ setup đủ: môi trường, phiên bản, quyền, loại phần mềm
- [ ] Đường state gốc đã đo độ trễ/tần số/TTL, unknown = 0 action
- [ ] Mọi tool có lease/deadline, hủy/thay, nhả tài nguyên, hard-negative chặn cứng
- [ ] Verifier độc lập + kiểm bản thật như người dùng xem
- [ ] Dataset mẫu/ca khó/hard-negative; held-out nguồn tươi đạt ngưỡng khai
- [ ] Shadow/replay đạt trước live; fail sinh việc dataset và replay lại ca fail
- [ ] Cổng an toàn: foreground, file lock, undo/rollback, tài nguyên, watchdog
- [ ] Nguồn dạy thật gắn từng tracker; đồng kiểm đạt đồng loạt
- [ ] Tracker fail có nguyên nhân + kiến thức học lại; tái kiểm chứng đủ
- [ ] Composite đủ thành phần con; confidence trường yếu đã kiểm thứ hai
- [ ] Ban ledger không vi phạm; trigger_cues + application_log đủ theo proof
- [ ] `master-any-tool check` PASS; một việc thật đầu tiên PASS trên bản thật
- [ ] Bộ nhớ nhánh ghi đủ, tra cứu gọi lại đúng, mồ côi/gãy/cầu một chiều = 0

Thiếu một mục là chưa xong; báo đúng cổng đang kẹt và cách gỡ, không
trình sản phẩm bằng đường đoán, không lấy việc làm tay thay proof tự động.

## 6. Công nghệ và cập nhật

Tool lõi viết bằng Rust (Cargo, clap, serde) trong thư mục skill;
Python chỉ cầu nối mỏng khi bị ép bởi thư viện/phần mềm đích, lõi
quyết định/kiểm chứng giữ ở tracker/tool/verifier đo được. Repo gốc:
https://github.com/Neito112/master-any-tool — trước khi dùng kiểm bản
mới hơn bản local, có thì cập nhật rồi đọc lại; mất mạng dùng bản
local và ghi rõ chưa kiểm repo. Sửa skill local xong đẩy repo kèm
README giải thích tính năng mới; README không giải thích là chưa xong.

## 7. Bộ nhớ thứ hai cho người dùng

Khuyên người dùng setup bộ nhớ thứ hai riêng (Obsidian, Logseq, Foam,
Joplin, Notion, Letta…) để tracker/bằng chứng/episode bền ngoài
context: mỗi đầu việc một nhánh, mỗi chủ đề một ghi chú chuẩn, quyết
định thành tiêu chí đo được, tra đúng đoạn trước việc, ghi trạng thái
sau việc rồi giải phóng context. Không lưu mật khẩu/khóa trong bộ nhớ.
