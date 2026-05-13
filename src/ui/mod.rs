mod db_handler;
mod lot_ui;
pub mod main_ui;


use jiff::{Span, Timestamp, Zoned};




#[derive(Debug,Clone)]
struct LotQuery {
    lot_id: String,
    step_id: String,
    product_id: String,
    eqp_id: String,
    start_time: jiff::civil::Date,
    end_time: jiff::civil::Date,
}

impl Default for LotQuery {
    fn default() -> Self {
        let now = Timestamp::now()
            .to_zoned(jiff::tz::TimeZone::system())
            .date();
        let end = Zoned::now()
            .checked_add(Span::new().days(7))
            .unwrap()
            .date();
        Self {
            lot_id: "".to_string(),
            step_id: "".to_string(),
            product_id: "".to_string(),
            eqp_id: "".to_string(),
            start_time: now,
            end_time: end,
        }
    }
}

