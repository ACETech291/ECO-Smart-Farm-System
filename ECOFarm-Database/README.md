# ECOFarm-Database (`ecofarm-database`)

Crate quản lý kết nối PostgreSQL 16 (`sqlx`), SQL migrations và repositories/transaction helpers cho hệ thống ECO Smart Farm.

## Cấu trúc

- `src/`: Pool factory, healthcheck, repositories & transaction helpers (dùng `SELECT ... FOR UPDATE` cho FIFO).
- `migrations/`: Các file SQL migration PostgreSQL 16.
- `scripts/`: Script seed dữ liệu, backup/restore hoặc tiện ích DB.

> Hỗ trợ chuẩn `SQLX_OFFLINE=true` (thư mục `.sqlx/`) cho Docker multi-stage build không cần kết nối DB thật.
