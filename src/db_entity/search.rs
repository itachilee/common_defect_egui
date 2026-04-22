// pub fn get_recipe_detail(
//     step_id: &str,
//     product_id: &str,
//     eqp_id: &str,
// ) -> Result<Option<LotAlarmRecipeDto>, Box<dyn std::error::Error>> {
//     let sql = "SELECT r.id, r.step_id, r.eqp_id, r.threshold, r.radius, r.create_time,d.PRODUCT_ID
// FROM WIN_RCP_TSP. TSP_COMMON_DFT_RECIPE r
// JOIN WIN_RCP_TSP. TSP_COMMON_DFT_DETAIL d
//   ON r.ID = d.RECIPE_ID
// WHERE r.STEP_ID = :step_id
//   AND (
//         d.PRODUCT_ID = :product_id
//         OR d.PRODUCT_ID = 'ALL'
//       )
//   AND (
//         r.EQP_ID = 'ALL'
//         OR INSTR(',' || r.EQP_ID || ',', ',' || :eqp_id || ',') > 0
//       )";
//     let pool = db::pool::DB_POOL.clone();
//     let conn = pool.get()?;
//
//     let mut rows = conn
//         .query(sql, &[&step_id, &product_id, &eqp_id])
//         .expect("获取 get_recipe_detail 结果出错");
//
//     if let Some(row_result) = rows.next() {
//         let row = row_result?;
//         let dto = LotAlarmRecipeDto {
//             id: row.get(0).expect("id err"),
//             step_id: row.get(1).expect("step_id err"),
//             eqp_id: row.get(2).expect("eqp_id err"),
//             threshold: row.get(3).expect("threshold err"),
//             radius: row.get(4).expect("radius err"),
//             create_time: row.get(5).expect("create_time err"),
//             product_id: row.get(6).expect("product_id err"),
//         };
//         info!(
//             "匹配到规则 raduis: {} threshold: {}",
//             dto.radius, dto.threshold
//         );
//         return Ok(Some(dto));
//     } else {
//         info!("未查询到数据");
//     }
//
//     return Ok(None);
// }
