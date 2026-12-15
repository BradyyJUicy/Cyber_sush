use crate::ui::still_image::StillImage;
use macroquad::input::KeyCode;
use macroquad::prelude::*;

pub struct Player {
    image: StillImage,
    speed: f32,
    pub move_dir: Vec2,
    old_pos: Vec2,
    pub health: f32,
}

impl Player {
    pub async fn new(x: f32, y: f32, width: f32, height: f32, image_name: &str, stretch: bool, zoom: f32) -> Player {
        let image = StillImage::new(image_name, width, height, x, y, stretch, zoom).await;
        Player {
            image,
            speed: 7.0,
            move_dir: vec2(0.0, 0.0),
            old_pos: vec2(0.0, 0.0),
            health: 5.0
        }
    }

    pub fn get_image(&self) -> &StillImage {
        &self.image
    }
    pub fn draw(&self) {
        self.image.draw();
    }
    pub fn keypress(&mut self) {
        // direction to move in
        self.move_dir = vec2(0.0, 0.0);
        self.old_pos = vec2(self.image.get_x(), self.image.get_y());

        // keyboard input
        if is_key_down(KeyCode::W) {
            self.move_dir.y = -self.speed;
        }
        if is_key_down(KeyCode::S) {
            self.move_dir.y = self.speed;
        }
        if is_key_down(KeyCode::A) {
            self.move_dir.x = -self.speed;
        }
        if is_key_down(KeyCode::D) {
            self.move_dir.x = self.speed;
        }
        if self.move_dir.length() > 0.0 {
            self.move_dir = self.move_dir.normalize() * self.speed;
        }
    }

    pub fn move_player(&mut self) {
        self.image.set_x(self.get_image().get_x() + self.move_dir.x);
        self.image.set_y(self.get_image().get_y() + self.move_dir.y);
    }

    pub fn move_back_x(&mut self) {
        self.image.set_x(self.old_pos.x);
    }

    pub fn move_back_y(&mut self) {
        self.image.set_y(self.old_pos.y);
    }
    pub fn set_player_x(&mut self, x: f32) {
        self.image.set_x(x);
    }
    pub fn set_player_y(&mut self, y: f32) {
        self.image.set_y(y);
    }
    pub fn player_restrict(&mut self, min_x: f32, max_x: f32, min_y: f32, max_y: f32) {
        let player_x = self.image.get_x();
        let player_y = self.image.get_y();

        if player_x < min_x {
            self.image.set_x(min_x);
        } else if player_x > max_x {
            self.image.set_x(max_x);
        }

        if player_y < min_y {
            self.image.set_y(min_y);
        } else if player_y > max_y {
            self.image.set_y(max_y);
        }
    }

     pub fn get_health(&self) -> f32 {
        self.health
    }

    pub fn set_health(&mut self, health: f32) {
        self.health = health;
    }

    pub fn get_speed(&self) -> f32 {
        self.speed
    }
    pub fn get_move_dir(&self) -> Vec2 {
        self.move_dir
    }

    pub fn clear_player(&mut self) {
        self.image.clear();
    }

    // player.draw();
    // player.keypress();
    //     player.move_player();

    //     // collision code for every still image in the program
    //     if player.move_dir.x != 0.0 {
    //         lbl_inst.set_visible(false);
    //         if check_collision(player.get_image(), &maze, 1) {
    //             player.move_back_x();
    //         }
    //     }
    //     if player.move_dir.y != 0.0 {
    //         lbl_inst.set_visible(false);
    //         if check_collision(player.get_image(), &maze, 1) {
    //             player.move_back_y();
    //         }
    //     }
}
