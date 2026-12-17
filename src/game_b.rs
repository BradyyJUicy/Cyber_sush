use macroquad::prelude::*;
use crate::custom::customer;
use crate::custom::sushi::Sushi;
use crate::custom::delivery::Delivery;
use crate::custom::player::{self, Player};
use crate::ui::label::Label;
use std::{thread, time::Duration};

pub async fn run(mut income: f64, prestige: i32) -> (String, f64, i32) {
    
    //forgot to add sushi asset to the assets folder, so I will just use a placeholder for now

let mut sushi_cook = Sushi::new(50.0, 50.0, 100.0, 100.0, "assets/sushi_1.png", false, 1.0).await;

let mut player = Player::new(200.0, 200.0, 50.0, 50.0, "assets/wong_takeshi_idle.png", false, 1.0).await;

let mut delivery = Delivery::new(income, 1.0).await;

let mut lbl_delivery = Label::new(&format!("Money: ${}", delivery.get_income()), 600.0, 100.0, 30);

let mut lbl_delivery_rate = Label::new(&format!("Rate: ${}/s", delivery.get_income_per_second()), 600.0, 150.0, 30);

// let mut customer = customer::Customer::new(400.0, 300.0, 50.0, 50.0, "assets/customer.png", false, 1.0).await;

let target_fps = 60.0;
    let target_frame_time = 1.0 / target_fps;

    loop {
        clear_background(RED);
        draw_text("Game_B", 20.0, 40.0, 30.0, WHITE);

        let frame_time = get_frame_time();
        if frame_time < target_frame_time {
            let sleep_duration = target_frame_time - frame_time;
            thread::sleep(Duration::from_secs_f32(sleep_duration));
        }

        delivery.update_tick(get_frame_time());

        if is_key_pressed(KeyCode::Space) {
            return ("game".to_string(), income, prestige);
        }
    
    delivery.set_income_per_second(1.0);
    lbl_delivery.set_text(&format!("Money: ${:.1}", delivery.get_income()));
    delivery.set_income(delivery.get_income() + 0.0);
    income = delivery.get_income();
    delivery.time_seconds();
    lbl_delivery_rate.set_text(&format!("Rate: ${:.1}/s", delivery.get_income_per_second()));

    //tested this please

get_frame_time(); // use this
        
player.keypress();
player.move_player();
player.draw();
        //sushi_cook.draw();
        lbl_delivery.draw();
        lbl_delivery_rate.draw();
        sushi_cook.cook_please();
        next_frame().await;
    }
}