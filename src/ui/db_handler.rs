use crate::db;
use crate::db_entity::lot_alarm::{LotAlarm, LotAlarmDetail};
use crate::ui::LotQuery;
use chrono::{Duration, Local, NaiveDateTime};
use fake::{Fake, Faker};
use rand::RngExt;
pub trait DbHandler {
    fn query_lot_from_db(&self, page: &Page, query: &LotQuery) -> Vec<LotAlarm>;
    fn query_lot_total(&self, query: &LotQuery) -> usize;

    fn verify_user(&self, user_id: &str, password: &str) -> bool;

    fn query_defects_total(&self, selected_lot: Option<i64>) -> usize;

    fn query_defects_from_db(
        &self,
        defect_page: &Page,
        selected_lot: Option<i64>,
    ) -> Vec<LotAlarmDetail>;

    fn set_confirmed(&mut self, user_id: &str, id: i64) -> bool;
}

#[derive(Debug, Default)]
pub struct DbStruct {
    query: LotQuery,
}
impl DbHandler for DbStruct {
    fn query_lot_from_db(&self, alarm_page: &Page, query: &LotQuery) -> Vec<LotAlarm> {
        let mut result = Vec::new();

        let pool = db::pool::DB_POOL.clone();
        let conn = pool.get().unwrap();
        // let mut sql = String::from(
        //     "SELECT *
        //  FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM WHERE 1=1",
        // );

        let mut sql = String::from(
            "
        SELECT t.*, ROW_NUMBER() OVER (ORDER BY CREATE_TIME DESC) rn
    FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM t
    where 1=1 ",
        );

        if !query.lot_id.trim().is_empty() {
            sql.push_str(&format!(" AND lot_id like '%{}%'", &query.lot_id));
        }

        // 👉 PRODUCT_ID
        if !query.product_id.trim().is_empty() {
            sql.push_str(&format!(" AND PRODUCT_ID like '%{}%'", &query.product_id));
        }

        // 👉 EQP_ID
        if !query.eqp_id.trim().is_empty() {
            sql.push_str(&format!(" AND EQP_ID like '%{}%'", &query.eqp_id));
        }

        if !query.step_id.trim().is_empty() {
            sql.push_str(&format!(" AND STEP_ID like '%{}%'", &query.step_id));
        }

        let start = query.start_time.at(0, 0, 0, 0);

        let start_str = start.strftime("%Y-%m-%d %H:%M:%S").to_string();

        sql.push_str(&format!(
            " AND CREATE_TIME >= TO_DATE('{}', 'YYYY-MM-DD HH24:MI:SS')",
            &start_str
        ));

        let end = query.end_time.at(23, 59, 59, 0);
        let end_str = end.strftime("%Y-%m-%d %H:%M:%S").to_string();

        sql.push_str(&format!(
            " AND CREATE_TIME <= TO_DATE('{}', 'YYYY-MM-DD HH24:MI:SS')",
            &end_str
        ));




        let real_sql = format!(
            "SELECT * FROM (
                {}
                )
                WHERE rn BETWEEN :1 AND :2",
            sql
        );
        // println!("real_sql: {}", real_sql);
        let page = alarm_page.page;
        let page_size = alarm_page.page_size;
        let start = page.saturating_sub(1) * page_size + 1;
        let end = page * page_size;

        let rows = conn
            .query(&real_sql, &[&start, &end])
            .expect("获取 query_lot_from_db 结果出错");

        for row_result in rows {
            match row_result {
                Ok(row) => match LotAlarm::from_row(&row) {
                    Ok(item) => result.push(item),
                    Err(_) => continue,
                },
                Err(_) => continue,
            }
        }

