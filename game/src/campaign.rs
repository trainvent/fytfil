use Action::*;

pub const GOAL: u16 = 60;
pub const MONTHS: u8 = 18;
pub const SEED: u8 = 5;
pub const SPREAD: u8 = 20;
pub const TOUR_MIN: u8 = 10;
const TIME_PRESSURE: f32 = 0.35;
const PACE_WEIGHT: f32 = 2.8;
const LATE_PRESSURE: f32 = 3.5;
const RECOVERY_WEIGHT: f32 = 0.6;
const PROJECTION_LIMIT: f32 = 0.85;
const FIRE_THRESHOLD: f32 = -0.55;
const DROUGHT_THRESHOLD: f32 = -0.12;
const RECOVERY_THRESHOLD: f32 = 0.12;
const GREEN_THRESHOLD: f32 = 0.55;
const MAX: u8 = 100;
pub const COUNT: usize = 10;
pub const BERLIN: usize = 4;
pub const ACTIONS: [Action; 3] = [Festival, Kitchen, Tour];

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Action {
    Festival,
    Kitchen,
    Tour,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Festival => "Streetfood",
            Kitchen => "Vegane Mensa",
            Tour => "Städtetour",
        }
    }
    fn base(self) -> u8 {
        match self {
            Festival => 16,
            Kitchen => 3,
            Tour => 5,
        }
    }
    fn bonus(self) -> u8 {
        match self {
            Festival => 6,
            Kitchen => 1,
            Tour => 2,
        }
    }
}

pub struct City {
    pub name: &'static str,
    pub country: &'static str,
    pub longitude: f32,
    pub latitude: f32,
    pub strength: Action,
}

const fn city(
    name: &'static str,
    country: &'static str,
    longitude: f32,
    latitude: f32,
    strength: Action,
) -> City {
    City {
        name,
        country,
        longitude,
        latitude,
        strength,
    }
}

pub const CITIES: [City; COUNT] = [
    city("Vancouver", "Kanada", -123.1, 49.3, Kitchen),
    city("New York", "USA", -74.0, 40.7, Tour),
    city("Mexiko-Stadt", "Mexiko", -99.1, 19.4, Festival),
    city("São Paulo", "Brasilien", -46.6, -23.6, Festival),
    city("Berlin", "Deutschland", 13.4, 52.5, Kitchen),
    city("Lagos", "Nigeria", 3.4, 6.5, Festival),
    city("Kapstadt", "Südafrika", 18.4, -33.9, Tour),
    city("Mumbai", "Indien", 72.9, 19.1, Festival),
    city("Tokio", "Japan", 139.7, 35.7, Kitchen),
    city("Sydney", "Australien", 151.2, -33.9, Tour),
];

pub const ROUTES: [(usize, usize); 16] = [
    (0, 1),
    (0, 2),
    (1, 2),
    (1, 4),
    (2, 3),
    (3, 5),
    (3, 6),
    (4, 5),
    (4, 7),
    (4, 8),
    (5, 6),
    (5, 7),
    (6, 9),
    (7, 8),
    (7, 9),
    (8, 9),
];

