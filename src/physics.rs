/*
Copyright (C) 2026 Berkay Aziz Şen <berkayazizsen@gmail.com>

This file is part of Fly Lokum.

Fly Lokum is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Fly Lokum is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Fly Lokum. If not, see <https://www.gnu.org/licenses/>.
 */

use macroquad::time::get_frame_time;

pub struct PhysicalObject {
    pub vy: f32,
    pub vx: f32,
    pub on_ground: bool,
    pub on_wall: bool,
    pub x: f32,
    pub y: f32,
}

impl PhysicalObject {
    pub fn new(x: f32, y: f32) -> PhysicalObject {
        PhysicalObject {
            vy: 0.0,
            vx: 0.0,
            on_ground: false,
            on_wall: false,
            x: x,
            y: y,
        }
    }

    pub fn update_physics(&mut self) {
        let delta_time = get_frame_time();
        self.x += self.vx * delta_time;
        self.y += self.vy * delta_time;

        if self.on_ground == false {
            self.vy += 800.0 * delta_time;
        } else {
            self.vy = 0.0;
        }
    }
}
