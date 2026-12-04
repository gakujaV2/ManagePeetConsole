use crate::menus::main_menu::{fun_main_menu, MainMenuAction};

pub enum GameState {
    MainMenu,
    Playing,
    Statistics,
    Exit
}

pub fn game_loop() {
    let mut state = GameState::MainMenu;

    loop {
        match state {
            GameState::MainMenu => {
                let action: MainMenuAction = fun_main_menu();
                match action {
                    MainMenuAction::Play => state =  GameState::Playing,
                    MainMenuAction::Statistics => state = GameState::Statistics,
                    MainMenuAction::Quit => state = GameState::Exit,
                    MainMenuAction::Invalid => {}
                }
            }
            GameState::Playing => {

            }
            GameState::Statistics => {

            }
            GameState::Exit => {
                break
            }
            _ => {

            }
        }
    }
}