use std::default::Default;
use crate::game_engine::TableType;
use eframe::egui;
use eframe::egui::Context;
use strum::IntoEnumIterator;
pub enum SettingsEvents {
	ChangeSchulteGrid(TableType),
	ChangeRedDotVisability(bool)
}

pub struct SettingsPopup {
	current_table_type: TableType,
	pub show_settings_popup: bool,
	pub show_red_color : bool
}

impl Default for SettingsPopup {
	fn default() -> Self {
		Self {
			show_red_color: true,
			show_settings_popup: false,
			current_table_type: TableType::default()
		}
	}
}

impl SettingsPopup {
	pub fn generate_settings_popup(&mut self, ctx: &Context) -> Option<SettingsEvents> {
		let mut return_state: Option<SettingsEvents> = None;
		let window_rect = ctx.content_rect();
		let center = window_rect.center();

		egui::Window::new("Settings")
			.default_pos(center)
			.collapsible(false)
			.resizable(false)
			.movable(true)
			.pivot(egui::Align2::CENTER_CENTER)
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
						if ui.checkbox(&mut self.show_red_color, "Show Red Helper Dot").changed() {
							return_state = Some(SettingsEvents::ChangeRedDotVisability(self.show_red_color));
						};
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
