pub mod egui_widgets;
mod engine;

use crate::egui_widgets::schulte_grid::SchulteGrid;
use eframe::egui::Ui;
use eframe::{Frame, egui};
use std::default::Default;
use crate::egui_widgets::main_navigation::MainNavigation;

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
}

impl eframe::App for TheApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let _navigation_section = self.main_navigation.generate_navigation_section(ui);
            let _grid_response = self.schulte_grid.build_main_grid(ui);
        });
    }
}
