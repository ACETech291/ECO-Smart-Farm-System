use ecofarm_database::create_pool_lazy;
use sqlx::PgPool;

/// Khởi tạo `PgPool` (và nơi gắn `sqlx::migrate!("../ECOFarm-Database/migrations")` khi có migration).
pub async fn init_db_pool(database_url: Option<&str>) -> Option<PgPool> {
    let Some(url) = database_url else {
        tracing::warn!("DATABASE_URL chưa được cấu hình; chạy không có DB pool");
        return None;
    };

    match create_pool_lazy(url, 10) {
        Ok(pool) => {
            tracing::info!("PostgreSQL pool initialized (lazy)");
            Some(pool)
        }
        Err(err) => {
            tracing::error!("DATABASE_URL không hợp lệ: {err}");
            None
        }
    }
}
