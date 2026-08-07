pub mod egui_widgets;
mod game_engine;

use crate::egui_widgets::main_engine::TheApp;
use eframe::egui;
use std::default::Default;

fn main() -> eframe::Result {
	let options = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
		..Default::default()
	};

	eframe::run_native(
		format!("Schulte Table Challenge ({}) by {}", env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_AUTHORS")).as_str(),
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
