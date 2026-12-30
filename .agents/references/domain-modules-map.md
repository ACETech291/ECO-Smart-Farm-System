# Bản đồ Các Miền Nghiệp vụ — ECO Smart Farm System

> Danh sách 15 nhóm miền nghiệp vụ cốt lõi cần triển khai theo từng Sprint trong `ECOFarm-Backend/src/modules/` và `ECOFarm-Frontend/src/pages/`.

| # | Miền nghiệp vụ | Phạm vi & Luồng chính |
| :--- | :--- | :--- |
| 1 | **Auth / User / Employee** | Đăng nhập (`argon2` + `tower-sessions`), quên mật khẩu/OTP, hồ sơ cá nhân, quản lý tài khoản & nhân sự (`Owner`/`Accountant`/`Worker`). |
| 2 | **Farm / Settings / Files** | Thông tin trang trại, khung giờ cho ăn (`meal-schedule`), upload tệp (giới hạn 10MB/file, 12MB/request). |
| 3 | **Khu nuôi / Chuồng / Phân công** | `farm_areas`, `barns`, `farm_area_warehouses`, `farm_area_workers`, `barn_workers` (`workers_override`), giao việc `work_tasks` & kiểm tra định kỳ `barn_routine_tasks`. |
| 4 | **Lứa nuôi & Đàn (`Cycles` / `Flocks`)** | Mở lứa, nhập đàn (hạn 3 ngày, kiểm tra cơ cấu giới tính), chuyển/tách đàn (chia tỷ lệ chi phí/tăng trọng), ghi nhận hao hụt/cân mẫu/chi phí, lịch sử lứa, `close-preview` & `close` workflow. |
| 5 | **Bệnh án (`Diseases`)** | Ghi nhận bệnh theo lứa (`cycle_diseases`), phác đồ điều trị (`treatment_logs`), nguồn thuốc từ kho khu, trừ FIFO & hoàn thuốc khi xóa điều trị. |
| 6 | **Kế hoạch ngày & Chương trình chăn nuôi** | `daily_plan` theo lứa/ngày, xác nhận phiếu việc (kiểm tra sai lệch `±10%` cám / `±1%` thuốc, trừ nguyên bao `cycle_opened_feeds`, undo 1:1), quản lý chương trình chăn nuôi & import/export Excel (`preview`/`commit`). |
| 7 | **Kho & Danh mục (`Inventory`)** | Kho hàng (Kho tổng, thứ tự, xóa kho nguyên tử), lô tồn kho FIFO (`inventory_items`), giá bình quân gia quyền, danh mục sản phẩm/loại/đơn vị/thương hiệu/quy cách. |
| 8 | **Xuất/Chuyển kho Nội bộ** | Phiếu xuất/chuyển nội bộ (`EXPORT`/`TRANSFER`), hủy phiếu hoàn lô, ẩn giá với `Worker`. |
| 9 | **Mua hàng & Công nợ NCC** | Nhà cung cấp & lịch sử công nợ, hóa đơn nhập hàng (`CRUD`, nhập kho đích theo dòng, thanh toán, hủy, OCR hóa đơn), tổng hợp công nợ. |
| 10 | **Xuất bán & Công nợ Khách** | Khách hàng & liên hệ, đơn xuất bán nhiều dòng JSONB (1–100 items, cặp Trống/Mái), thanh toán, in hóa đơn từng dòng, OCR phiếu cân 7 cột. |
| 11 | **Báo cáo & Dashboard** | Tổng quan trang trại, báo cáo đa tab, backtest tồn đàn & lợi nhuận thực (`realized_profit`) vs dở dang (`wip_cost`/`wip_revenue`) theo khoảng `[from, to]`. |
| 12 | **Trợ lý AI & Voice STT** | Chat/stream trợ lý AI theo vai trò, 12 core tools, tạo khu/chuồng (`OWNER`), `PendingActionCard` ký HMAC-SHA256, nhận diện giọng nói STT + hậu xử lý ngữ âm. |
| 13 | **IoT Telemetry & Điều khiển Relay** | Nhận telemetry cảm biến qua Mosquitto LAN (`rumqttc`), lưu snapshot live RAM, điều khiển tự động (hysteresis `1°C`, chống lặp `10s`) và tay, nhật ký bật thiết bị (`iot_activation_events`). |
| 14 | **Camera Chuồng & Phone Camera** | Cấu hình stream camera chuồng (`barn_cameras`, `OWNER` ghi, `Worker` xem theo scope) và ghép cặp điện thoại làm camera tạm (RAM 8h, JPEG `<= 200KB`). |
| 15 | **Realtime (SSE/WS) & Web Push** | Đẩy cập nhật realtime sau mutation qua `/realtime/events` (SSE) & `/realtime/ws` (WebSocket), tránh self-echo bằng `X-Client-Id`; gửi Web Push cảnh báo IoT & hao hụt cho đúng người phụ trách. |
