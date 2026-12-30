# Quy tắc Nghiệp vụ Trợ lý AI, Voice STT & OCR Chứng từ

> Áp dụng cho `ECOFarm-AiService` (tiền xử lý ảnh/PDF, OCR, Vision LLM, Voice STT — chế độ BYOK & VendorHost Proxy) và module AI trong `ECOFarm-Backend`.

---

## 1. Trợ lý AI & Kiểm soát Quyền (Actionable AI RBAC)

- **Kiến trúc thực thi:** Ưu tiên LLM-first (native tool calling chạy ngoài DB transaction), có nhánh nhanh tạo cấu trúc trang trại/điều hướng và tầng fallback tất định.
- **12 Core Tools phân quyền chặt theo vai trò (do server xác thực, không tin câu nói của user):**
  - `Owner`: toàn bộ 12 tools (6 đọc / 6 ghi).
  - `Accountant`: chỉ 6 tools đọc (không có lệnh ghi nhật ký chuồng).
  - `Worker`: 9 tools (5 đọc + 4 thao tác nhật ký/việc trong chuồng được giao; loại bỏ toàn bộ tools tài chính và `create_area`/`create_barn`).
- **Tạo khu / tạo chuồng (`create_area` / `create_barn`):** Chỉ `Owner`, giữ nháp theo phiên, hỏi rõ tên/khu/sức chứa còn thiếu — **không tự đoán phần tử đầu danh sách**.
- **Xác nhận hành động ghi DB (Human-in-the-Loop):**
  - Mọi thao tác ghi dữ liệu đều trả về **`PendingActionCard`** chứa `action_id` và `action_token` ký **HMAC-SHA256**, **TTL 5 phút**, **chống replay** (mỗi token chỉ dùng 1 lần).
  - `auto_execute` mặc định luôn là **`false`** trong production.
  - Kiểm tra role & scope ở **cả 2 thời điểm**: lúc sinh thẻ và lúc thực thi; preflight tồn kho chỉ là kiểm tra sớm, không thay thế trừ FIFO nguyên tử trong transaction.
  - Thiếu tham số bắt buộc phải trả `CLARIFICATION_REQUIRED`, tuyệt đối không bịa số lượng/đơn giá/nhiệt độ mặc định.
- **Bảo mật ranh giới AI (`AiSecurityGuard`):**
  - Lọc prompt injection/scope đầu vào, loại bỏ dữ liệu tài chính trước khi gửi LLM nếu user là `Worker`.
  - Xác thực ranh giới nội bộ giữa `Backend` và `AiService` bằng token nội bộ (fail-closed khi production thiếu token).

---

## 2. Nhận diện Giọng nói (Voice STT)

- Hỗ trợ Groq `whisper-large-v3` (hoặc provider cấu hình qua `.env`) kèm `context_prompt` giới hạn tối đa **650 ký tự** (không dump toàn bộ DB), kết hợp lọc segment nhiễu và hậu xử lý ngữ âm.
- Giữ đầy đủ metadata trả về: `raw_text`, `normalized_text`, `confidence`, `auto_submit_eligible`, `rejected_reason`, `corrections`, `segments_filtered`.
- **Quy tắc an toàn:**
  - `auto_submit_eligible` chỉ cho phép tự gửi transcript vào ô chat — **tuyệt đối không tự xác nhận ghi DB**.
  - Hậu xử lý ngữ âm không được làm mất chữ số trong mã chuồng/tên hàng hóa.

---

## 3. Pipeline OCR Hóa đơn Nhập & Phiếu Cân Xuất bán

### 3.1. Quy chuẩn Tệp Đầu vào
- Định dạng hỗ trợ: **JPG, PNG, PDF**, tối đa **`10MB`**, PDF tối đa **`4 trang`**.
- Bắt buộc kiểm tra **magic bytes** (không tin mỗi đuôi file).
- Chỉ lưu tệp gốc vĩnh viễn khi người dùng xác nhận đơn; nếu transaction lưu đơn thất bại phải **rollback dọn tệp đã ghi**.

### 3.2. OCR Hóa đơn Nhập hàng
- Tiền xử lý ảnh bằng xoay thẳng (deskew) / cân bằng tương phản (CLAHE) trước khi gửi Vision LLM.
- Nếu provider lỗi/timeout/`429` phải trả lỗi rõ ràng hoặc fallback an toàn — **không bịa dữ liệu mẫu**.
- Trạng thái nháp gắn `MSG30` / `MSG55`; người dùng chọn kho nhận từng dòng hoặc rơi về Kho tổng (không đoán kho theo tên).

### 3.3. OCR Phiếu Cân Xuất bán (Mẫu 7 cột)
- Chỉ `Owner` / `Accountant` được truy cập các endpoint OCR phiếu cân.
- **Giữ ảnh mực gốc là căn cứ:** Tạo view chỉnh phối cảnh/crop hỗ trợ chữ viết tay, **không** ép ảnh chụp phiếu cân qua CLAHE thay thế ảnh gốc như hóa đơn in.
- **Cấu trúc mẫu 7 cột chuẩn:**
  1. Mã dòng / Bì (chung ô)
  2. Số lồng
  3. Cân cả lồng (`gross`)
  4. Cân thực tế (`net`)
  5. Số con
  6. Trống (`male`)
  7. Mái (`female`)
- **Quy tắc kiểm tra chéo bắt buộc:**
  - Mã dòng và số lồng **không phải** số con.
  - Ô không đọc được phải trả **`null`**, **tuyệt đối không tự điền `0`**.
  - Đối chiếu `gross - tare = net` (`MSG31`), tổng `male + female = quantity`, tổng từng dòng khớp tổng phiếu và thành tiền.
  - Mọi xung đột hoặc giá trị không chắc chắn phải giữ trong `review_fields` / `warnings`; lượt đọc kiểm tra lại không được xóa cờ nghi ngờ nếu thiếu chứng cứ từng dòng.
  - **Tách kg Trống/Mái:** Chỉ tách riêng trọng lượng trống/mái từ các lượt cân có chứng cứ rõ trên phiếu; nếu thiếu kg riêng bắt buộc người dùng nhập tay, **không tự chia kg theo tỷ lệ số con**.
