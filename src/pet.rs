
pub struct Pet {
    name: String,
    health: u8,
    hunger: u8,
    happiness: u8,
    energy: u8,
    hygiene: u8,
}

impl Pet {
    pub fn new(name: String) -> Self {
        Self {
            name,
            health: 100,
            hunger: 0,
            happiness: 100,
            energy: 100,
            hygiene: 100,
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn feed(&mut self) {
        self.hunger = self.hunger.saturating_sub(20);
    }

    pub fn play(&mut self) {
        self.happiness = self.happiness.saturating_add(15).min(100);
        self.energy = self.energy.saturating_sub(10);
        self.hunger = self.hunger.saturating_add(10).min(100);
        self.hygiene = self.hygiene.saturating_sub(5);
    }

    pub fn clean(&mut self) {
        self.hygiene = 100;
    }

    pub fn sleep(&mut self) {
        self.energy = 100;
    }
}
