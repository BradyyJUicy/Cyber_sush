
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

//     pub fn set_tick_interval(&mut self, interval: Duration) {
//         self.tick_interval = interval;
//     }

//     pub fn set_income (&mut self, income: i64) {
//         self.income = income;
//     }

//     pub fn set_rate(&mut self, rate_per_second: u64) {
//     self.update(); // Cash out progress at the old rate first
//     self.rate_per_second = rate_per_second;
// }
    
//     pub fn update(&mut self) {
//            let elapsed = self.last_tick.elapsed();
//         let interval_nanos = self.tick_interval.as_nanos();

//      if interval_nanos > 0 && elapsed >= self.tick_interval {
//         let ticks = (elapsed.as_nanos() / interval_nanos) as u64;
//         self.income = self.income.saturating_add(ticks * self.rate_per_second);
//         self.last_tick += self.tick_interval * (ticks as u32);

        // let elapsed = self.last_tick.elapsed();
        
        // if elapsed >= self.tick_interval {
        //     // Calculate how many full intervals passed (handles lag spikes)
        //     let ticks = elapsed.as_secs() / self.tick_interval.as_secs();
        //     self.income += ticks * self.rate_per_second;
            
        //     // Advance last_tick cleanly without losing leftover milliseconds
        //     self.last_tick += self.tick_interval * (ticks as u32);
//      }
//     }
// }
   
    
      
    // let passivedelivery = std::time::Instant::now();

    // let mut sum: u64 = 0;

    // for i in 0..1_000_000 {
    //     sum += i;
    // }

    // let duration = passivedelivery.elapsed();

    // println!("Result: {}", sum);
    // println!("Frame time: {:?}", duration);
    // println!("Frame time (ms): {:.3} ms", duration.as_secs_f64() * 1000.0);
  