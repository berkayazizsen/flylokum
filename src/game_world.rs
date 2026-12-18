/*
Copyright (C) 2026 Berkay Aziz Şen <berkayazizsen@gmail.com>

This file is part of Fly Lokum.

Fly Lokum is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Fly Lokum is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Fly Lokum. If not, see <https://www.gnu.org/licenses/>.
 */

use crate::objects::*;
use crate::player::*;
use macroquad::input;
use macroquad::input::KeyCode::Left;
use macroquad::input::KeyCode::Right;
use macroquad::prelude::*;

pub struct GameWorld {
    pub player: Player,
    pub objects: Vec<Object>,
}

impl GameWorld {
    pub async fn create_world(&mut self) {}

    pub async fn update_world(&mut self) {
        self.player.update_player();

        for object in &mut self.objects {
            object.draw();
            if self.player.rect.overlaps(&object.rect) {
                if self.player.physics.y + self.player.h <= object.y + 10.0 {
                    self.player.physics.on_ground = true;
                } else {
                    if is_key_down(Right) {
                        self.player.physics.x = object.x - self.player.w;
                    } else if is_key_down(Left) {
                        self.player.physics.x = object.x + object.w;
                    }
                    self.player.physics.on_ground = false;
                }
            } else {
                self.player.physics.on_ground = false;
            }
        }
    }
}
