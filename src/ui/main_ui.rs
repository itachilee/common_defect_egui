use crate::audio::{AudioPlayer, check_and_play_sound};
use crate::db_entity::lot_alarm::{LotAlarm, LotAlarmDetail};
use crate::ui::LotQuery;
use crate::ui::db_handler::{DbHandler, DbStruct, FakeDb, Page, page};
use eframe::egui;
// use egui_flex::{Flex, FlexAlignContent, item};
use egui_inbox::UiInbox;
use rfd::FileDialog;
use std::sync::Arc;
use std::time::{Duration as StdDuration, Instant};

pub fn run() {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "中文字体",
        native_options,
        Box::new(|cc| Ok(Box::new(MyEguiApp::<DbStruct>::new(cc)))),
    )
    .expect("启动软件失败");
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
    // 搜索
    Search,
    // 重置lot_query查询条件
    Reset,
}
enum DetailAction {
    //关闭弹窗
    CancelDialog,
    // 确认弹窗
    ConfirmDialog,
}

enum DefectAction {
    Prev,
    Next,
    ToFirst,
    ToLast,
}
enum LotAlarmAction {
    Prev,
    Next,
    ToFirst,
    ToLast,
}
enum ClickEvent {
    OpenDetail,
}
enum Action {
    // lot 查询条件
    LotAction(LotAction),
    // 点击弹窗
    DetailAction(DetailAction),
    ClickEvent(ClickEvent),
    DefectAction(DefectAction),
    LotAlarmAction(LotAlarmAction),
}

#[derive(Clone, Default)]
struct ConfirmDialog {
    show: bool,
    user_id: String,
    password: String,
    error_msg: String,
}

#[derive(Clone, Default)]
struct Details {
    show_detail: bool,
    defect_page: Page,
    defects: Vec<LotAlarmDetail>,
}
#[derive(Clone, Default)]
struct Alarms {
    show_detail: bool,
    page: Page,
    alarm_details: Vec<LotAlarm>,
}
#[derive(Clone)]
struct RefreshStatus {
    // last_alarm_state: bool,
    is_searching_lot: bool,
    last_refresh: Instant,
    refresh_interval: StdDuration,
}
impl Default for RefreshStatus {
    fn default() -> Self {
        Self {
            // last_alarm_state: false,
            is_searching_lot: false,
            last_refresh: Instant::now(),
            refresh_interval: StdDuration::from_secs(30), // 10秒刷新一次
        }
    }
}
#[derive(Default)]
struct MyEguiApp<T: DbHandler + Default> {
    ui_inbox: UiInbox<Action>,
    messages: Vec<Action>,
    lot_query: LotQuery,
    alarms: Alarms,
    selected_lot: Option<i64>,
    db_handler: T,
    confirm_dialog: ConfirmDialog,
    details: Details,
    player: AudioPlayer,
    refresh_status: RefreshStatus,
}

impl<T: DbHandler + Default> MyEguiApp<T> {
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
impl<T: DbHandler + Default> eframe::App for MyEguiApp<T> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.heading("Hello World!");
            // Flex::horizontal().show(ui, |flex| {
            //     flex.add(item().grow(1.0), Button::new("Growing button"));
            //     flex.add(item().grow(2.0), Button::new("Non-growing button"));
            //
            //     // Nested flex
            //     flex.add_flex(
            //         item().grow(1.0),
            //         // We need the FlexAlignContent::Stretch to make the buttons fill the space
            //         Flex::vertical().align_content(FlexAlignContent::Stretch),
            //         |flex| {
            //             flex.add(item(), Button::new("Vertical button"));
            //             flex.add(item(), Button::new("Another Vertical button"));
            //         },
            //     );
            // });

