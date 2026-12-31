use crate::{Intent, Overlay, Session, View, campaign::*, de, globe::Orbit};
use bevy::prelude::*;

const AMBER: Color = Color::srgb_u8(255, 166, 90);
const STORY_WIDTH: f32 = 920.;
const STORY_HEIGHT: f32 = 108.;
const STORY_COMPACT_HEIGHT: f32 = 180.;
const LIME: Color = Color::srgb_u8(182, 250, 80);
const INK: Color = Color::srgb_u8(8, 21, 34);
const PANEL: Color = Color::srgba_u8(9, 27, 45, 245);
const BORDER: Color = Color::srgba_u8(156, 214, 238, 85);
const BUTTON: Color = Color::srgb_u8(27, 54, 76);
const MUTED: Color = Color::srgb_u8(186, 211, 228);
const HOVER: Color = Color::srgb_u8(46, 83, 105);
const LIGHT: Color = Color::srgb_u8(207, 255, 140);
const DISABLED: Color = Color::srgb_u8(117, 144, 163);
const ROUND: f32 = 10.;
const BASE_WIDTH: f32 = 1220.;
const BASE_HEIGHT: f32 = 780.;
const COMPACT_WIDTH: f32 = 1100.;
const MAX_SCALE: f32 = 2.;
const PORTRAIT_HEIGHT: f32 = 1000.;
const BODY: f32 = 17.;
const HEADING: f32 = 30.;
const KEY: f32 = 48.;
const MARGIN: f32 = 22.;
const DOCK_HEIGHT: f32 = 100.;
const PORTRAIT_DOCK_HEIGHT: f32 = 166.;
const TAG_HEIGHT: f32 = 28.;
const PORTRAIT_WIDTH: f32 = 540.;
const PROJECT_WIDTH: f32 = 824.;
const PROJECT_HEIGHT: f32 = 195.;
const PROJECT_PHONE_HEIGHT: f32 = 152.;
const PROJECT_GAP: f32 = 12.;
const PROJECT_HEADER: f32 = 98.;
const PROJECT_FOOTER: f32 = 80.;
const SKY: Color = Color::srgb_u8(115, 214, 255);

#[derive(Resource)]
pub struct Fonts {
    display: Handle<Font>,
    body: Handle<Font>,
}
pub fn load_fonts(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        display: assets.load("display.ttf"),
        body: assets.load("body.ttf"),
    });
}

#[derive(Component)]
pub struct Hud;

#[derive(Component)]
pub struct Control {
    pub rect: Rect,
    pub command: Intent,
    color: Color,
}

#[derive(Component)]
pub struct Marker {
    pub id: usize,
    pub tag: Option<Rect>,
    offset: Vec2,
    scale: f32,
}

struct Frame<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    fonts: &'a Fonts,
    scale: f32,
    screen: Vec2,
    z: i32,
}

fn area(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w, y + h)
}

