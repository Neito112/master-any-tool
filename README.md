# master-any-tool

Biến việc agent học một phần mềm, quy trình hay giao diện thành tool nhỏ chạy lại được: học một lần, lần sau gọi tool, không suy luận lại từ đầu.

## Làm được gì

- Sinh tool từ thao tác thật: mỗi tool một việc, kiểm chứng được, dùng lại được.
- Nối các tool thành chuỗi chạy tự động, tham số lấy từ yêu cầu và trạng thái hiện tại.
- Dừng ngay khi trạng thái lạ, cũ hoặc thiếu dữ liệu; không đoán, không chạy tiếp.
- Kiểm kết quả bằng trạng thái mới sau hành động; sai thì sửa đúng chỗ và kiểm lại.
- Chỉ tin tool sau khi qua mẫu thật, ca khó và dữ liệu chưa từng học.

## Cách dùng

Đưa cho agent tài liệu [AGENT-TOOL-GENERATION.md](AGENT-TOOL-GENERATION.md) và việc cần học. Agent sinh tool, kiểm chứng, lưu lại để gọi lần sau.

Thiết kế chuẩn: [DESIGN.md](DESIGN.md)
