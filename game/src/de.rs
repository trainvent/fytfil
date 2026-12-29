use crate::{Overlay, Session, campaign::*};

pub const TITLE: &str = "Fytfil – Mach die Welt grün";
pub const BRAND: &str = "FYTFIL";
pub const CHOOSE: &str = "WÄHLE DEINE STARTSTADT";
pub const NEW: &str = "NEU";
pub const CENTER: &str = "ZIEL";
pub const START: &str = "KAMPAGNE STARTEN";
pub const PLANET: &str = "ERDE";
pub const BEFORE: &str = "VORHER";
pub const AFTER: &str = "NACHHER";
pub const ARCTIC: &str = "ARKTIS";
pub const SAHARA: &str = "SAHARA";
pub const AGAIN: &str = "NOCH MAL";
pub const ORIGINAL: &str = "DIE WELT ZU BEGINN";
pub const TODAY: &str = "Vor deiner ersten Kampagne";
pub const ORIGINAL_STORY: &str =
    "Die Sahara reicht bis zum Roten Meer. Im Norden treibt Packeis zwischen Grönland und dem Pol.";
pub const BACK: &str = "ZURÜCK";
pub const CLOSE: &str = "SCHLIESSEN";
pub const INITIATIVES_LABEL: &str = "INITIATIVEN";
pub const INITIATIVES_HINT: &str = "Protest & mehr";

fn tree_count(count: u32) -> String {
    const THOUSAND: u32 = 1000;
    if count < THOUSAND {
        return count.to_string();
    }
    format!("{}.{:03}", count / THOUSAND, count % THOUSAND)
}

fn trees(count: u32) -> String {
    format!("{} Bäume gepflanzt", tree_count(count))
}

pub fn story_with_trees(game: &Campaign, story: &str) -> String {
    if game.trees() == 0 {
        return story.into();
    }
    format!("{story}\nSeitan Forest · {}", trees(game.trees()))
}

pub fn initiative_card(
    game: &Campaign,
    city: usize,
    project: Initiative,
) -> (&'static str, String, String) {
    use Initiative::*;
    let full = "ALLE ERREICHT";
    match project {
        March => (
            "LAUTER LAUCH",
            format!(
                "Eine Demo pro Stadt. +{MARCH_LOCAL} vor Ort und +{MARCH_NEIGHBOR} in jeder Nachbarstadt."
            ),
            if game.marches[city] {
                "HIER SCHON DEMONSTRIERT"
            } else if !game.can_organize(city, project) {
                full
            } else {
                "DEMO STARTEN"
            }
            .into(),
        ),
        Rally => (
            "RÜBENREBELLION",
            format!(
                "Weltweiter Protest für +{RALLY_GAIN} in jeder erreichten Stadt. Einmal pro Partie."
            ),
            if game.rally_held {
                "PROTEST VORBEI".into()
            } else if game.reached() < RALLY_MIN {
                format!("AB {RALLY_MIN} STÄDTEN")
            } else if !game.can_organize(city, project) {
                full.into()
            } else {
                "WELTWEIT PROTESTIEREN".into()
            },
        ),
        Congress => (
            "AUFKLÄRUNGSKONGRESS",
            format!(
                "+{CONGRESS_LOCAL} vor Ort. Für {CONGRESS_DURATION} Monate erhält jede Nachbarstadt monatlich +{CONGRESS_NEIGHBOR}."
            ),
            match game.congresses[city] {
                0 if !game.can_organize(city, project) => full.into(),
                0 => "KONGRESS ABHALTEN".into(),
                1 => "NOCH 1 MONAT AKTIV".into(),
                n => format!("NOCH {n} MONATE AKTIV"),
            },
        ),
        Forest => (
            "SEITAN FOREST",
            format!(
                "Monatlich {} neue Bäume und +{FOREST_GAIN} vor Ort durch die vegane Küche.",
                tree_count(TREES_PER_MONTH)
            ),
            if game.forests[city].is_some() {
                trees(u32::from(game.forest_months(city, game.month)) * TREES_PER_MONTH)
                    .to_uppercase()
            } else if game.trees() > 0 {
                "ORTSGRUPPE GRÜNDEN".into()
            } else {
                "INITIATIVE GRÜNDEN".into()
            },
        ),
    }
}

