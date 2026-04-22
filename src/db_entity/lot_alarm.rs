use oracle::Row;

// win_jpc_tsp.common_dft_lot_alarm
#[derive(Debug,Clone)]
pub struct LotAlarm {
    pub id: i64,
    pub lot_id: String,
    pub lot_seq: i32,
    pub product_id: String,
    pub eqp_id: String,

    pub threshold: i32,
    pub radius: f64,
    pub status: String,
    pub check_op_id: Option<i32>,
    pub create_time: chrono::NaiveDateTime,
}


// win_jpc_tsp.common_dft_lot_alarm_detail
pub struct LotAlarmDetail {
    pub id: i64,
    pub lot_alarm_id: i64,
    pub aoi_coor_x: f64,
    pub aoi_coor_y: f64,
    pub panel_id: String,
    pub gls_id: String,
    pub slot_id: i32,
    pub create_time: chrono::NaiveDateTime,
}


impl LotAlarm {
    pub fn from_row( row: &Row) -> oracle::Result<Self> {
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
    
    pub fn alarm_time(&self) -> String {
        self.create_time.format("%Y-%m-%d").to_string()
    }
    
    pub fn set_confirmed(&self) -> bool {
        self.status == "1"
    }
}