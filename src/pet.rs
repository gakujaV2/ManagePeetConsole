pub struct Pet {
    name: String,
    health: u8,
    hunger: u8,
    happiness: u8,
    energy: u8,
    hygiene: u8
}

impl Pet {
    pub fn new(name: String) -> Self {
        Self {
            name,
            health: 100,
            hunger: 0,
            happiness: 100,
            energy: 100,
            hygiene: 100
        }
    }
    pub fn get_name(&self) -> &str {
        &self.name
    }
}
