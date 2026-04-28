mod engine;
use crate::engine::TableType;
use crate::engine::table::{CellProperties, ErrorCell, TableProperties};
use eframe::egui::{Color32, Ui};
use eframe::{Frame, egui};
use std::default::Default;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Schulte Table Challenge",
        options,
        Box::new(|cc| {
            //setting the default item spacing
            let mut style = (*cc.egui_ctx.global_style()).clone();
            style.spacing.item_spacing = egui::vec2(10.0,10.0);
            cc.egui_ctx.set_global_style(style);

            Ok(Box::<TheApp>::default())
        }),
    )
}

struct TheApp {
    table_properties: TableProperties,
    initial_width: Option<f32>,
    initial_height: Option<f32>,
}

impl Default for TheApp {
    fn default() -> Self {
        Self {
            table_properties: TableProperties::new()
                .table_type(TableType::default())
                .build(),
            initial_width: None,
            initial_height: None
        }
    }
}

fn draw_clickable_container(
    ui: &mut egui::Ui,
    cell_width: f32,
    cell_height: f32,
    color: egui::Color32,
    label_number: u8,
) -> bool {
    let mut clicked = false;
    egui::Frame::canvas(ui.style())
        .fill(color)
        .corner_radius(2.0)
        .show(ui, |ui| {
            // 2. Allocate the exact size for the rectangle inside the cell
            let (rect, response) = ui
                .allocate_exact_size(egui::vec2(cell_width, cell_height), egui::Sense::click());

            if response.clicked() {
                clicked = true;
            }
            let visual_color = if response.hovered() {
                egui::Color32::GREEN
            } else {
                color
            };
            // 3. Paint the actual rectangle
            ui.painter().rect_filled(rect, 2.0, visual_color);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("{}", label_number),
                egui::FontId::proportional(cell_width * 0.2),
                egui::Color32::WHITE,
            )
        });
    clicked
}
impl TheApp {
    fn build_main_grid(
        &mut self,
        ui: &mut Ui
    ) -> egui::response::InnerResponse<()> {
        let spacing = ui.spacing().item_spacing;
        let current_time = ui.input(|i| i.time);
        let table_dimension = self.table_properties.table_type.table_dimension();
        let available_width = ui.available_width();
        let available_height = ui.available_height();
        let cell_width = ((available_width - (spacing.x * (table_dimension.width as f32 - 1.0))) / table_dimension.width as f32).floor() - 5.5;
        let cell_height = ((available_height - (spacing.y * (table_dimension.height as f32 - 1.0))) / table_dimension.height as f32).floor() - 5.5;

        self.reset_error_cell(current_time);
        egui::Grid::new("main_grid")
            .spacing(spacing)
            .num_columns(table_dimension.width as usize)
            .min_col_width(cell_width)
            .min_row_height(cell_height)
            .show(ui, |ui| {
                let mut current_cell_index = 1;
                for _ in 1..=table_dimension.height {
                    for _ in 1..=table_dimension.width {
                        let cell_value_properties = self
                            .table_properties
                            .cell_values
                            .get(&current_cell_index)
                            .expect("Error reading the current cell index");

                        let current_cell_color = self.get_cell_color(cell_value_properties);
                        if draw_clickable_container(
                            ui,
                            cell_width,
                            cell_height,
                            current_cell_color,
                            cell_value_properties.value,
                        ) {
                            if self.table_properties.handle_cell_click(current_cell_index) {
                                self.table_properties.last_error_cell = None;
                            } else {
                                self.table_properties.last_error_cell = Some( ErrorCell { last_cell_index_on_error:current_cell_index, expires_at:current_time + 0.9 } );
                            }
                        }
                        current_cell_index += 1;
                    }
                    ui.end_row();

                }
            })
    }

    fn reset_error_cell(&mut self, current_time: f64) {
        if let Some(last_error_cell) = self.table_properties.last_error_cell.as_mut() {
            if current_time > last_error_cell.expires_at {
                self.table_properties.last_error_cell = None;
            }
        }
    }

    fn get_cell_color(&self, cell_value_properties: &CellProperties) -> Color32 {
        let current_cell_color = if cell_value_properties.success {
            egui::Color32::ORANGE
        } else if self.table_properties.last_error_cell.is_some()
            && cell_value_properties.cell_index
            == self.table_properties.last_error_cell.as_ref().unwrap().last_cell_index_on_error
        {
            egui::Color32::RED
        } else {
            egui::Color32::LIGHT_BLUE
        };
        current_cell_color
    }
}

impl eframe::App for TheApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let _grid_response = self.build_main_grid(ui);
        });
    }
}
