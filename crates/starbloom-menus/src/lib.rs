use starbloom_core_client::prelude::*;
use starbloom_core_shared::prelude::*;

mod main_menu;
mod pause_menu;

use main_menu::*;
use pause_menu::*;

pub struct MenusPlugin;

impl Plugin<ClientPlugin> for MenusPlugin {
    fn create(&self, _world: &mut World, schedule: &mut Schedule) {
        schedule.add_systems(render_main_menu.in_set(ClientState::MainMenu));
        //schedule.add_systems(render_pause_menu.in_set(ClientState::PauseMenu));

        //schedule.add_systems(pause_menu_toggle.in_set(ClientState::Mainloop));
    }
}
