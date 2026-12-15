mod game_world;
mod player;

use std::vec;

use crate::game_world::*;
use crate::player::*;
use macroquad::prelude::*;

#[macroquad::main("Fly Lokum")]
async fn main() {
    set_pc_assets_folder("assets");
    let mut my_game_world = game_world::GameWorld {
        players: Vec::new(),
    };
    my_game_world.create_world().await;

    loop {
        clear_background(BLUE);
        my_game_world.update_world().await;
        next_frame().await
    }
}