impl Frame<'_, '_, '_> {
    fn compact(&self) -> bool {
        self.screen.x < COMPACT_WIDTH
    }

    fn panel(&mut self, r: Rect, bg: Color, border: Color, radius: f32) -> Entity {
        self.z += 1;
        self.commands
            .spawn((
                Hud,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(r.min.x * self.scale),
                    top: px(r.min.y * self.scale),
                    width: px(r.width() * self.scale),
                    height: px(r.height() * self.scale),
                    border_radius: BorderRadius::all(px(radius * self.scale)),
                    border: UiRect::all(px(if border == Color::NONE { 0. } else { 1. })),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor::all(border),
                BackgroundColor(bg),
                GlobalZIndex(self.z),
            ))
            .id()
    }
    fn text(
        &mut self,
        id: Entity,
        label: impl Into<String>,
        size: f32,
        color: Color,
        display: bool,
    ) {
        let font = if display {
            self.fonts.display.clone()
        } else {
            self.fonts.body.clone()
        };
        self.commands.entity(id).with_child((
            Text::new(label.into()),
            TextColor(color),
            TextFont {
                font: font.into(),
                font_size: FontSize::Px(size * self.scale),
                ..default()
            },
            TextLayout::justify(Justify::Center),
        ));
    }
    fn label(&mut self, r: Rect, label: impl Into<String>, size: f32, color: Color, display: bool) {
        let id = self.panel(r, Color::NONE, Color::NONE, 0.);
        self.text(id, label, size, color, display);
    }
    fn bind(&mut self, id: Entity, r: Rect, command: Intent, color: Color) {
        self.commands.entity(id).insert(Control {
            rect: Rect::from_corners(r.min * self.scale, r.max * self.scale),
            command,
            color,
        });
    }
    fn button(&mut self, r: Rect, label: &str, command: Intent, primary: bool) {
        let (bg, fg) = if primary {
            (LIME, INK)
        } else {
            (BUTTON, Color::WHITE)
        };
        let id = self.panel(r, bg, BORDER, ROUND);
        self.text(id, label, if primary { 24. } else { 21. }, fg, true);
        self.bind(id, r, command, bg);
    }
    fn marker(&mut self, session: &Session, id: usize) {
        let selected = id == session.city;
        let reached = session.support(id) > 0;
        let accent = if selected || reached {
            LIME
        } else {
            Color::WHITE
        };
        self.z = if selected { 5 } else { 1 };
        let radius = if selected { 15. } else { 10. };
        let part = |ui: &mut Self, r: Rect, bg, border, corners| {
            let e = ui.panel(r, bg, border, corners);
            ui.commands.entity(e).insert(Marker {
                id,
                tag: (r.min.y > 0.).then_some(r),
                offset: r.min,
                scale: ui.scale,
            });
            e
        };
        let dot = |r: f32| area(-r, -r, r * 2., r * 2.);
        if selected {
            part(
                self,
                dot(radius + 6.),
                Color::srgba_u8(179, 255, 30, 95),
                LIME,
                99.,
            );
        }
        part(self, dot(radius), INK, accent, 99.);
        part(self, dot(radius * 0.56), accent, Color::NONE, 99.);
        let name = CITIES[id].name;
        let title = if let Some(game) = &session.game {
            format!("{name}  {} %", game.support[id])
        } else {
            name.into()
        };
        let width = title.chars().count() as f32 * 8.6 + 18.;
        let tag = part(
            self,
            area(-width / 2., radius + 8., width, TAG_HEIGHT),
            if selected { LIME } else { PANEL },
            Color::NONE,
            6.,
        );
        self.text(tag, title, 16., if selected { INK } else { accent }, false);
    }
    fn header(&mut self, session: &Session) {
        let w = self.screen.x;
        let mid = w * 0.5;
        let compact = self.compact();
        if !compact {
            self.label(area(MARGIN, MARGIN, 100., 46.), de::BRAND, 40., LIME, true);
        }
        let (headline, caption) = de::headline(session);
        let width = if compact { w - 166. } else { 560. };
        let title_size = if compact { 24. } else { 34. };
        let title = self.panel(
            area(mid - width / 2., 10., width, 72.),
            PANEL,
            BORDER,
            ROUND,
        );
        self.text(title, headline, title_size, Color::WHITE, true);
        let caption_color = session.game.as_ref().map_or(MUTED, climate_color);
        self.text(title, caption, 16., caption_color, false);
        if let Some(game) = &session.game {
            let progress = (game.total() as f32 / (COUNT as f32 * GOAL as f32)).min(1.);
            self.panel(
                area(mid - width / 2., 79., width * progress, 4.),
                LIME,
                Color::NONE,
                2.,
            );
        }
        let right = w - MARGIN - KEY;
        self.button(area(right, MARGIN, KEY, KEY), "?", Intent::Help, false);
        if session.game.is_some() {
            let planet_button = if compact {
                area(mid + 88., 95., 85., KEY)
            } else {
                area(right - 205., MARGIN, 89., KEY)
            };
            self.button(planet_button, de::PLANET, Intent::Planet, false);
            let x = if compact { MARGIN } else { right - 106. };
            self.button(
                area(x, MARGIN, if compact { KEY } else { 94. }, KEY),
                de::NEW,
                Intent::Restart,
                false,
            );
        }
        let y = self.screen.y * 0.5;
        for (i, (label, cmd)) in [
            ("+", Intent::ZoomIn),
            ("–", Intent::ZoomOut),
            (de::CENTER, Intent::Center),
        ]
        .into_iter()
        .enumerate()
        {
            let step = (i as f32 - 1.5) * (KEY + 6.);
            let r = if compact {
                area(mid + step, 95., KEY, KEY)
            } else {
                area(right, y + step, KEY, KEY)
            };
            self.button(r, label, cmd, false);
        }
    }

    fn roster(&mut self, session: &Session, game: &Campaign) {
        let row = 34.;
        let width = 182.;
        let top = self.screen.y * 0.47 - row * COUNT as f32 / 2.;
        for (i, city) in CITIES.iter().enumerate() {
            let bg = if i == session.city { LIME } else { PANEL };
            let fg = if i == session.city {
                INK
            } else if game.support[i] > 0 {
                Color::WHITE
            } else {
                MUTED
            };
            let r = area(MARGIN, top + i as f32 * row, width, row - 2.);
            let id = self.panel(r, bg, Color::NONE, 4.);
            self.text(
                id,
                format!("{}   {} %", city.name, game.support[i]),
                16.,
                fg,
                false,
            );
            self.bind(id, r, Intent::Select(i), bg);
        }
    }

    fn dock(&mut self, session: &Session) {
        let compact = self.compact();
        let width = (self.screen.x - 2. * MARGIN).min(940.);
        let x = (self.screen.x - width) / 2.;
        let h = if compact {
            PORTRAIT_DOCK_HEIGHT
        } else {
            DOCK_HEIGHT
        };
        let y = self.screen.y - h - MARGIN;
        self.panel(area(x, y, width, h), PANEL, BORDER, ROUND);
        let city = &CITIES[session.city];
        let picker = if compact { width } else { 306. };
        let arrows_y = y + if compact { 14. } else { 26. };
        self.button(area(x + 14., arrows_y, KEY, KEY), "<", Intent::Prev, false);
        self.button(
            area(x + picker - KEY - 14., arrows_y, KEY, KEY),
            ">",
            Intent::Next,
            false,
        );
        let name = self.panel(
            area(
                x + KEY + 14.,
                y,
                picker - 2. * KEY - 28.,
                if compact { 76. } else { h },
            ),
            Color::NONE,
            Color::NONE,
            0.,
        );
        self.text(name, city.country, 15., MUTED, false);
        self.text(name, city.name.to_uppercase(), HEADING, Color::WHITE, true);
        if let Some(game) = &session.game {
            self.text(
                name,
                de::local(game.support[session.city]),
                16.,
                LIME,
                false,
            );
        }
        let start = if compact { x + 12. } else { x + picker };
        let top = if compact { y + 80. } else { y + 14. };
        let free = x + width - start - 14.;
        let bar = area(start, top, free, 72.);
        let Some(game) = &session.game else {
            let play = if compact { 190. } else { 245. };
            let perk = self.panel(
                area(start, top, free - play, 72.),
                Color::NONE,
                Color::NONE,
                0.,
            );
            self.text(perk, de::strength(city), BODY, LIME, false);
            self.text(perk, de::routes(session.city), BODY, MUTED, false);
            self.button(
                area(start + free - play, top, play, 72.),
                de::START,
                Intent::Start,
                true,
            );
            return;
        };
        if game.support[session.city] == 0 {
            self.label(bar, de::origins(session.city), BODY, MUTED, false);
        } else {
            let gap = 8.;
            let slots = ACTIONS.len() as f32 + 1.;
            let w = (free + gap) / slots - gap;
            let action_font_size = if compact { 18. } else { 23. };
            let detail_size = if compact { 14. } else { 16. };
            for (i, action) in ACTIONS.into_iter().enumerate() {
                let r = area(start + i as f32 * (w + gap), top, w, 72.);
                let enabled = game.allowed(session.city, action);
                let desc = de::effect(game, session.city, action);
                let bonus =
                    city.strength == action || game.event().is_some_and(|e| e.action == action);
                let e = self.panel(
                    r,
                    if enabled { BUTTON } else { INK },
                    if enabled && bonus { LIME } else { BORDER },
                    ROUND,
                );
                self.text(
                    e,
                    action.label().to_uppercase(),
                    action_font_size,
                    if !enabled {
                        DISABLED
                    } else if bonus {
                        LIME
                    } else {
                        Color::WHITE
                    },
                    true,
                );
                self.text(
                    e,
                    desc,
                    detail_size,
                    if enabled { MUTED } else { DISABLED },
                    false,
                );
                if enabled {
                    self.bind(e, r, Intent::Act(action), BUTTON)
                }
            }
            let r = area(start + free - w, top, w, 72.);
            let projects = self.panel(r, BUTTON, SKY, ROUND);
            self.text(projects, de::INITIATIVES_LABEL, action_font_size, SKY, true);
            self.text(projects, de::INITIATIVES_HINT, detail_size, MUTED, false);
            self.bind(projects, r, Intent::Initiatives, BUTTON);
        }
        let caption = de::news(game, compact);
        let info_area = if compact {
            area(self.screen.x / 2. - 220., y - 43., 440., 35.)
        } else {
            area(self.screen.x - MARGIN - 225., y - 84., 225., 70.)
        };
        let info = self.panel(info_area, PANEL, BORDER, ROUND);
        let color = if game.turning_point() && game.event().is_none() {
            climate_color(game)
        } else {
            LIME
        };
        self.text(info, caption, BODY, color, false);
    }

    fn planet(&mut self, game: &Campaign, before: bool) {
        let compact = self.compact();
        let mid = self.screen.x / 2.;
        let width = (self.screen.x - MARGIN * 2.).min(STORY_WIDTH);
        let x = mid - width / 2.;
        let height = if compact {
            STORY_COMPACT_HEIGHT
        } else {
            STORY_HEIGHT
        };
        let y = self.screen.y - height - MARGIN;
        let (title, caption, story) = if before {
            (de::ORIGINAL.into(), de::TODAY.into(), de::ORIGINAL_STORY)
        } else {
            de::planet(game)
        };
        let accent = if before { MUTED } else { climate_color(game) };
        let title_width = width.min(560.);
        let header = self.panel(
            area(mid - title_width / 2., 10., title_width, 72.),
            PANEL,
            BORDER,
            ROUND,
        );
        self.text(header, title, HEADING, accent, true);
        self.text(header, caption, BODY, Color::WHITE, false);
        self.panel(area(x, y, width, height), PANEL, BORDER, ROUND);
        let controls = if compact { width - MARGIN } else { 444. };
        let lines = if compact {
            area(x + MARGIN, y, width - 2. * MARGIN, 100.)
        } else {
            area(x + MARGIN, y, width - controls - 2. * MARGIN, height)
        };
        let story = if before {
            story.into()
        } else {
            de::story_with_trees(game, story)
        };
        self.label(lines, story, BODY, Color::WHITE, false);
        let bx = x + width - controls - MARGIN / 2.;
        let by = if compact {
            y + height - KEY - MARGIN
        } else {
            y + (height - KEY) / 2.
        };
        let toggle = if before { de::AFTER } else { de::BEFORE };
        let exit = if game.outcome().is_some() {
            (de::AGAIN, Intent::Reset)
        } else {
            (de::BACK, Intent::Network)
        };
        let buttons = [
            (de::SAHARA, Intent::Sahara),
            (de::ARCTIC, Intent::Arctic),
            (toggle, Intent::Compare),
            exit,
        ];
        let step = controls / buttons.len() as f32;
        for (i, (label, intent)) in buttons.into_iter().enumerate() {
            self.button(
                area(bx + i as f32 * step, by, step - 6., KEY),
                label,
                intent,
                intent == exit.1,
            );
        }
    }

    fn projects(&mut self, game: &Campaign, city: usize, bounds: Rect) {
        let compact = self.compact();
        let columns = if compact { 1 } else { 2 };
        let width =
            (bounds.width() - MARGIN * 2. - (columns - 1) as f32 * PROJECT_GAP) / columns as f32;
        let height = if compact {
            PROJECT_PHONE_HEIGHT
        } else {
            PROJECT_HEIGHT
        };
        for (i, project) in INITIATIVES.into_iter().enumerate() {
            let x = bounds.min.x + MARGIN + (i % columns) as f32 * (width + PROJECT_GAP);
            let y = bounds.min.y + PROJECT_HEADER + (i / columns) as f32 * (height + PROJECT_GAP);
            let (title, effect, button) = de::initiative_card(game, city, project);
            let enabled = game.can_organize(city, project);
            let accent = match project {
                Initiative::March | Initiative::Rally => AMBER,
                Initiative::Congress => SKY,
                Initiative::Forest => LIME,
            };
            let padding = PROJECT_GAP;
            let left = x + padding;
            let inner = width - padding * 2.;
            let line = if compact { 36. } else { 52. };
            self.panel(area(x, y, width, height), INK, BORDER, ROUND);
            self.label(area(left, y + 4., inner, line), title, 25., accent, true);
            self.label(
                area(left, y + line, inner, height - line - KEY - padding),
                effect,
                BODY,
                MUTED,
                false,
            );
            let r = area(left, y + height - KEY - padding, inner, KEY);
            if enabled {
                self.button(r, &button, Intent::Organize(project), false);
            } else {
                self.label(r, button, 20., DISABLED, true);
            }
        }
    }

    fn modal(&mut self, session: &Session, overlay: Overlay) {
        let initiatives = overlay == Overlay::Initiatives;
        let width = (self.screen.x - 40.).min(if initiatives { PROJECT_WIDTH } else { 580. });
        let height = match overlay {
            Overlay::Help => 490.,
            Overlay::Restart => 240.,
            Overlay::Initiatives => {
                let (rows, h) = if self.compact() {
                    (4., PROJECT_PHONE_HEIGHT)
                } else {
                    (2., PROJECT_HEIGHT)
                };
                PROJECT_HEADER + rows * (h + PROJECT_GAP) - PROJECT_GAP + PROJECT_FOOTER
            }
        };
        let x = (self.screen.x - width) / 2.;
        let y = (self.screen.y - height) / 2.;
        self.panel(
            area(0., 0., self.screen.x, self.screen.y),
            Color::srgba_u8(0, 7, 17, 200),
            Color::NONE,
            0.,
        );
        self.panel(area(x, y, width, height), PANEL, BORDER, ROUND);
        let (title, details, confirm) = de::dialog(session, overlay);
        self.label(area(x, y + 18., width, 44.), title, 34., LIME, true);
        if initiatives && let Some(game) = &session.game {
            self.label(area(x, y + 58., width, 28.), details, BODY, MUTED, false);
            self.projects(game, session.city, area(x, y, width, height));
        } else {
            self.label(
                area(x + 26., y + 65., width - 52., height - 150.),
                details,
                BODY,
                Color::WHITE,
                false,
            );
        }
        let bottom = y + height - 70.;
        if let Some(label) = confirm {
            self.button(
                area(x + 20., bottom, width / 2. - 26., KEY),
                de::BACK,
                Intent::Close,
                false,
            );
            self.button(
                area(x + width / 2. + 6., bottom, width / 2. - 26., KEY),
                label,
                Intent::Reset,
                true,
            );
        } else {
            self.button(
                area(x + 20., bottom, width - 40., KEY),
                de::CLOSE,
                Intent::Close,
                !initiatives,
            );
        }
    }
}

