
use macroquad::time::get_frame_time;
use macroquad::prelude::*;


pub struct Delivery {
    pub income: f64,
    pub income_per_second: f64,
    tick_timer: f32,
    tick_interval: f32,
    elapsed: f32,
}

impl Delivery {
    pub async fn new(income: f64, starting_rate: f64) -> Delivery {
        Delivery {
            income: income,
            income_per_second: starting_rate,
            tick_timer: 0.0,
            tick_interval: 1.0, // Payout every 1.0 second
            elapsed: 0.0,
        }
    }

    pub fn update_tick(&mut self, delta_time: f32) -> bool {
        self.tick_timer += delta_time;
        
        if self.tick_timer >= self.tick_interval {
            // Subtract interval instead of resetting to 0.0 to preserve leftover time
            self.tick_timer -= self.tick_interval; 
            self.income += self.income_per_second * (self.tick_interval as f64);
            return true; // Returns true on frames where a payout occurred
        }
        false
    }

     pub fn update(&mut self, delta_time: f32) {
        self.elapsed += delta_time;

        let mut timer = 0.0_f32;
        let mut seconds_elapsed = 0.0_f32;

        timer += get_frame_time();
        if timer >= 1.0 {
            seconds_elapsed += 1.0;
            timer -= 1.0;
        }
        
        // Use a `while` loop so lag spikes don't lose leftover time
        while self.elapsed >= self.tick_interval {
            self.income += self.income_per_second * (self.tick_interval as f64);
            self.elapsed -= self.tick_interval;
        }
    }

    pub fn buy_upgrade(&mut self, cost: f64, rate_increase: f64) -> bool {
        if self.income>= cost {
            self.income -= cost;
            self.income_per_second += rate_increase;
            return true;
        }
        false
    }

    pub fn get_income(&self) -> f64 {
        self.income
    } 

    pub fn get_income_per_second(&self) -> f64 {
        self.income_per_second
    }

    pub fn set_income_per_second(&mut self, new_rate: f64) {
        self.income_per_second = new_rate;
    }

    pub fn set_income(&mut self, new_income: f64) {
        self.income = new_income;
    }

    pub fn set_tick_interval(&mut self, new_interval: f32) {
        self.tick_interval = new_interval;
    }

    pub fn time_seconds(&mut self) {
        let mut timer = 0.0_f32;
        let mut seconds_elapsed = 0.0_f32;

        timer += get_frame_time();
        if timer >= 1.0 {
            seconds_elapsed += 1.0;
            timer -= 1.0;
        }

    }
}

