use crate::{
    Session, View,
    campaign::{CITIES, COUNT, ROUTES, SPREAD},
};
use bevy::{
    camera::ScalingMode,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use std::f32::consts::{FRAC_PI_2, TAU};

const SAHARA_CENTER: (f32, f32) = (23., 24.);
const POLAR_CENTER: (f32, f32) = (-12., 82.);
const CLIMATE_SPEED: f32 = 3.2;
const NEW_FOREST: f32 = 0.53;
const FOREST_GROWTH: f32 = 0.04;
const SETTLED: f32 = 0.001;
const EMBER_START: f32 = -0.48;
const EMBER_PERIOD: f32 = 4.;
const MIN_ZOOM: f32 = 1.;
const MAX_ZOOM: f32 = 2.6;
const ZOOM_STEP: f32 = 1.22;
const DAMPING: f32 = 8.;
const TILT_LIMIT: f32 = 1.48;
const RADIUS_FRACTION: f32 = 0.343;
const PORTRAIT_RADIUS: f32 = 0.285;
const HORIZONTAL_LIMIT: f32 = 0.46;
const CENTER_HEIGHT: f32 = 0.465;
const HORIZON: f32 = 0.045;
const MESH_SEGMENTS: u32 = 256;
const CAMERA_Z: f32 = 5.;
const SKY_WIDTH: f32 = 40.;
const ROUTE_SEGMENTS: usize = 64;
const FLIGHT_TIME: f32 = 3.;
const ARC_HEIGHT: f32 = 0.085;
const SURFACE: f32 = 1.005;
const ACTIVE: Color = Color::srgb_u8(177, 255, 57);
const PREVIEW: Color = Color::srgb_u8(242, 252, 255);

const GLOW: Color = Color::srgba_u8(119, 255, 0, 68);
const SHADOW: Color = Color::srgba_u8(0, 52, 75, 66);
const GLOW_WIDTH: f32 = 8.;
const ROUTE_WIDTH: f32 = 2.4;
const BEND: f32 = 0.065;

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct Halo;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Earth {
    #[texture(0)]
    #[sampler(1)]
    atlas: Handle<Image>,
    #[uniform(2)]
    regions: [Vec4; COUNT],
    #[texture(3)]
    #[sampler(4)]
    habitat: Handle<Image>,
    #[uniform(5)]
    climate: Vec4,
}

impl Material for Earth {
    fn fragment_shader() -> ShaderRef {
        "earth.wesl".into()
    }
}

#[derive(Component)]
pub struct Surface;

#[derive(Resource)]
pub struct Orbit {
    center: Vec2,
    target: Vec2,
    zoom: f32,
    target_zoom: f32,
}

impl Default for Orbit {
    fn default() -> Self {
        let center = Vec2::new(16f32.to_radians(), 24f32.to_radians());
        Self {
            center,
            target: center,
            zoom: MIN_ZOOM,
            target_zoom: MIN_ZOOM,
        }
    }
}

impl Orbit {
    pub fn sahara(&mut self) {
        self.target = Vec2::new(SAHARA_CENTER.0.to_radians(), SAHARA_CENTER.1.to_radians());
        self.target_zoom = MIN_ZOOM;
    }
    pub fn arctic(&mut self) {
        self.target = Vec2::new(POLAR_CENTER.0.to_radians(), POLAR_CENTER.1.to_radians());
        self.target_zoom = MIN_ZOOM;
    }
    pub fn focus(&mut self, id: usize) {
        let city = &CITIES[id];
        self.target = Vec2::new(city.longitude.to_radians(), city.latitude.to_radians());
    }
    pub fn zoom(&mut self, steps: f32) {
        self.target_zoom = (self.target_zoom * ZOOM_STEP.powf(steps)).clamp(MIN_ZOOM, MAX_ZOOM);
    }
    pub fn drag(&mut self, delta: Vec2, screen: Vec2) {
        self.target += Vec2::new(-delta.x, delta.y) / self.radius(screen);
        self.target.y = self.target.y.clamp(-TILT_LIMIT, TILT_LIMIT);
    }
    pub fn radius(&self, screen: Vec2) -> f32 {
        let fraction = if screen.y >= screen.x {
            PORTRAIT_RADIUS
        } else {
            RADIUS_FRACTION
        };
        self.zoom * (screen.y * fraction).min(screen.x * HORIZONTAL_LIMIT)
    }
    pub fn origin(screen: Vec2) -> Vec2 {
        Vec2::new(screen.x * 0.5, screen.y * CENTER_HEIGHT)
    }
    fn rotation(&self) -> Quat {
        Quat::from_rotation_x(self.center.y) * Quat::from_rotation_y(-self.center.x)
    }
    fn position(&self, id: usize) -> Vec3 {
        self.rotation() * city_normal(id)
    }
    pub fn project(&self, id: usize, screen: Vec2) -> Option<Vec2> {
        let p = self.position(id);
        (p.z > HORIZON).then(|| Self::origin(screen) + Vec2::new(p.x, -p.y) * self.radius(screen))
    }
}

fn city_normal(id: usize) -> Vec3 {
    let city = &CITIES[id];
    let (x, z) = city.longitude.to_radians().sin_cos();
    let (y, r) = city.latitude.to_radians().sin_cos();
    Vec3::new(x * r, y, z * r)
}

pub fn support(
    session: Res<Session>,
    time: Res<Time>,
    surface: Single<&MeshMaterial3d<Earth>, With<Surface>>,
    mut materials: ResMut<Assets<Earth>>,
) {
    let Some(material) = materials.get(&surface.0) else {
        return;
    };
    let before = session.view == View::Before;
    let visible_game = session.game.as_ref().filter(|_| !before);
    let target = visible_game.map_or(0., |game| game.climate());
    let current = material.climate.x;
    let diff = target - current;
    if !session.is_changed() && diff == 0. && current >= EMBER_START {
        return;
    }
    let level = if diff.abs() < SETTLED || session.game.is_none() {
        target
    } else {
        current + diff * (1. - (-CLIMATE_SPEED * time.delta_secs()).exp())
    };
    let phase = (time.elapsed_secs() % EMBER_PERIOD) * TAU / EMBER_PERIOD;
    let Some(mut material) = materials.get_mut(&surface.0) else {
        return;
    };
    material.climate = Vec4::new(level, phase, 0., 0.);
    if session.is_changed() {
        material.regions = std::array::from_fn(|i| {
            let strength = visible_game.map_or(0., |game| {
                let age = game.forest_months(i, game.month);
                let forest = if age > 0 {
                    NEW_FOREST + FOREST_GROWTH * age as f32
                } else {
                    0.
                };
                (game.support[i] as f32 / 100. + forest).min(1.)
            });
            city_normal(i).extend(strength)
        });
    }
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Earth>>,
    assets: Res<AssetServer>,
    mut config: ResMut<GizmoConfigStore>,
) {
    config.config_mut::<Halo>().0.line.width = GLOW_WIDTH;
    config.config_mut::<DefaultGizmoConfigGroup>().0.line.width = ROUTE_WIDTH;
    let material = materials.add(Earth {
        regions: [Vec4::ZERO; COUNT],
        atlas: assets.load("globe.webp"),
        habitat: assets.load("habitat.webp"),
        climate: Vec4::ZERO,
    });
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection::default_3d()),
        Transform::from_xyz(0., 0., CAMERA_Z),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.).mesh().uv(MESH_SEGMENTS, MESH_SEGMENTS / 2))),
        MeshMaterial3d(material.clone()),
        Surface,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(SKY_WIDTH, SKY_WIDTH))),
        MeshMaterial3d(material),
        Transform::from_xyz(0., 0., -2.),
    ));
}

