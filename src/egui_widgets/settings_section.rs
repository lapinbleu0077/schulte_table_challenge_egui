use crate::engine::TableType;
use eframe::egui;
use eframe::egui::Ui;
use strum::IntoEnumIterator;

pub enum SettingsEvents {
    ChangeSchulteGrid(TableType),
}

#[derive(Default)]
pub struct SettingsGroup {
    current_table_type: TableType,
}

impl SettingsGroup {
    pub fn generate_settings_section<F>(
        &mut self,
        ui: &mut Ui,
        custom_event: &mut F,
    ) -> egui::response::InnerResponse<()>
    where
        F: FnMut(SettingsEvents),
    {
        let spacing = ui.spacing().item_spacing;
        egui::Grid::new("settings_section")
            .spacing(spacing)
            .num_columns(1)
            .show(ui, |ui| {
                egui::ComboBox::from_label("Table Types")
                    .selected_text(self.current_table_type.to_string())
                    .show_ui(ui, |ui| {
                        for table_type in TableType::iter() {
                            if ui
                                .radio_value(
                                    &mut self.current_table_type,
                                    table_type,
                                    table_type.to_string(),
                                )
                                .clicked()
                            {
                                custom_event(SettingsEvents::ChangeSchulteGrid(table_type));
                            }
                        }
                    });

                ui.end_row();
            })
    }
}
