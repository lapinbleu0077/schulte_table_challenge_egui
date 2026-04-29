use eframe::egui;
use eframe::egui::{Ui, Vec2, vec2};

#[derive(Default)]
pub enum VisibleTab {
    #[default]
    Game,
    Scores,
    Settings,
}

pub enum NavigationEvents {
    ClickedGameTab,
    ClickedScoresTab,
    ClickedSettingsTab,
}

#[derive(Default)]
pub struct MainNavigation;

impl MainNavigation {
    pub fn generate_navigation_section<F>(
        &mut self,
        ui: &mut Ui,
        custom_event: &mut F,
    ) -> egui::response::InnerResponse<()>
    where
        F: FnMut(NavigationEvents),
    {
        let window_width = ui.available_width();
        let spacing = ui.spacing().item_spacing;
        let cell_width = (window_width - (spacing.x * 2.0)) / 3.0;
        let cell_size = Vec2::new(cell_width, 40.0);
        egui::Grid::new("main_navigation")
            .spacing(spacing)
            .num_columns(3)
            .min_row_height(50.0)
            .min_col_width(150.0)
            .show(ui, |ui| {
                if ui.add_sized(cell_size, egui::Button::new("Game")).clicked() {
                    custom_event(NavigationEvents::ClickedGameTab);
                }
                if ui
                    .add_sized(cell_size, egui::Button::new("Scores"))
                    .clicked()
                {
                    custom_event(NavigationEvents::ClickedScoresTab);
                }
                if ui
                    .add_sized(cell_size, egui::Button::new("Settings"))
                    .clicked()
                {
                    custom_event(NavigationEvents::ClickedSettingsTab);
                }
            })
    }
}
