# master-any-tool

## Tiếng Việt

**master-any-tool** là phiên bản nhẹ của tư duy Cortex: chỉ tập trung vào **sinh tool trong lúc học và vận hành**.

Nó không phải bộ nhớ đầy đủ, không có thẻ hologram, không có mode cloud, không thay thế Cortex. Việc của nó hẹp và rõ: khi agent học một phần mềm, một quy trình, một giao diện hay một công việc lặp lại, agent không chỉ ghi nhớ bằng chữ. Agent phải biến điều đã học thành tool nhỏ, kiểm chứng được, dùng lại được.

Ý tưởng cốt lõi:

- Học là sinh tool.
- Tool không phải một file code dài chạy thẳng tới kết quả. Tool được tách thành nhiều node chuyên gia nhỏ, mỗi node làm một thao tác hoặc một khái niệm.
- Các node móc nối thành graph, tham số được nội suy từ prompt và trạng thái tươi.
- Agent đọc kịch bản một lần, biên dịch thành chuỗi tool, rồi chạy chuỗi đó với **0 token suy luận trung gian**.
- Sensor trả trạng thái gốc, không suy luận. Tool hành động có lease/deadline, hủy và thay thế tức thì khi trạng thái lạ, cũ hoặc thiếu.
- Verifier chỉ nhận trạng thái mới sau hành động. Fail thì sinh việc sửa đúng chỗ và kiểm lại ca fail.
- Tool mới chỉ được tin sau held-out: mẫu thật, ca khó, hard-negative và nguồn tươi chưa học.

master-any-tool phù hợp khi bạn muốn agent học dùng một công cụ thật nhanh, chính xác và lặp lại được, mà không cần dựng cả bộ não vận hành như Cortex.

Tài liệu cho agent: [AGENT-TOOL-GENERATION.md](AGENT-TOOL-GENERATION.md)

## English

**master-any-tool** is the lightweight version of the Cortex idea: it focuses only on **generating tools while learning and operating**.

It is not a full memory system, has no hologram card, no cloud modes, and does not replace Cortex. Its job is narrow and clear: when an agent learns software, a workflow, an interface, or a repeated task, it should not only remember text. It must turn what it learned into small, verifiable, reusable tools.

Core idea:

- Learning means generating tools.
- A tool is not one long code file running straight to a result. It is split into small specialist nodes, each responsible for one operation or concept.
- Nodes link into a graph; parameters are interpolated from the prompt and fresh state.
- The agent reads the script once, compiles it into a tool chain, then runs that chain with **0 intermediate reasoning tokens**.
- Sensors return raw state without inference. Action tools carry leases and deadlines, and cancel or replace immediately when state is strange, stale, or missing.
- Verifiers accept only fresh state after action. Failure creates a targeted repair task and rechecks the failing case.
- A new tool is trusted only after held-out verification: real samples, hard cases, hard negatives, and fresh unseen sources.

Use master-any-tool when you want an agent to learn a real tool quickly, accurately, and repeatably, without building a full operating brain like Cortex.

Agent documentation: [AGENT-TOOL-GENERATION.md](AGENT-TOOL-GENERATION.md)

## Cập nhật 21/12/2026

- Tách bạch đầu việc: master-any-tool là bản rút gọn một điểm mạnh của Cortex (sinh tool + kiểm chứng tracker), không trộn với Cortex đầy đủ, Cortex Thinking hay 49 chuyên gia.
- Chuẩn Cortex hoàn chỉnh đã khóa 20/12/2026: nguyên tử hai mặt khái niệm+tool, sensor tươi+TTL unknown=0 action, held-out trước khi tin tool, móc nối thật kèm lý do/chiều, ba vai không tự làm tự duyệt, ba điểm chặn cưỡng chế.
- Tracker v0.5: co-check đồng loạt, record-fail học lại, reverify theo proof level, ban ledger, watchdog, phân chia model scout/standard/deep.