pub fn headline(session: &Session) -> (String, String) {
    if let Some(game) = &session.game {
        let month = (game.month + 1).min(MONTHS);
        (
            format!("MONAT {month} / {MONTHS}     |     {} VEGAN", game.global()),
            format!("Ziel {GOAL} %   ·   {}", landscape(game.landscape())),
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
    } else if let Some(project) = game.last_initiative {
        match project {
            Initiative::March => format!("Lauter Lauch{gap}Die Demo zieht Kreise."),
            Initiative::Rally => format!("Rübenrebellion{gap}Weltweiter Protest"),
            Initiative::Congress => format!("Kongress eröffnet{gap}Die Vortragsreihe läuft."),
            Initiative::Forest => format!("Seitan Forest{gap}{}", trees(game.trees())),
        }
    } else if game.turning_point() {
        dispatch(game.landscape()).into()
    } else {
        let gain: u16 = game.gains.iter().map(|&v| v as u16).sum();
        if gain > 0 {
            format!(
                "Weltweit +{:.1} Punkte{gap}{} Städte erreicht",
                gain as f32 / COUNT as f32,
                game.reached()
            )
            .replace('.', ",")
        } else {
            format!("Ab {SPREAD} % erreichst du auch Nachbarstädte.")
        }
    }
}

pub fn dialog(session: &Session, overlay: Overlay) -> (&'static str, String, Option<&'static str>) {
    match overlay {
        Overlay::Initiatives => (
            INITIATIVES_LABEL,
            format!(
                "{} · Monat {} von {MONTHS}",
                CITIES[session.city].name,
                session.game.as_ref().map_or(1, |game| game.month + 1)
            ),
            None,
        ),
        Overlay::Help => (
            "SO SPIELST DU",
            format!(
                "Erreiche in {MONTHS} Monaten im Schnitt {GOAL} % über alle {COUNT} Städte. Je schneller du wächst, desto eher weicht die Dürre.\n\nStarte mit {SEED} % in einer Stadt. Pro Monat hast du eine Aktion. Streetfood wirkt sofort, eine Mensa jeden Monat. Ab {TOUR_MIN} % erreicht eine Tour alle verbundenen Städte.\n\nAb {SPREAD} % schickt eine Stadt jeden Monat einen Punkt an jede Nachbarstadt. Grüne Aktionen bringen einen Bonus. Unter „Initiativen“ kannst du Proteste und Kongresse organisieren oder Wald pflanzen.\n\nZiehe zum Drehen und zoome mit Mausrad oder zwei Fingern. Unter „Erde“ siehst du, wie sich die Welt verändert."
            ),
            None,
        ),
        Overlay::Restart => (
            "NEU STARTEN?",
            "Die laufende Kampagne geht verloren.".into(),
            Some("NEU STARTEN"),
        ),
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

pub fn landscape(state: Landscape) -> &'static str {
    match state {
        Landscape::Fires => "Großbrände",
        Landscape::Drought => "Die Wüsten wachsen",
        Landscape::Balance => "Am Kipppunkt",
        Landscape::Recovery => "Die Erde erholt sich",
        Landscape::Bloom => "Die Wüste blüht",
    }
}

fn dispatch(state: Landscape) -> &'static str {
    match state {
        Landscape::Fires => "Feuer ziehen durch die letzten Wälder.",
        Landscape::Drought => "Das Packeis bricht auf. Böden trocknen aus.",
        Landscape::Balance => "Die Erde steht am Kipppunkt.",
        Landscape::Recovery => "Im Sahel sprießen die ersten Gräser.",
        Landscape::Bloom => "Grüne Täler durchziehen die Sahara.",
    }
}

pub fn planet(game: &Campaign) -> (String, String, &'static str) {
    let (title, story) = match game.outcome() {
        Some(Outcome::Won) => (
            "DIE GRÜNE WENDE",
            "Eine Generation später ziehen sich grüne Täler durch die Sahara und Arabien. Das Packeis kehrt zurück.",
        ),
        Some(Outcome::Lost) => (
            "DAS GESCHÄFT MIT DEM EIS",
            "Eine Generation später brennen die Wälder. Milliardäre verkaufen das letzte Trinkwasser aus dem Polareis.",
        ),
        None => {
            return (
                landscape(game.landscape()).to_uppercase(),
                format!(
                    "Kampagne · {} von {MONTHS} Monaten · {} vegan",
                    game.month,
                    game.global()
                ),
                dispatch(game.landscape()),
            );
        }
    };
    (
        title.into(),
        format!(
            "{} vegan · Ziel {GOAL} % · {} Monate",
            game.global(),
            game.month
        ),
        story,
    )
}
