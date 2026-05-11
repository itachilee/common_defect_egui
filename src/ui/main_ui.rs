use crate::db_entity::lot_alarm::{LotAlarm, LotAlarmDetail};
use chrono::NaiveDate;
use eframe::egui;
use eframe::egui::Button;
use egui_flex::{Flex, FlexAlignContent, item};
use egui_inbox::UiInbox;
use jiff::civil::Date;
use jiff::{Span, Timestamp, Zoned};
use std::sync::Arc;
use std::time::Duration;
pub fn run() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "中文字体",
        native_options,
        Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc)))),
    );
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

enum LotAction {
    Search,
    Reset,
}
enum Action {
    LotAction(LotAction),
}

#[derive(Clone, Default)]
struct ConfirmDialog {
    show: bool,
    // alarm_id: i64,
    user_id: String,
    password: String,
    error_msg: String,
}
#[derive(Default)]
struct MyEguiApp {
    ui_inbox: UiInbox<Action>,
    messages: Vec<Action>,
    lot_query: LotQuery,
    alarms: Vec<LotAlarm>,
        selected_lot: Option<i64>,
        show_detail: bool,
        confirm_dialog: ConfirmDialog,
}

impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_global_style.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        setup_fonts(&cc.egui_ctx);
        Self::default()
    }
}
#[derive(PartialEq, Default)]
enum Enum {
    #[default]
    First,
    Second,
    Third,
}
impl eframe::App for MyEguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.heading("Hello World!");
            Flex::horizontal().show(ui, |flex| {
                flex.add(item().grow(1.0), Button::new("Growing button"));
                flex.add(item().grow(2.0), Button::new("Non-growing button"));

                // Nested flex
                flex.add_flex(
                    item().grow(1.0),
                    // We need the FlexAlignContent::Stretch to make the buttons fill the space
                    Flex::vertical().align_content(FlexAlignContent::Stretch),
                    |flex| {
                        flex.add(item(), Button::new("Vertical button"));
                        flex.add(item(), Button::new("Another Vertical button"));
                    },
                );
            });

            if let Some(msg) = self.ui_inbox.read(ui).last() {
                match msg {
                    Action::LotAction(LotAction::Search) => {
                        todo!();
                    }
                    Action::LotAction(LotAction::Reset) => {
                        self.lot_query = LotQuery::default();
                    }
                    _ => {}
                }
            }

            //
            ui.group(|ui| {
                ui.label("查询条件");

                egui::Grid::new("query_grid").show(ui, |ui| {
                    ui.label("Lot ID");
                    // ui.text_edit_singleline(&mut query.lot_id);
                    ui.add_sized(
                        [200.0, 28.0],
                        egui::TextEdit::singleline(&mut self.lot_query.lot_id),
                    );

                    ui.label("Step ID");
                    ui.add_sized(
                        [200.0, 28.0],
                        egui::TextEdit::singleline(&mut self.lot_query.step_id),
                    );
                    ui.end_row();

                    ui.label("Product ID");
                    ui.text_edit_singleline(&mut self.lot_query.product_id);

                    ui.label("Eqp ID");
                    ui.text_edit_singleline(&mut self.lot_query.eqp_id);

                    ui.end_row();

                    ui.label("开始时间");
                    // ui.text_edit_singleline(&mut query.start_time);

                    ui.push_id("start_date", |ui| {
                        ui.add(egui_extras::DatePickerButton::new(
                            &mut self.lot_query.start_time,
                        ));
                    });

                    ui.label("结束时间");

                    ui.push_id("end_time", |ui| {
                        ui.add(egui_extras::DatePickerButton::new(
                            &mut self.lot_query.end_time,
                        ));
                    });

                    ui.end_row();
                });

                ui.horizontal(|ui| {
                    if ui.button("查询").clicked() {
                        let tx = self.ui_inbox.sender();
                        let action = Action::LotAction(LotAction::Search);
                        tx.send(action).ok();
                    }

                    if ui.button("重置").clicked() {
                        self.lot_query = LotQuery::default();
                    }
                });
            });

            // draw_table
            let ctx = ui.ctx();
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
                                ui.heading("CheckOpId");
                                ui.end_row();

                                for alarm in self.alarms.clone() {
                                    let color = if !alarm.confirmed() && blink {
                                        egui::Color32::RED
                                    } else {
                                        egui::Color32::BLACK
                                    };

                                    ui.colored_label(color, &alarm.lot_id);
                                    ui.label(&alarm.alarm_time());

                                    ui.label(if alarm.confirmed() {
                                        "已确认"
                                    } else {
                                        "未确认"
                                    });
                                    ui.label(if alarm.check_op_id().is_some() {
                                        alarm.check_op_id().unwrap()
                                    } else {
                                        "None".to_string()
                                    });
                                    if ui.button("详情").clicked() {
                                        println!("查看 {}", alarm.id);
                                        self.show_detail = true;
                                        self.selected_lot = Some(alarm.id.clone());
                                        // 👉 查询数据库
                                        todo!()
                                        // self.query_defects_total();
                                        // self.query_defects();
                                    }

                                    if ui.button("确认").clicked() {
                                        self.selected_lot = Some(alarm.id.clone());
                                        self.confirm_dialog.show = true;
                                    }

                                    ui.end_row();
                                }
                            });
                    });
                });
        });
    }
}

#[derive(Clone)]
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
