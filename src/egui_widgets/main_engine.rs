use crate::egui_widgets::game_finish_popup::{GameFinishPopup, GameFinishPopupEvents};
use crate::egui_widgets::main_navigation::{MainNavigation, NavigationEvents, VisibleTab};
use crate::egui_widgets::schulte_grid_tab::{GameTabEvents, SchulteGridTab};
use crate::egui_widgets::scores_tab::ScoresTab;
//use crate::egui_widgets::settings_tab::{SettingsEvents, SettingsTab};
use crate::egui_widgets::settings_popup::{SettingsEvents, SettingsPopup};
use eframe::egui::{Context, Ui};
use eframe::{Frame, egui};

#[derive(Default)]
pub struct TheApp {
	main_navigation: MainNavigation,
	schulte_grid_tab: SchulteGridTab,
	visible_tab: VisibleTab,
	scores_tab: ScoresTab,
	game_finish_popup: GameFinishPopup,
	settings_popup: SettingsPopup,
}

impl eframe::App for TheApp {
	fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
		egui::CentralPanel::default().show_inside(ui, |ui| {
			self.main_navigation
				.generate_navigation_section(ui, &mut |nav_event| match nav_event {
					NavigationEvents::ClickedGameTab => {
						self.visible_tab = VisibleTab::Game;
					}
					NavigationEvents::ClickedScoresTab => {
						self.visible_tab = VisibleTab::Scores;
					}
					NavigationEvents::ClickedSettingsTab => {
						self.settings_popup.show_settings_popup = true;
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
					self.scores_tab.build_scores_section(ui);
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

		if self.settings_popup.show_settings_popup
			&& let Some(popup_event) = self.settings_popup.generate_settings_popup(ctx)
		{
			match popup_event {
				SettingsEvents::ChangeSchulteGrid(table_type) => {
					self.scores_tab.finished_current_game();
					self.schulte_grid_tab.reset_game_grid_with_table_type(table_type);
					self.settings_popup.show_settings_popup = false;
				}
				SettingsEvents::ChangeRedDotVisability(enabled_state) => {
					self.schulte_grid_tab.show_red_circle = enabled_state;
				}
			};
		}
	}
}
