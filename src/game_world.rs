/*
Copyright (C) 2026 Berkay Aziz Şen <berkayazizsen@gmail.com>

This file is part of Fly Lokum.

Fly Lokum is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Fly Lokum is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Fly Lokum. If not, see <https://www.gnu.org/licenses/>.
 */

use std::array;

use crate::player::{self, *};
use macroquad::experimental::animation::{AnimatedSprite, Animation};
use macroquad::prelude::*;

pub struct GameWorld {
    pub players: Vec<Player>,
}

impl GameWorld {
    pub async fn create_world(&mut self) {
        let player_texture: Texture2D = load_texture("images/lokum_sprite.png")
            .await
            .expect("Couldn't load file");
        build_textures_atlas();
        let mut player_sprite = AnimatedSprite::new(
            32,
            32,
            &[
                Animation {
                    name: "right_idle".to_string(),
                    row: 0,
                    frames: 1,
                    fps: 12,
                },
                Animation {
                    name: "left_idle".to_string(),
                    row: 1,
                    frames: 1,
                    fps: 12,
                },
                Animation {
                    name: "left".to_string(),
                    row: 0,
                    frames: 5,
                    fps: 12,
                },
                Animation {
                    name: "right".to_string(),
                    row: 1,
                    frames: 5,
                    fps: 12,
                },
            ],
            true,
        );

        let mut player = Player {
            x: screen_width() / 2.0,
            y: screen_height() / 2.0,
            w: 16.0,
            h: 16.0,
            speed: 200.0,
            sprite: player_sprite,
            texture: player_texture,
            face: false,
        };

        self.players.push(player);
    }

    pub async fn update_world(&mut self) {
        for player in &mut self.players {
            player.update_player();
        }
    }
}
