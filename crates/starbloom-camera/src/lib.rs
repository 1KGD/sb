use bevy_ecs::prelude::*;
use egor::render::*;
use starbloom_base::*;

pub struct CameraPlugin;

impl Plugin<ClientPlugin> for CameraPlugin {
    fn create(&self, _world: &mut World, _schedule: &mut Schedule) {}
}

#[derive(Resource)]
pub struct MainCamera(Camera);

impl MainCamera {
    pub fn new(camera: Camera) -> Self {
        Self(camera)
    }
}

impl std::ops::Deref for MainCamera {
    type Target = Camera;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for MainCamera {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
