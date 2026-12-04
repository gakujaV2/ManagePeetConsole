use std::io::{stdin, stdout, Write};

pub enum MainMenuAction {
    Play,
    Statistics,
    Quit,
    Invalid
}

pub fn fun_main_menu() -> MainMenuAction{
    let mut option: String;
    println!("-- Main Menu --");
    println!("1. Play");
    println!("2. Statistics");
    println!("3. Quit");
    print!("--> ");
    stdout().flush().unwrap();
    option = String::new();
    stdin().read_line(&mut option).unwrap();
    match option.trim() {
        "1" => return MainMenuAction::Play,
        "2" => return MainMenuAction::Statistics,
        "3" => return MainMenuAction::Quit,
        _ => {
            println!("Invalid option.");
            return MainMenuAction::Invalid
        }
    }

}