pub fn neighbors(id: usize) -> impl Iterator<Item = usize> {
    ROUTES.iter().filter_map(move |&(a, b)| {
        if a == id {
            Some(b)
        } else if b == id {
            Some(a)
        } else {
            None
        }
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Campaign {
    pub month: u8,
    pub support: [u8; COUNT],
    pub kitchens: [u8; COUNT],
    pub gains: [u8; COUNT],
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Outcome {
    Won,
    Lost,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Landscape {
    Fires,
    Drought,
    Balance,
    Recovery,
    Bloom,
}

impl Landscape {
    pub fn from_score(value: f32) -> Self {
        if value <= FIRE_THRESHOLD {
            Self::Fires
        } else if value <= DROUGHT_THRESHOLD {
            Self::Drought
        } else if value >= GREEN_THRESHOLD {
            Self::Bloom
        } else if value >= RECOVERY_THRESHOLD {
            Self::Recovery
        } else {
            Self::Balance
        }
    }
}

pub struct Event {
    pub name: &'static str,
    pub action: Action,
}

impl Campaign {
    pub fn new(start: usize) -> Self {
        let mut support = [0; COUNT];
        support[start] = SEED;
        Self {
            month: 0,
            support,
            kitchens: [0; COUNT],
            gains: [0; COUNT],
        }
    }

    pub fn total(&self) -> u16 {
        self.support.iter().copied().map(u16::from).sum()
    }

    pub fn global(&self) -> String {
        format!("{:.1} %", self.total() as f32 / COUNT as f32).replace('.', ",")
    }

    // A fictional tug of war between elapsed time and the movement's reach.
    fn score(month: u8, total: u16) -> f32 {
        let progress = (total - SEED as u16) as f32 / (GOAL * COUNT as u16 - SEED as u16) as f32;
        let time = month as f32 / MONTHS as f32;
        let pace = progress - time;
        let recovery = RECOVERY_WEIGHT * progress.powi(3);
        (recovery + (PACE_WEIGHT + LATE_PRESSURE * time) * pace
            - TIME_PRESSURE * time * (1. - progress))
            .clamp(-PROJECTION_LIMIT, PROJECTION_LIMIT)
    }

    pub fn climate(&self) -> f32 {
        match self.outcome() {
            Some(Outcome::Won) => 1.,
            Some(Outcome::Lost) => -1.,
            None => Self::score(self.month, self.total()),
        }
    }

    pub fn landscape(&self) -> Landscape {
        Landscape::from_score(self.climate())
    }

    pub fn turning_point(&self) -> bool {
        let gain: u16 = self.gains.iter().map(|&v| u16::from(v)).sum();
        let previous = Self::score(self.month.saturating_sub(1), self.total() - gain);
        self.landscape() != Landscape::from_score(previous)
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.total() >= GOAL * COUNT as u16 {
            Some(Outcome::Won)
        } else if self.month >= MONTHS {
            Some(Outcome::Lost)
        } else {
            None
        }
    }

    pub fn event(&self) -> Option<Event> {
        let (name, action) = match self.month + 1 {
            3 => ("Campuswoche", Kitchen),
            6 => ("Sommerfest", Festival),
            9 => ("Bahnfestival", Tour),
            12 => ("Semesterstart", Kitchen),
            15 => ("Weltvegantag", Festival),
            18 => ("Welttournee", Tour),
            _ => return None,
        };
        Some(Event { name, action })
    }

    pub fn power(&self, id: usize, action: Action) -> u8 {
        let local = CITIES[id].strength == action;
        let special = self.event().is_some_and(|e| e.action == action);
        action.base() + (local as u8 + special as u8) * action.bonus()
    }

    pub fn allowed(&self, id: usize, action: Action) -> bool {
        let here = self.support[id];
        self.outcome().is_none()
            && here > 0
            && match action {
                Kitchen => self.kitchens[id] == 0 && here < MAX,
                Festival => here < MAX,
                Tour => here >= TOUR_MIN && neighbors(id).any(|j| self.support[j] < MAX),
            }
    }

    pub fn act(&mut self, id: usize, action: Action) {
        if !self.allowed(id, action) {
            return;
        }
        let before = self.support;
        let strength = self.power(id, action);
        match action {
            Festival => self.support[id] += strength,
            Kitchen => self.kitchens[id] = strength,
            Tour => {
                for j in neighbors(id) {
                    self.support[j] += strength;
                }
            }
        }
        // Every city spreads from the same snapshot. A newly reached city can only relay next month.
        let network = self.support;
        for i in 0..COUNT {
            let incoming = neighbors(i).filter(|&j| network[j] >= SPREAD).count() as u8;
            self.support[i] = (network[i] + self.kitchens[i] + incoming).min(MAX);
            self.gains[i] = self.support[i] - before[i];
        }
        self.month += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drought_can_be_reversed_and_invalid_actions_do_not_change_it() {
        let mut game = Campaign::new(BERLIN);
        assert_eq!(game.climate(), 0.);
        assert!(!game.turning_point());
        game.act(BERLIN, Tour);
        assert_eq!(game.climate(), 0.);
        for id in [BERLIN, 5, 7] {
            game.act(id, Festival);
        }
        assert_eq!(game.landscape(), Landscape::Drought);
        for id in [3, 2, 2, 2, 2] {
            game.act(id, Festival);
        }
        assert_eq!(game.landscape(), Landscape::Recovery);
        assert!(game.turning_point());
    }

    #[test]
    fn growth_always_helps_at_the_same_point_in_time() {
        for month in 1..=MONTHS {
            let mut last = -1.;
            for total in SEED as u16..=GOAL * COUNT as u16 {
                let score = Campaign::score(month, total);
                assert!(score >= last);
                last = score;
            }
        }
    }

    #[test]
    fn one_hop_per_month() {
        let mut game = Campaign::new(BERLIN);
        game.act(BERLIN, Festival);
        assert_eq!(game.support, [0, 1, 0, 0, 21, 1, 0, 1, 1, 0]);
        game.act(BERLIN, Tour);
        assert_eq!(game.support, [0, 7, 0, 0, 21, 7, 0, 7, 7, 0]);
    }

    #[test]
    fn invalid_actions_are_free_and_monthly_bonus_persists() {
        let mut game = Campaign::new(BERLIN);
        game.act(BERLIN, Tour);
        game.act(0, Festival);
        assert_eq!(game.month, 0);
        game.act(BERLIN, Festival);
        game.act(BERLIN, Tour);
        game.act(BERLIN, Kitchen);
        game.act(BERLIN, Kitchen);
        assert_eq!(game.month, 3);
        assert_eq!(game.kitchens[BERLIN], 5);
        game.act(1, Festival);
        assert_eq!(game.gains[BERLIN], 6);
    }

    #[test]
    fn each_start_can_win() {
        for start in 0..COUNT {
            let mut game = Campaign::new(start);
            for _ in 0..MONTHS {
                if game.outcome().is_some() {
                    break;
                }
                let mut best = game.clone();
                for i in 0..COUNT {
                    for action in ACTIONS {
                        let mut option = game.clone();
                        option.act(i, action);
                        if option.total() > best.total() {
                            best = option
                        }
                    }
                }
                game = best;
            }
            assert_eq!(game.outcome(), Some(Outcome::Won), "{}", CITIES[start].name);
            assert_eq!(game.climate(), 1.);
            let final_state = game.clone();
            game.act(start, Tour);
            assert_eq!(game, final_state);
        }
    }

    #[test]
    fn local_strategy_can_lose() {
        let mut game = Campaign::new(0);
        for _ in 0..MONTHS {
            let action = if game.allowed(0, Festival) {
                Festival
            } else {
                Tour
            };
            game.act(0, action);
        }
        assert_eq!(game.support[0], MAX);
        assert_eq!(game.outcome(), Some(Outcome::Lost));
        assert_eq!(game.climate(), -1.);
    }
}
