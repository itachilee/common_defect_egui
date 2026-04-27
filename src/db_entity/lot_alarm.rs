use crate::db;
use oracle::Row;
use oracle::sql_type::ToSql;

// win_jpc_tsp.common_dft_lot_alarm
#[derive(Debug, Clone)]
pub struct LotAlarm {
    pub id: i64,
    pub lot_id: String,
    pub lot_seq: i64,
    pub product_id: String,
    pub eqp_id: String,

    pub threshold: i32,
    pub radius: f64,
    pub status: String,
    pub check_op_id: Option<String>,
    pub create_time: chrono::NaiveDateTime,
}

impl LotAlarm {
    pub fn from_row(row: &Row) -> oracle::Result<Self> {
        Ok(Self {
            id: row.get("ID")?,
            lot_id: row.get("LOT_ID")?,
            lot_seq: row.get("LOT_SEQ")?,
            product_id: row.get("PRODUCT_ID")?,
            eqp_id: row.get("EQP_ID")?,
            threshold: row.get("THRESHOLD")?,
            radius: row.get("RADIUS")?,
            status: row.get("STATUS")?,
            check_op_id: row.get("CHECK_OP_ID")?,
            create_time: row.get("CREATE_TIME")?,
        })
    }

    pub fn confirmed(&self) -> bool {
        self.status == "1"
    }

    pub fn check_op_id(&self) -> Option<String>{
        self.check_op_id.clone()
    }

    pub fn alarm_time(&self) -> String {
        self.create_time.format("%Y-%m-%d").to_string()
    }

    pub fn set_confirmed(&mut self, user_id: &str) {
        self.update_db_status(user_id)
    }

    fn update_db_status(&mut self, user_id: &str) {
        let pool = db::pool::DB_POOL.clone();
        let conn = pool.get().unwrap();
        let sql = String::from(
            "UPDATE
        WIN_JPC_TSP.COMMON_DFT_LOT_ALARM
        SET STATUS = '1', CHECK_OP_ID = :1
        WHERE id =:2",
        );
        println!("SQL: {}  {} {}", sql,user_id, self.id);

        conn.execute(&sql, &[&user_id, &self.id])
            .expect("更新报警状态 update_db_status 结果出错");

        conn.commit().unwrap();
        self.status = "1".to_string();
    }
}

// win_jpc_tsp.common_dft_lot_alarm_detail

#[derive(Debug, Clone)]
pub struct LotAlarmDetail {
    pub id: i64,
    pub lot_alarm_id: i64,
    pub aoi_coor_x: f64,
    pub aoi_coor_y: f64,
    pub panel_id: String,
    pub gls_id: String,
    pub slot_id: i32,
    pub count: i32,
    pub create_time: chrono::NaiveDateTime,
}

impl LotAlarmDetail {
    pub fn from_row(row: &Row) -> oracle::Result<Self> {
        Ok(Self {
            id: row.get("ID")?,
            lot_alarm_id: row.get("LOT_ALARM_ID")?,
            aoi_coor_x: row.get("AOI_COOR_X")?,
            aoi_coor_y: row.get("AOI_COOR_Y")?,
            panel_id: row.get("PANEL_ID")?,
            gls_id: row.get("GLS_ID")?,
            slot_id: row.get("SLOT_ID")?,
            count: row.get("COUNT")?,
            create_time: row.get("CREATE_TIME")?,
        })
    }
}

// WIN_RCP_TSP.TSP_USER_INFO_TBL
