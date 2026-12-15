/*
By: <Brady Big Canoe & Austin Smith>
Date: 2026-12-07
Program Details: <Capitilism Roguelike Tycoon Game>
*/

mod ui;
mod utils;
mod custom;

mod game;
mod lose;
mod end_night;
mod prestige;
mod login;
mod cutscene;


use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "Cyber_sush".to_string(),
        window_width: 1524,
        window_height: 1068,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut current_screen = "game".to_string();
    let mut last_switch = get_time() - 0.02;
    let income = 0;
// gegeg



    loop {
        if get_time() - last_switch > 0.01 {
            current_screen = match current_screen.as_str() {
                "lose" => lose::run().await,
                "game" => game::run().await,
                "end_night" => end_night::run().await,
                "login" => login::run().await,
                "prestige" => prestige::run().await,
                "cutscene" => cutscene::run().await,
                "exit" => break,
                //"prestige" => prestige::run().await,
                _ => break,
            };
            last_switch = get_time();
        }
        next_frame().await;
    }
}