fn climate_color(game: &Campaign) -> Color {
    match game.landscape() {
        Landscape::Fires | Landscape::Drought => AMBER,
        Landscape::Balance => MUTED,
        Landscape::Bloom | Landscape::Recovery => LIME,
    }
}

pub fn paint(
    mut commands: Commands,
    session: Res<Session>,
    fonts: Res<Fonts>,
    window: Single<&Window>,
    mut last: Local<Vec2>,
    old: Query<Entity, With<Hud>>,
) {
    let size = window.size();
    if size.min_element() <= 0. || (size == *last && !session.is_changed()) {
        return;
    }
    *last = size;
    for id in &old {
        commands.entity(id).despawn();
    }
    let scale = (size.x / BASE_WIDTH)
        .min(size.y / BASE_HEIGHT)
        .min(MAX_SCALE);
    let scale = if size.y >= size.x {
        (size.x / PORTRAIT_WIDTH).min(size.y / PORTRAIT_HEIGHT)
    } else {
        scale
    };
    let mut ui = Frame {
        commands: &mut commands,
        fonts: &fonts,
        screen: size / scale,
        scale,
        z: 1,
    };
    if session.view != View::Network
        && let Some(game) = &session.game
    {
        ui.planet(game, session.view == View::Before);
        return;
    }
    for id in 0..COUNT {
        ui.marker(&session, id)
    }
    ui.z = 10;
    if let Some(overlay) = session.overlay {
        ui.modal(&session, overlay);
        return;
    }
    if !ui.compact()
        && let Some(game) = &session.game
    {
        ui.roster(&session, game)
    }
    ui.header(&session);
    ui.dock(&session);
}

