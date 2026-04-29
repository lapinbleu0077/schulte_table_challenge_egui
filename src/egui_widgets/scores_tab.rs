use std::cmp::min;
use crate::engine::TableType;
use chrono::{Local, NaiveDateTime};
use eframe::egui;
use eframe::egui::Ui;
use eframe::egui::ahash::HashMap;
use eframe::egui::ecolor::gamma_from_linear;
use egui_extras::{Column, TableBuilder};

#[derive(Default)]
pub struct CellStats {
    pub times_clicked: u32,
}

pub struct ScoreRow {
    pub game_number: u16,
    pub table_type: TableType,
    pub score: u32,
    pub cell_stats: HashMap<u8, CellStats>,
    pub start_time: Option<NaiveDateTime>,
    pub finish_time: Option<NaiveDateTime>,
    pub is_ready: bool,
}

impl Default for ScoreRow {
    fn default() -> Self {
        Self {
            game_number: 1,
            table_type: Default::default(),
            score: 0,
            cell_stats: Default::default(),
            start_time: None,
            finish_time: None,
            is_ready: false,
        }
    }
}

impl ScoreRow {
    fn new() -> Self {
        Self {
            start_time: Some(Local::now().naive_local()),
            game_number: 1,
            is_ready: true,
            ..ScoreRow::default()
        }
    }

    fn game_number(mut self, game_number: u16) -> Self {
        self.game_number = game_number;
        self.is_ready = false;
        self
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
    pub current_score_position: u32,
    pub scores: HashMap<u32, ScoreRow>,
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
        ui.vertical_centered(|ui| {
            if self.scores.is_empty() {
                ui.strong("No scores are available !");
            } else {
                TableBuilder::new(ui)
                    .column(Column::initial(100.0))
                    .column(Column::initial(100.0))
                    .column(Column::initial(100.0))
                    .column(Column::initial(100.0))
                    .column(Column::initial(100.0))
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .header(20.0, |mut header| {
                        header.col(|ui| {
                            ui.label("Game #");
                        });
                        header.col(|ui| {
                            ui.label("Game Type");
                        });
                        header.col(|ui| {
                            ui.label("Start Time");
                        });
                        header.col(|ui| {
                            ui.label("End Time");
                        });
                        header.col(|ui| {
                            ui.label("Duration");
                        });
                    })
                    .body(|body| {
                        let row_height = 25.0;
                        body.rows(row_height, self.scores.len(), |mut row| {
                            let index = row.index() as u32;
                            let item = &self.scores[&index];
                            row.col(|ui| {
                                ui.label(item.game_number.to_string());
                            });
                            row.col(|ui| {
                                ui.label(item.table_type.to_string());
                            });
                            row.col(|ui| {
                                ui.label(
                                    item.start_time
                                        .expect("Unable to get the start time for the row")
                                        .format("%H:%M:%S")
                                        .to_string(),
                                );
                            });

                            row.col(|ui| match item.finish_time {
                                None => {
                                    ui.label("");
                                }
                                Some(finish_time) => {
                                    ui.label(finish_time.format("%H:%M:%S").to_string());
                                }
                            });

                            row.col(|ui| {
                                ui.label(self.game_duration(&item));
                            });
                        })
                    });
            }
        })
    }

    pub fn update_correct_score(&mut self, table_type: TableType, cell_value: u8) {
        let current_score_row = self
            .scores
            .entry(self.current_score_position)
            .or_insert(ScoreRow::new().table_type(table_type).build());
        current_score_row.score += 1;
        current_score_row
            .cell_stats
            .entry(cell_value)
            .or_insert(CellStats::default());
    }

    pub fn update_wrong_score(&mut self, table_type: TableType, cell_value: u8) {
        let current_score_row = self
            .scores
            .entry(self.current_score_position)
            .or_insert(ScoreRow::new().table_type(table_type).build());
        let cell_stats = current_score_row
            .cell_stats
            .entry(cell_value)
            .or_insert(CellStats::default());
        cell_stats.times_clicked += 1;
    }

    pub fn finished_current_game(&mut self) {
        let current_score_row = self
            .scores
            .get_mut(&self.current_score_position).expect("Unable to get the current score");

        current_score_row.finish_time = Some(Local::now().naive_local());
        self.current_score_position += 1;
    }

    pub fn game_duration(&self, score_row: &ScoreRow) -> String {
        match score_row.finish_time {
            None => {
                "".to_string()
            }
            Some(finish_time) => {
                let duration_seconds = (finish_time - score_row.start_time.unwrap()).num_seconds();
                let minutes = duration_seconds / 60;
                let seconds = duration_seconds % 60;
                format!("{:02}:{:02}",minutes, seconds)
            }
        }
    }
}
