use noise::Simplex;

use starbloom_core_shared::prelude::*;

mod biome;

use crate::biome::*;

pub struct WorldgenServerPlugin;

impl Plugin<ServerPlugin> for WorldgenServerPlugin {
    fn create(&self, world: &mut World, _schedule: &mut Schedule) {
        world.insert_resource(WorldgenProvider::new(0));
    }
}

#[derive(Resource)]
pub struct WorldgenProvider {
    _biome_noise: Simplex,
    _biomes: std::collections::HashMap<&'static str, Biome>,
}

impl WorldgenProvider {
    fn new(seed: u32) -> Self {
        Self {
            _biome_noise: Simplex::new(seed),
            _biomes: std::collections::HashMap::new(),
        }
    }

    pub fn generate_chunk_data(
        &self,
        _chunk_pos: IVec2,
    ) -> [[u16; consts::CHUNK_DIM]; consts::CHUNK_DIM] {
        [[1; consts::CHUNK_DIM]; consts::CHUNK_DIM]
    }
}
