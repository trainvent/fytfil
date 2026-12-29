use crate::{Overlay, Session, campaign::*};

pub const TITLE: &str = "Fytfil – Mach die Welt vegan";
pub const BRAND: &str = "FYTFIL";
pub const CHOOSE: &str = "WÄHLE DEINE STARTSTADT";
pub const NEW: &str = "NEU";
pub const CENTER: &str = "ZIEL";
pub const START: &str = "KAMPAGNE STARTEN";
pub const RESULT: &str = "ERGEBNIS";
pub const BACK: &str = "ZURÜCK";
pub const CLOSE: &str = "SCHLIESSEN";

pub fn headline(session: &Session) -> (String, String) {
    if let Some(game) = &session.game {
        let month = (game.month + 1).min(MONTHS);
        (
            format!("MONAT {month} / {MONTHS}     |     {} VEGAN", game.global()),
            format!("Weltweites Ziel   {GOAL} %"),
        )
    } else {
        (
            CHOOSE.into(),
            format!("Erreiche weltweit {GOAL} % vegan in {MONTHS} Monaten."),
        )
    }
}

pub fn effect(game: &Campaign, city: usize, action: Action) -> String {
    let n = game.power(city, action);
    match action {
        Action::Kitchen if game.kitchens[city] > 0 => {
            format!("Schon offen (+{})", game.kitchens[city])
        }
        Action::Tour if game.support[city] < TOUR_MIN => {
            format!("Ab {TOUR_MIN} %")
        }
        _ if !game.allowed(city, action) => "Ziel erreicht".into(),
        Action::Festival => format!("+{n} vor Ort"),
        Action::Kitchen => format!("+{n} pro Monat"),
        Action::Tour => format!("+{n} je Zielstadt"),
    }
}

pub fn news(game: &Campaign, compact: bool) -> String {
    let gap = if compact { " · " } else { "\n" };
    if let Some(e) = game.event() {
        format!("{}{gap}Bonus für {}", e.name, e.action.label())
    } else {
        let gain: u16 = game.gains.iter().map(|&v| v as u16).sum();
        if gain > 0 {
            format!(
                "Weltweit +{:.1} Punkte{gap}{} Städte erreicht",
                gain as f32 / COUNT as f32,
                game.support.iter().filter(|&&s| s > 0).count()
            )
            .replace('.', ",")
        } else {
            format!("Ab {SPREAD} % erreichst du auch Nachbarstädte.")
        }
    }
}

pub fn dialog(session: &Session, overlay: Overlay) -> (&'static str, String, Option<&'static str>) {
    match overlay {
        Overlay::Help => (
            "SO SPIELST DU",
            format!(
                "Erreiche in {MONTHS} Monaten im Schnitt {GOAL} % über alle {COUNT} Städte.\n\nStarte mit {SEED} % in einer Stadt. Pro Monat hast du eine Aktion. Streetfood wirkt sofort, eine Mensa jeden Monat. Ab {TOUR_MIN} % erreicht eine Tour alle verbundenen Städte.\n\nAb {SPREAD} % schickt eine Stadt jeden Monat einen Punkt an jede Nachbarstadt. Grüne Aktionen bringen einen Bonus.\n\nZiehen zum Drehen, Mausrad oder zwei Finger zum Zoomen. Pfeile wechseln die Stadt, 1 bis 3 wählen Aktionen."
            ),
            None,
        ),
        Overlay::Restart => (
            "NEU STARTEN?",
            "Die laufende Kampagne geht verloren.".into(),
            Some("NEU STARTEN"),
        ),
        Overlay::Result => {
            let game = session.game.as_ref().unwrap();
            (
                if game.outcome() == Some(Outcome::Won) {
                    "ZIEL ERREICHT!"
                } else {
                    "ZEIT ABGELAUFEN"
                },
                format!(
                    "Nach {} Monaten leben weltweit {} vegan.\nDu hast {} von {COUNT} Städten erreicht.",
                    game.month,
                    game.global(),
                    game.support.iter().filter(|&&n| n > 0).count()
                ),
                Some("NOCH MAL"),
            )
        }
    }
}

pub fn strength(city: &City) -> String {
    format!("{} mit Bonus", city.strength.label())
}
pub fn routes(id: usize) -> String {
    format!("{} Verbindungen", neighbors(id).count())
}
pub fn origins(id: usize) -> String {
    let from = neighbors(id)
        .map(|i| CITIES[i].name)
        .collect::<Vec<_>>()
        .join(" · ");
    format!("Erreiche {} über\n{from}", CITIES[id].name)
}
pub fn local(value: u8) -> String {
    format!("{value} % vegan")
}
