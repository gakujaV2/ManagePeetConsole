use std::io::{stdin, stdout, Write};
use crate::statistics::Statistics;

pub enum StatisticsMenuAction {
    Quit,
    Invalid,
}

pub fn fun_statistics_menu(statistics: &Statistics) -> StatisticsMenuAction {
    let mut option: String;

    println!("--- ESTADISTICAS ---");
    println!("Veces alimentado: {}", statistics.get_times_fed());
    println!("Veces jugado: {}", statistics.get_times_played());
    println!("Veces bañado: {}", statistics.get_times_cleaned());
    println!("Veces dormido: {}", statistics.get_times_slept());
    println!("Total de acciones: {}", statistics.get_total_actions());

    println!("--------------------");
    println!("1. volver");
    print!("--> ");

    stdout().flush().unwrap();
    option = String::new();
    stdin().read_line(&mut option).unwrap();

    match option.trim() {
        "1" => return StatisticsMenuAction::Quit,
        _ => return StatisticsMenuAction::Invalid,
    }
}