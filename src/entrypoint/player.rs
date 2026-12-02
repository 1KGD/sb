use naia_shared::Replicate;
#[sided(Client)]
use starbloom_core_client::prelude::*;
use starbloom_core_shared::prelude::*;

use egor::math::Rect;

// How fast the player moves, in world pixels/sec
#[sided(Client)]
const PLAYER_SPEED: f32 = 200.;

// The font size of remote player names
#[sided(Client)]
const PLAYER_NAME_FNT_SIZE: f32 = 16.;

#[derive(Component, Default, Replicate)]
#[require(Position)]
pub struct Player;

#[derive(Component, Default)]
#[require(Player)]
pub struct LocalPlayer;

#[sided(Client)]
#[derive(Component, Default)]
#[require(Player)]
pub struct RemotePlayer {
    pub name: String,
}

#[sided(Client)]
pub struct PlayerClientPlugin;

#[sided(Server)]
pub struct PlayerServerPlugin;

// The handle for the player texture asset.
#[sided(Client)]
#[derive(Component, Debug, Clone, Copy)]
struct PlayerTexture;

#[sided(Client)]
impl Plugin<ClientPlugin> for PlayerClientPlugin {
    fn create(&self, world: &mut World, schedule: &mut Schedule) {
        declare_texture_asset(
            world,
            include_bytes!("../../assets/debug.png"),
            PlayerTexture,
        );
        schedule.add_systems(update_local_player.in_set(ClientStep::ProcessInput));
        schedule.add_systems(
            (render_players, render_player_names)
                .chain()
                .in_set(ClientStep::RenderEntities),
        );
    }
}

#[sided(Server)]
impl Plugin<ServerPlugin> for PlayerServerPlugin {
    fn create(&self, world: &mut World, _schedule: &mut Schedule) {
        world.spawn(LocalPlayer::default());
    }
}

// Draw all the players (local and remote)
#[sided(Client)]
fn render_players(
    query: Query<&Position, With<Player>>,
    texture: Single<&TextureAsset, With<PlayerTexture>>,
    texture_regestry: NonSendMut<TextureRegestry>,
    main_camera: Res<MainCamera>,
    mut renderer: NonSendMut<Renderer>,
) {
    for pos in query {
        renderer
            .rect()
            .texture(texture.resolve(&texture_regestry))
            .pivot(Pivot::Center)
            .size(Vec2::splat(16.))
            .at(main_camera.world_to_screen(**pos));
    }
}

// Draw the remote player names.
#[sided(Client)]
fn render_player_names(
    query: Query<(&Position, &RemotePlayer), With<Player>>,
    main_camera: Res<MainCamera>,
    mut renderer: NonSendMut<Renderer>,
) {
    for (pos, remote) in query {
        let rect: Rect = Rect::new(
            main_camera.world_to_screen(**pos)
                - vec2(renderer.screen_size().x / 2., renderer.screen_size().y)
                - vec2(0., 10.),
            renderer.screen_size(),
        );
        renderer
            .text(&remote.name)
            .in_rect(rect, Align::BottomCenter)
            .font("Pixelify Sans".to_owned())
            .size(PLAYER_NAME_FNT_SIZE);
    }
}

// TODO: move the player movement to the server, with client-side prediction.
#[sided(Client)]
fn update_local_player(
    mut query: Query<&mut Position, With<LocalPlayer>>,
    mut main_camera: ResMut<MainCamera>,
    input: Res<InputCtx>,
    frame_data: Res<FrameData>,
) {
    if let Ok(mut pos) = query.single_mut() {
        let mut motion: Vec2 = Vec2::ZERO;

        if input.action_held(Action::Down) {
            motion.y += 1.;
        }

        if input.action_held(Action::Up) {
            motion.y -= 1.;
        }

        if input.action_held(Action::Left) {
            motion.x -= 1.;
        }

        if input.action_held(Action::Right) {
            motion.x += 1.;
        }

        // Don't use an expensive square root if you don't need it.
        if motion.distance_squared(Vec2::ZERO) != 0. {
            **pos = **pos + motion.normalize() * PLAYER_SPEED * frame_data.delta;
        }

        main_camera.center(**pos, frame_data.screen_size);
    }
}
