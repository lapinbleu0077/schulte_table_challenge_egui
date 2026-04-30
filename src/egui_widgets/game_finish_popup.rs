use eframe::egui;
use eframe::egui::Context;

pub enum GameFinishPopupEvents {
	StartAnotherGame,
	ExitProgram,
}

#[derive(Default)]
pub struct GameFinishPopup {
	pub show_finish_game_popup: bool,
}

impl GameFinishPopup {
	pub fn show_game_finish_popup(&self, ctx: &Context) -> Option<GameFinishPopupEvents> {
		let mut return_state: Option<GameFinishPopupEvents> = None;

		egui::Window::new("Game Over")
			.collapsible(false)
			.resizable(false)
			.anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
			.show(ctx, |ui| {
				ui.label("Congrats, you win ! Do you want to start over or exit ? ");
				ui.horizontal(|ui| {
					if ui.button("Start Over").clicked() {
						return_state = Some(GameFinishPopupEvents::StartAnotherGame);
					}

					if ui.button("Exit Game").clicked() {
						return_state = Some(GameFinishPopupEvents::ExitProgram);
					}
				})
			});

		return_state
	}
}
