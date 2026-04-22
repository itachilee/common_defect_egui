mod lot_ui;

use crate::audio::{AudioPlayer, check_and_play_sound, create_player};
use crate::db_entity::lot_alarm::LotAlarm;
use crate::{DetectResult, db, query_defects};
use chrono::{Duration, NaiveDate, NaiveTime, Utc};
use eframe::egui;
use egui_extras::DatePickerButton;
use std::sync::Arc;
use std::time::{Duration as StdDuration, Instant};

#[derive(Clone)]
struct LotQuery {
    lot_id: String,
    step_id: String,
    product_id: String,
    eqp_id: String,
    start_time: NaiveDate,
    end_time: NaiveDate,
}

impl Default for LotQuery {
    fn default() -> Self {
        Self {
            lot_id: "".to_string(),
            step_id: "".to_string(),
            product_id: "".to_string(),
            eqp_id: "".to_string(),
            start_time: (Utc::now() - Duration::days(1)).date_naive(),
            end_time: (Utc::now() + Duration::days(1)).date_naive(),
        }
    }
}

struct MyApp {
    query: LotQuery,
    alarms: Vec<LotAlarm>,
    selected_lot: Option<i64>,
    show_confirm_dialog: bool,
    user: String,
    password: String,
    show_detail: bool,
    defects: Option<Vec<DetectResult>>,
    last_alarm_state: bool,
    player: AudioPlayer,
    is_searching_lot: bool,
    last_refresh: Instant,
    refresh_interval: StdDuration,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            query: LotQuery::default(),
            alarms: vec![],
            selected_lot: None,
            show_confirm_dialog: false,
            user: "".into(),
            password: "".into(),
            show_detail: false,
            defects: None,
            last_alarm_state: false,
            player: create_player(),
            is_searching_lot: false,
            last_refresh: Instant::now(),
            refresh_interval: StdDuration::from_secs(3), // 10秒刷新一次
        }
    }
}

fn draw_query_panel(ui: &mut egui::Ui, query: &mut LotQuery) -> bool {
    let mut do_query = false;

    ui.group(|ui| {
        ui.label("查询条件");

        egui::Grid::new("query_grid").show(ui, |ui| {
            ui.label("Lot ID");
            // ui.text_edit_singleline(&mut query.lot_id);
            ui.add_sized([200.0, 28.0], egui::TextEdit::singleline(&mut query.lot_id));

            ui.label("Step ID");
            ui.add_sized(
                [200.0, 28.0],
                egui::TextEdit::singleline(&mut query.step_id),
            );
            ui.end_row();

            ui.label("Product ID");
            ui.text_edit_singleline(&mut query.product_id);

            ui.label("Eqp ID");
            ui.text_edit_singleline(&mut query.eqp_id);

            ui.end_row();

            ui.label("开始时间");
            // ui.text_edit_singleline(&mut query.start_time);

            ui.push_id("start_date", |ui| {
                ui.add(egui_extras::DatePickerButton::new(&mut query.start_time));
            });

            ui.label("结束时间");

            ui.push_id("end_time", |ui| {
                ui.add(egui_extras::DatePickerButton::new(&mut query.end_time));
            });

            ui.end_row();
        });

        ui.horizontal(|ui| {
            if ui.button("查询").clicked() {
                do_query = true;
            }

            if ui.button("重置").clicked() {
                *query = LotQuery::default();
                do_query = true;
            }
        });
    });

    do_query
}

