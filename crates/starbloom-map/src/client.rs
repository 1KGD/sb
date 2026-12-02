use crate::*;

pub struct MapClientPlugin;

impl Plugin<ClientPlugin> for MapClientPlugin {
    fn create(&self, world: &mut World, schedule: &mut Schedule) {
        schedule.add_systems((request_chunks, cull_chunks).in_set(ClientStep::UpdateMap));
        schedule.add_systems(render_chunks.in_set(ClientStep::RenderMap));
        world.insert_resource(Messages::<ChunkRequest>::default());
        world.insert_resource(ChunkManager::new());
    }
}

fn request_chunks(
    mut requests: MessageWriter<ChunkRequest>,
    main_camera: Res<MainCamera>,
    frame_data: Res<FrameData>,
    mut manager: ResMut<ChunkManager>,
) {
    let viewport: Rect = main_camera.viewport(frame_data.screen_size);

    let min: IVec2 = (viewport.min() / consts::CHUNK_SIZE).as_ivec2() - IVec2::ONE;
    let max: IVec2 = (viewport.max() / consts::CHUNK_SIZE).as_ivec2() + IVec2::ONE;

    for x in min.x..max.x {
        for y in min.y..max.y {
            let pos: IVec2 = ivec2(x, y);
            if !Chunk::from_pos(pos).should_be_culled(viewport) {
                if !manager.has_chunk(pos) {
                    requests.write(ChunkRequest(pos));
                    manager.add_chunk(pos);
                }
            }
        }
    }
}

fn cull_chunks(
    mut commands: Commands,
    chunks: Query<(Entity, &Chunk)>,
    frame_data: Res<FrameData>,
    main_camera: Res<MainCamera>,
    mut manager: ResMut<ChunkManager>,
) {
    let viewport: Rect = main_camera.viewport(frame_data.screen_size);
    for (entity, chunk) in chunks {
        if chunk.should_be_culled(viewport) {
            commands.entity(entity).despawn();
            manager.remove_chunk(chunk.pos);
        }
    }
}

fn render_chunks(
    query: Query<&Chunk>,
    tile_regestry: Res<TileRegestry>,
    main_camera: Res<MainCamera>,
    texture_regestry: NonSendMut<TextureRegestry>,
    mut renderer: NonSendMut<Renderer>,
) {
    for chunk in &query {
        if let Some(tiles) = chunk.tiles {
            for (x, row) in tiles.iter().enumerate() {
                for (y, tile_idx) in row.iter().enumerate() {
                    let tile = tile_regestry.get_tile_by_idx(tile_idx);
                    if let Some(texture) = tile.texture {
                        let pos: Vec2 = main_camera.world_to_screen(
                            vec2(x as f32, y as f32) * consts::TILE_SIZE + chunk.get_world_pos(),
                        );
                        renderer
                            .rect()
                            .texture(texture.resolve(&texture_regestry))
                            .size(vec2(consts::TILE_SIZE, consts::TILE_SIZE))
                            .at(pos);
                    }
                }
            }
        }
    }
}
