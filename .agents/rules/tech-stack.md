# ECO-Smart-Farm-System — Agent Rules (Tech Stack & Coding Standards)

Bám sát 100% bản chốt công nghệ tại `doc/TECH_STACK.md`:

1. **Workspace 6 crates 100% Rust (edition `2024`, toolchain `stable` + `wasm32-unknown-unknown`):**
   - `ECOFarm-Shared`, `ECOFarm-Database`, `ECOFarm-Iot`, `ECOFarm-AiService`, `ECOFarm-Backend`, `ECOFarm-Frontend`.
   - Đồng bộ version dependency tập trung tại `[workspace.dependencies]` trong `Cargo.toml` root.
   - `ECOFarm-Shared` **bắt buộc** biên dịch được trên cả native và `wasm32-unknown-unknown`.

2. **Zero-Float Policy:**
   - Không dùng `f32`/`f64` cho tiền tệ, tồn kho FIFO, FCR, ADG.
   - Luôn dùng `rust_decimal::Decimal` với `RoundingStrategy::MidpointAwayFromZero` (`HALF_UP`).

3. **Security & Production Hygiene:**
   - Không đặt Ed25519 Private Key của `SmartFarm-VendorHost` vào repo này (chỉ nhúng Public Key để verify).
   - Không hardcode secret; mọi cấu hình nhạy cảm đọc từ `.env` (khai báo đầy đủ trong `.env.example`).
   - Không dùng `unwrap()` / `expect()` trong luồng xử lý HTTP/WebSocket request production.
   - Port `5432` của PostgreSQL khóa kín trong mạng nội bộ Docker `ecofarm_net`.

4. **Database & Build Standards:**
   - Hỗ trợ `SQLX_OFFLINE=true` (thư mục `.sqlx/`) để build Docker multi-stage bằng `cargo-chef` không cần kết nối DB.
   - Dùng `SELECT ... FOR UPDATE` cho mọi giao dịch trừ kho FIFO.
   - Frontend build bằng `trunk build --release` (Leptos CSR WASM + CSS thuần, không cài Node/npm trong container runtime) và được `ECOFarm-Backend` serve trực tiếp.
