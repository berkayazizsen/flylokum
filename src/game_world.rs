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
