pub const MAX_HP: u8 = 5;
pub const MAX_BALLS: u8 = 3;

pub struct Game {
    pub x: usize,
    pub y: usize,
    pub hp: u8,
    pub balls: u8,
    pub wild_hp: u8,
    pub party: Vec<&'static str>,
    pub message: String,
    pub selection: usize,
    pub party_open: bool,
}

impl Game {
    pub fn new() -> Self {
        Self {
            x: 8,
            y: 7,
            hp: MAX_HP,
            balls: MAX_BALLS,
            wild_hp: 0,
            party: vec!["Pikachu"],
            message: "Welcome to Willow Village!".into(),
            selection: 0,
            party_open: false,
        }
    }

    pub fn move_by(&mut self, dx: isize, dy: isize) {
        if self.party_open {
            return;
        }
        if self.wild_hp > 0 {
            let delta = if dx != 0 { dx } else { dy };
            self.selection = (self.selection as isize + delta).rem_euclid(3) as usize;
            return;
        }
        self.x = self.x.saturating_add_signed(dx).clamp(1, 38);
        self.y = self.y.saturating_add_signed(dy).clamp(1, 11);
        if self.x >= 28 && (2..=5).contains(&self.y) {
            self.wild_hp = 2;
            self.selection = 0;
            self.message = "A wild Pidgey appeared!".into();
        }
    }

    pub fn toggle_party(&mut self) {
        self.party_open = !self.party_open;
    }

    pub fn enter(&mut self) {
        if self.party_open {
            self.party_open = false;
            return;
        }
        if self.wild_hp > 0 {
            match self.selection {
                0 => {
                    self.wild_hp -= 1;
                    if self.wild_hp == 0 {
                        self.message = "Pidgey was defeated.".into();
                    } else {
                        self.hp -= 1;
                        self.message = format!(
                            "Pikachu attacks! Pidgey retaliates. Pikachu HP: {}/5.",
                            self.hp
                        );
                        if self.hp == 0 {
                            self.hp = MAX_HP;
                            self.wild_hp = 0;
                            self.x = 8;
                            self.y = 7;
                            self.message =
                                "Pikachu fainted. Returned to town and recovered HP.".into();
                        }
                    }
                }
                1 if self.balls == 0 => {
                    self.message = "No Poké Balls left. Visit the healer.".into()
                }
                1 => {
                    self.balls -= 1;
                    if self.wild_hp == 1 {
                        self.party.push("Pidgey");
                        self.wild_hp = 0;
                        self.message = format!("Caught Pidgey! Balls left: {}.", self.balls);
                    } else {
                        self.message = format!(
                            "Pidgey broke free. Weaken it first! Balls left: {}.",
                            self.balls
                        );
                    }
                }
                _ => {
                    self.wild_hp = 0;
                    self.message = "You fled to the Route.".into();
                }
            }
        } else if self.x.abs_diff(12) <= 1 && self.y.abs_diff(3) <= 1 {
            self.hp = MAX_HP;
            self.balls = MAX_BALLS;
            self.message = "Healer: Pikachu restored and balls replenished.".into();
        } else {
            self.message = "Explore the grass or visit the healer (H).".into();
        }
    }
}
