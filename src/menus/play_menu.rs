use std::io::{stdin, stdout, Write};
use crate::pet::Pet;
pub enum PlayMenuAction {
    Feed,
    Play,
    Clean,
    Sleep,
    Quit
}

pub fn fun_play_menu(pet: &mut  Pet) -> PlayMenuAction {
    return PlayMenuAction::Feed;
}