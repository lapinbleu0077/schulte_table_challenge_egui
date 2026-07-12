use std::collections::HashMap;
use crate::game_engine::TableType;
use chrono::{Local, NaiveDateTime};
use eframe::egui;
use eframe::egui::Ui;
//use eframe::egui::ahash::HashMap;
use egui_extras::{Column, TableBuilder};

#[derive(Default)]
pub struct CellStats {
	pub times_clicked: u32,
}

pub struct ScoreRow {
	pub game_number: u32,
	pub table_type: TableType,
	pub score: u32,
	pub cell_stats: HashMap<u8, CellStats>,
	pub start_time: Option<NaiveDateTime>,
	pub finish_time: Option<NaiveDateTime>,
	pub is_ready: bool,
	pub won_game: bool,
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
			won_game: false,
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

	fn game_number(mut self, game_number: u32) -> Self {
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
	pub current_table_type: TableType,
	pub scores: HashMap<u32, ScoreRow>,
}

impl ScoresTab {
	pub fn build_scores_section(&mut self, ui: &mut Ui) {
		ui.set_width(ui.available_width());
		egui::Frame::new().inner_margin(10.0).show(ui, |ui| {
			if self.scores.is_empty() {
				ui.vertical_centered_justified(|ui| {
					ui.strong("No scores are available !");
				});
			} else {
				ui.vertical_centered_justified(|ui| {
					egui::ScrollArea::vertical().show(ui, |ui| {
						self.build_scores_table(ui);
					});
				});
				ui.vertical_centered(|ui| {
					ui.add_space(20.0);
					if ui.button("Clear Scores").clicked() {
						self.reset_all();
					}
				});
			}
		});
	}

	fn build_scores_table(&self, ui: &mut Ui) {
		TableBuilder::new(ui)
			.column(Column::initial(100.0))
			.column(Column::remainder().at_least(120.0))
			.column(Column::remainder().at_least(120.0))
			.column(Column::remainder().at_least(120.0))
			.column(Column::remainder().at_least(120.0))
			.column(Column::remainder().at_least(120.0))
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
				header.col(|ui| {
					ui.label("Won Game?");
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
						ui.label(self.game_duration(item));
					});
					row.col(|ui| {
						ui.label(if item.won_game { "Yes" } else { "No" });
					});
				})
			});
	}
	pub fn update_correct_score(&mut self, table_type: TableType, cell_value: u8) {
		self.current_table_type = table_type;
		let current_score_row = self.get_current_score_row();
		current_score_row.score += 1;
		let cell_stats = current_score_row.cell_stats.entry(cell_value).or_default();
		cell_stats.times_clicked += 1;
		self.update_game_won();
	}

	pub fn update_wrong_score(&mut self, table_type: TableType, cell_value: u8) {
		self.current_table_type = table_type;
		let current_score_row = self.get_current_score_row();
		let cell_stats = current_score_row.cell_stats.entry(cell_value).or_default();
		cell_stats.times_clicked += 1;
	}

	fn get_current_score_row(&mut self) -> &mut ScoreRow {
		self.scores.entry(self.current_score_position).or_insert(
			ScoreRow::new()
				.table_type(self.current_table_type)
				.game_number(self.current_score_position + 1)
				.build(),
		)
	}

	fn update_game_won(&mut self) {
		let current_game_row = self.get_current_score_row();
		current_game_row.won_game = current_game_row.score == current_game_row.table_type.total_cells() as u32;
	}

	pub fn finished_current_game(&mut self) {
		let current_score_row = self.get_current_score_row();
		current_score_row.finish_time = Some(Local::now().naive_local());
		self.current_score_position += 1;
	}

	pub fn game_duration(&self, score_row: &ScoreRow) -> String {
		match score_row.finish_time {
			None => "".to_string(),
			Some(finish_time) => {
				let duration_seconds = (finish_time
					- score_row.start_time.expect("Unable to get the start time for the row"))
				.num_seconds();
				let minutes = duration_seconds / 60;
				let seconds = duration_seconds % 60;
				format!("{:02}:{:02}", minutes, seconds)
			}
		}
	}

	fn reset_all(&mut self) {
		self.scores.clear();
		self.current_score_position = 0;
	}
}
