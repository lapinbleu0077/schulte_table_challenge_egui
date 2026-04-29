use eframe::egui;
use eframe::egui::{vec2, Ui, Vec2};

#[derive(Default)]
pub struct MainNavigation;

impl MainNavigation {
    pub fn generate_navigation_section(&mut self, ui: &mut Ui) -> egui::response::InnerResponse<()> {
        let window_width = ui.available_width();
        let spacing = ui.spacing().item_spacing;
        let cell_width = (window_width - (spacing.x * 2.0)) / 3.0;
        let cell_size = Vec2::new(cell_width, 40.0);
        let response = egui::Grid::new("main_navigation")
            .spacing(spacing)
            .num_columns(3)
            .min_row_height(50.0)
            .min_col_width(150.0)
            .show(ui, |ui| {
                if ui
                    .add_sized(cell_size, egui::Button::new("Game"))
                    .clicked()
                {}
                if ui
                    .add_sized(cell_size, egui::Button::new("Scores"))
                    .clicked()
                {}
                if ui
                    .add_sized(cell_size, egui::Button::new("Settings"))
                    .clicked()
                {}
            });

        ui.painter()
            .debug_rect(response.response.rect, egui::Color32::RED, "Label Area");

        response
    }
}