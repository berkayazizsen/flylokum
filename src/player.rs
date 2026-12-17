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
    pub face: bool,             // Player's face direction
    pub rect: Rect,             // Player's collide box
}

impl Player {
    pub async fn new() -> Player {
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

        let x = screen_width() / 2.0;
        let y = screen_height() / 2.0;
        let w = 16.0;
        let h = 16.0;

        let rect = Rect { x, y, w, h };

        Player {
            x,
            y,
            w,
            h,
            speed: 200.0,
            sprite: player_sprite,
            texture: player_texture,
            face: false,
            rect,
        }
    }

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
                self.sprite.update();
            } else {
                self.sprite.set_animation(0);
                self.sprite.update();
            }
        }

        self.rect.x = self.x;
        self.rect.y = self.y;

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
