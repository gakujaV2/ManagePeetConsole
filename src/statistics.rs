pub struct Statistics {
    times_fed: u32,
    times_played: u32,
    times_cleaned: u32,
    times_slept: u32,
    total_actions: u32,
}

impl Statistics {
    pub fn new() -> Self {
        Self {
            times_fed: 0,
            times_played: 0,
            times_cleaned: 0,
            times_slept: 0,
            total_actions: 0,
        }
    }

    pub fn register_feed(&mut self) {
        self.times_fed += 1;
        self.total_actions += 1;
    }

    pub fn register_play(&mut self) {
        self.times_played += 1;
        self.total_actions += 1;
    }

    pub fn register_clean(&mut self) {
        self.times_cleaned += 1;
        self.total_actions += 1;
    }

    pub fn register_sleep(&mut self) {
        self.times_slept += 1;
        self.total_actions += 1;
    }

    pub fn get_times_fed(&self) -> u32 {
        self.times_fed
    }

    pub fn get_times_played(&self) -> u32 {
        self.times_played
    }

    pub fn get_times_cleaned(&self) -> u32 {
        self.times_cleaned
    }

    pub fn get_times_slept(&self) -> u32 {
        self.times_slept
    }

    pub fn get_total_actions(&self) -> u32 {
        self.total_actions
    }
}