//! Lightweight, pooled sword-energy visual effect (Q). No combat damage yet.
use crate::{art::*, journey::Journey};
use bevy::prelude::*;

const LIFE: f32 = 0.78;
const COOLDOWN: f32 = 2.4;

#[derive(Resource)]
pub struct SkillState {
    age: f32,
    cooldown: f32,
    origin: Vec3,
    heading: f32,
}

impl Default for SkillState {
    fn default() -> Self {
        Self {
            age: LIFE,
            cooldown: 0.,
            origin: Vec3::ZERO,
            heading: 0.,
        }
    }
}

impl SkillState {
    pub fn trigger(&mut self, g: &Journey) -> bool {
        if self.cooldown > 0. {
            return false;
        }
        self.age = 0.;
        self.cooldown = COOLDOWN;
        self.origin = Vec3::new(
            g.pos.x,
            crate::journey::ground(g.pos) + g.altitude(),
            g.pos.y,
        );
        self.heading = (-g.dir.x).atan2(-g.dir.y);
        true
    }
}

#[derive(Component)]
enum SwordFx {
    Ring(usize),
    Arc(usize),
    Spark(usize),
}

pub fn install(app: &mut App) {
    app.init_resource::<SkillState>()
        .add_systems(Startup, setup)
        .add_systems(Update, (cast, update).chain().after(crate::control));
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    profile: Res<crate::graphics::GraphicsProfile>,
) {
    let jade = mats.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.93, 0.82, 0.70),
        emissive: LinearRgba::new(0.16, 2.8, 2.0, 1.),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    let gold = mats.add(StandardMaterial {
        base_color: Color::srgba(1., 0.65, 0.18, 0.82),
        emissive: LinearRgba::new(3.0, 1.4, 0.2, 1.),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    let mut ring = Art::default();
    ring.ring(Vec3::ZERO, 1., 0.055, 0xffffff);
    let ring = meshes.add(ring.mesh());
    let mut arc = Art::default();
    for i in 0..32 {
        let u = i as f32 / 32.;
        let v = (i + 1) as f32 / 32.;
        let a = -1.4 + u * 2.8;
        let b = -1.4 + v * 2.8;
        let thickness = |x: f32| 0.16 * (std::f32::consts::PI * x).sin().max(0.01);
        let pt = |angle: f32, r: f32| p(angle.sin() * r, 0., -angle.cos() * r);
        arc.quad(
            pt(a, 1.),
            pt(a, 1. - thickness(u)),
            pt(b, 1. - thickness(v)),
            pt(b, 1.),
            0xffffff,
            1.,
        );
    }
    let arc = meshes.add(arc.mesh());
    let spark = meshes.add(Sphere::new(0.065).mesh().ico(1).unwrap());
    let mut put = |mesh: Handle<Mesh>, material: Handle<StandardMaterial>, part: SwordFx| {
        commands.spawn((
            part,
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::Hidden,
            bevy::render::view::NoFrustumCulling,
            bevy::render::batching::NoAutomaticBatching,
            bevy::pbr::NotShadowCaster,
            bevy::pbr::NotShadowReceiver,
        ));
    };
    for i in 0..2 {
        put(
            ring.clone(),
            if i == 0 { jade.clone() } else { gold.clone() },
            SwordFx::Ring(i),
        );
    }
    for i in 0..3 {
        put(
            arc.clone(),
            if i == 1 { gold.clone() } else { jade.clone() },
            SwordFx::Arc(i),
        );
    }
    for i in 0..if profile.simple { 16 } else { 48 } {
        put(
            spark.clone(),
            if i % 3 == 0 {
                gold.clone()
            } else {
                jade.clone()
            },
            SwordFx::Spark(i),
        );
    }
}

fn cast(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    g: Res<Journey>,
    mut state: ResMut<SkillState>,
) {
    let dt = time.delta_secs().min(0.06);
    state.age = (state.age + dt).min(LIFE);
    state.cooldown = (state.cooldown - dt).max(0.);
    if keys.just_pressed(KeyCode::KeyQ) {
        state.trigger(&g);
    }
}

fn update(state: Res<SkillState>, mut effects: Query<(&SwordFx, &mut Transform, &mut Visibility)>) {
    let t = state.age / LIFE;
    let alive = t < 1.;
    let fade = (1. - t).max(0.01);
    let yaw = Quat::from_rotation_y(state.heading);
    for (effect, mut transform, mut vis) in &mut effects {
        let (at, rotation, scale, show) = match *effect {
            SwordFx::Ring(i) => {
                let delay = i as f32 * 0.10;
                let f = (t - delay).max(0.);
                (
                    state.origin + Vec3::Y * (0.08 + i as f32 * 0.07),
                    Quat::IDENTITY,
                    Vec3::new(0.35 + 4.0 * f, 1., 0.35 + 4.0 * f),
                    t >= delay && alive,
                )
            }
            SwordFx::Arc(i) => {
                let delay = i as f32 * 0.075;
                let f = (t - delay).max(0.);
                let center =
                    state.origin + yaw * Vec3::new(0., 0.95 + i as f32 * 0.18, -0.20 - 2.3 * f);
                let rot = yaw
                    * Quat::from_rotation_z((i as f32 - 1.) * 0.28)
                    * Quat::from_rotation_x(-0.16 + i as f32 * 0.12);
                (
                    center,
                    rot,
                    Vec3::splat(0.6 + 2.8 * f),
                    t >= delay && t < 0.84,
                )
            }
            SwordFx::Spark(i) => {
                let a = i as f32 * 2.3999632;
                let speed = 1.4 + (i % 9) as f32 * 0.25;
                let radial = Vec3::new(a.cos(), 0., a.sin());
                let at = state.origin
                    + radial * (0.15 + speed * t)
                    + Vec3::Y * (0.45 + 1.6 * t - 0.7 * t * t);
                (at, Quat::IDENTITY, Vec3::splat(0.40 + fade * 0.95), alive)
            }
        };
        *transform = Transform::from_translation(at)
            .with_rotation(rotation)
            .with_scale(scale);
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cast_has_cooldown_and_anchors_to_player() {
        let mut fx = SkillState::default();
        let g = Journey::default();
        assert!(fx.trigger(&g));
        assert_eq!(fx.origin.x, g.pos.x);
        assert_eq!(fx.origin.z, g.pos.y);
        assert!(!fx.trigger(&g));
        fx.cooldown = 0.;
        assert!(fx.trigger(&g));
    }
}
