use crate::game_engine::TableType;
use eframe::egui;
use eframe::egui::Context;
use strum::IntoEnumIterator;
pub enum SettingsEvents {
	ChangeSchulteGrid(TableType),
}

#[derive(Default)]
pub struct SettingsPopup {
	current_table_type: TableType,
	pub show_settings_popup: bool,
}

impl SettingsPopup {
	pub fn generate_settings_popup(&mut self, ctx: &Context) -> Option<SettingsEvents> {
		let mut return_state: Option<SettingsEvents> = None;
		egui::Window::new("Settings")
			.collapsible(false)
			.resizable(false)
			.anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
			.show(ctx, |ui| {
				egui::Frame::new().inner_margin(10.0).show(ui, |ui| {
					egui::ComboBox::from_label("Table Types")
						.selected_text(self.current_table_type.to_string())
						.show_ui(ui, |ui| {
							for table_type in TableType::iter() {
								if ui
									.radio_value(&mut self.current_table_type, table_type, table_type.to_string())
									.clicked()
								{
									return_state = Some(SettingsEvents::ChangeSchulteGrid(table_type));
								}
							}
						});

					ui.vertical_centered(|ui| {
						ui.add_space(20.0);
						if ui.button("Close").clicked() {
							self.show_settings_popup = false;
						}
					});
				});

				ui.end_row();
			});

		return_state
	}
}
