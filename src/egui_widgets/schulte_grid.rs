use crate::engine::TableType;
use crate::engine::table::{CellProperties, ErrorCell, TableProperties};
use eframe::egui;
use eframe::egui::{Color32, Ui};

pub struct CellClickInfo {
    pub table_type: TableType,
    pub cell_value: u8,
    pub times_clicked: u32,
}
pub enum GameTabEvents {
    RightCellClicked(CellClickInfo),
    WrongCellClicked(CellClickInfo),
    FinishCurrentGame,
}

pub struct SchulteGrid {
    pub table_properties: TableProperties,
}

impl Default for SchulteGrid {
    fn default() -> Self {
        SchulteGrid::new(TableType::default())
    }
}

impl SchulteGrid {
    pub fn new(table_type: TableType) -> Self {
        Self {
            table_properties: TableProperties::new().table_type(table_type).build(),
        }
    }

    pub fn draw_clickable_container(
        &self,
        ui: &mut Ui,
        cell_width: f32,
        cell_height: f32,
        color: Color32,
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
                    Color32::GREEN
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
                    Color32::WHITE,
                )
            });
        clicked
    }

    pub fn build_main_grid<F>(
        &mut self,
        ui: &mut Ui,
        custom_event: &mut F,
    ) -> egui::response::InnerResponse<()>
    where
        F: FnMut(GameTabEvents),
    {
        let spacing = ui.spacing().item_spacing;
        let current_time = ui.input(|i| i.time);
        let table_dimension = self.table_properties.table_type.table_dimension();
        let available_width = ui.available_width();
        let available_height = ui.available_height();
        let cell_width = ((available_width
            - (spacing.x * (table_dimension.column_count as f32 - 1.0)))
            / table_dimension.column_count as f32)
            .floor()
            - 5.5;
        let cell_height = ((available_height
            - (spacing.y * (table_dimension.row_count as f32 - 1.0)))
            / table_dimension.row_count as f32)
            .floor()
            - 5.5;

        self.reset_error_cell(current_time);
        egui::Grid::new("main_grid")
            .spacing(spacing)
            .num_columns(table_dimension.column_count as usize)
            .min_col_width(cell_width)
            .min_row_height(cell_height)
            .show(ui, |ui| {
                let mut current_cell_index = 1;
                for _ in 1..=table_dimension.row_count {
                    for _ in 1..=table_dimension.column_count {
                        let cell_value_properties = self
                            .table_properties
                            .cell_values
                            .get(&current_cell_index)
                            .expect("Error reading the current cell index");

                        let current_cell_color = self.get_cell_color(cell_value_properties);
                        if self.draw_clickable_container(
                            ui,
                            cell_width,
                            cell_height,
                            current_cell_color,
                            cell_value_properties.value,
                        ) {
                            let cell_click_info = CellClickInfo {
                                table_type: self.table_properties.table_type,
                                cell_value: cell_value_properties.value,
                                times_clicked: cell_value_properties.times_clicked,
                            };
                            if self.table_properties.handle_cell_click(current_cell_index) {
                                self.table_properties.last_error_cell = None;
                                custom_event(GameTabEvents::RightCellClicked(cell_click_info));

                                if self.table_properties.cell_values.iter().all(|x| x.1.success) {
                                    custom_event(GameTabEvents::FinishCurrentGame);
                                }
                            } else {
                                self.table_properties.last_error_cell = Some(ErrorCell {
                                    last_cell_index_on_error: current_cell_index,
                                    expires_at: current_time + 0.9,
                                });
                                custom_event(GameTabEvents::WrongCellClicked(cell_click_info));
                            }
                        }
                        current_cell_index += 1;
                    }
                    ui.end_row();
                }
            })
    }

    pub fn reset_error_cell(&mut self, current_time: f64) {
        if let Some(last_error_cell) = self.table_properties.last_error_cell.as_mut()
            && current_time > last_error_cell.expires_at
        {
            self.table_properties.last_error_cell = None;
        }
    }

    pub fn get_cell_color(&self, cell_value_properties: &CellProperties) -> Color32 {
        if cell_value_properties.success {
            Color32::ORANGE
        } else if self.table_properties.last_error_cell.is_some()
            && cell_value_properties.cell_index
                == self
                    .table_properties
                    .last_error_cell
                    .as_ref()
                    .unwrap()
                    .last_cell_index_on_error
        {
            Color32::RED
        } else {
            Color32::LIGHT_BLUE
        }
    }
}