        result
    }

    fn query_lot_total(&self, query: &LotQuery) -> usize {
        let pool = db::pool::DB_POOL.clone();
        let conn = pool.get().unwrap();
        let mut sql = String::from(
            "SELECT count(*)
         FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM WHERE 1=1",
        );

        let mut params: Vec<&dyn oracle::sql_type::ToSql> = Vec::new();

        if !query.lot_id.trim().is_empty() {
            sql.push_str(&format!(" AND lot_id = :{}", params.len() + 1));
            params.push(&query.lot_id);
        }

        // 👉 PRODUCT_ID
        if !query.product_id.trim().is_empty() {
            sql.push_str(&format!(" AND PRODUCT_ID = :{}", params.len() + 1));
            params.push(&query.product_id);
        }

        // 👉 EQP_ID
        if !query.eqp_id.trim().is_empty() {
            sql.push_str(&format!(" AND EQP_ID = :{}", params.len() + 1));
            params.push(&query.eqp_id);
        }

        if !query.step_id.trim().is_empty() {
            sql.push_str(&format!(" AND STEP_ID = :{}", params.len() + 1));
            params.push(&query.step_id);
        }
        // 👉 开始时间
        // let start_str = query
        //     .start_time
        //     .and_hms_opt(0, 0, 0)
        //     .unwrap()
        //     .format("%Y-%m-%d %H:%M:%S")
        //     .to_string();
        let start = query.start_time.at(0, 0, 0, 0);

        let start_str = start.strftime("%Y-%m-%d %H:%M:%S").to_string();

        sql.push_str(&format!(
            " AND CREATE_TIME >= TO_DATE(:{}, 'YYYY-MM-DD HH24:MI:SS')",
            params.len() + 1
        ));

        params.push(&start_str);

        // 👉 结束时间
        // let end_str = query
        //     .end_time
        //     .and_hms_opt(23, 59, 59)
        //     .unwrap()
        //     .format("%Y-%m-%d %H:%M:%S")
        //     .to_string();

        let end = query.end_time.at(23, 59, 59, 0);
        let end_str = end.strftime("%Y-%m-%d %H:%M:%S").to_string();

        sql.push_str(&format!(
            " AND CREATE_TIME <= TO_DATE(:{}, 'YYYY-MM-DD HH24:MI:SS')",
            params.len() + 1
        ));

        params.push(&end_str);

        let rows = conn.query_row(&sql, &params).expect("ccccccccccccc");

        let result = 0;


        if let Ok(row) = conn.query_row(&sql, &params) {
            let result: usize = row.get(0).unwrap();
            return result;
        }

        result
    }

    fn verify_user(&self, user_id: &str, password: &str) -> bool {
        let pool = db::pool::DB_POOL.clone();
        let conn = pool.get().unwrap();
        let sql = "SELECT USER_PWD FROM WIN_RCP_TSP.TSP_USER_INFO_TBL WHERE USER_ID = :1";

        if let Ok(row) = conn.query_row(sql, &[&user_id]) {
            let user_pwd: String = row.get(0).unwrap();

            return password == user_pwd;
        }

        false
    }

    fn query_defects_total(&self, selected_lot: Option<i64>) -> usize {
        let mut total = 0;

        if let Some(lot_alarm_id) = selected_lot {
            let pool = db::pool::DB_POOL.clone();
            let conn = pool.get().unwrap();
            let count: i64 = conn.query_row_as(
                "SELECT COUNT(*) FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM_DETAIL WHERE lot_alarm_id =:lot_alarm_id",
                &[&lot_alarm_id],
            ).unwrap();

            total = count as usize;
        } else {
            total = 0;
        }
        total
    }

    fn query_defects_from_db(
        &self,
        defect_page: &Page,
        selected_lot: Option<i64>,
    ) -> Vec<LotAlarmDetail> {
        let mut result = Vec::new();

        let defect_page = defect_page.clone();
        if let Some(lot_alarm_id) = selected_lot {
            let page = defect_page.page;
            let page_size = defect_page.page_size;
            let start = page.saturating_sub(1) * page_size + 1;
            let end = page * page_size;
            let pool = db::pool::DB_POOL.clone();
            let conn = pool.get().unwrap();
            let sql = String::from(
                "SELECT * FROM (
    SELECT t.*, ROW_NUMBER() OVER (ORDER BY CREATE_TIME DESC) rn
    FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM_DETAIL  t
    WHERE lot_alarm_id =:1
    )
    WHERE rn BETWEEN :2 AND :3",
            );
            let rows = conn
                .query(&sql, &[&lot_alarm_id, &start, &end])
                .expect("获取 query_defects_from_db 结果出错");

            println!("SQL: {}  {} {} {}", sql, lot_alarm_id, start, end);
            for row_result in rows {
                match row_result {
                    Ok(row) => match LotAlarmDetail::from_row(&row) {
                        Ok(item) => result.push(item),
                        Err(_) => continue,
                    },
                    Err(_) => continue,
                }
            }
        }

        result
    }

    fn set_confirmed(&mut self, user_id: &str, id: i64) -> bool {
        let pool = db::pool::DB_POOL.clone();
        let conn = pool.get().unwrap();
        let sql = String::from(
            "UPDATE
        WIN_JPC_TSP.COMMON_DFT_LOT_ALARM
        SET STATUS = '1', CHECK_OP_ID = :1
        WHERE id =:2",
        );
        println!("SQL: {}  {} {}", sql, user_id, id);

        let rows = conn
            .execute(&sql, &[&user_id, &id])
            .expect("更新报警状态 update_db_status 结果出错");

        conn.commit().unwrap();
        rows.row_count()
            .expect("获取更新报警状态 update_db_status 受影响的行数时出错")
            > 0
    }
}

