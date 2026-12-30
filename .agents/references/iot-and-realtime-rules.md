# Quy tắc Nghiệp vụ IoT, Camera, Realtime & Web Push

> Áp dụng cho `ECOFarm-Iot` (`rumqttc` + Mosquitto LAN) và `ECOFarm-Backend` (`/realtime/events` SSE, `/realtime/ws` WebSocket, Web Push).

---

## 1. Realtime Đồng bộ Dữ liệu (SSE & WebSocket)
- Sau mỗi mutation API thành công (`2xx`), Backend phát sự kiện cập nhật vào `RealtimeHub` (đẩy qua SSE `/realtime/events` và WebSocket `/realtime/ws`).
- Sử dụng header `X-Client-Id` để tránh tự đồng bộ ngược (self-echo) trên tab vừa thao tác; Frontend debounce làm mới khoảng `200ms` và tự đồng bộ lại toàn trang khi kết nối lại.
- Trợ lý AI chỉ phát sự kiện đồng bộ khi hành động thực thi thành công (`executed = true`).
- Các luồng không phát broadcast mutation: `/api/auth/*`, `/api/ai/*`, `/api/voice/*`, `/api/files/*`, `/api/phone-camera/*`, `/api/iot/*`, `/api/push/*`; import Excel chỉ phát khi `mode = commit`.

---

## 2. MQTT Telemetry & Điều khiển Relay Tự động
- **Broker:** Eclipse Mosquitto 2 chạy cục bộ trong mạng LAN (kết nối qua `rumqttc` tự động reconnect).
- **Snapshot live:** Lưu snapshot telemetry mới nhất trong RAM; khi thiếu dữ liệu hoặc cảm biến quá hạn (`> 5 phút`, `MSG22`), UI và AI phải báo rõ trạng thái mất tín hiệu, **tuyệt đối không bịa nhiệt độ/độ ẩm** từ dữ liệu lịch sử.
- **Điều khiển tự động relay (quạt/đèn/sưởi):**
  - Độ trễ trễ nhiệt (**hysteresis**): **`1°C`**.
  - Chống bật/tắt lặp (**anti-chatter**): tối thiểu **`10 giây`** giữa hai lần chuyển trạng thái.
  - Chỉ kích hoạt tự động khi dữ liệu cảm biến còn mới (**`<= 15 giây`**).
  - Khi người dùng **bật/tắt thủ công** relay, hệ thống **bắt buộc tắt chế độ tự động** của relay đó để tránh xung đột.
- **Nhật ký bật/tắt thiết bị (`iot_activation_events`):**
  - Lưu `UUID` chống ghi lặp (idempotency), `barn_id`, `device`, `relay`, `mode` (`AUTO`/`MANUAL`), nhiệt độ cảm biến tại thời điểm kích hoạt, `occurred_at`, `recorded_at`, `actor`.
  - API phân trang `5 dòng/trang`, sắp xếp `occurred_at DESC, id DESC`; kiểm tra quyền truy cập theo scope chuồng.

---

## 3. Hai Luồng Camera Độc lập
1. **Camera Chuồng cố định (`barn_cameras`):**
   - Lưu trong DB (`barn_id` PK, `stream_path`).
   - `stream_path` chỉ chấp nhận ký tự `A-Za-z0-9_-`, độ dài `1–100`.
   - Quyền: `PUT` chỉ `OWNER`, `GET` yêu cầu đăng nhập + kiểm tra scope chuồng.
2. **Phone Camera tạm thời (RAM):**
   - Ghép cặp qua token có hiệu lực `8 giờ` trong RAM; quản lý ghép cặp chỉ `OWNER`.
   - `PUT` đẩy khung hình JPEG (`<= 200KB/khung`, chu kỳ ~5 giây) dùng token công khai; không lưu lẫn với cấu hình stream camera chuồng.

---

## 4. Cảnh báo Đẩy (Web Push / Notification)
- **4 nhóm tùy chọn thông báo trên từng tài khoản:** Tài khoản `Worker` luôn cố định `notify_debt_overdue = false`.
- **Cảnh báo vượt ngưỡng IoT (`MSG34`) & Hao hụt bất thường (`DEATH >= 5 con` hoặc `>= 0,5%` đàn):**
  - **Chỉ gửi** tới `Owner` và các `Worker` **được phân công đúng chuồng đó** (và có bật tùy chọn nhận thông báo).
  - **Không gửi** cho `Accountant` hoặc `Worker` phụ trách chuồng khác.
  - Cooldown cảnh báo IoT: **`5 phút` (`300.000ms`) mỗi chuồng** để tránh spam.
- Khi provider Web Push trả `404`/`410`, tự đánh dấu subscription `active = false`.
- Nội dung thông báo push hoàn toàn bằng tiếng Việt, không lộ mã `MSG` hay chi tiết kỹ thuật.
