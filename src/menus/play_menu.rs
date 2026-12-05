use std::io::{stdin, stdout, Write};
use crate::menus::main_menu::MainMenuAction;
use crate::pet::Pet;
pub enum PlayMenuAction {
    Feed,
    Play,
    Clean,
    Sleep,
    Quit,
    Invalid
}

pub fn fun_play_menu(pet: &mut  Pet) -> PlayMenuAction {
    let mut option: String;
    println!("que haras  con {}?", pet.get_name());
    println!("1. darle de comer");
    println!("2. jugar con {}", pet.get_name());
    println!("3. bañarlo");
    println!("4. dormir");
    println!("5. volver");
    print!("--> ");

    stdout().flush().unwrap();
    option = String::new();
    stdin().read_line(&mut option).unwrap();

    match option.trim() {
        "1" => return PlayMenuAction::Feed,
        "2" => return PlayMenuAction::Play,
        "3" => return PlayMenuAction::Clean,
        "4" => return PlayMenuAction::Sleep,
        "5" => return PlayMenuAction::Quit,
        _ => return PlayMenuAction::Invalid
    }
}