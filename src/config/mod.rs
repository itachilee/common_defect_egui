use config::{Config as ConfigLoader, Environment, File};
use serde::Deserialize;

const USERMAME: &str = "WIN_ADMIN";
const PASSWORD: &str = "DNLSVH";
const CONN_STR: &str = "10.95.172.75:1521/TMSRAC";
#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub oracle: OracleConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct OracleConfig {
    pub username: String,
    pub password: String,
    pub conn_str: String,
}

impl Default for OracleConfig {
    // 默认数据库配置（配置文件不存在时使用）
    fn default() -> Self {
        Self {
            username: USERMAME.to_string(),
            password: PASSWORD.to_string(),
            conn_str: CONN_STR.to_string(),
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            oracle: OracleConfig::default(),
        }
    }
}

impl AppConfig {
    pub fn load() -> Self {
        let mut builder = ConfigLoader::builder();

        builder = builder.add_source(File::with_name("config").required(false));

        let cfg = builder.build();

        match cfg {
            Ok(cfg) => cfg.try_deserialize::<AppConfig>().unwrap_or_default(),
            Err(_) => AppConfig::default(),
        }
    }
}
