use macroquad::prelude::*;

pub async fn run(income: f64, prestige: i32) -> (String, f64, i32) {
    loop {
        clear_background(BLUE);
        draw_text("prestige", 20.0, 40.0, 30.0, WHITE);

        if is_key_pressed(KeyCode::Space) {
            return ("game".to_string(), income, prestige);
        }

        next_frame().await;
    }
}