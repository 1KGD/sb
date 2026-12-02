#[cfg(feature = "client")]
use starbloom_core_client::prelude::*;
use starbloom_core_shared::prelude::*;
#[cfg(feature = "client")]
use starbloom_map::*;
use starbloom_tiles::*;
#[cfg(feature="server")]
use starbloom_worldgen::*;

use crate::entrypoint::player::*;

// The core plugins that both the client and server need, regardless of the presense of the other.
const CORE_SHARED_PLUGINS: &'static [&dyn Plugin<SharedPlugin>] = &[&DefaultTilePlugin];

// The core plugins that should only exist in a build with a client
#[cfg(feature = "client")]
const CORE_CLIENT_PLUGINS: &'static [&dyn Plugin<ClientPlugin>] = &[
    &ClientStatePlugin,
    &BootstrapPlugin,
    &ClientStepPlugin,
    &CameraPlugin,
    &InputPlugin,
    &PlayerClientPlugin,
    &MapClientPlugin,
    #[cfg(feature = "multiplayer")]
    &starbloom_networking::ClientNetworkingPlugin,
    #[cfg(feature = "intro")]
    &starbloom_intro::IntroPlugin,
    &starbloom_menus::MenusPlugin,
];

// The cor plugins that should only exist in a build with a server (does not have to be networked)
#[cfg(feature = "server")]
const CORE_SERVER_PLUGINS: &'static [&dyn Plugin<ServerPlugin>] = &[
    &PlayerServerPlugin,
    &MapServerPlugin,
    &WorldgenServerPlugin,
    #[cfg(feature = "remote_host")]
    &starbloom_networking::ServerNetworkingPlugin,
];

#[allow(unreachable_code)]
pub fn main() {
    let modded: bool = false;

    // Setup the wasm-specific env with the logger and panic hook.
    #[cfg(feature = "web")]
    {
        use std::panic;

        wasm_logger::init(
            wasm_logger::Config::new(if cfg!(feature = "debug_logging") {
                Level::Debug
            } else {
                Level::Info
            })
            .module_prefix("starbloom"),
        );
        panic::set_hook(Box::new(|info: &panic::PanicHookInfo| {
            console_error_panic_hook::hook(&info);
            // A totally sane number of unwrap calls
            let element = web_sys::window()
                .unwrap()
                .document()
                .unwrap()
                .get_element_by_id(&"panic-message-message")
                .unwrap();
            element.set_inner_html(&info.to_string());
        }));
    }

    // Configure the native logger.
    #[cfg(feature = "env_logger")]
    env_logger::builder()
        .format_timestamp(None)
        .filter(
            Some("starbloom"),
            if cfg!(feature = "debug_logging") {
                LevelFilter::Debug
            } else {
                LevelFilter::Info
            },
        )
        .init();

    info!("STARBLOOM v{}", VERSION);

    // Init ECS.
    let mut world: World = World::new();
    let mut schedule: Schedule = Schedule::default();

    for plugin in CORE_SHARED_PLUGINS {
        plugin.create(&mut world, &mut schedule);
    }

    #[cfg(feature = "client")]
    for plugin in CORE_CLIENT_PLUGINS {
        plugin.create(&mut world, &mut schedule);
    }

    #[cfg(feature = "server")]
    for plugin in CORE_SERVER_PLUGINS {
        plugin.create(&mut world, &mut schedule);
    }

    // If dedicated server, launch.
    #[cfg(not(feature = "client"))]
    #[cfg(feature = "remote_host")]
    crate::server::main(world, schedule, modded);

    // Otherwise, start the client.
    #[cfg(feature = "client")]
    crate::entrypoint::client::main(world, schedule, modded);
}
