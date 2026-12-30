# ECO Smart Farm System

Hệ thống quản lý trang trại thông minh **On-Premise Docker** xây dựng **100% bằng Rust** theo kiến trúc Cargo Workspace (6 crates). Xem bản chốt công nghệ đầy đủ tại [doc/TECH_STACK.md](doc/TECH_STACK.md).

## Cấu trúc Workspace (6 Crates)

```text
ECO-Smart-Farm-System/
├── Cargo.toml                  # Cargo workspace root (đồng bộ version dependencies)
├── rust-toolchain.toml         # Rust stable + wasm32-unknown-unknown + rustfmt/clippy
├── Dockerfile                  # Multi-stage (cargo-chef + trunk + postgresql-client)
├── docker-compose.yml          # Khối A: On-Premise Docker stack (ecofarm_net)
├── .env.example                # Mẫu biến môi trường (không hardcode secret)
├── ECOFarm-Shared/             # DTO, MSG01–MSG60, Decimal HALF_UP, License/Heartbeat contract
├── ECOFarm-Database/           # SQLx PostgreSQL 16 pool, migrations/, scripts/, repositories
├── ECOFarm-Iot/                # rumqttc worker, firmware/, mosquitto/
├── ECOFarm-AiService/          # Axum internal service (OCR/LLM/Voice STT: BYOK & Proxy)
├── ECOFarm-Backend/            # Axum core (REST + /ws + serve Leptos WASM + Auth/RBAC/License/Backup)
└── ECOFarm-Frontend/           # Leptos CSR WASM + Trunk (CSS thuần)
```

## Chạy & Kiểm tra nhanh

### 1. Chạy toàn bộ On-Premise Stack bằng Docker (Khuyến nghị)

```bash
# Tạo file môi trường từ mẫu
cp .env.example .env

# Chạy chế độ LAN offline (Backend + Leptos WASM + Postgres 16 + Mosquitto + AI Service)
docker compose up --build -d

# Truy cập UI: http://localhost:8080
# Healthcheck: http://localhost:8080/api/health

# (Tùy chọn) Bật Cloudflare Tunnel để truy cập từ xa qua HTTPS
docker compose --profile tunnel up -d
```

### 2. Kiểm tra cục bộ bằng Cargo

```bash
# Kiểm tra toàn bộ workspace
cargo check --workspace

# Kiểm tra target WASM cho Frontend & Shared
cargo check -p ecofarm-shared -p ecofarm-frontend --target wasm32-unknown-unknown

# Kiểm tra hợp lệ Docker Compose
docker compose config
```
