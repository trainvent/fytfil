use crate::{
    Intent, Overlay, Session, View,
    campaign::{ACTIONS, COUNT, INITIATIVES},
    globe::Orbit,
    hud::{Control, Marker},
};
use bevy::{
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    prelude::*,
};

const DRAG_THRESHOLD: f32 = 5.;
const WHEEL_PIXELS: f32 = 100.;
const MARKER_RADIUS: f32 = 22.;
const PINCH_STEP: f32 = 60.;

#[derive(Resource, Default)]
pub struct Pointer {
    start: Option<Vec2>,
    previous: Vec2,
    pressed: Option<Intent>,
    dragging: bool,
    pinch: Option<f32>,
}

fn shortcut(keys: &ButtonInput<KeyCode>, session: &Session) -> Option<Intent> {
    use Intent::*;
    let number = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ]
    .into_iter()
    .position(|key| keys.just_pressed(key));
    if session.overlay.is_some() {
        if keys.just_pressed(KeyCode::Escape) {
            return Some(Close);
        }
        if session.overlay == Some(Overlay::Initiatives) {
            return number.map(|i| Organize(INITIATIVES[i]));
        }
        if keys.just_pressed(KeyCode::Enter) {
            return Some(if session.overlay == Some(Overlay::Help) {
                Close
            } else {
                Reset
            });
        }
        return None;
    }
    if session.view != View::Network {
        if keys.just_pressed(KeyCode::Space) {
            return Some(Compare);
        }
        let ended = session.game.as_ref()?.outcome().is_some();
        if keys.just_pressed(KeyCode::Enter) {
            return Some(if ended { Reset } else { Network });
        }
        if !ended && (keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyE)) {
            return Some(Network);
        }
        return None;
    }
    let bindings = [
        (KeyCode::ArrowLeft, Prev),
        (KeyCode::ArrowRight, Next),
        (KeyCode::KeyH, Help),
        (KeyCode::Equal, ZoomIn),
        (KeyCode::Minus, ZoomOut),
        (KeyCode::Space, Center),
    ];
    if let Some((_, command)) = bindings.iter().find(|(k, _)| keys.just_pressed(*k)) {
        return Some(*command);
    }
    if session.game.is_none() {
        return keys.just_pressed(KeyCode::Enter).then_some(Start);
    }
    if keys.just_pressed(KeyCode::KeyE) {
        return Some(Planet);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        return Some(Restart);
    }
    if keys.just_pressed(KeyCode::KeyI) {
        return Some(Initiatives);
    }
    number.map(|i| ACTIONS.get(i).copied().map_or(Initiatives, Act))
}

pub fn read(
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    wheel: Res<AccumulatedMouseScroll>,
    touches: Res<Touches>,
    controls: Query<&Control>,
    markers: Query<&Marker>,
    mut pointer: ResMut<Pointer>,
    mut session: ResMut<Session>,
    mut orbit: ResMut<Orbit>,
) {
    if let Some(key) = shortcut(&keys, &session) {
        session.apply(key, &mut orbit);
        return;
    }
    let size = window.size().max(Vec2::ONE);
    let modal = session.overlay.is_some();
    let mut fingers = touches.iter();
    let first = fingers.next();
    if let (Some(a), Some(b)) = (first, fingers.next()) {
        let distance = a.position().distance(b.position());
        if let Some(previous) = pointer.pinch
            && !modal
        {
            orbit.zoom((distance - previous) / PINCH_STEP);
        }
        pointer.pinch = Some(distance);
        pointer.start = None;
        return;
    }
    pointer.pinch = None;
    if !modal && wheel.delta.y != 0. {
        orbit.zoom(match wheel.unit {
            MouseScrollUnit::Line => wheel.delta.y,
            MouseScrollUnit::Pixel => wheel.delta.y / WHEEL_PIXELS,
        });
    }
    let touch_down = touches.iter_just_pressed().next();
    let touch_up = touches.iter_just_released().next();
    let Some(point) = touch_up
        .or(first)
        .or(touch_down)
        .map(|t| t.position())
        .or_else(|| window.cursor_position())
    else {
        pointer.start = None;
        return;
    };
    let hit = |orbit: &Orbit| {
        if let Some(control) = controls.iter().find(|c| c.rect.contains(point)) {
            return Some(control.command);
        }
        if modal || session.view != View::Network {
            return None;
        }
        (0..COUNT)
            .find(|&id| {
                orbit
                    .project(id, size)
                    .is_some_and(|p| point.distance(p) <= MARKER_RADIUS)
            })
            .or_else(|| {
                markers
                    .iter()
                    .find(|m| m.tag.is_some_and(|tag| tag.contains(point)))
                    .map(|m| m.id)
            })
            .map(Intent::Select)
    };
    if mouse.just_pressed(MouseButton::Left) || touch_down.is_some() {
        pointer.start = Some(point);
        pointer.previous = point;
        pointer.pressed = hit(&orbit);
        pointer.dragging = false;
    }
    let Some(start) = pointer.start else { return };
    if start.distance(point) > DRAG_THRESHOLD {
        pointer.dragging = true
    }
    if pointer.dragging && !modal && matches!(pointer.pressed, None | Some(Intent::Select(_))) {
        orbit.drag(point - pointer.previous, size);
    }
    pointer.previous = point;
    if mouse.just_released(MouseButton::Left) || touch_up.is_some() {
        if !pointer.dragging
            && let Some(command) = pointer.pressed
            && hit(&orbit) == Some(command)
        {
            session.apply(command, &mut orbit);
        }
        pointer.start = None;
    }
}
