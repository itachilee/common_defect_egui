mod db_handler;
mod lot_ui;
pub mod main_ui;

// use crate::audio::{AudioPlayer, check_and_play_sound, create_player};
// use crate::db;
// use crate::db_entity::lot_alarm::{LotAlarm, LotAlarmDetail};
// use crate::ui::db_handler::{query_lot_from_db, verify_user};
use chrono::{Duration, NaiveDate, Utc};
use jiff::{Span, Timestamp, Zoned};
// use eframe::egui::Ui;
// use eframe::{Frame, egui};
// use egui_inbox::UiInbox;
// use std::sync::Arc;
// use std::time::{Duration as StdDuration, Instant};
//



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


//
// #[derive(Clone)]
// struct Page {
//     // 当前页
//     page: usize,
//     // 页码
//     page_size: usize,
//
//     // 总页数
//     total: usize,
// }
// impl Default for Page {
//     fn default() -> Self {
//         Self {
//             page: 1,
//             page_size: 10,
//             total: 0,
//         }
//     }
// }
// impl Page {
//     pub fn reset(&mut self) {
//         self.page = 0;
//         self.page_size = 0;
//         self.total = 0;
//     }
//     pub fn next_page(&mut self) {
//         if self.page >= self.total {
//             self.page = self.total;
//             return;
//         }
//         self.page = self.page + 1;
//     }
//     pub fn last_page(&mut self) {
//         if self.page <= 0 {
//             self.page = 0;
//             return;
//         }
//         self.page = self.page - 1;
//     }
// }
// #[derive(Clone, Default)]
// struct ConfirmDialog {
//     show: bool,
//     // alarm_id: i64,
//     user_id: String,
//     password: String,
//     error_msg: String,
// }
//
// #[derive(Clone)]
// struct RefreshStatus {
//     // last_alarm_state: bool,
//     is_searching_lot: bool,
//     last_refresh: Instant,
//     refresh_interval: StdDuration,
// }
// impl Default for RefreshStatus {
//     fn default() -> Self {
//         Self {
//             // last_alarm_state: false,
//             is_searching_lot: false,
//             last_refresh: Instant::now(),
//             refresh_interval: StdDuration::from_secs(30), // 10秒刷新一次
//         }
//     }
// }
//
// struct MyApp {
//     query: LotQuery,
//     alarms: Vec<LotAlarm>,
//     selected_lot: Option<i64>,
//     confirm_dialog: ConfirmDialog,
//     show_detail: bool,
//     defects: Option<Vec<LotAlarmDetail>>,
//     defect_page: Page,
//     player: AudioPlayer,
//     refresh_status: RefreshStatus,
//     ui_inbox: UiInbox<String>,
// }
//
// impl Default for MyApp {
//     fn default() -> Self {
//         Self {
//             query: LotQuery::default(),
//             alarms: vec![],
//             selected_lot: None,
//             confirm_dialog: ConfirmDialog::default(),
//             // user: "".into(),
//             // password: "".into(),
//             show_detail: false,
//             defects: None,
//             // defect_action: None,
//             defect_page: Page::default(),
//             player: create_player(),
//             refresh_status: RefreshStatus::default(),
//             ui_inbox: UiInbox::default(), // last_alarm_state: false,
//                                           // is_searching_lot: false,
//                                           // last_refresh: Instant::now(),
//                                           // refresh_interval: StdDuration::from_secs(30), // 10秒刷新一次
//         }
//     }
// }
// impl MyApp {
//     pub fn query_defects(&mut self) {
//         self.defects = self.query_defects_from_db();
//     }
//
//     pub fn query_defects_from_db(&self) -> Option<Vec<LotAlarmDetail>> {
//         let defect_page = self.defect_page.clone();
//         if let Some(lot_alarm_id) = self.selected_lot {
//             let page = defect_page.page;
//             let page_size = defect_page.page_size;
//             let start = page.saturating_sub(1) * page_size + 1;
//             let end = page * page_size;
//             let pool = db::pool::DB_POOL.clone();
//             let conn = pool.get().unwrap();
//             let sql = String::from(
//                 "SELECT * FROM (
//     SELECT t.*, ROW_NUMBER() OVER (ORDER BY CREATE_TIME DESC) rn
//     FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM_DETAIL  t
//     WHERE lot_alarm_id =:1
//     )
//     WHERE rn BETWEEN :2 AND :3",
//             );
//             let rows = conn
//                 .query(&sql, &[&lot_alarm_id, &start, &end])
//                 .expect("获取 query_defects_from_db 结果出错");
//
//             let mut result = Vec::new();
//             println!("SQL: {}  {} {} {}", sql, lot_alarm_id, start, end);
//             for row_result in rows {
//                 match row_result {
//                     Ok(row) => match LotAlarmDetail::from_row(&row) {
//                         Ok(item) => result.push(item),
//                         Err(_) => continue,
//                     },
//                     Err(_) => continue,
//                 }
//             }
//             return Some(result);
//         }
//
//         None
//     }
//
//     pub fn query_defects_total(&mut self) {
//         if let Some(lot_alarm_id) = self.selected_lot {
//             let pool = db::pool::DB_POOL.clone();
//             let conn = pool.get().unwrap();
//             let count: i64 = conn.query_row_as(
//                 "SELECT COUNT(*) FROM WIN_JPC_TSP.COMMON_DFT_LOT_ALARM_DETAIL WHERE lot_alarm_id =:lot_alarm_id",
//                 &[&lot_alarm_id],
//             ).unwrap();
//
//             self.defect_page.total = count as usize;
//         } else {
//             self.defect_page.total = 0;
//         }
//     }
//
//     fn draw_detail(&mut self, ctx: &egui::Context) {
//         let mut show_detail = self.show_detail;
//         if show_detail {
//             egui::Window::new("Defect 详情")
//                 .open(&mut show_detail)
//                 .show(ctx, |ui| {
//                     if let Some(lot) = &self.selected_lot {
//                         ui.heading(format!("LOT: {}", lot));
//                     }
//
//                     ui.separator();
//
//                     if let Some(_defects) = &mut self.defects {
//                         let action = show_defect_table(&self, ui);
//
//                         if let Some(act) = action {
//                             match act {
//                                 DefectAction::Prev => {
//                                     if self.defect_page.page > 1 {
//                                         self.defect_page.page -= 1;
//                                     }
//                                 }
//                                 DefectAction::Next => {
//                                     self.defect_page.page += 1;
//                                 }
//                                 DefectAction::ToFirst => {
//                                     self.defect_page.page = 1;
//                                 }
//                                 DefectAction::ToEnd => {
//                                     if self.defect_page.page_size <= 0 {
//                                         self.defect_page.page_size = 10;
//                                     }
//                                     self.defect_page.page = (self.defect_page.total
//                                         + self.defect_page.page_size.saturating_sub(1))
//                                         / self.defect_page.page_size;
//                                 }
//                             }
//
//                             self.query_defects();
//                         }
//                         ui.separator();
//                     }
//                 });
//
//             self.show_detail = show_detail;
//         }
//     }
// }
// fn draw_query_panel(ui: &mut egui::Ui, query: &mut LotQuery) -> bool {
//     let mut do_query = false;
//
//     ui.group(|ui| {
//         ui.label("查询条件");
//
//         egui::Grid::new("query_grid").show(ui, |ui| {
//             ui.label("Lot ID");
//             // ui.text_edit_singleline(&mut query.lot_id);
//             ui.add_sized([200.0, 28.0], egui::TextEdit::singleline(&mut query.lot_id));
//
//             ui.label("Step ID");
//             ui.add_sized(
//                 [200.0, 28.0],
//                 egui::TextEdit::singleline(&mut query.step_id),
//             );
//             ui.end_row();
//
//             ui.label("Product ID");
//             ui.text_edit_singleline(&mut query.product_id);
//
//             ui.label("Eqp ID");
//             ui.text_edit_singleline(&mut query.eqp_id);
//
//             ui.end_row();
//
//             ui.label("开始时间");
//             // ui.text_edit_singleline(&mut query.start_time);
//
//             ui.push_id("start_date", |ui| {
//                 // ui.add(egui_extras::DatePickerButton::new(&mut query.start_time));
//             });
//
//             ui.label("结束时间");
//
//             ui.push_id("end_time", |ui| {
//                 // ui.add(egui_extras::DatePickerButton::new(&mut query.end_time));
//             });
//
//             ui.end_row();
//         });
//
//         ui.horizontal(|ui| {
//             if ui.button("查询").clicked() {
//                 do_query = true;
//             }
//
//             if ui.button("重置").clicked() {
//                 *query = LotQuery::default();
//                 do_query = true;
//             }
//         });
//     });
//
//     do_query
// }
//
// fn draw_table(app: &mut MyApp, ui: &mut egui::Ui, alarms: &Vec<LotAlarm>, ctx: &egui::Context) {
//     let t = ctx.input(|i| i.time);
//     let blink = (t % 1.0) < 0.5;
//
//     egui::Frame::none()
//         .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
//         .show(ui, |ui| {
//             let width = ui.available_width();
//             egui::ScrollArea::vertical().show(ui, |ui| {
//                 egui::Grid::new("alarm_table")
//                     .min_col_width(width / 6.0)
//                     .spacing([10.0, 8.0])
//                     .show(ui, |ui| {
//                         ui.heading("Lot ID");
//                         ui.heading("时间");
//                         ui.heading("状态");
//                         ui.heading("CheckOpId");
//                         ui.end_row();
//
//                         for alarm in alarms {
//                             let color = if !alarm.confirmed() && blink {
//                                 egui::Color32::RED
//                             } else {
//                                 egui::Color32::BLACK
//                             };
//
//                             ui.colored_label(color, &alarm.lot_id);
//                             ui.label(&alarm.alarm_time());
//
//                             ui.label(if alarm.confirmed() {
//                                 "已确认"
//                             } else {
//                                 "未确认"
//                             });
//                             ui.label(if alarm.check_op_id().is_some() {
//                                 alarm.check_op_id().unwrap()
//                             } else {
//                                 "None".to_string()
//                             });
//                             if ui.button("详情").clicked() {
//                                 println!("查看 {}", alarm.id);
//                                 app.show_detail = true;
//                                 app.selected_lot = Some(alarm.id.clone());
//                                 // 👉 查询数据库
//                                 app.query_defects_total();
//                                 app.query_defects();
//                             }
//
//                             if ui.button("确认").clicked() {
//                                 app.selected_lot = Some(alarm.id.clone());
//                                 app.confirm_dialog.show = true;
//                             }
//
//                             ui.end_row();
//                         }
//                     });
//             });
//         });
// }
//
// impl eframe::App for MyApp {
//     // fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
//     //     todo!()
//     // }
//
//     // fn ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
//
//     fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
//         if self.refresh_status.last_refresh.elapsed() > self.refresh_status.refresh_interval {
//             self.refresh_status.is_searching_lot = true;
//             println!("refreshing alarms");
//
//             if let Ok(alarms) = query_lot_from_db(&self.query) {
//                 self.alarms = alarms;
//                 println!("refreshing alarms OK");
//             } else {
//                 println!("Failed to fetch alarms");
//             }
//             self.refresh_status.last_refresh = Instant::now();
//         }
//
//         egui::CentralPanel::default().show_inside(ui,|ui| {
//             if let Some(last) = self.ui_inbox.read(ui).last() {
//                 // state = last;
//             }
//             ui.heading("AOI 报警系统");
//
//             let do_query = draw_query_panel(ui, &mut self.query);
//
//             ui.separator();
//
//             if do_query {
//                 println!("do_query alarms query OK");
//                 self.alarms = query_lot_from_db(&self.query).unwrap();
//                 println!("do_query alarms query end");
//             }
//
//             let alarms = self.alarms.clone();
//
//             draw_table(self, ui, &alarms, ctx);
//         });
//
//         let mut confirm_action = None;
//         // 弹窗
//         if self.confirm_dialog.show {
//             egui::Window::new("确认报警").show(ctx, |ui| {
//                 ui.label("工号");
//                 ui.push_id("user_id", |ui| {
//                     ui.text_edit_singleline(&mut self.confirm_dialog.user_id);
//                 });
//
//                 ui.label("密码");
//                 ui.push_id("password", |ui| {
//                     // ui.text_edit_singleline(&mut self.confirm_dialog.password);
//                     ui.add(
//                         egui::TextEdit::singleline(&mut self.confirm_dialog.password)
//                             .password(true),
//                     );
//                 });
//
//                 // ui.text_edit_singleline(&mut self.confirm_dialog.password);
//
//                 if !self.confirm_dialog.error_msg.is_empty() {
//                     ui.colored_label(egui::Color32::RED, &self.confirm_dialog.error_msg);
//                 }
//                 if ui.button("确认").clicked() {
//                     confirm_action = Some(ConfirmAction::Confirm);
//                 }
//
//                 if ui.button("取消").clicked() {
//                     // self.confirm_dialog.show = false;
//                     confirm_action = Some(ConfirmAction::Cancel);
//                 }
//             });
//         }
//
//         if let Some(confirm_action) = confirm_action {
//             match confirm_action {
//                 ConfirmAction::Confirm => {
//                     if let Some(lot) = &self.selected_lot {
//                         for a in &mut self.alarms {
//                             if &a.id == lot {
//                                 let user_id = self.confirm_dialog.user_id.clone();
//                                 let password = self.confirm_dialog.password.clone();
//                                 if verify_user(&user_id, &password) {
//                                     // todo update db status
//                                     a.set_confirmed(&self.confirm_dialog.user_id);
//                                     self.confirm_dialog.show = false;
//                                 } else {
//                                     self.confirm_dialog.error_msg =
//                                         "user_id或密码不正确".to_string();
//                                 }
//                             }
//                         }
//                     }
//                 }
//                 ConfirmAction::Cancel => {
//                     self.confirm_dialog.show = false;
//                 }
//             }
//         }
//         // 详情
//         self.draw_detail(ctx);
//
//         check_and_play_sound(&self.alarms, &self.player);
//         // 刷新（实现“闪烁”效果）
//         ctx.request_repaint();
//     }
// }
//
// enum ConfirmAction {
//     Confirm,
//     Cancel,
// }
// enum DefectAction {
//     Prev,
//     Next,
//     ToFirst,
//     ToEnd,
// }
//
// fn show_defect_table(app: &MyApp, ui: &mut egui::Ui) -> Option<DefectAction> {
//     let mut action = None;
//     let row_height = 28.0;
//
//     let defects = app.defects.clone();
//
//     if let Some(defects) = defects {
//         let total_rows = defects.len();
//
//         egui::ScrollArea::vertical()
//             .auto_shrink([false; 2])
//             .show_rows(ui, row_height, total_rows, |ui, row_range| {
//                 egui::Grid::new("defect_table").show(ui, |ui| {
//                     ui.label("GLS_ID");
//                     ui.label("PANEL_ID");
//                     ui.label("SLOT_ID");
//                     ui.label("AOI_COOR_X");
//                     ui.label("AOI_COOR_Y");
//                     ui.label("Count");
//                     ui.label("CREATE_TIME");
//                     ui.end_row();
//
//                     for d in defects {
//                         ui.label(d.gls_id.to_string());
//                         ui.label(&d.panel_id);
//                         ui.label(&d.slot_id.to_string());
//                         ui.label(format!("{:.1}", d.aoi_coor_x));
//                         ui.label(format!("{:.1}", d.aoi_coor_y));
//                         ui.label(d.count.to_string());
//                         ui.label(d.create_time.to_string());
//                         ui.end_row();
//                     }
//                 });
//
//                 ui.horizontal(|ui| {
//                     if ui.button("<<").clicked() {
//                         action = Some(DefectAction::ToFirst);
//                     }
//
//                     if ui.button("<").clicked() {
//                         action = Some(DefectAction::Prev);
//                     }
//
//                     ui.label(format!(
//                         "第 {} 页 / 共 {} 页",
//                         app.defect_page.page,
//                         (app.defect_page.total + app.defect_page.page_size - 1)
//                             / app.defect_page.page_size
//                     ));
//
//                     if ui.button(">").clicked() {
//                         // app.defetct_page.page += 1;
//                         action = Some(DefectAction::Next);
//                     }
//
//                     if ui.button(">>").clicked() {
//                         // app.defetct_page.page =
//                         //     (app.defetct_page.total + app.defetct_page.page_size - 1)
//                         //         / app.defetct_page.page_size;
//                         action = Some(DefectAction::ToEnd);
//                     }
//                 });
//             });
//     }
//
//     action
// }
//
// fn setup_fonts(ctx: &egui::Context) {
//     let mut fonts = egui::FontDefinitions::default();
//
//     // 加载字体文件
//     fonts.font_data.insert(
//         "my_font".to_owned(),
//         Arc::from(egui::FontData::from_static(include_bytes!(
//             "../NotoSans.ttf"
//         ))),
//     );
//
//     // 替换默认字体
//     fonts
//         .families
//         .get_mut(&egui::FontFamily::Proportional)
//         .unwrap()
//         .insert(0, "my_font".to_owned());
//
//     fonts
//         .families
//         .get_mut(&egui::FontFamily::Monospace)
//         .unwrap()
//         .insert(0, "my_font".to_owned());
//
//     ctx.set_fonts(fonts);
// }
//
// pub fn run_app() {
//     let options = eframe::NativeOptions::default();
//     eframe::run_native(
//         "AOI Alarm",
//         options,
//         Box::new(|_cc| {
//             setup_fonts(&_cc.egui_ctx);
//             Ok(Box::new(MyApp::default()))
//         }),
//     )
//     .unwrap();
// }
