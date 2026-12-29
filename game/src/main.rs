mod campaign;
mod de;
mod globe;
mod hud;
mod input;

use bevy::{
    prelude::*,
    winit::{UpdateMode, WinitSettings},
};
use campaign::{Action, BERLIN, COUNT, Campaign, Initiative};
use globe::Orbit;
use std::time::Duration;

const WINDOW_SIZE: (u32, u32) = (1360, 820);
const SPACE: Color = Color::srgb_u8(4, 12, 25);
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const BACKGROUND_INTERVAL: Duration = Duration::from_secs(1);

fn main() {
    App::new()
        .insert_resource(ClearColor(SPACE))
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::reactive_low_power(FRAME_INTERVAL),
            unfocused_mode: UpdateMode::reactive_low_power(BACKGROUND_INTERVAL),
        })
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: bevy::asset::AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: de::TITLE.into(),
                        resolution: WINDOW_SIZE.into(),
                        canvas: Some("#game".into()),
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins(MaterialPlugin::<globe::Earth>::default())
        .init_gizmo_group::<globe::Halo>()
        .init_resource::<Orbit>()
        .init_resource::<Session>()
        .init_resource::<input::Pointer>()
        .add_systems(Startup, (globe::setup, hud::load_fonts))
        .add_systems(
            Update,
            (
                input::read,
                globe::update,
                globe::support,
                hud::paint,
                hud::position_markers,
                hud::hover,
                globe::routes,
            )
                .chain(),
        )
        .run();
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Overlay {
    Help,
    Restart,
    Initiatives,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Network,
    Planet,
    Before,
}

#[derive(Resource)]
struct Session {
    game: Option<Campaign>,
    city: usize,
    overlay: Option<Overlay>,
    view: View,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            game: None,
            city: BERLIN,
            overlay: None,
            view: View::Network,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intent {
    Select(usize),
    Prev,
    Next,
    Start,
    Act(Action),
    Initiatives,
    Organize(Initiative),
    Help,
    Restart,
    Reset,
    Close,
    Planet,
    Compare,
    Network,
    Arctic,
    Sahara,
    ZoomIn,
    ZoomOut,
    Center,
}

impl Session {
    fn support(&self, id: usize) -> u8 {
        self.game.as_ref().map_or(0, |game| game.support[id])
    }

    fn apply(&mut self, command: Intent, orbit: &mut Orbit) {
        use Intent::*;
        match command {
            Close => self.overlay = None,
            Help => self.overlay = Some(Overlay::Help),
            Initiatives => {
                if self.support(self.city) > 0 && self.view == View::Network {
                    self.overlay = Some(Overlay::Initiatives);
                }
            }
            Restart => self.overlay = Some(Overlay::Restart),
            Planet => {
                self.view = View::Planet;
                orbit.sahara();
            }
            Compare => {
                self.view = if self.view == View::Before {
                    View::Planet
                } else {
                    View::Before
                }
            }
            Network => {
                self.view = View::Network;
                orbit.focus(self.city);
            }
            Arctic => orbit.arctic(),
            Sahara => orbit.sahara(),
            Reset => {
                *self = Self::default();
                *orbit = Orbit::default();
            }
            Start => {
                self.game = Some(Campaign::new(self.city));
                orbit.focus(self.city);
            }
            Act(action) => {
                if let Some(game) = &mut self.game {
                    game.act(self.city, action);
                }
            }
            Organize(project) => {
                if let Some(game) = &mut self.game
                    && game.organize(self.city, project)
                {
                    self.overlay = None;
                }
            }
            Select(i) => {
                self.city = i;
                orbit.focus(i)
            }
            Prev => self.apply(Select((self.city + COUNT - 1) % COUNT), orbit),
            Next => self.apply(Select((self.city + 1) % COUNT), orbit),
            ZoomIn => orbit.zoom(1.),
            ZoomOut => orbit.zoom(-1.),
            Center => orbit.focus(self.city),
        }
        if matches!(command, Act(_) | Organize(_))
            && self.game.as_ref().and_then(Campaign::outcome).is_some()
        {
            self.apply(Planet, orbit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_valid_project_uses_a_month_and_closes_the_menu() {
        let mut session = Session::default();
        let mut orbit = Orbit::default();
        session.apply(Intent::Start, &mut orbit);
        session.apply(Intent::Initiatives, &mut orbit);
        session.apply(Intent::Organize(Initiative::Rally), &mut orbit);
        assert!(session.overlay == Some(Overlay::Initiatives));
        assert_eq!(session.game.as_ref().unwrap().month, 0);
        session.apply(Intent::Close, &mut orbit);
        session.apply(Intent::Initiatives, &mut orbit);
        session.apply(Intent::Organize(Initiative::Forest), &mut orbit);
        assert!(session.overlay.is_none());
        assert_eq!(session.game.as_ref().unwrap().month, 1);
        session.apply(Intent::Reset, &mut orbit);
        session.apply(Intent::Start, &mut orbit);
        assert_eq!(session.game.as_ref().unwrap().trees(), 0);
    }

    #[test]
    fn comparing_the_planet_does_not_spend_a_turn() {
        let mut session = Session::default();
        let mut orbit = Orbit::default();
        session.apply(Intent::Start, &mut orbit);
        session.apply(Intent::Act(Action::Festival), &mut orbit);
        let snapshot = session.game.clone();
        for cmd in [Intent::Planet, Intent::Arctic, Intent::Compare] {
            session.apply(cmd, &mut orbit);
        }
        assert!(session.view == View::Before);
        session.apply(Intent::Compare, &mut orbit);
        assert!(session.view == View::Planet);
        session.apply(Intent::Network, &mut orbit);
        assert!(session.view == View::Network);
        assert_eq!(snapshot, session.game);
    }

    #[test]
    fn changing_cities_and_cancelling_restart_preserve_progress() {
        let mut session = Session::default();
        let mut orbit = Orbit::default();
        for cmd in [
            Intent::Select(0),
            Intent::Start,
            Intent::Act(Action::Festival),
            Intent::Prev,
            Intent::Restart,
            Intent::Close,
        ] {
            session.apply(cmd, &mut orbit);
        }
        assert_eq!(session.city, COUNT - 1);
        assert_eq!(session.game.as_ref().unwrap().month, 1);
        assert!(session.support(0) >= campaign::SPREAD);
        assert!(session.overlay.is_none());
        session.apply(Intent::Next, &mut orbit);
        assert_eq!(session.city, 0);
        session.apply(Intent::Restart, &mut orbit);
        session.apply(Intent::Reset, &mut orbit);
        assert!(session.game.is_none());
        assert_eq!(session.city, BERLIN);
        assert!(session.overlay.is_none());
    }
}
