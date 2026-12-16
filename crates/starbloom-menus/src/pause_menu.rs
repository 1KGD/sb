use crate::*;

pub(crate) fn render_pause_menu(ui: NonSend<Egui>, mut state_manager: ResMut<ClientStateManager>) {
    egui::Modal::new(egui::Id::unique("main_menu")).show(&ui, |ui: &mut egui::Ui| {
        ui.heading("PAUSED");

        if ui.button("Resume").clicked() {
            state_manager.switch(ClientState::Mainloop);
        }

        if ui.button("Exit").clicked() {
            panic!("Whoops... Well, it did exit...");
        }
    });
}

pub(crate) fn pause_menu_toggle(
    input: Res<InputCtx>,
    mut state_manager: ResMut<ClientStateManager>,
) {
    if input.action_held(Action::Pause) {
        state_manager.switch(ClientState::PauseMenu);
    }
}
