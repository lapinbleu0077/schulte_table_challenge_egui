mod engine;
use crate::engine::TableType;
use crate::engine::table::TableProperties;
use eframe::egui::Ui;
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
}

impl Default for TheApp {
    fn default() -> Self {
        Self {
            table_properties: TableProperties::new()
                .table_type(TableType::default())
                .build(),
        }
    }
}

fn draw_clickable_container(ui: &mut egui::Ui, color: egui::Color32, label_number: u8) -> bool {
    let mut clicked = false;
    egui::Frame::canvas(ui.style())
        .fill(color)
        .corner_radius(2.0)
        .show(ui, |ui| {
            // 2. Allocate the exact size for the rectangle inside the cell
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(100.0, 100.0), egui::Sense::click());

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
                egui::FontId::proportional(25.0),
                egui::Color32::WHITE,
            )
        });
    clicked
}
impl TheApp {
    fn build_main_grid(&self, ui: &mut Ui) -> egui::response::InnerResponse<()> {
        egui::Grid::new("main_grid")
            .spacing([5.0, 5.0])
            .min_col_width(100.0)
            .min_row_height(100.0)
            .show(ui, |ui| {
                let table_dimension = self.table_properties.table_type.table_dimension();
                let mut current_cell_index = 1;
                for _ in 1..=table_dimension.height {
                    for _ in 1..=table_dimension.width {
                        let cell_value_property = self
                            .table_properties
                            .cell_values
                            .get(&current_cell_index)
                            .expect("Error reading the current cell index");
                        if draw_clickable_container(
                            ui,
                            egui::Color32::LIGHT_BLUE,
                            cell_value_property.value,
                        ) {
                            println!("Clicked on {}", cell_value_property.value);
                        }
                        current_cell_index += 1;
                    }
                    ui.end_row();
                }
            })
    }
}

impl eframe::App for TheApp {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let grid_response = self.build_main_grid(ui);
            let grid_size = grid_response.response.rect.size();
            ui.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                grid_size + egui::vec2(40.0,40.0)
            ))
        });
    }
}
