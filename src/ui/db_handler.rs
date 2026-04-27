use crate::db;
use crate::db_entity::lot_alarm::LotAlarm;
use crate::ui::LotQuery;

pub fn query_lot_from_db(query: &LotQuery) -> oracle::Result<Vec<LotAlarm>> {
    let pool = db::pool::DB_POOL.clone();
    let conn = pool.get().unwrap();
    let mut sql = String::from(
        "SELECT *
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
    let start_str = query
        .start_time
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();

    sql.push_str(&format!(
        " AND CREATE_TIME >= TO_DATE(:{}, 'YYYY-MM-DD HH24:MI:SS')",
        params.len() + 1
    ));

    params.push(&start_str);

    // 👉 结束时间
    let end_str = query
        .end_time
        .and_hms_opt(23, 59, 59)
        .unwrap()
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();

    sql.push_str(&format!(
        " AND CREATE_TIME <= TO_DATE(:{}, 'YYYY-MM-DD HH24:MI:SS')",
        params.len() + 1
    ));

    params.push(&end_str);

    // 👉 排序 + 限制
    sql.push_str(" ORDER BY CREATE_TIME DESC ");

    println!("SQL: {}", sql);

    let rows = conn.query(&sql, &params).expect("ccccccccccccc");
    println!("aaa: {}", sql);
    let mut result = Vec::new();

    for row_result in rows {
        match row_result {
            Ok(row) => match LotAlarm::from_row(&row) {
                Ok(item) => result.push(item),
                Err(_) => continue,
            },
            Err(_) => continue,
        }
    }

    Ok(result)

}


pub fn verify_user(user_id: &str, password: &str) -> bool {
    let pool = db::pool::DB_POOL.clone();
    let conn = pool.get().unwrap();
    let sql = "SELECT USER_PWD FROM WIN_RCP_TSP.TSP_USER_INFO_TBL WHERE USER_ID = :1";

    if let Ok(row) = conn.query_row(sql, &[&user_id]) {
        let user_pwd: String = row.get(0).unwrap();

        return password == user_pwd;
    }

    false
}