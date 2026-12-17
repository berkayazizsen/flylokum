/*
Copyright (C) 2026 Berkay Aziz Şen <berkayazizsen@gmail.com>

This file is part of Fly Lokum.

Fly Lokum is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Fly Lokum is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Fly Lokum. If not, see <https://www.gnu.org/licenses/>.
 */

use macroquad::prelude::*;
use macroquad::texture::Texture2D;

pub struct Object {
    texture: Texture2D,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rect: Rect,
}

impl Object {
    pub async fn new(texture: String, x: f32, y: f32, w: f32, h: f32) -> Object {
        let object_texture: Texture2D = load_texture(&texture).await.expect("Couldn't load file");
        build_textures_atlas();

        let rect = Rect { x, y, w, h };

        Object {
            texture: object_texture,
            x,
            y,
            w,
            h,
            rect,
        }
    }

    pub fn draw(&self) {
        draw_texture_ex(
            &self.texture,
            self.x,
            self.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(self.w, self.h)),
                ..Default::default()
            },
        );
    }
}
