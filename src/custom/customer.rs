use crate::ui::still_image::StillImage;
use macroquad::prelude::*;
use macroquad::time::get_frame_time;

pub struct Customer {
    image: StillImage,
    speed: f32,
    pub move_dir: Vec2,
    old_pos: Vec2,
    patience: f32,
}

impl Customer {
    pub fn new(image: StillImage, move_dir: Vec2, patience: f32) -> Customer {
        Customer {
            image,
            speed: 2.0,
            move_dir: Vec2::ZERO,
            old_pos: Vec2::ZERO,
            patience,
        }
    }

    pub fn draw(&self) {
        self.image.draw();
    }

    pub fn get_image(&self) -> &StillImage {
        &self.image
    }

    pub fn get_x(&self) -> f32 {
        self.image.get_x()
    }

    pub fn get_y(&self) -> f32 {
        self.image.get_y()
    }

    pub fn set_move_dir(&mut self, dir: Vec2) {
        self.move_dir = dir;
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    pub fn set_x(&mut self, x: f32) {
        self.image.set_x(x);
    }

    pub fn set_y(&mut self, y: f32) {
        self.image.set_y(y);
    }

    pub fn customer_speed(&self) -> f32 {
        self.speed.clone()
    }

    pub fn patience_timer(&mut self) {
        let mut timer = 0.0_f32;
        let mut seconds_elapsed = 0.0_f32;

        timer += get_frame_time();
        if timer >= 1.0 {
            seconds_elapsed -= 1.0;
            timer == 1.0;
        }
    }
    pub fn get_patience(&self) -> f32 {
        self.patience
    }

    pub fn set_patience(&mut self, new_patience: f32) {
        self.patience = new_patience;
    }

    pub fn patience_decrease(&mut self, amount: f32) {
        self.patience -= amount;
    }

    pub fn get_old_pos(&self) -> Vec2 {
        self.old_pos
    }

    pub fn update_position(&mut self) {
        self.old_pos = Vec2::new(self.image.get_x(), self.image.get_y());
        let new_x = self.old_pos.x + self.move_dir.x * self.speed;
        let new_y = self.old_pos.y + self.move_dir.y * self.speed;
        self.image.set_x(new_x);
        self.image.set_y(new_y);
    }
}
