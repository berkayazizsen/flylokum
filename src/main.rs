/*
Copyright (C) 2026 Berkay Aziz Şen <berkayazizsen@gmail.com>

This file is part of Fly Lokum.

Fly Lokum is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Fly Lokum is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Fly Lokum. If not, see <https://www.gnu.org/licenses/>.
 */

mod game_world;
mod objects;
mod physics;
mod player;

use std::vec;

use crate::game_world::*;
use crate::player::*;
use macroquad::prelude::*;

#[macroquad::main("Fly Lokum")]
async fn main() {
    set_pc_assets_folder("assets");
    let mut player = Player::new().await;
    let mut my_game_world = game_world::GameWorld {
        player: player,
        objects: Vec::new(),
    };
    my_game_world.create_world().await;

    loop {
        clear_background(BLUE);
        my_game_world.update_world().await;
        next_frame().await
    }
}
