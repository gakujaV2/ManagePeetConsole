use std::io::{stdin, stdout, Write};

pub enum StatisticsMenuAction {
    Quit,
    Invalid
}

pub fn fun_statistics_menu() -> StatisticsMenuAction {
    let mut option: String;
    println!("-- ESTADISTICAS --");
    println!("1. volver");
    print!("--> ");

    stdout().flush().unwrap();
    option = String::new();
    stdin().read_line(&mut option).unwrap();

    match option.trim() {
        "1" => return StatisticsMenuAction::Quit,
        _ => return StatisticsMenuAction::Invalid
    }
}