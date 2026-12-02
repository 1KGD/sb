use crate::*;

pub(crate) fn render_main_menu(ui: NonSend<Egui>, mut state_manager: ResMut<ClientStateManager>) {
    egui::Modal::new(egui::Id::unique("main_menu")).show(&ui, |ui: &mut egui::Ui| {
        ui.heading("STARBLOOM");

        // The play button
        if ui.button("Play").clicked() {
            state_manager.switch(ClientState::Mainloop);
        }

        // The exit button
        if ui.button("Exit").clicked() {
            panic!("Whoops... Well, it did exit...");
        }

        ui.group(|ui: &mut egui::Ui| {
            // The version number.
            ui.label(format!("v{VERSION}"));

            // A link to the github repository.
            let repo_url: &str = env!("CARGO_PKG_REPOSITORY");
            if ui.link(repo_url).clicked() {
                let _ = webbrowser::open(repo_url); // We don't care if this fails
            }
        });
    });
}
