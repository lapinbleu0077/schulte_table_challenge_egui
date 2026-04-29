pub mod egui_widgets;
mod engine;

use crate::egui_widgets::main_navigation::{MainNavigation, NavigationEvents, VisibleTab};
use crate::egui_widgets::schulte_grid::{GameTabEvents, SchulteGrid};
use crate::egui_widgets::scores_tab::ScoresTab;
use crate::egui_widgets::settings_section::{SettingsEvents, SettingsGroup};
use crate::engine::table::TableProperties;
use eframe::egui::Ui;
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
    schulte_grid: SchulteGrid,
    settings_group: SettingsGroup,
    visible_tab: VisibleTab,
    scores_tab: ScoresTab,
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
                    self.schulte_grid
                        .build_main_grid(ui, &mut |game_event| match game_event {
                            GameTabEvents::RightCellClicked(cell_click_info) => {
                                self.scores_tab.update_correct_score(
                                    cell_click_info.table_type,
                                    cell_click_info.cell_value,
                                );
                            }
                            GameTabEvents::WrongCellClicked(cell_click_info) => {
                                self.scores_tab.update_wrong_score(
                                    cell_click_info.table_type,
                                    cell_click_info.cell_value,
                                );
                            }
                            GameTabEvents::FinishCurrentGame => {
                                self.scores_tab.finished_current_game();
                            }
                        });
                }
                VisibleTab::Scores => {
                    self.scores_tab
                        .build_scores_section(ui, &mut |scores_tab_event| {});
                }
                VisibleTab::Settings => {
                    self.settings_group
                        .generate_settings_section(
                            ui,
                            &mut |settings_event| match settings_event {
                                SettingsEvents::ChangeSchulteGrid(table_type) => {
                                    self.schulte_grid.table_properties =
                                        TableProperties::new().table_type(table_type).build()
                                }
                            },
                        );
                }
            }
        });
    }
}
