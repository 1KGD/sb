use crate::*;
use starbloom_worldgen::*;

pub struct MapServerPlugin;

impl Plugin<ServerPlugin> for MapServerPlugin {
    fn create(&self, _world: &mut World, schedule: &mut Schedule) {
        schedule.add_systems(spawn_requested_chunks.in_set(ServerStep::UpdateMap));
    }
}

fn spawn_requested_chunks(
    mut commands: Commands,
    mut requests: MessageReader<ChunkRequest>,
    worldgen_provider: NonSend<WorldgenProvider>,
) {
    for request in requests.read() {
        //debug!("Spawned chunk at {}", request.0);
        commands.spawn(Chunk {
            pos: request.0,
            tiles: Some(worldgen_provider.generate_chunk_data(request.0)),
        });
    }
    requests.clear();
}
