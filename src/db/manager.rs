use crate::config::OracleConfig;
use oracle::{Connection, Error, conn};
use r2d2::ManageConnection;

pub struct OracleManager {
    config: OracleConfig,
}

impl OracleManager {
    pub fn new(config: OracleConfig) -> Self {
        Self { config }
    }
}

impl ManageConnection for OracleManager {
    type Connection = Connection;
    type Error = Error;

    fn connect(&self) -> Result<Self::Connection, Self::Error> {
        Connection::connect(&self.config.username, &self.config.password, &self.config.conn_str)
    }

    fn is_valid(&self, conn: &mut Self::Connection) -> Result<(), Self::Error> {
        conn.ping()
    }

    fn has_broken(&self, _conn: &mut Self::Connection) -> bool {
        false
    }
}
