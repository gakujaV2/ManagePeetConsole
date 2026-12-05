use crate::menus::main_menu::{fun_main_menu, MainMenuAction};
use crate::menus::statistics_menu::{fun_statistics_menu, StatisticsMenuAction};
use crate::menus::play_menu::{fun_play_menu, PlayMenuAction};
use crate::menus::create_peet_menu::{fun_create_peet_menu, CreatePeetMenuAction};

use crate::pet::Pet;

pub enum GameState {
    MainMenu,
    CreatePeet,
    Playing,
    Statistics,
    Exit
}

pub fn game_loop() {
    let mut state = GameState::MainMenu;
    let mut pet: Option<Pet> = None;

    loop {
        match state {
            GameState::MainMenu => {
                let action: MainMenuAction = fun_main_menu();
                match action {
                    MainMenuAction::Play => {
                        if pet.is_none() {
                            state = GameState::CreatePeet;
                        } else {
                            state = GameState::Playing;
                        }
                    }
                    MainMenuAction::Statistics => state = GameState::Statistics,
                    MainMenuAction::Quit => state = GameState::Exit,
                    MainMenuAction::Invalid => {
                        println!("Invalid menu action");
                    }
                }
            }
            GameState::CreatePeet => {
                let action: CreatePeetMenuAction = fun_create_peet_menu();
                match action {
                    CreatePeetMenuAction::Create(new_pet) => {
                        pet = Some(new_pet);
                        state = GameState::Playing;
                    }
                    CreatePeetMenuAction::Quit => state = GameState::MainMenu,
                    CreatePeetMenuAction::Invalid => {
                        println!("Invalid menu action");
                    }
                }
            }
            GameState::Playing => {
                if let Some(current_pet) = pet.as_mut() {
                    let action: PlayMenuAction = fun_play_menu(current_pet);
                }
            }
            GameState::Statistics => {
                let action: StatisticsMenuAction = fun_statistics_menu();
                match action {
                    StatisticsMenuAction::Quit => state = GameState::MainMenu,
                    StatisticsMenuAction::Invalid => {
                        println!("Invalid menu action");
                    }
                }
            }
            GameState::Exit => {
                break
            }
            _ => {
                    println!("Invalid menu action");
            }
        }
    }
}