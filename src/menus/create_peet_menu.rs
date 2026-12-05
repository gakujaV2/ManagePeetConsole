use std::io::{stdin, stdout, Write};
use crate::game::GameState;
use crate::pet::{Pet};

pub enum CreatePeetMenuAction {
    Create(Pet),
    Quit,
    Invalid
}

pub fn fun_create_peet_menu() -> CreatePeetMenuAction {
    let mut option: String;
    let mut name_peet: String;
    let mut pet: Pet;
    println!("-- CREA TU MASCOTA --");
    println!("1. darle un nombre");
    println!("2. volver");
    print!("--> ");

    stdout().flush().unwrap();
    option = String::new();
    stdin().read_line(&mut option).unwrap();

    match option.trim() {
        "1" => {
            println!("escribe el nombre de tu mascota");
            print!("--> ");

            stdout().flush().unwrap();
            name_peet = String::new();
            stdin().read_line(&mut name_peet).unwrap();

            pet = Pet::new(name_peet.trim().to_string());
            println!("bien, {} esta listo para que lo cuides", pet.get_name());

            return CreatePeetMenuAction::Create(pet);
        }
        "2" => return CreatePeetMenuAction::Quit,
        _ => return CreatePeetMenuAction::Invalid
    }
}