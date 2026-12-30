# ECO-Smart-Farm-System — Bản Chốt Công Nghệ & Cấu Hình Cơ Bản

Hãy cấu hình toàn bộ workspace, dependencies, toolchain, Dockerfile và docker-compose bám sát bản chốt công nghệ dưới đây (ưu tiên ổn định, nhẹ RAM, chạy On-Premise Docker độc lập cho từng hộ).

## 1. Kiến trúc tổng thể (2 Khối tách biệt)
- **Khối A — On-Premise Node (Repo hiện tại `ECO-Smart-Farm-System`):** Chạy 100% độc lập trong Docker tại máy chủ mỗi hộ (mất Internet vẫn dùng nội bộ qua LAN `http://farm.local`; có mạng truy cập từ xa qua Cloudflare Tunnel `cloudflared`).
- **Khối B — `SmartFarm-VendorHost` (Tách repo riêng trên VPS, KHÔNG đặt Private Key vào repo này):** Chỉ nhận Outbound HTTPS Heartbeat 1 chiều, cấp/thu hồi License Ed25519, xác thực Rolling Nonce chống clone và quản lý Private Docker Registry (`ghcr.io`). Zero-Knowledge với dữ liệu kinh doanh của hộ.

## 2. Toolchain & Workspace (100% Rust)
- **Toolchain (`rust-toolchain.toml`):** Rust `stable`, bắt buộc khai báo sẵn target `wasm32-unknown-unknown` và component `rustfmt`, `clippy`.
- **Workspace 6 crates (dùng Workspace Dependencies trong `Cargo.toml` gốc để đồng bộ version):**
  1. `ECOFarm-Shared`: DTO, mã lỗi/thông báo `MSG01–MSG60`, công thức `Decimal`, validation, License & Heartbeat contract.
  2. `ECOFarm-Database`: Kết nối pool `sqlx`, toàn bộ SQL migrations (57 bảng PostgreSQL 16), repositories & transaction helpers.
  3. `ECOFarm-Iot`: Worker `rumqttc` kết nối Mosquitto LAN, parser telemetry cảm biến, điều khiển relay và bắn sự kiện vào kênh nội bộ.
  4. `ECOFarm-AiService`: Service nội bộ (Axum) tiền xử lý ảnh/PDF, gọi LLM/OCR/Voice STT (hỗ trợ cả BYOK lẫn Proxy qua VendorHost).
  5. `ECOFarm-Backend`: Core Axum server (REST JSON + WebSocket `/ws` + serve trực tiếp static WASM của Frontend), JWT Auth, RBAC, License Guard, WsHub, Heartbeat Worker, Encrypted Backup Worker.
  6. `ECOFarm-Frontend`: Web App Leptos WASM (CSR), giữ nguyên CSS thuần từ `DESIGN.md`, kết nối REST + `/ws` của Backend.

## 3. Bộ Crates & Công Nghệ Chốt Theo Từng Tầng

### A. Shared Domain (`ECOFarm-Shared`)
- **Serialization & Types:** `serde` (`derive`), `serde_json`, `uuid` (`v4`, `serde`), `chrono` (`serde`), `thiserror`.
- **Zero-Float Policy (Tài chính & Chăn nuôi):** `rust_decimal` (`serde-with-str`, `maths`) — bắt buộc dùng `RoundingStrategy::MidpointAwayFromZero` (`HALF_UP`) cho tiền, tồn kho FIFO, FCR, ADG. Tuyệt đối không dùng `f32`/`f64` cho tiền tệ và định lượng kho.
- **Validation:** `validator` (`derive`).
- **License & Heartbeat Contract:** Struct `LicensePayload`, `SignedLicense`, `HeartbeatRequest`, `HeartbeatResponse` dùng chung giữa Backend và VendorHost.

### B. Backend & Security (`ECOFarm-Backend`)
- **Web & Async Runtime:** `tokio` (`full`), `axum` (`ws`, `multipart`, `macros`), `tower`, `tower-http` (`fs` cho `ServeDir` + SPA fallback, `trace`, `cors`, `compression-gzip`, `limit`).
- **Auth & RBAC:** `argon2` (hash mật khẩu), `jsonwebtoken` (Access/Refresh JWT), RBAC 3 vai trò: `Owner`, `Accountant`, `Worker`.
- **License Guard & Chống Clone:**
  - `ed25519-dalek` (nhúng Public Key, xác thực chữ ký cục bộ không cần mạng).
  - Cơ chế **Lease 14 ngày** + **Rolling Nonce** + **Machine Fingerprint** (`sha2` + `hex` băm từ `/etc/machine-id` mount read-only; có fallback `DEV_MACHINE_ID` cho Windows dev và cờ `LICENSE_DEV_BYPASS=true` chỉ bật ở local dev).
