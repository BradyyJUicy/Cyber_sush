use crate::ui::still_image::StillImage;
use macroquad::input::KeyCode;
use macroquad::prelude::*;
use miniquad::date;
use std::thread;

use std::time::{Duration, Instant};



pub struct Sushi {
   pub random_cook: i32,
   pub should_stop_early: bool,
   pub is_cooking: bool,
    pub cook_start: Option<Instant>,
        cooking: bool,
frame: f32,

}

impl Sushi {
    pub async fn new(x: f32, y: f32, width: f32, height: f32, image_name: &str, stretch: bool, zoom: f32) -> Sushi {
        Sushi {
            random_cook: rand::gen_range(1, 1),
should_stop_early: false,
is_cooking: false,
cook_start: None,
cooking: false,
frame: 0.0,

        }
    }

//hello world("print");

pub fn cook(&mut self) {

         if  is_key_down(KeyCode::M) {
         rand::srand(date::now() as u64);
 let start = Instant::now();

  thread::sleep(Duration::from_millis(2000));
  let elapsed: Duration = start.elapsed();

 match self.random_cook {
     1 => {if is_key_pressed(KeyCode::W) == true && is_key_pressed(KeyCode::A) == true && is_key_pressed(KeyCode::L) == true    {
 println!("You cooked a sushi roll!"); 
         println!("In milliseconds: {}", elapsed.as_millis());
         }
    
     },
     2 => {},
     3 => {},
     4 => {},
     5 => {},
     6 => {},
     7 => {},
      _ => println!("Invalid code"),
 }}}
 //helepoepdppdpd meeee


// pub fn update_cooking(&mut self) {
//         if !self.is_cooking {
//             println!("You are not currently cooking.");
//             return;
//         }

//         if let Some(start) = self.cook_start {
//             if start.elapsed() >= Duration::from_secs(2) {
//                 println!("Time's up! You failed to cook.");
//                 self.is_cooking = false;
//                 return;
//             }

//             match self.random_cook {
//                 1 => {
//                     if is_key_down(KeyCode::W) {
//                         println!("You cooked a sushi roll!");
//                         self.is_cooking = false;
//                     }
//                 }
//                 2..=7 => {
//                     // Add your other recipes and keys here
//                 }
//                 _ => println!("Invalid code"),
//             }
//         }
//     }





pub fn cook_please(&mut self) {
    if is_key_pressed(KeyCode::Y) {
        rand::srand(date::now() as u64);

        self.random_cook = rand::gen_range(1, 8);
        self.should_stop_early = false;
        self.cooking = true;
        self.frame = 0.0;
    }

    if self.cooking == true {
        println!("tested");
        self.frame += get_frame_time();

        match self.random_cook {
            1 => {
                if is_key_pressed(KeyCode::W) {
                    println!("You cooked a sushi roll!");
                    self.should_stop_early = true;
                }
            }
            2 => {}
            3 => {}
            4 => {}
            5 => {}
            6 => {}
            7 => {}
            _ => println!("Invalid code"),
        }

        if self.should_stop_early == true || self.frame >= 100000.0 {
            println!("test");
            self.cooking = false;
            self.should_stop_early = false;
        }
    }
}
//fun code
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


//*
//     if  is_key_down(KeyCode::M) {
//         rand::srand(date::now() as u64);
// let start = Instant::now();

//  thread::sleep(Duration::from_millis(3000));
//  let elapsed: Duration = start.elapsed();

// match self.random_cook {
//     1 => {if is_key_pressed(KeyCode::W) == true && is_key_pressed(KeyCode::A) == true && is_key_pressed(KeyCode::L) == true {
// println!("You cooked a sushi roll!"); //fix this do it the way below
//         println!("In milliseconds: {}", elapsed.as_millis());
        
//         }
    
//     },
//     2 => {},
//     3 => {},
//     4 => {},
//     5 => {},
//     6 => {},
//     7 => {},
//      _ => println!("Invalid code"),
// }}
//*