pub fn position_markers(
    window: Single<&Window>,
    orbit: Res<Orbit>,
    mut markers: Query<(&mut Marker, &mut Node)>,
) {
    let size = window.size();
    let visible = Rect::from_corners(Vec2::ZERO, size);
    for (mut marker, mut node) in &mut markers {
        if let Some(p) = orbit
            .project(marker.id, size)
            .filter(|p| visible.contains(*p))
        {
            let scale = marker.scale;
            let mut xy = p + marker.offset * scale;
            if marker.tag.is_some() {
                let tag_size = Vec2::new(-marker.offset.x * 2., TAG_HEIGHT) * scale;
                let dock = if size.x / scale < COMPACT_WIDTH {
                    PORTRAIT_DOCK_HEIGHT + KEY
                } else {
                    DOCK_HEIGHT
                };
                if xy.y + tag_size.y > size.y - (dock + MARGIN) * scale {
                    xy.y = p.y - marker.offset.y * scale - tag_size.y;
                }
                xy.x = xy.x.clamp(0., (size.x - tag_size.x).max(0.));
                marker.tag = Some(Rect::from_corners(xy, xy + tag_size));
            }
            node.left = px(xy.x);
            node.top = px(xy.y);
            node.display = Display::Flex;
        } else {
            if marker.tag.is_some() {
                marker.tag = Some(Rect::EMPTY);
            }
            node.display = Display::None;
        }
    }
}

pub fn hover(window: Single<&Window>, mut buttons: Query<(&Control, &mut BackgroundColor)>) {
    for (button, mut color) in &mut buttons {
        let hovering = window
            .cursor_position()
            .is_some_and(|pos| button.rect.contains(pos));
        let target = if !hovering {
            button.color
        } else if button.color == LIME {
            LIGHT
        } else {
            HOVER
        };
        if color.0 != target {
            color.0 = target;
        }
    }
}
