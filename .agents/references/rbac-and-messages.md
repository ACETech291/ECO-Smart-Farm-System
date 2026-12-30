# Ma trận RBAC, Chính sách AI & Thông báo Public (`MSG01–MSG60`)

> Quy tắc phân quyền 3 vai trò (`Owner`, `Accountant`, `Worker`), bảo vệ dữ liệu tài chính, chính sách thông báo tiếng Việt và kiểm soát hành động AI cho ECO Smart Farm System.

---

## 1. Phân quyền 3 Vai trò (`Role`)

- Ba vai trò duy nhất: `Owner`, `Accountant`, `Worker`.
- Nhóm quyền chuẩn:
  - `OWNER_ONLY`: `Owner`
  - `FINANCE_ROLES`: `Owner`, `Accountant`
  - `FARM_ROLES`: `Owner`, `Worker`
  - `ALL_ROLES`: `Owner`, `Accountant`, `Worker`

### 1.1. Ma trận Route Frontend

| Route | Quyền truy cập & Hành vi |
| :--- | :--- |
| `/` | `Worker` điều hướng về `/today-tasks`; `Owner`/`Accountant` vào `/dashboard` |
| `/dashboard`, `/purchases`, `/sales`, `/reports` | `FINANCE_ROLES` |
| `/areas`, `/areas/:id`, `/barns`, `/today-tasks`, `/journal` | `FARM_ROLES` (`Accountant` không vào) |
| `/barns/:id`, `/cycles/history`, `/inventory`, `/transfers`, `/internal-stock` | `ALL_ROLES` (`Worker` bị mask toàn bộ số liệu tài chính và chỉ thấy dữ liệu trong phạm vi chuồng được giao) |
| `/account`, `/catalog-settings`, `/breeding-settings`, `/general-settings`, `/iot` | `OWNER_ONLY` |
| `/notifications`, `/profile` | `ALL_ROLES` |
| `/phone-camera` | Public publisher theo token ghép cặp; quản lý ghép cặp chỉ `OWNER_ONLY` |

### 1.2. Quyền API & Scope Dữ liệu (Backend)
- **Tách biệt Route FE và API BE:** Ẩn mục trên sidebar không thay thế kiểm tra quyền ở Backend. Mọi endpoint ngoài whitelist (`/api/auth/*`, `/health`, `/api/health`, `PUT /api/phone-camera/publish/*`) đều yêu cầu xác thực phiên (`tower-sessions` / JWT) và kiểm tra vai trò + phạm vi dữ liệu.
- **Scope cho `Worker`:**
  - Mọi thao tác trên chuồng phải kiểm tra phân công (chuồng riêng hoặc kế thừa từ Khu). Ngoài phân công trả **`BARN_NOT_ASSIGNED` (`MSG51`)**.
  - **Mask tài chính ở tầng DTO/Service (`can_see_finance = false -> None`):** Tuyệt đối không trả giá nhập, giá bán, tổng tiền, công nợ, lợi nhuận cho `Worker` ở list, detail, report lẫn ngữ cảnh AI (không chỉ ẩn cột ở UI).
- **Bảo vệ chứng từ:**
  - API `purchases`, `debts`, `sales`, `suppliers`, `customer-contacts`: `FINANCE_ROLES` (`Owner`/`Accountant`).
  - Cấu trúc khu/chuồng, chương trình chăn nuôi, xóa kho, cấu hình camera chuồng: `OWNER_ONLY`.
  - Hóa đơn nhập kho/thanh toán và hóa đơn con giống gắn đàn có bảo vệ `MSG39` / `PURCHASE_FLOCK_LINKED`; không cho xóa lẻ `feed_record`/`expense` sinh từ phiếu việc ngày.
- **Chuẩn HTTP status xác thực (khắc phục lỗi lệch cũ):**
  - Chưa đăng nhập / hết phiên (`MSG06`): trả **HTTP `401 Unauthorized`** (để FE đồng bộ auto-logout).
  - Không đủ quyền (`MSG05`): trả **HTTP `403 Forbidden`**.

---

## 2. Chính sách Thông báo Public & Mã máy `MSG01–MSG60`

- `MSG01–MSG60` là **mã máy (`error_code` / `message_code`)**, **không hiển thị trực tiếp mã nội bộ hay stack trace lên UI**; câu người dùng nhìn thấy phải là tiếng Việt tự nhiên, rõ ràng.
- Các mã cốt lõi cần giữ nhất quán:
  - `MSG05`: Không có quyền thao tác.
  - `MSG06`: Phiên đăng nhập hết hạn / chưa xác thực.
  - `MSG07`: Dữ liệu đầu vào không hợp lệ.
  - `MSG22`: Cảm biến mất tín hiệu / quá hạn (`> 5 phút`).
  - `MSG27`: Tồn kho không đủ (`STOCK_NOT_ENOUGH`).
  - `MSG30`: Bản nháp OCR chờ kiểm tra.
  - `MSG31`: Sai lệch công thức cân (`gross - tare != net`).
  - `MSG34`: Cảnh báo vượt ngưỡng IoT.
  - `MSG38`: Khuyến nghị thú y (mang tính tham khảo).
  - `MSG39`: Chứng từ đã quyết toán/liên kết, không được sửa/xóa.
  - `MSG51`: Chuồng không thuộc phạm vi phân công (`BARN_NOT_ASSIGNED`).
  - `MSG55`: Cần đối chiếu lại thông tin trước khi xác nhận.
  - `MSG60`: Xác nhận hành động AI.
- **Nguyên tắc lọc nội dung public:** Không bao giờ biến đổi hoặc lọc tên khách hàng, tên sản phẩm, ghi chú kinh doanh hay payload/chữ ký của `PendingActionCard`.
- **Kênh hiển thị UI:** inline/empty state, input validation error, toast (4,5s), advisory banner (`MSG30`/`MSG55`/`MSG38`), modal xác nhận, critical push (`MSG34`).
- **Chuẩn nhập liệu số trên form:** Tiền tệ dùng input có phân tách nghìn & đơn vị; số lượng/kg/con dùng input định lượng chính xác (không dùng raw float input); nút submit khóa/loading khi đang gửi; modal đang có thay đổi chưa lưu không tự đóng khi click ra ngoài.
