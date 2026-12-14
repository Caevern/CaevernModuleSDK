#[link(wasm_import_module = "env")]
unsafe extern "C" {
    #[link_name = "connect"]
    fn game_connect(world: u32);

    #[link_name = "cache_world"]
    fn game_cache_world(world: u32);

    #[link_name = "is_world_cached"]
    fn game_is_world_cached(world: u32) -> u32;
}

pub fn connect(world: usize) {
    unsafe {
        game_connect(world as u32);
    }
}

pub fn cache_world(world: usize) {
    unsafe {
        game_cache_world(world as u32);
    }
}

pub fn is_world_cached(world: usize) -> bool {
    unsafe { game_is_world_cached(world as u32) == 1 }
}