            if let Some(msg) = self.ui_inbox.read(ui).last() {
                match msg {
                    Action::LotAction(LotAction::Search) => {
                        let count = self.db_handler.query_lot_total(&self.lot_query);
                        println!("count: {}", count);
                        self.alarms.page.set_total(count);

                        let _alarms = self
                            .db_handler
                            .query_lot_from_db(&self.alarms.page, &self.lot_query);
                        self.alarms.alarm_details = _alarms;
                    }
                    Action::LotAction(LotAction::Reset) => {
                        self.lot_query = LotQuery::default();
                    }
                    Action::DetailAction(DetailAction::ConfirmDialog) => {
                        if let Some(lot) = &self.selected_lot {
                            for a in &mut self.alarms.alarm_details {
                                if &a.id == lot {
                                    let user_id = self.confirm_dialog.user_id.clone();
                                    let password = self.confirm_dialog.password.clone();
                                    let flag = self.db_handler.verify_user(&user_id, &password);
                                    println!("verify_user {}", flag);
                                    if flag {
                                        self.db_handler.set_confirmed(&user_id, a.id);
                                        // self.confirm_dialog.show = false;
                                        self.confirm_dialog = ConfirmDialog::default();
                                    } else {
                                        self.confirm_dialog.error_msg =
                                            "user_id或密码不正确".to_string();
                                    }
                                }
                            }
                        }
                    }
                    Action::DetailAction(DetailAction::CancelDialog) => {
                        self.confirm_dialog.show = false;
                    }

                    Action::DefectAction(DefectAction::Prev) => {
                        self.details.defect_page.previous_page();
                        let defects = self
                            .db_handler
                            .query_defects_from_db(&self.details.defect_page, self.selected_lot);
                        self.details.defects = defects;
                    }
                    Action::DefectAction(DefectAction::Next) => {
                        self.details.defect_page.next_page();
                        let defects = self
                            .db_handler
                            .query_defects_from_db(&self.details.defect_page, self.selected_lot);
                        self.details.defects = defects;
                    }
                    Action::DefectAction(DefectAction::ToFirst) => {
                        self.details.defect_page.to_first();
                        let defects = self
                            .db_handler
                            .query_defects_from_db(&self.details.defect_page, self.selected_lot);
                        self.details.defects = defects;
                    }
                    Action::DefectAction(DefectAction::ToLast) => {
                        self.details.defect_page.to_last();
                        let defects = self
                            .db_handler
                            .query_defects_from_db(&self.details.defect_page, self.selected_lot);
                        self.details.defects = defects;
                    }
                    Action::ClickEvent(ClickEvent::OpenDetail) => {
                        self.details.show_detail = true;
                        let count = self.db_handler.query_defects_total(self.selected_lot);

                        self.details.defect_page.set_total(count);
                        let defects = self
                            .db_handler
                            .query_defects_from_db(&self.details.defect_page, self.selected_lot);
                        self.details.defects = defects;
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

                    if ui.button("导出 CSV").clicked() {
                        match export_csv(&self.alarms.alarm_details) {
                            Ok(_) => {
                                // self.message = "导出成功".to_string();
                            }
                            Err(_e) => {
                                // self.message = format!("导出失败: {}", e);
                            }
                        }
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
                            .min_col_width(width / 15.0)
                            .max_col_width(width / 11.0)
                            .spacing([6.0, 4.0])
                            .show(ui, |ui| {
                                ui.heading("Lot ID");
                                ui.heading("Product ID");
                                ui.heading("Step ID");
                                ui.heading("Eqp ID");
                                ui.heading("Threshold");
                                ui.heading("Radius");
                                ui.heading("时间");
                                ui.heading("状态");
                                ui.heading("CheckOpId");
                                ui.end_row();

                                for alarm in self.alarms.alarm_details.clone() {
                                    let color = if !alarm.confirmed() && blink {
                                        egui::Color32::RED
                                    } else {
                                        egui::Color32::BLACK
                                    };

                                    ui.colored_label(color, &alarm.lot_id);
                                    ui.label(&alarm.product_id);
                                    ui.label(&alarm.step_id);
                                    ui.label(&alarm.eqp_id);
                                    ui.label(&alarm.threshold.to_string());
                                    ui.label(&alarm.radius.to_string());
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
                                        self.details.show_detail = true;
                                        self.selected_lot = Some(alarm.id.clone());
                                        // 👉 查询数据库
                                        let tx = self.ui_inbox.sender();
                                        let action = Action::ClickEvent(ClickEvent::OpenDetail);
                                        tx.send(action).ok();
                                    }

                                    if ui.button("确认").clicked() {
                                        self.selected_lot = Some(alarm.id.clone());
                                        self.confirm_dialog.show = true;
                                    }

                                    ui.end_row();
                                }
                            });

                        // 分页

                        let tx = self.ui_inbox.sender();

                        ui.horizontal(|ui| {
                            if ui.button("<<").clicked() {
                                // action = Some(DefectAction::ToFirst);
                                let action = Action::LotAlarmAction(LotAlarmAction::ToFirst);
                                tx.send(action).ok();
                            }

                            if ui.button("<").clicked() {
                                let action = Action::LotAlarmAction(LotAlarmAction::Prev);
                                tx.send(action).ok();
                            }

                            let page = self.alarms.page.page();
                            let total = self.alarms.page.total();
                            let page_size = self.alarms.page.page_size();
                            ui.label(format!(
                                "第 {} 页 / 共 {} 页",
                                page,
                                (total + page_size.saturating_sub(1)) / page_size
                            ));

                            if ui.button(">").clicked() {
                                let action = Action::LotAlarmAction(LotAlarmAction::Next);
                                tx.send(action).ok();
                            }

                            if ui.button(">>").clicked() {
                                let action = Action::LotAlarmAction(LotAlarmAction::ToLast);
                                tx.send(action).ok();
                            }
                        });
                    });
                });

            // op确认弹窗
            if self.confirm_dialog.show {
                egui::Window::new("确认报警").show(ui, |ui| {
                    ui.label("工号");
                    ui.push_id("user_id", |ui| {
                        ui.text_edit_singleline(&mut self.confirm_dialog.user_id);
                    });

                    ui.label("密码");
                    ui.push_id("password", |ui| {
                        // ui.text_edit_singleline(&mut self.confirm_dialog.password);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.confirm_dialog.password)
                                .password(true),
                        );
                    });

                    // ui.text_edit_singleline(&mut self.confirm_dialog.password);

                    if !self.confirm_dialog.error_msg.is_empty() {
                        ui.colored_label(egui::Color32::RED, &self.confirm_dialog.error_msg);
                    }

                    ui.horizontal(|ui| {
                        if ui.button("确认").clicked() {
                            let tx = self.ui_inbox.sender();
                            let action = Action::DetailAction(DetailAction::ConfirmDialog);
                            tx.send(action).ok();
                        }

                        if ui.button("取消").clicked() {
                            let tx = self.ui_inbox.sender();
                            let action = Action::DetailAction(DetailAction::CancelDialog);
                            tx.send(action).ok();
                        }
                    });
                });
            }

            // 详情弹窗

            if self.details.show_detail {
                egui::Window::new("Defect 详情")
                    .open(&mut self.details.show_detail)
                    .show(ui, |ui| {
                        if let Some(lot) = &self.selected_lot {
                            ui.heading(format!("LOT: {}", lot));
                        }

                        ui.separator();

                        let row_height = 28.0;

                        let defects = self.details.defects.clone();
                        let total_rows = defects.len();
                        egui::ScrollArea::vertical()
                            .auto_shrink([false; 2])
                            .show_rows(ui, row_height, total_rows, |ui, _row_range| {
                                egui::Grid::new("defect_table").show(ui, |ui| {
                                    ui.label("GLS_ID");
                                    ui.label("PANEL_ID");
                                    ui.label("SLOT_ID");
                                    ui.label("AOI_COOR_X");
                                    ui.label("AOI_COOR_Y");
                                    ui.label("Count");
                                    ui.label("CREATE_TIME");
                                    ui.end_row();

                                    for d in defects {
                                        ui.label(d.gls_id.to_string());
                                        ui.label(&d.panel_id);
                                        ui.label(&d.slot_id.to_string());
                                        ui.label(format!("{:.1}", d.aoi_coor_x));
                                        ui.label(format!("{:.1}", d.aoi_coor_y));
                                        ui.label(d.count.to_string());
                                        ui.label(d.create_time.to_string());
                                        ui.end_row();
                                    }
                                });

                                let tx = self.ui_inbox.sender();

                                ui.horizontal(|ui| {
                                    if ui.button("<<").clicked() {
                                        // action = Some(DefectAction::ToFirst);
                                        let action = Action::DefectAction(DefectAction::ToFirst);
                                        tx.send(action).ok();
                                    }

                                    if ui.button("<").clicked() {
                                        let action = Action::DefectAction(DefectAction::Prev);
                                        tx.send(action).ok();
                                    }

                                    let page = self.details.defect_page.page();
                                    let total = self.details.defect_page.total();
                                    let page_size = self.details.defect_page.page_size();
                                    ui.label(format!(
                                        "第 {} 页 / 共 {} 页",
                                        page,
                                        (total + page_size.saturating_sub(1)) / page_size
                                    ));

                                    if ui.button(">").clicked() {
                                        let action = Action::DefectAction(DefectAction::Next);
                                        tx.send(action).ok();
                                    }

                                    if ui.button(">>").clicked() {
                                        let action = Action::DefectAction(DefectAction::ToLast);
                                        tx.send(action).ok();
                                    }
                                });
                            });

                        ui.separator();
                    });
            }

            check_and_play_sound(&self.alarms.alarm_details, &self.player);
            //         // 刷新（实现“闪烁”效果）
            ui.request_repaint();
        });
    }
}

fn export_csv(data: &[LotAlarm]) -> Result<(), Box<dyn std::error::Error>> {
    // 打开保存文件对话框
    let path = FileDialog::new()
        .add_filter("CSV File", &["csv"])
        .set_file_name("alarm_data.csv")
        .save_file();

    // 用户取消
    let Some(path) = path else {
        return Ok(());
    };

    let mut writer = csv::Writer::from_path(path)?;

    // 写入数据
    for item in data {
        writer.serialize(item)?;
    }

    writer.flush()?;

    Ok(())
}
