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
        &self,
        ui: &mut Ui,
        initial_width: f32,
    ) -> egui::response::InnerResponse<()> {
        let padding = 10.0;
        let table_dimension = self.table_properties.table_type.table_dimension();
        let total_spacing = padding * (table_dimension.width as f32 + 1.0);
        let dynamic_width = ((initial_width
            - (total_spacing / (table_dimension.width as f32 - 1.0)))
            / table_dimension.width as f32);

        println!("total_spacing:{total_spacing}, dynamic_width:{dynamic_width}");

        egui::Grid::new("main_grid")
            .spacing([padding, padding])
            .min_col_width(dynamic_width)
            .min_row_height(dynamic_width)
            .show(ui, |ui| {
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
                            dynamic_width,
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
            let initial_width = *self.inital_width.get_or_insert(ui.available_width());
            let grid_response = self.build_main_grid(ui, initial_width);
            let grid_size = grid_response.response.rect.size() + egui::vec2(20.0, 40.0);
            if ui.input(|i| i.content_rect().size().ne(&grid_size)) {
                ui.send_viewport_cmd(egui::ViewportCommand::InnerSize(grid_size))
            }
        });
    }
}
