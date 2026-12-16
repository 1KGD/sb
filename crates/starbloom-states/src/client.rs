use log::*;
use starbloom_base::*;
use starbloom_derive::*;

use crate::*;

#[derive(Resource, StateSetManager)]
pub struct ClientStateManager {
    state: ClientState,
}

impl ClientStateManager {
    fn new() -> Self {
        Self {
            state: ClientState::Bootstrap,
        }
    }
}

#[derive(SystemSet, Hash, Debug, PartialEq, Eq, Clone, Copy)]
pub enum ClientState {
    Bootstrap,
    Intro,
    MainMenu,
    Mainloop,
    PauseMenu,
}

pub struct ClientStepPlugin;

impl Plugin<ClientPlugin> for ClientStepPlugin {
    fn create(&self, _world: &mut World, schedule: &mut Schedule) {
        schedule.configure_sets(
            (
                ClientStep::Prepare,
                ClientStep::SyncMultiplayer,
                (ClientStep::UpdateMap),
                (
                    ClientStep::RenderMap,
                    ClientStep::RenderEntities,
                    ClientStep::RenderUI,
                )
                    .chain(),
                ClientStep::Cleanup,
            )
                .chain()
                .in_set(ClientState::Mainloop),
        );
    }
}

#[derive(SystemSet, Hash, Debug, PartialEq, Eq, Clone, Copy)]
pub enum ClientStep {
    Prepare,

    ProcessInput,
    SyncMultiplayer,
    UpdateMap,

    RenderMap,
    RenderEntities,
    //Add a RenderPost for post-processing effects (e.g. lighting) when I add them
    RenderUI,

    Cleanup,
}

pub struct ClientStatePlugin;

impl Plugin<ClientPlugin> for ClientStatePlugin {
    fn create(&self, world: &mut World, schedule: &mut Schedule) {
        let manager: ClientStateManager = ClientStateManager::new();
        manager.configure(schedule, ClientState::Bootstrap);
        manager.configure(schedule, ClientState::Intro);
        manager.configure(schedule, ClientState::MainMenu);
        manager.configure(schedule, ClientState::Mainloop);
        manager.configure(schedule, ClientState::PauseMenu);
        world.insert_resource(manager);
        schedule.add_systems(on_state_switch);
    }
}

fn on_state_switch(state_manager: Res<ClientStateManager>) {
    if state_manager.is_changed() {
        info!(
            "Switched CLIENT state to {:#?} within this frame",
            state_manager.state
        );
    }
}
