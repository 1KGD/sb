use bevy_ecs::{prelude::*, system::SystemParam};

use crate::prelude::*;

#[derive(SystemParam)]
pub struct ClientCtx<'w> {
    pub camera: Res<'w, MainCamera>,
    pub frame: Res<'w, FrameData>,
    pub input: Res<'w, InputCtx>,
}

#[derive(SystemParam)]
pub struct MutClientCtx<'w> {
    pub camera: ResMut<'w, MainCamera>,
    pub frame: Res<'w, FrameData>,
    pub input: Res<'w, InputCtx>,
}