pub(crate) trait page {
    fn total(&self) -> usize;
    fn set_total(&mut self, total: usize);
    fn page_size(&self) -> usize;
    fn page(&self) -> usize;
    fn reset(&mut self);
    fn next_page(&mut self);
    fn previous_page(&mut self);
    fn to_first(&mut self);
    fn to_last(&mut self);
}

#[derive(Clone)]
pub struct Page {
    // 当前页
    page: usize,
    // 页码
    page_size: usize,

    // 总页数
    total: usize,
}
impl Default for Page {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 10,
            total: 0,
        }
    }
}

impl page for Page {
    fn total(&self) -> usize {
        self.total
    }

    fn set_total(&mut self, total: usize) {
        self.total = total
    }

    fn page_size(&self) -> usize {
        self.page_size
    }

    fn page(&self) -> usize {
        self.page
    }

    fn reset(&mut self) {
        *self = Self::default()
    }

    fn next_page(&mut self) {
        if self.page >= self.total {
            self.page = self.total;
            return;
        }
        self.page = self.page.saturating_add(1);
    }

    fn previous_page(&mut self) {
        if self.page <= 0 {
            self.page = 0;
            return;
        }
        self.page = self.page.saturating_sub(1);
    }

    fn to_first(&mut self) {
        self.page = 1;
    }

    fn to_last(&mut self) {
        if self.page_size <= 0 {
            self.page_size = 10;
        }
        self.page = (self.total + self.page_size.saturating_sub(1)) / self.page_size;
    }
}

fn random_time_within_week() -> NaiveDateTime {
    let now = Local::now().naive_local();

    let mut rng = rand::rng();

    // 随机生成 0~7天
    let days = rng.random_range(0..7);

    // 随机生成一天中的秒数
    let seconds = rng.random_range(0..86400);

    now - Duration::days(days) - Duration::seconds(seconds)
}
#[derive(Debug, Default)]
pub struct FakeDb {}

impl DbHandler for FakeDb {
    fn query_lot_from_db(&self, _alarm_page: &Page, _query: &LotQuery) -> Vec<LotAlarm> {
        let mut rng = rand::rng();
        let alarms: Vec<LotAlarm> = (0..10)
            .map(|_| LotAlarm {
                id: Faker.fake(),
                lot_id: format!("LOT-{}", Faker.fake::<u32>()),
                lot_seq: Faker.fake(),
                product_id: format!("P-{}", Faker.fake::<u32>()),
                step_id: "".to_string(),
                eqp_id: format!("EQP-{}", Faker.fake::<u16>()),

                threshold: rng.random_range(1..20),
                radius: rng.random_range(1.0..10.0),

                status: "0".to_string(),

                check_op_id: Some(format!("OP{}", Faker.fake::<u16>())),

                create_time: random_time_within_week(),
            })
            .collect();
        alarms
    }

    fn query_lot_total(&self, query: &LotQuery) -> usize {
        Faker.fake::<usize>()
    }

    fn verify_user(&self, _user_id: &str, _password: &str) -> bool {
        Faker.fake::<bool>()
    }

    fn query_defects_total(&self, _selected_lot: Option<i64>) -> usize {
        Faker.fake::<usize>()
    }

    fn query_defects_from_db(
        &self,
        _defect_page: &Page,
        _selected_lot: Option<i64>,
    ) -> Vec<LotAlarmDetail> {
        let _rng = rand::rng();
        let alarms: Vec<LotAlarmDetail> = (0..10)
            .map(|_| LotAlarmDetail {
                id: Faker.fake(),

                lot_alarm_id: Faker.fake(),
                aoi_coor_x: Faker.fake(),
                aoi_coor_y: Faker.fake(),
                panel_id: format!("panel_id-{}", Faker.fake::<u32>()),
                gls_id: format!("gls_id-{}", Faker.fake::<u32>()),
                slot_id: Faker.fake(),
                count: Faker.fake(),
                create_time: random_time_within_week(),
            })
            .collect();
        alarms
    }

    fn set_confirmed(&mut self, _user_id: &str, _id: i64) -> bool {
        Faker.fake::<bool>()
    }
}