- **Realtime & Workers:** `tokio::sync::broadcast` (`WsHub` đẩy realtime từ IoT và thao tác đa người dùng), `tokio-cron-scheduler` (hoặc tokio interval) cho Heartbeat & Backup đêm.
- **Encrypted Backup:** Gọi `pg_dump` (cài sẵn `postgresql-client` trong runtime image) + mã hóa **`aes-gcm` (AES-256-GCM)** trước khi lưu ổ cứng/cloud.
- **Observability:** `tracing`, `tracing-subscriber` (`env-filter`, `json`).

### C. Frontend (`ECOFarm-Frontend`)
- **Framework:** `leptos` (chế độ **CSR WASM**, build ra `dist/` bằng **`trunk`** để `ECOFarm-Backend` serve trực tiếp cùng domain, bỏ Nginx và không dính lỗi CORS).
- **Styling:** CSS thuần bám sát `DESIGN.md` (không cài Node/npm runtime vào container sản phẩm).
- **Client I/O:** `gloo-net` (REST JSON + WebSocket client tự reconnect), `gloo-storage`, `web-sys` (Audio/MediaRecorder cho Voice STT, Upload ảnh OCR).

### D. Database (`ECOFarm-Database`)
- **DBMS:** **PostgreSQL 16** (khóa kín port `5432` trong mạng nội bộ Docker, không expose ra host ở bản production).
- **Driver & Migration:** `sqlx` (`runtime-tokio`, `tls-rustls`, `postgres`, `uuid`, `chrono`, `rust_decimal`, `json`, `migrate`).
- **Bắt buộc:** Bật chuẩn `SQLX_OFFLINE=true` (kèm thư mục `.sqlx/`) để build Docker multi-stage không cần kết nối DB thật; giữ tường minh `SELECT ... FOR UPDATE` cho nghiệp vụ xuất kho FIFO.

### E. IoT (`ECOFarm-Iot`)
- **Broker:** **Eclipse Mosquitto 2** chạy LAN (có `mosquitto.conf` + auth user/pass, không mở public ra Internet).
- **Rust Client:** `rumqttc` chạy nền trên Tokio, tự động reconnect khi mạng chuồng chập chờn.

### F. AI Service (`ECOFarm-AiService`)
- **HTTP & Image:** `axum`, `reqwest` (`rustls-tls`, `json`, `multipart`), `image` (auto-orient EXIF, resize, nén JPEG trước khi gửi Vision LLM/OCR).
- **Chế độ vận hành:** Hỗ trợ cấu hình `.env` chuyển linh hoạt giữa **BYOK** (gọi thẳng OpenAI/Groq/Gemini) và **VendorHost Stateless Proxy** (đếm quota bằng `license_id`, không lưu ảnh chứng từ).

## 4. Quy Chuẩn Docker & Triển Khai
- **Build:** Multi-stage `Dockerfile` dùng **`cargo-chef`** để cache dependencies + **`trunk build --release`** build WASM. Stage runtime dùng `debian:bookworm-slim` có sẵn `ca-certificates` và `postgresql-client` (cho `pg_dump`).
- **Docker Compose (`docker-compose.yml`):**
  - Network nội bộ riêng (`ecofarm_net`), chỉ expose cổng HTTP duy nhất của `backend` cho LAN.
  - Services: `postgres` (5432 nội bộ), `mosquitto` (1883 LAN), `ai-service` (nội bộ), `backend` (serve API + `/ws` + Frontend WASM), và `cloudflared` (đặt trong `profiles: ["tunnel"]` để bật tùy chọn khi nối mạng ngoài).
- **Nguyên tắc cấu hình:** Toàn bộ biến nhạy cảm đọc từ `.env` (có `.env.example` đầy đủ); không hardcode secret, không bật `unwrap()`/`expect()` trong luồng xử lý request production.

## Yêu cầu thực hiện ngay:
1. Lưu bản chốt này vào `doc/TECH_STACK.md` và cập nhật đồng bộ vào `AGENTS.md` / `.agents/rules/` để mọi agent sau này tuân thủ thống nhất.
2. Rà soát và chuẩn hóa `rust-toolchain.toml`, `Cargo.toml` (workspace dependencies), `Dockerfile`, `docker-compose.yml` và `.env.example` khớp đúng 100% các mục trên.
3. Chạy `cargo check --workspace` (kèm kiểm tra target `wasm32-unknown-unknown` cho `ECOFarm-Frontend`) và xác nhận `docker compose config` hợp lệ, sau đó báo cáo ngắn gọn các điểm đã điều chỉnh.