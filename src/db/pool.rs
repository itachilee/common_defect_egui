use crate::config::AppConfig;
use crate::db::manager::OracleManager;
use once_cell::sync::Lazy;
use r2d2::Pool;

pub static DB_POOL: Lazy<Pool<OracleManager>> = Lazy::new(|| {
    let config = AppConfig::load();

    let manager = OracleManager::new(config.oracle);

    Pool::builder()
        .max_size(10) // 最大连接数
        .min_idle(Some(2)) // 最小空闲
        .build(manager)
        .expect("Failed to create pool")
});
