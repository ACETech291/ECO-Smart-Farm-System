# ECO-Smart-Farm-System — Agent Rules (Domain Business Logic)

## Nguồn đối chiếu bản thương mại chuẩn (FarmShift — Read-Only)
- **Repo chuẩn:** `D:\Smart-Farm-Management-System` (bản thương mại đã hoàn thiện gồm `backendFarmShift/`, `frontendFarmShift/`, `aiServiceFarmShift/`, `docs/`, `.agents/`).
- **Khi chưa rõ nghiệp vụ hoặc cần đối xứng chi tiết** (edge-case, luồng xử lý, công thức, hợp đồng dữ liệu, UI/UX): chủ động đọc tham khảo trực tiếp từ `D:\Smart-Farm-Management-System`.
- **Tuyệt đối chỉ đọc (read-only):** Không bao giờ sửa, xóa hoặc ghi tệp sang `D:\Smart-Farm-Management-System`.
- **Định hướng rebase:** Giữ đúng hành vi nghiệp vụ bản chuẩn, nhưng **rebase hoàn toàn sang Rust** và tổ chức lại thư mục, module, package sao cho **gọn gàng, nhất quán, dễ đọc, dễ tìm, dễ hiểu** — không sao chép máy móc cấu trúc cũ của Java/React.

Trước khi thiết kế schema, viết API hoặc dựng UI cho bất kỳ module nghiệp vụ nào trong `ECOFarm-Backend/src/modules/` hoặc `ECOFarm-Frontend/src/pages/`, **bắt buộc đọc tài liệu miền tương ứng** trong `.agents/references/`:

1. **Công thức & Quy tắc lõi (FIFO, Giá bình quân, KPI FCR/ADG, Cám nguyên bao, Lứa/Đàn, Xuất bán JSONB):**
   - `.agents/references/domain-formulas-and-rules.md`
2. **Phân quyền RBAC (Owner/Accountant/Worker), Mask tài chính & Mã thông báo `MSG01–MSG60`:**
   - `.agents/references/rbac-and-messages.md`
3. **Bản đồ 15 miền nghiệp vụ:**
   - `.agents/references/domain-modules-map.md`
4. **IoT Telemetry, Relay Hysteresis, Camera & Web Push:**
   - `.agents/references/iot-and-realtime-rules.md`
5. **Trợ lý AI, Voice STT & OCR Hóa đơn / Phiếu cân 7 cột:**
   - `.agents/references/ai-and-ocr-rules.md`

## Nguyên tắc bất biến khi triển khai
- Luôn tuân thủ **Zero-Float Policy** (`rust_decimal::Decimal` + `RoundingStrategy::MidpointAwayFromZero`).
- Luôn giữ `SELECT ... FOR UPDATE` và hoàn tác 1:1 cho xuất kho FIFO.
- Luôn mask toàn bộ trường tài chính thành `None` ở DTO/Service cho `Worker` và kiểm tra scope chuồng được giao (`MSG51`).
- Không lặp lại 2 lỗi thiết kế cũ đã ghi nhận: (1) mất `flock_id` khi `cycle_id` null ở đơn bán nhiều dòng; (2) tự đặt `CLOSED` khi bán hết mà bỏ qua `close` workflow (xử lý cám mở dư & bệnh án).
