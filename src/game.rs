
use crate::menus::main_menu::{fun_main_menu, MainMenuAction};
use crate::menus::statistics_menu::{fun_statistics_menu, StatisticsMenuAction};
use crate::menus::play_menu::{fun_play_menu, PlayMenuAction};
use crate::menus::create_peet_menu::{fun_create_peet_menu, CreatePeetMenuAction};

use crate::pet::Pet;
use crate::statistics::Statistics;

pub enum GameState {
    MainMenu,
    CreatePeet,
    Playing,
    Statistics,
    Exit,
}

pub fn game_loop() {
    let mut state = GameState::MainMenu;
    let mut pet: Option<Pet> = None;
    let mut statistics = Statistics::new();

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

                    MainMenuAction::Statistics => {
                        state = GameState::Statistics;
                    }

                    MainMenuAction::Quit => {
                        state = GameState::Exit;
                    }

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

                    CreatePeetMenuAction::Quit => {
                        state = GameState::MainMenu;
                    }

                    CreatePeetMenuAction::Invalid => {
                        println!("Invalid menu action");
                    }
                }
            }

            GameState::Playing => {
                if let Some(current_pet) = pet.as_mut() {
                    let action: PlayMenuAction = fun_play_menu(current_pet);

                    match action {
                        PlayMenuAction::Feed => {
                            current_pet.feed();
                            statistics.register_feed();

                            println!("Has alimentado a {}", current_pet.get_name());
                        }

                        PlayMenuAction::Play => {
                            current_pet.play();
                            statistics.register_play();

                            println!("Has jugado con {}", current_pet.get_name());
                        }

                        PlayMenuAction::Clean => {
                            current_pet.clean();
                            statistics.register_clean();

                            println!("Has bañado a {}", current_pet.get_name());
                        }

                        PlayMenuAction::Sleep => {
                            current_pet.sleep();
                            statistics.register_sleep();

                            println!("{} ha dormido", current_pet.get_name());
                        }

                        PlayMenuAction::Quit => {
                            state = GameState::MainMenu;
                        }

                        PlayMenuAction::Invalid => {
                            println!("Invalid menu action");
                        }
                    }
                } else {
                    state = GameState::CreatePeet;
                }
            }

            GameState::Statistics => {
                let action: StatisticsMenuAction =
                    fun_statistics_menu(&statistics);

                match action {
                    StatisticsMenuAction::Quit => {
                        state = GameState::MainMenu;
                    }

                    StatisticsMenuAction::Invalid => {
                        println!("Invalid menu action");
                    }
                }
            }

            GameState::Exit => {
                break;
            }
        }
    }
}