pub fn update(
    time: Res<Time>,
    window: Single<&Window>,
    mut orbit: ResMut<Orbit>,
    mut earth: Single<&mut Transform, With<Surface>>,
    camera: Single<(&mut Transform, &mut Projection), (With<Camera3d>, Without<Surface>)>,
) {
    let screen = window.size().max(Vec2::ONE);
    let ease = 1. - (-DAMPING * time.delta_secs()).exp();
    let mut delta = orbit.target - orbit.center;
    delta.x = (delta.x + TAU / 2.).rem_euclid(TAU) - TAU / 2.;
    orbit.center += delta * ease;
    orbit.zoom += (orbit.target_zoom - orbit.zoom) * ease;
    let (mut camera, mut projection) = camera.into_inner();
    let radius = orbit.radius(screen);
    if let Projection::Orthographic(p) = &mut *projection {
        p.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: screen.y / radius,
        };
    }
    camera.translation.y = (Orbit::origin(screen).y - screen.y / 2.) / radius;
    // Bevy UV spheres put the pole on +Z and the map seam on +X.
    earth.rotation =
        orbit.rotation() * Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2);
}

fn arc(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    let arch = 4. * t * (1. - t);
    (a.lerp(b, t) + a.cross(b) * BEND * arch).normalize() * (SURFACE + ARC_HEIGHT * arch)
}

pub fn routes(
    mut gizmos: Gizmos,
    mut halo: Gizmos<Halo>,
    time: Res<Time>,
    orbit: Res<Orbit>,
    session: Res<Session>,
) {
    if session.view != View::Network {
        return;
    }
    for (i, (a, b)) in ROUTES.iter().copied().enumerate() {
        let active = session.support(a) >= SPREAD || session.support(b) >= SPREAD;
        if !active && a != session.city && b != session.city {
            continue;
        }
        let (start, end) = (orbit.position(a), orbit.position(b));
        let trace = |t| arc(start, end, t);
        for j in 0..ROUTE_SEGMENTS {
            if !active && j % 2 == 1 {
                continue;
            }
            let p = trace(j as f32 / ROUTE_SEGMENTS as f32);
            let q = trace((j + 1) as f32 / ROUTE_SEGMENTS as f32);
            halo.line(p, q, if active { GLOW } else { SHADOW });
            gizmos.line(p, q, if active { ACTIVE } else { PREVIEW });
        }
        if active {
            let t = (time.elapsed_secs() / FLIGHT_TIME + i as f32 * 0.3).fract();
            let p = trace(if session.support(a) < session.support(b) {
                1. - t
            } else {
                t
            });
            gizmos.circle(Isometry3d::from_translation(p), 0.012, ACTIVE);
            gizmos.circle(Isometry3d::from_translation(p), 0.006, Color::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn focus_matches_city_and_occludes_far_side() {
        let mut orbit = Orbit::default();
        for id in 0..CITIES.len() {
            orbit.focus(id);
            orbit.center = orbit.target;
            assert!(orbit.position(id).distance(Vec3::Z) < 1e-5);
            orbit.center.x += TAU / 2.;
            orbit.center.y *= -1.;
            assert!(orbit.project(id, Vec2::splat(900.)).is_none());
        }
    }
    #[test]
    fn zoom_and_tilt_are_limited() {
        let mut orbit = Orbit::default();
        orbit.zoom(100.);
        assert_eq!(orbit.target_zoom, MAX_ZOOM);
        orbit.zoom(-100.);
        assert_eq!(orbit.target_zoom, MIN_ZOOM);
        orbit.drag(Vec2::splat(10000.), Vec2::splat(800.));
        assert_eq!(orbit.target.y, TILT_LIMIT);
    }
}
