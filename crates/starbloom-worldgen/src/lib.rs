use noise::{NoiseFn, Simplex};

use starbloom_core_shared::prelude::*;

mod biome;

use crate::biome::*;

pub struct WorldgenServerPlugin;

impl Plugin<ServerPlugin> for WorldgenServerPlugin {
    fn create(&self, world: &mut World, _schedule: &mut Schedule) {
        world.insert_non_send(WorldgenProvider::new(0));
    }
}

/// Provides the generated tile data for chunks.
pub struct WorldgenProvider {
    biome_noise: Simplex,
    _biomes: std::collections::HashMap<&'static str, Biome>,
}

impl WorldgenProvider {
    fn new(seed: u32) -> Self {
        Self {
            biome_noise: Simplex::new(seed),
            _biomes: std::collections::HashMap::new(),
        }
    }

    pub fn generate_chunk_data(
        &self,
        chunk_pos: IVec2,
    ) -> [[u16; consts::CHUNK_DIM]; consts::CHUNK_DIM] {
        let mut result: [[u16; consts::CHUNK_DIM]; consts::CHUNK_DIM] =
            [[0; consts::CHUNK_DIM]; consts::CHUNK_DIM];
        for x in 0..consts::CHUNK_DIM {
            for y in 0..consts::CHUNK_DIM {
                result[x][y] = (self.biome_noise.get([
                    (x as f64 + chunk_pos.x as f64 * consts::CHUNK_DIM as f64) / 300., // DANGER: BIG NUMBERS. Keep away from children.
                    (y as f64 + chunk_pos.y as f64 * consts::CHUNK_DIM as f64) / 300.,
                ]) * 3.)
                    .round() as u16;
            }
        }
        result
    }
}
