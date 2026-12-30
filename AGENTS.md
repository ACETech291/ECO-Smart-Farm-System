# AGENTS.md — ECO Smart Farm System

> Tài liệu chuẩn hóa công nghệ chi tiết nằm tại [doc/TECH_STACK.md](doc/TECH_STACK.md). Mọi thay đổi kiến trúc hoặc dependency phải bám sát tài liệu đó.

## 1. Kiến trúc 2 Khối

- **Khối A — On-Premise Node (Repo hiện tại `ECO-Smart-Farm-System`):** Chạy 100% độc lập trong Docker tại máy chủ mỗi hộ (LAN `http://farm.local` khi mất mạng; Cloudflare Tunnel `cloudflared` khi có mạng).
- **Khối B — `SmartFarm-VendorHost` (Repo tách biệt trên VPS):** Quản lý License Ed25519 (giữ Private Key), Heartbeat/Rolling Nonce và Docker Registry. **Tuyệt đối không** đưa Vendor Private Key vào repo này.

## 2. Tech Stack & Workspace (100% Rust — 6 Crates)

- **Toolchain (`rust-toolchain.toml`):** Rust `stable`, edition `2024`, target `wasm32-unknown-unknown`, components `rustfmt` và `clippy`.
- **Workspace members (6 crates, quản lý version tập trung tại `[workspace.dependencies]` trong `Cargo.toml` gốc):**
  1. `ECOFarm-Shared` (`ecofarm-shared`): DTO, mã lỗi `MSG01–MSG60`, công thức `Decimal`, validation, License & Heartbeat contract. **Bắt buộc** compile được trên cả native và `wasm32-unknown-unknown` (không thêm dependency phụ thuộc OS/Tokio/SQLx).
  2. `ECOFarm-Database` (`ecofarm-database`): `sqlx` PostgreSQL 16 pool, SQL migrations (`migrations/`), repositories & transaction helpers.
  3. `ECOFarm-Iot` (`ecofarm-iot`): Worker `rumqttc` kết nối Mosquitto LAN, parser telemetry & điều khiển relay (kèm thư mục `firmware/` và `mosquitto/`).
  4. `ECOFarm-AiService` (`ecofarm-ai-service`): Service nội bộ (Axum + `reqwest` + `image`) tiền xử lý ảnh/PDF, OCR/LLM/Voice STT (hỗ trợ BYOK & VendorHost Proxy).
  5. `ECOFarm-Backend` (`ecofarm-backend`): Core Axum server (REST JSON + WebSocket `/ws` + serve trực tiếp static WASM Frontend qua `ServeDir`), JWT Auth (`argon2`, `jsonwebtoken`), RBAC (`Owner`/`Accountant`/`Worker`), License Guard (`ed25519-dalek` + Lease 14 ngày + Rolling Nonce), `WsHub`, Heartbeat Worker, Encrypted Backup (`pg_dump` + `aes-gcm`).
  6. `ECOFarm-Frontend` (`ecofarm-frontend`): Web App Leptos CSR WASM build bằng `trunk`, CSS thuần từ `DESIGN.md`, `gloo-net`, `gloo-storage`, `web-sys`.

## 3. Quy tắc Bắt buộc

- **Zero-Float Policy:** Tuyệt đối không dùng `f32`/`f64` cho tiền tệ, tồn kho FIFO, FCR, ADG. Bắt buộc dùng `rust_decimal::Decimal` với `RoundingStrategy::MidpointAwayFromZero` (`HALF_UP`).
- **SQLx Offline & FIFO Concurrency:** Bật chuẩn `SQLX_OFFLINE=true` (kèm `.sqlx/`) cho Docker build không cần DB thật; giữ tường minh `SELECT ... FOR UPDATE` cho xuất kho FIFO.
- **Bảo mật & Ổn định Production:** Không hardcode secret (đọc toàn bộ từ `.env`); không dùng `unwrap()` / `expect()` trong luồng xử lý request production; khóa kín port `5432` của PostgreSQL trong mạng nội bộ Docker (`ecofarm_net`).
- **Kiểm tra trước khi commit:** `cargo check --workspace`, `cargo check -p ecofarm-frontend --target wasm32-unknown-unknown`, và `docker compose config`.
