pub mod egui_widgets;
mod engine;

use crate::egui_widgets::game_finish_popup::{GameFinishPopup, GameFinishPopupEvents};
use crate::egui_widgets::main_navigation::{MainNavigation, NavigationEvents, VisibleTab};
use crate::egui_widgets::schulte_grid::{GameTabEvents, SchulteGridTab};
use crate::egui_widgets::scores_tab::ScoresTab;
use crate::egui_widgets::settings_section::{SettingsEvents, SettingsTab};
use eframe::egui::{Context, Ui};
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
		Box::new(|cc| {
			//setting the default item spacing
			let mut style = (*cc.egui_ctx.global_style()).clone();
			style.spacing.item_spacing = egui::vec2(10.0, 10.0);
			cc.egui_ctx.set_global_style(style);
			Ok(Box::<TheApp>::default())
		}),
	)
}

#[derive(Default)]
struct TheApp {
	main_navigation: MainNavigation,
	schulte_grid_tab: SchulteGridTab,
	settings_tab: SettingsTab,
	visible_tab: VisibleTab,
	scores_tab: ScoresTab,
	game_finish_popup: GameFinishPopup,
}

impl eframe::App for TheApp {
	fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
		egui::CentralPanel::default().show_inside(ui, |ui| {
			let _navigation_section =
				self.main_navigation
					.generate_navigation_section(ui, &mut |nav_event| match nav_event {
						NavigationEvents::ClickedGameTab => {
							self.visible_tab = VisibleTab::Game;
						}
						NavigationEvents::ClickedScoresTab => {
							self.visible_tab = VisibleTab::Scores;
						}
						NavigationEvents::ClickedSettingsTab => {
							self.visible_tab = VisibleTab::Settings;
						}
					});

			match self.visible_tab {
				VisibleTab::Game => {
					self.schulte_grid_tab
						.build_main_grid(ui, &mut |game_event| match game_event {
							GameTabEvents::RightCellClicked(cell_click_info) => {
								self.scores_tab
									.update_correct_score(cell_click_info.table_type, cell_click_info.cell_value);
							}
							GameTabEvents::WrongCellClicked(cell_click_info) => {
								self.scores_tab
									.update_wrong_score(cell_click_info.table_type, cell_click_info.cell_value);
							}
							GameTabEvents::ShowGameOverPopup => {
								self.game_finish_popup.show_finish_game_popup = true;
							}
						});
				}
				VisibleTab::Scores => {
					self.scores_tab.build_scores_section(ui, &mut |scores_tab_event| {});
				}
				VisibleTab::Settings => {
					self.settings_tab
						.generate_settings_section(ui, &mut |settings_event| match settings_event {
							SettingsEvents::ChangeSchulteGrid(table_type) => {
								self.scores_tab.finished_current_game();
								self.schulte_grid_tab.reset_game_grid_with_table_type(table_type);
							}
						});
				}
			}
		});
	}

	fn update(&mut self, ctx: &Context, _frame: &mut Frame) {
		//ctx.set_debug_on_hover(true);
		if self.game_finish_popup.show_finish_game_popup
			&& let Some(popup_event) = self.game_finish_popup.show_game_finish_popup(ctx)
		{
			match popup_event {
				GameFinishPopupEvents::StartAnotherGame => {
					self.schulte_grid_tab.reset_game_grid();
					self.scores_tab.finished_current_game();
					self.game_finish_popup.show_finish_game_popup = false;
				}
				GameFinishPopupEvents::ExitProgram => {
					ctx.send_viewport_cmd(egui::ViewportCommand::Close);
				}
			};
		}
	}
}
