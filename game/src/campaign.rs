use Action::*;

pub const GOAL: u16 = 60;
pub const YEARS: u8 = 30;
pub const SEED: u8 = 5;
pub const SPREAD: u8 = 20;
pub const TOUR_MIN: u8 = 10;
const TIME_PRESSURE: f32 = 0.35;
const PACE_WEIGHT: f32 = 2.8;
const LATE_PRESSURE: f32 = 3.5;
const RECOVERY_WEIGHT: f32 = 0.6;
const PROJECTION_LIMIT: f32 = 0.85;
const ANNUAL_CLIMATE_CHANGE: f32 = 0.085;
const FIRE_THRESHOLD: f32 = -0.55;
const DROUGHT_THRESHOLD: f32 = -0.12;
const RECOVERY_THRESHOLD: f32 = 0.12;
const GREEN_THRESHOLD: f32 = 0.55;
const MAX: u8 = 100;
pub const COUNT: usize = 10;
pub const BERLIN: usize = 4;
pub const ACTIONS: [Action; 3] = [Festival, Kitchen, Tour];
pub const INITIATIVES: [Initiative; 4] = [
    Initiative::March,
    Initiative::Rally,
    Initiative::Congress,
    Initiative::Forest,
];
pub const MARCH_LOCAL: u8 = 8;
pub const MARCH_NEIGHBOR: u8 = 1;
pub const RALLY_MIN: usize = 4;
pub const RALLY_GAIN: u8 = 3;
pub const CONGRESS_LOCAL: u8 = 5;
pub const CONGRESS_DURATION: u8 = 3;
pub const CONGRESS_NEIGHBOR: u8 = 1;
pub const FOREST_GAIN: u8 = 1;
pub const TREES_PER_YEAR: u32 = 12_000;
const FOREST_RECOVERY: f32 = 0.006;
const FOREST_LIMIT: f32 = 0.18;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Initiative {
    March,
    Rally,
    Congress,
    Forest,
}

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
            Festival => 11,
            Kitchen => 1,
            Tour => 3,
        }
    }
    fn bonus(self) -> u8 {
        match self {
            Festival => 4,
            Kitchen => 1,
            Tour => 1,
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
    pub year: u8,
    climate_score: f32,
    previous_landscape: Landscape,
    pub support: [u8; COUNT],
    pub kitchens: [u8; COUNT],
    pub gains: [u8; COUNT],
    pub marches: [bool; COUNT],
    pub rally_held: bool,
    pub congresses: [u8; COUNT],
    pub forests: [Option<u8>; COUNT],
    pub last_initiative: Option<Initiative>,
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
            year: 0,
            climate_score: 0.,
            previous_landscape: Landscape::Balance,
            support,
            kitchens: [0; COUNT],
            gains: [0; COUNT],
            marches: [false; COUNT],
            rally_held: false,
            congresses: [0; COUNT],
            forests: [None; COUNT],
            last_initiative: None,
        }
    }

    pub fn total(&self) -> u16 {
        self.support.iter().copied().map(u16::from).sum()
    }

    pub fn global(&self) -> String {
        format!("{:.1} %", self.total() as f32 / COUNT as f32).replace('.', ",")
    }

    // A fictional tug of war between elapsed time and the movement's reach.
    fn score(year: u8, total: u16) -> f32 {
        let progress = (total - SEED as u16) as f32 / (GOAL * COUNT as u16 - SEED as u16) as f32;
        let time = year as f32 / YEARS as f32;
        let pace = progress - time;
        let recovery = RECOVERY_WEIGHT * progress.powi(3);
        (recovery + (PACE_WEIGHT + LATE_PRESSURE * time) * pace
            - TIME_PRESSURE * time * (1. - progress))
            .clamp(-PROJECTION_LIMIT, PROJECTION_LIMIT)
    }

    pub fn forest_years(&self, id: usize, year: u8) -> u8 {
        self.forests[id].map_or(0, |start| year.saturating_sub(start))
    }

    fn planting_years(&self, year: u8) -> u32 {
        (0..COUNT)
            .map(|i| u32::from(self.forest_years(i, year)))
            .sum()
    }

    pub fn trees(&self) -> u32 {
        self.planting_years(self.year) * TREES_PER_YEAR
    }

    fn update_climate(&mut self) {
        let recovery = self.planting_years(self.year) as f32 * FOREST_RECOVERY;
        let target = (Self::score(self.year, self.total()) + recovery.min(FOREST_LIMIT))
            .min(PROJECTION_LIMIT);
        self.previous_landscape = Landscape::from_score(self.climate_score);
        self.climate_score +=
            (target - self.climate_score).clamp(-ANNUAL_CLIMATE_CHANGE, ANNUAL_CLIMATE_CHANGE);
    }

    pub fn climate(&self) -> f32 {
        match self.outcome() {
            Some(Outcome::Won) => 1.,
            Some(Outcome::Lost) => -1.,
            None => self.climate_score,
        }
    }

    pub fn landscape(&self) -> Landscape {
        Landscape::from_score(self.climate())
    }

    pub fn turning_point(&self) -> bool {
        self.landscape() != self.previous_landscape
    }

    pub fn outcome(&self) -> Option<Outcome> {
        if self.total() >= GOAL * COUNT as u16 {
            Some(Outcome::Won)
        } else if self.year >= YEARS {
            Some(Outcome::Lost)
        } else {
            None
        }
    }

    pub fn event(&self) -> Option<Event> {
        let (name, action) = match self.year + 1 {
            5 => ("Campuswoche", Kitchen),
            10 => ("Sommerfest", Festival),
            15 => ("Bahnfestival", Tour),
            20 => ("Semesterstart", Kitchen),
            25 => ("Weltvegantag", Festival),
            30 => ("Welttournee", Tour),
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

    pub fn reached(&self) -> usize {
        self.support.iter().filter(|&&v| v > 0).count()
    }

    pub fn can_organize(&self, id: usize, initiative: Initiative) -> bool {
        let can_grow = || neighbors(id).any(|j| self.support[j] < MAX);
        self.outcome().is_none()
            && self.support[id] > 0
            && match initiative {
                Initiative::March => !self.marches[id] && (self.support[id] < MAX || can_grow()),
                Initiative::Rally => {
                    !self.rally_held
                        && self.reached() >= RALLY_MIN
                        && self.support.iter().any(|&v| v > 0 && v < MAX)
                }
                Initiative::Congress => self.congresses[id] == 0 && can_grow(),
                Initiative::Forest => self.forests[id].is_none(),
            }
    }

    pub fn organize(&mut self, id: usize, initiative: Initiative) -> bool {
        if !self.can_organize(id, initiative) {
            return false;
        }
        let before = self.support;
        match initiative {
            Initiative::March => {
                self.marches[id] = true;
                self.support[id] += MARCH_LOCAL;
                for j in neighbors(id) {
                    self.support[j] += MARCH_NEIGHBOR;
                }
            }
            Initiative::Rally => {
                self.rally_held = true;
                for value in &mut self.support {
                    if *value > 0 {
                        *value += RALLY_GAIN;
                    }
                }
            }
            Initiative::Congress => {
                self.support[id] += CONGRESS_LOCAL;
                self.congresses[id] = CONGRESS_DURATION;
            }
            Initiative::Forest => self.forests[id] = Some(self.year),
        }
        self.last_initiative = Some(initiative);
        self.settle(before);
        true
    }

    pub fn act(&mut self, id: usize, action: Action) {
        if !self.allowed(id, action) {
            return;
        }
        let before = self.support;
        self.last_initiative = None;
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
        self.settle(before);
    }

    fn settle(&mut self, before: [u8; COUNT]) {
        // Every city spreads from the same snapshot. A newly reached city can only relay next year.
        let network = self.support;
        for i in 0..COUNT {
            let spread = neighbors(i).any(|j| network[j] >= SPREAD);
            let lectures = neighbors(i).filter(|&j| self.congresses[j] > 0).count() as u8;
            let incoming = u8::from(spread) + lectures * CONGRESS_NEIGHBOR;
            let kitchen = self.kitchens[i] + u8::from(self.forests[i].is_some()) * FOREST_GAIN;
            self.support[i] = (network[i] + kitchen + incoming).min(MAX);
            self.gains[i] = self.support[i] - before[i];
        }
        for remaining in &mut self.congresses {
            *remaining = remaining.saturating_sub(1);
        }
        self.year += 1;
        self.update_climate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Initiative::*;

    #[test]
    fn march_reaches_neighbors_and_unlocks_one_global_rally() {
        let mut game = Campaign::new(BERLIN);
        assert!(!game.organize(BERLIN, Rally));
        assert!(!game.organize(0, March));
        assert_eq!(game.year, 0);
        assert!(game.organize(BERLIN, March));
        assert_eq!(game.support, [0, 1, 0, 0, 13, 1, 0, 1, 1, 0]);
        assert!(!game.organize(BERLIN, March));
        assert!(game.can_organize(1, March));
        assert!(game.organize(1, Rally));
        assert_eq!(game.support, [0, 4, 0, 0, 16, 4, 0, 4, 4, 0]);
        assert!(!game.organize(BERLIN, Rally));
        assert_eq!(game.year, 2);
    }

    #[test]
    fn congress_lasts_three_years_including_the_opening_year() {
        let mut game = Campaign::new(BERLIN);
        assert!(game.organize(BERLIN, Congress));
        assert_eq!(game.support[BERLIN], 10);
        assert_eq!(game.support[1], 1);
        assert!(!game.organize(BERLIN, Congress));
        game.organize(BERLIN, Forest);
        game.act(BERLIN, Kitchen);
        assert_eq!(game.support[1], 3);
        assert_eq!(game.year, 3);
        assert!(game.can_organize(BERLIN, Congress));
        game.act(BERLIN, Festival);
        assert_eq!(game.gains[1], 1);
    }

    #[test]
    fn forest_chapters_plant_independently_and_recover_land() {
        let mut game = Campaign::new(BERLIN);
        assert!(game.organize(BERLIN, Forest));
        assert_eq!(game.trees(), TREES_PER_YEAR);
        assert_eq!(game.support[BERLIN], 6);
        assert!(game.climate() > Campaign::score(game.year, game.total()));
        assert!(!game.organize(BERLIN, Forest));
        assert!(!game.organize(1, Forest));
        game.act(BERLIN, Festival);
        game.act(BERLIN, Festival);
        assert!(game.organize(1, Forest));
        assert_eq!(game.year, 4);
        assert_eq!(game.trees(), 5 * TREES_PER_YEAR);
        assert_eq!(game.gains[1], FOREST_GAIN + 1);
        assert_eq!(game.gains[BERLIN], FOREST_GAIN);
    }

    #[test]
    fn initiatives_respect_the_cap_and_end_the_campaign() {
        let mut game = Campaign::new(BERLIN);
        game.support = [99, 99, 99, 99, 99, 99, 0, 0, 0, 0];
        assert!(game.organize(BERLIN, Rally));
        assert_eq!(game.support, [100, 100, 100, 100, 100, 100, 1, 1, 1, 0]);
        assert_eq!(game.outcome(), Some(Outcome::Won));
        let final_state = game.clone();
        for project in INITIATIVES {
            assert!(!game.organize(BERLIN, project));
        }
        assert_eq!(game, final_state);
    }

    #[test]
    fn drought_can_be_reversed_and_invalid_actions_do_not_change_it() {
        let mut game = Campaign::new(BERLIN);
        assert_eq!(game.climate(), 0.);
        assert!(!game.turning_point());
        game.act(BERLIN, Tour);
        assert_eq!(game.climate(), 0.);
        for _ in 0..4 {
            game.act(BERLIN, Festival);
        }
        assert_eq!(game.landscape(), Landscape::Drought);
        for id in [BERLIN, 1, 7, 8, 5] {
            game.act(id, Kitchen);
        }
        for _ in 0..10 {
            let previous = game.climate();
            game.act(BERLIN, Tour);
            assert!((game.climate() - previous).abs() <= ANNUAL_CLIMATE_CHANGE + f32::EPSILON);
            if game.landscape() == Landscape::Recovery {
                break;
            }
        }
        assert_eq!(game.landscape(), Landscape::Recovery);
        assert!(game.turning_point());
    }

    #[test]
    fn growth_always_helps_at_the_same_point_in_time() {
        for year in 1..=YEARS {
            let mut last = -1.;
            for total in SEED as u16..=GOAL * COUNT as u16 {
                let score = Campaign::score(year, total);
                assert!(score >= last);
                last = score;
            }
        }
    }

    #[test]
    fn one_hop_per_year() {
        let mut game = Campaign::new(BERLIN);
        game.act(BERLIN, Festival);
        assert_eq!(game.reached(), 1);
        game.act(BERLIN, Festival);
        assert_eq!(game.support, [0, 1, 0, 0, 27, 1, 0, 1, 1, 0]);
        game.act(BERLIN, Tour);
        assert_eq!(game.support, [0, 5, 0, 0, 27, 5, 0, 5, 5, 0]);
    }

    #[test]
    fn invalid_actions_are_free_and_annual_bonus_persists() {
        let mut game = Campaign::new(BERLIN);
        game.act(BERLIN, Tour);
        game.act(0, Festival);
        assert_eq!(game.year, 0);
        game.act(BERLIN, Festival);
        for _ in 0..3 {
            game.act(BERLIN, Tour);
        }
        game.act(BERLIN, Kitchen);
        game.act(BERLIN, Kitchen);
        assert_eq!(game.year, 5);
        assert_eq!(game.kitchens[BERLIN], 3);
        game.act(1, Festival);
        assert_eq!(game.gains[BERLIN], 4);
    }

    #[test]
    fn each_start_can_win() {
        for start in 0..COUNT {
            let mut game = Campaign::new(start);
            for _ in 0..YEARS {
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
            assert!((20..=30).contains(&game.year));
            assert_eq!(game.climate(), 1.);
            let final_state = game.clone();
            game.act(start, Tour);
            assert_eq!(game, final_state);
        }
    }

    #[test]
    fn bonuses_return_every_five_years_and_the_last_action_can_win() {
        let mut game = Campaign::new(BERLIN);
        for year in 1..=30 {
            game.year = year - 1;
            assert_eq!(game.event().is_some(), year % 5 == 0);
        }
        game.support = [57; COUNT];
        game.support[BERLIN] = 62;
        assert_eq!(game.outcome(), None);
        game.act(BERLIN, Tour);
        assert_eq!(game.year, 30);
        assert_eq!(game.outcome(), Some(Outcome::Won));
    }

    #[test]
    fn local_strategy_can_lose() {
        let mut game = Campaign::new(0);
        for _ in 0..YEARS {
            let action = if game.allowed(0, Festival) {
                Festival
            } else {
                Tour
            };
            game.act(0, action);
        }
        assert_eq!(game.year, 30);
        assert_eq!(game.support[0], MAX);
        assert_eq!(game.outcome(), Some(Outcome::Lost));
        assert_eq!(game.climate(), -1.);
    }
}
