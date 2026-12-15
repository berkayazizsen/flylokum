/*
Copyright (C) 2026 Berkay Aziz Şen <berkayazizsen@gmail.com>

This file is part of Fly Lokum.

Fly Lokum is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Fly Lokum is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Fly Lokum. If not, see <https://www.gnu.org/licenses/>.
 */

use macroquad::experimental::animation::{AnimatedSprite, Animation};
use macroquad::prelude::*;

// Defining Player
pub struct Player {
    pub x: f32,                 // Player's x location
    pub y: f32,                 // Player's y location
    pub w: f32,                 // Player's width
    pub h: f32,                 // Player's height
    pub sprite: AnimatedSprite, // Player's sprite
    pub texture: Texture2D,     // Player's texture
    pub speed: f32,             // Player's speed
    pub face: bool,
}

impl Player {
    pub fn update_player(&mut self) {
        let delta_time = get_frame_time();

        // Get input and update movement
        if is_key_down(KeyCode::Right) {
            self.x += self.speed * delta_time;
            self.sprite.set_animation(2);
            self.sprite.update();
            self.face = false;
        } else if is_key_down(KeyCode::Left) {
            self.x -= self.speed * delta_time;
            self.sprite.set_animation(3);
            self.face = true;
            self.sprite.update();
        } else {
            if self.face == true {
                self.sprite.set_animation(1);
            } else {
                self.sprite.set_animation(0);
            }
        }

        // Draw player
        let player_frame = self.sprite.frame();
        draw_texture_ex(
            &self.texture,
            self.x - player_frame.dest_size.x,
            self.y - player_frame.dest_size.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(player_frame.dest_size * 2.0),
                source: Some(player_frame.source_rect),
                ..Default::default()
            },
        );
    }
    //pub fn kill_player(&self) {}
}
