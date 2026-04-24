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
        Box::new(|_cc| Ok(Box::<TheApp>::default())),
    )
}

struct TheApp {
    table_properties: TableProperties,
    inital_width: Option<f32>,
}

impl Default for TheApp {
    fn default() -> Self {
        Self {
            table_properties: TableProperties::new()
                .table_type(TableType::default())
                .build(),
            inital_width: None,
        }
    }
}

fn draw_clickable_container(
    ui: &mut egui::Ui,
    dynamic_size: f32,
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
                .allocate_exact_size(egui::vec2(dynamic_size, dynamic_size), egui::Sense::click());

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
                egui::FontId::proportional(dynamic_size * 0.2),
                egui::Color32::WHITE,
            )
        });
    clicked
}
impl TheApp {
    fn build_main_grid(
        &mut self,
        ui: &mut Ui,
        initial_width: f32,
    ) -> egui::response::InnerResponse<()> {
        let padding = 10.0;
        let current_time = ui.input(|i| i.time);
        let table_dimension = self.table_properties.table_type.table_dimension();
        let total_spacing = padding * (table_dimension.width as f32 + 1.0);
        let dynamic_width = (initial_width
            - (total_spacing / (table_dimension.width as f32 - 1.0)))
            / table_dimension.width as f32;

        self.reset_error_cell(current_time);

        egui::Grid::new("main_grid")
            .spacing([padding, padding])
            .min_col_width(dynamic_width)
            .min_row_height(dynamic_width)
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
                            dynamic_width,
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
            let initial_width = *self.inital_width.get_or_insert(ui.available_width());
            let grid_response = self.build_main_grid(ui, initial_width);
            let grid_size = grid_response.response.rect.size() + egui::vec2(20.0, 40.0);
            if ui.input(|i| i.content_rect().size().ne(&grid_size)) {
                ui.send_viewport_cmd(egui::ViewportCommand::InnerSize(grid_size))
            }
        });
    }
}
