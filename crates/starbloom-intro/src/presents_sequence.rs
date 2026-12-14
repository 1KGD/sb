use crate::*;

#[sided(Client)]
const SEQUENCE_TIME: f32 = 7.;

#[sided(Client)]
const TEXT: &'static str = include_str!("../../../Cargo.toml"); // Rule of cool

#[sided(Client)]
pub(crate) struct PresentsSequencePlugin;

#[sided(Client)]
impl Plugin<ClientPlugin> for PresentsSequencePlugin {
    fn create(&self, _world: &mut World, schedule: &mut Schedule) {
        schedule.add_systems(
            all_the_text_stuff_in_one_system
                .in_set(IntroState::Presents)
                .after(clear_background),
        );
    }
}

#[sided(Client)]
fn all_the_text_stuff_in_one_system(
    mut renderer: NonSendMut<Renderer>,
    mut progress: Local<f32>,
    mut manager: ResMut<IntroStateManager>,
    frame_data: Res<FrameData>,
) {
    *progress += frame_data.delta / SEQUENCE_TIME;
    if let Some(text) = TEXT
        .chars()
        .collect::<Vec<char>>()
        .get(
            ((*progress * TEXT.chars().count() as f32) - 1000.).max(0.) as usize
                ..(*progress * TEXT.chars().count() as f32) as usize,
        )
        .map(|t: &[char]| t.iter().collect::<String>())
    {
        renderer
            .text(&text)
            .color(Color::GREEN)
            .size(3.)
            .font("Pixelify Sans")
            .filter(TextureFilter::Nearest);

        if *progress > 0.3 {
            renderer
                .text("John Schiefelbein")
                .color(Color::WHITE)
                .font("Pixelify Sans")
                .filter(TextureFilter::Nearest)
                .in_rect(
                    Rect::new(
                        Vec2::ZERO,
                        vec2(frame_data.screen_size.x, frame_data.screen_size.y / 2.),
                    ),
                    Align::BottomCenter,
                );
        }

        if *progress > 0.6 {
            renderer
                .text("Presents")
                .color(Color::WHITE)
                .font("Pixelify Sans")
                .filter(TextureFilter::Nearest)
                .in_rect(
                    Rect::new(
                        vec2(0., frame_data.screen_size.y / 2.),
                        vec2(frame_data.screen_size.x, frame_data.screen_size.y / 2.),
                    ),
                    Align::TopCenter,
                );
        }
    } else {
        manager.switch(IntroState::Title);
    }
}
