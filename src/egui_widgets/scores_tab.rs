use crate::egui_widgets::settings_section::SettingsEvents;
use crate::engine::TableType;
use chrono::{Local, NaiveDateTime};
use eframe::egui;
use eframe::egui::Ui;
use eframe::egui::ahash::HashMap;

#[derive(Default)]
pub struct CellStats {
    pub times_clicked: u32
}

#[derive(Default)]
pub struct ScoreRow {
    pub table_type: TableType,
    pub score: u32,
    pub cell_stats: HashMap<u8, CellStats>,
    pub start_time: Option<NaiveDateTime>,
    pub finish_time: Option<NaiveDateTime>,
    pub is_ready: bool,
}

impl ScoreRow {
    fn new() -> Self {
        Self {
            start_time: Some(Local::now().naive_local()),
            is_ready: true,
            ..Self::default()
        }
    }
    fn table_type(mut self, table_type: TableType) -> Self {
        self.table_type = table_type;
        self.is_ready = false;
        self
    }

    fn build(mut self) -> Self {
        self.is_ready = true;
        self
    }
}

#[derive(Default)]
pub struct ScoresTab {
    pub current_score_position: u8,
    pub scores: HashMap<u8, ScoreRow>,
}

pub enum ScoresTabEvents {}

impl ScoresTab {
    pub fn build_scores_section<F>(
        &mut self,
        ui: &mut Ui,
        custom_event: &mut F,
    ) -> egui::response::InnerResponse<()>
    where
        F: FnMut(ScoresTabEvents),
    {
        let spacing = ui.spacing().item_spacing;
        egui::Grid::new("scores_section")
            .spacing(spacing)
            .num_columns(1)
            .show(ui, |ui| {
                if self.scores.is_empty() {
                    ui.strong("No scores are available !");
                } else {
                    
                }
            })
    }
    pub fn update_correct_score(&mut self, table_type: TableType, cell_value: u8) {
        let current_score_row = self.scores.entry(self.current_score_position).or_insert(ScoreRow::new().table_type(table_type).build());
        current_score_row.score += 1;
        current_score_row.cell_stats.entry(cell_value).or_insert(CellStats::default());
    }

    pub fn update_wrong_score(&mut self, table_type: TableType, cell_value: u8) {
        let current_score_row = self.scores.entry(self.current_score_position).or_insert(ScoreRow::new().table_type(table_type).build());
        let cell_stats = current_score_row.cell_stats.entry(cell_value).or_insert(CellStats::default());
        cell_stats.times_clicked += 1;
    }
}
