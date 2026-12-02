use starbloom_core_shared::prelude::*;
use starbloom_tiles::*;

/// A section of the world.
#[derive(Component, Default)]
pub struct Chunk {
    pub(crate) pos: IVec2,
    pub(crate) tiles: Option<[[TileRepr; consts::CHUNK_DIM]; consts::CHUNK_DIM]>,
}

impl Chunk {
    pub(crate) fn from_pos(pos: IVec2) -> Self {
        Self { pos, tiles: None }
    }

    pub(crate) fn get_world_pos(&self) -> Vec2 {
        self.pos.as_vec2() * consts::CHUNK_SIZE
    }

    #[sided(Client)]
    pub(crate) fn get_bounding_rect(&self) -> Rect {
        Rect::new(self.get_world_pos(), Vec2::splat(consts::CHUNK_SIZE))
    }

    #[sided(Client)]
    pub(crate) fn should_be_culled(&self, viewport: Rect) -> bool {
        let viewport_with_margins: Rect = Rect::new(
            viewport.position - Vec2::splat(consts::CHUNK_SIZE),
            viewport.size + Vec2::splat(consts::CHUNK_SIZE),
        );
        for vert in self.get_bounding_rect().corners() {
            if viewport_with_margins.contains(vert) {
                return false;
            }
        }
        true
    }
}