fn draw_table(app: &mut MyApp, ui: &mut egui::Ui, alarms: &Vec<LotAlarm>, ctx: &egui::Context) {
    let t = ctx.input(|i| i.time);
    let blink = (t % 1.0) < 0.5;

    egui::Frame::none()
        .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
        .show(ui, |ui| {
            let width = ui.available_width();
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("alarm_table")
                    .min_col_width(width / 6.0)
                    .spacing([10.0, 8.0])
                    .show(ui, |ui| {
                        ui.heading("Lot ID");
                        ui.heading("时间");
                        ui.heading("状态");
                        ui.end_row();

                        for alarm in alarms {
                            let color = if !alarm.confirmed() && blink {
                                egui::Color32::RED
                            } else {
                                egui::Color32::WHITE
                            };

                            ui.colored_label(color, &alarm.lot_id);
                            ui.label(&alarm.alarm_time());
                            ui.label(if alarm.confirmed() {
                                "已确认"
                            } else {
                                "未确认"
                            });

                            if ui.button("详情").clicked() {
                                println!("查看 {}", alarm.id);
                                app.show_detail = true;

                                // 👉 查询数据库
                                app.defects = query_defects(&alarm.lot_id);
                            }

                            if ui.button("确认").clicked() {
                                app.selected_lot = Some(alarm.id.clone());
                                app.show_confirm_dialog = true;
                            }

                            ui.end_row();
                        }
                    });
            });
        });
}


fn query_lot_from_db(query: &LotQuery) -> oracle::Result<Vec<LotAlarm>> {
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

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_refresh.elapsed() > self.refresh_interval {
            self.is_searching_lot = true;
            println!("refreshing alarms");

            if let Ok(alarms) = query_lot_from_db(&self.query) {
                self.alarms = alarms;
                println!("refreshing alarms OK");

            }else{
                println!("Failed to fetch alarms");
            }
            self.last_refresh = Instant::now();
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("AOI 报警系统");

            let do_query = draw_query_panel(ui, &mut self.query);

            ui.separator();

            if do_query {
                println!("do_query alarms query OK");
                self.alarms = query_lot_from_db(&self.query).unwrap();
                println!("do_query alarms query end");
            }

            let alarms = self.alarms.clone();

            draw_table(self, ui, &alarms, ctx);
        });
        // 弹窗
        if self.show_confirm_dialog {
            egui::Window::new("确认报警").show(ctx, |ui| {
                ui.label("工号");
                ui.text_edit_singleline(&mut self.user);

                ui.label("密码");
                ui.text_edit_singleline(&mut self.password);

                if ui.button("确认").clicked() {
                    if let Some(lot) = &self.selected_lot {
                            for a in &mut self.alarms {
                                if &a.id == lot {
                                    // todo update db status
                                    a.set_confirmed();
                                }
                            }
                    }
                    self.show_confirm_dialog = false;
                }

                if ui.button("取消").clicked() {
                    self.show_confirm_dialog = false;
                }
            });
        }

        if self.show_detail {
            egui::Window::new("Defect 详情")
                .open(&mut self.show_detail)
                .show(ctx, |ui| {
                    if let Some(lot) = &self.selected_lot {
                        ui.heading(format!("LOT: {}", lot));
                    }

                    ui.separator();

                    if let Some(defects) = &self.defects {
                        show_defect_table(ui, &defects);

                        ui.separator();
                    }
                });
        }
        check_and_play_sound(&self.alarms, &self.player);
        // 刷新（实现“闪烁”效果）
        ctx.request_repaint();
    }
}

fn show_defect_table(ui: &mut egui::Ui, defects: &Vec<DetectResult>) {
    egui::Grid::new("defect_table").show(ui, |ui| {
        ui.label("Slot");
        ui.label("GLS");
        ui.label("PNL");
        ui.label("X");
        ui.label("Y");
        ui.label("Count");
        ui.end_row();

        for d in defects {
            ui.label(d.slot_id.to_string());
            ui.label(&d.gls_id);
            ui.label(&d.pnl_id);
            ui.label(format!("{:.1}", d.aoi_coor_x));
            ui.label(format!("{:.1}", d.aoi_coor_y));
            ui.label(d.count.to_string());
            ui.end_row();
        }
    });
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // 加载字体文件
    fonts.font_data.insert(
        "my_font".to_owned(),
        Arc::from(egui::FontData::from_static(include_bytes!(
            "../NotoSans.ttf"
        ))),
    );

    // 替换默认字体
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "my_font".to_owned());

    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .insert(0, "my_font".to_owned());

    ctx.set_fonts(fonts);
}

pub fn run_app() {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "AOI Alarm",
        options,
        Box::new(|_cc| {
            setup_fonts(&_cc.egui_ctx);
            Ok(Box::new(MyApp::default()))
        }),
    )
    .unwrap();
}
