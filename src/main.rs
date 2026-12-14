#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod actor;
mod art;
mod blender_assets;
mod characters;
mod graphics;
mod ink;
mod journey;
mod sound;
mod town;
mod vfx;

use art::*;
use bevy::{
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::MouseWheel,
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::WindowResolution,
};
use journey::*;

#[derive(Component, Clone, Copy)]
enum Moving {
    Mill,
    Aura(Vec3, usize),
    Person(bool),
    Shadow(bool),
    Marker(usize),
    Field(usize),
    Petal(Vec3),
    Destination,
    Pulse,
    Water(f32, f32),
    Gate(usize),
}
#[derive(Component, PartialEq, Eq, Clone, Copy)]
enum Label {
    Sound,
    Title,
    Quest,
    Hint,
    Name,
    Focus,
    Controls,
}

fn main() {
    use bevy::render::settings::{Backends, WgpuSettings};
    let fallback = std::env::args().any(|s| s == "--vulkan")
        || std::env::current_exe()
            .ok()
            .and_then(|path| path.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
            .is_some_and(|s| s.contains("vulkan"));
    let backend = if cfg!(windows) && !fallback {
        Backends::DX12
    } else {
        Backends::VULKAN
    };
    let log = std::env::current_exe()
        .unwrap_or_default()
        .with_file_name("Lac-Van.log");
    let _ = std::fs::write(
        &log,
        format!("Lac Van 0.5.1 / {backend:?} / CPU mesh preparation\n"),
    );
    let capture_mode = std::env::args().any(|x| x == "--capture");
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&log) {
            let _ = writeln!(f, "{info}");
        }
        previous(info);
        // Worker-thread GPU failures must fail CI immediately, not hang the window.
        if capture_mode {
            std::process::exit(1);
        }
    }));
    let mut app = App::new();
    app.insert_resource(ClearColor(hue(0x9bd6f1)))
        .init_resource::<Journey>()
        .init_resource::<sound::Mixer>()
        .add_plugins(
            DefaultPlugins
                .set(bevy::pbr::PbrPlugin {
                    use_gpu_instance_buffer_builder: false,
                    ..default()
                })
                .set(bevy::render::RenderPlugin {
                    render_creation: WgpuSettings {
                        backends: Some(backend),
                        ..default()
                    }
                    .into(),
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: format!("Thiên Cơ 3099  •  Lạc Vân Thành  0.5.1  |  {backend:?}"),
                        present_mode: bevy::window::PresentMode::Fifo,
                        resolution: WindowResolution::new(1280., 720.)
                            .with_scale_factor_override(1.),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(PreStartup, graphics::configure)
        .add_systems(
            PostUpdate,
            graphics::budget_textures
                .before(bevy::render::view::VisibilitySystems::CheckVisibility),
        )
        .add_systems(Startup, (setup, sound::start))
        .add_systems(Update, (control, sound::play, animate, hud).chain());
    ink::install(&mut app);
    blender_assets::install(&mut app);
    characters::install(&mut app);
    vfx::install(&mut app);
    app.add_systems(Update, characters::play.after(control));
    if std::env::args().any(|x| x == "--capture") {
        app.add_systems(Last, capture);
    }
    app.run();
}
fn setup(
    mut cmd: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut landscapes: ResMut<Assets<ink::Landscape>>,
    mut fonts: ResMut<Assets<Font>>,
    profile: Res<graphics::GraphicsProfile>,
) {
    let simple = profile.simple;
    let mut camera = cmd.spawn((
        Camera3d::default(),
        Camera {
            hdr: !simple,
            ..default()
        },
        bevy::core_pipeline::fxaa::Fxaa {
            enabled: !simple,
            ..default()
        },
        bevy::render::view::NoIndirectDrawing,
        camera_at(&Journey::default()),
        if simple {
            Tonemapping::None
        } else {
            Tonemapping::AgX
        },
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 0.99,
            near: 0.09,
            far: 155.,
            ..default()
        }),
        DistanceFog {
            color: hue(0xc1e4ea),
            falloff: FogFalloff::Linear {
                start: 14.,
                end: 72.,
            },
            ..default()
        },
    ));
    if !simple {
        camera.insert(bevy::core_pipeline::bloom::Bloom {
            intensity: 0.13,
            ..bevy::core_pipeline::bloom::Bloom::NATURAL
        });
    }
    let paint = mats.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    let mut scenery = cmd.spawn((
        Mesh3d(meshes.add(town::atmosphere().mesh())),
        bevy::render::view::NoFrustumCulling,
        bevy::render::batching::NoAutomaticBatching,
    ));
    if simple {
        scenery.insert(MeshMaterial3d(paint.clone()));
    } else {
        scenery.insert(MeshMaterial3d(landscapes.add(ink::Landscape {
            sun: Vec4::new(-0.287, 0.247, 0., 0.),
        })));
    }
    if !simple {
        let fade = mats.add(StandardMaterial {
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            ..default()
        });
        let amber = meshes.add(Art::glow(0xff7821).mesh());
        let jade = meshes.add(Art::glow(0x39fff5).mesh());
        let mut aura = |at: Vec3, i: usize| {
            cmd.spawn((
                Mesh3d(if i == 3 { amber.clone() } else { jade.clone() }),
                MeshMaterial3d(fade.clone()),
                bevy::render::view::NoFrustumCulling,
                bevy::render::batching::NoAutomaticBatching,
                Moving::Aura(at, i),
            ));
        };
        for s in [-1., 1.] {
            for z in [10., 3.] {
                aura(p(s * 1.96, 2.05, z + 0.25), 3);
            }
            for z in [-9., -4., 1.] {
                aura(p(s * 3.36, 2.05, z + 0.25), 3);
            }
        }
        for (i, at) in SEALS.iter().enumerate() {
            aura(loc(*at, 1.), i);
        }
    }
    let mut put = |m: Art, part: Moving| {
        cmd.spawn((
            Mesh3d(meshes.add(m.mesh())),
            MeshMaterial3d(paint.clone()),
            bevy::render::view::NoFrustumCulling,
            bevy::render::batching::NoAutomaticBatching,
            part,
        ));
    };
    for npc in [false, true] {
        let mut shadow = Art::default();
        shadow.disc(Vec3::ZERO, 0.43, 0x795b56);
        put(shadow, Moving::Shadow(npc));
    }
    for i in 0..3 {
        let mut dial = Art::default();
        dial.ring(Vec3::ZERO, 1.11 - i as f32 * 0.31, 0.067, 0x6ffff2);
        for s in [-1., 1.] {
            dial.block(
                p(0., 0., s * (1.11 - i as f32 * 0.31)),
                p(0.28, 0.12, 0.24),
                0xffc45f,
            );
        }
        put(dial, Moving::Gate(i));
    }
    for i in 0..4 {
        let col = if i == 3 { 0xffc632 } else { 0x29fff1 };
        put(actor::jewel(col), Moving::Marker(i));
        let mut a = Art::default();
        a.ring(Vec3::ZERO, 0.96, 0.035, col);
        a.ring(Vec3::ZERO, 0.74, 0.062, col);
        for j in 0..8 {
            let t = j as f32 * std::f32::consts::FRAC_PI_4;
            a.disc(p(t.cos(), 0., t.sin()) * 0.85, 0.054, 0xfffeed);
        }
        put(a, Moving::Field(i));
    }
    for part in [Moving::Destination, Moving::Pulse] {
        let mut a = Art::default();
        a.ring(Vec3::ZERO, 0.6, 0.045, 0xfff1be);
        put(a, part);
    }
    let mut r = Seed(27);
    let mut petal = Art::default();
    petal.quad(
        p(-0.052, 0., 0.),
        p(0., 0.012, -0.035),
        p(0.062, 0., 0.),
        p(0., 0., 0.035),
        0xff96b2,
        1.,
    );
    let petal = meshes.add(petal.mesh());
    for _ in 0..if simple { 24 } else { 70 } {
        cmd.spawn((
            Mesh3d(petal.clone()),
            MeshMaterial3d(paint.clone()),
            bevy::render::view::NoFrustumCulling,
            bevy::render::batching::NoAutomaticBatching,
            Moving::Petal(p(r.spread(12.), r.rand() * 6., 4. + r.spread(13.))),
        ));
    }
    for _ in 0..if simple { 6 } else { 12 } {
        let mut a = Art::default();
        a.ring(Vec3::ZERO, 0.5, 0.024, 0xaffff3);
        cmd.spawn((
            Mesh3d(meshes.add(a.mesh())),
            MeshMaterial3d(paint.clone()),
            bevy::render::view::NoFrustumCulling,
            bevy::render::batching::NoAutomaticBatching,
            Moving::Water(
                r.spread(7.) + if r.rand() > 0.5 { 10. } else { -10. },
                6.5 + r.spread(2.6),
            ),
        ));
    }
    let font = fonts.add(
        Font::try_from_bytes(include_bytes!("../assets/BeVietnamPro-Medium.ttf").to_vec()).unwrap(),
    );
    for (kind, txt, size, x, y) in [
        (Label::Sound, "", 13., 24., 65.),
        (Label::Title, "LẠC VÂN THÀNH", 21., 24., 20.),
        (Label::Quest, "", 17., 24., 20.),
        (Label::Hint, "", 16., 24., 76.),
        (Label::Name, "Vân Nhi", 15., 0., 0.),
        (Label::Focus, "", 17., 0., 0.),
        (Label::Controls, "", 15., 0., 0.),
    ] {
        let center = matches!(kind, Label::Controls | Label::Focus);
        let right = matches!(kind, Label::Quest | Label::Hint);
        let small = kind == Label::Name;
        let mut n = Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(
                Val::Px(if small { 7. } else { 18. }),
                Val::Px(if small { 2. } else { 7. }),
            ),
            border: UiRect::bottom(Val::Px(if small { 0. } else { 2. })),
            ..default()
        };
        if center {
            n.width = Val::Percent(96.);
            n.max_width = Val::Px(if kind == Label::Focus { 680. } else { 720. });
            n.bottom = Val::Px(if kind == Label::Focus { 75. } else { 18. });
        } else {
            n.top = Val::Px(if kind == Label::Hint { 64. } else { y });
            if right {
                n.right = Val::Px(x);
            } else {
                n.left = Val::Px(x);
            }
        }
        n.align_items = AlignItems::Center;
        n.justify_content = JustifyContent::Center;
        cmd.spawn((
            n,
            BorderRadius::all(Val::Px(7.)),
            BorderColor(hue(0xe1ae5d)),
            BackgroundColor(Color::srgba(0.035, 0.093, 0.14, 0.89)),
            kind,
        ))
        .with_child((
            Text::new(txt),
            TextFont {
                font: font.clone(),
                font_size: size,
                ..default()
            },
            TextColor(hue(
                if matches!(kind, Label::Title | Label::Quest | Label::Focus) {
                    0xffdf93
                } else {
                    0xfff5e2
                },
            )),
            TextLayout::new_with_justify(JustifyText::Center),
        ));
    }
}

fn camera_at(g: &Journey) -> Transform {
    let pos = p(g.pos.x, 0., g.pos.y);
    let t = (g.zoom - 1.).max(0.);
    let lift = g.altitude() * 0.48;
    Transform::from_translation(pos + p(0., 2.75 + 6.25 * t, 6.35) * g.zoom + Vec3::Y * lift)
        .looking_at(pos + p(0., 1.24 + lift, -1.77), Vec3::Y)
}
fn loc(v: Vec2, h: f32) -> Vec3 {
    p(v.x, ground(v) + h, v.y)
}
fn control(
    mut g: ResMut<Journey>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: EventReader<MouseWheel>,
    time: Res<Time>,
    window: Single<&Window>,
    mut cam: Single<(&Camera, &GlobalTransform, &mut Transform), With<Camera3d>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        *g = Journey::default();
    }
    for e in wheel.read() {
        g.zoom = (g.zoom - e.y.clamp(-1., 1.) * 0.09).clamp(0.75, 1.85);
    }
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(cursor) = window.cursor_position() {
            let direct = g.targets().find(|v| {
                let h = if *v == GUIDE { 1.45 } else { 1.0 };
                cam.0
                    .world_to_viewport(cam.1, loc(*v, h))
                    .is_ok_and(|xy| (xy.x - cursor.x).abs() < 34. && (xy.y - cursor.y).abs() < 76.)
            });
            if let Some(v) = direct {
                g.click(v);
            } else if let Ok(ray) = cam.0.viewport_to_world(cam.1, cursor) {
                if let Some(d) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Dir3::Y)) {
                    g.click(
                        ray.get_point(d)
                            .xz()
                            .clamp(Vec2::new(-10.5, -10.), Vec2::new(10.5, 18.)),
                    );
                }
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyF) {
        g.interact();
    }
    let axis = |a, b| (keys.pressed(a) as i32 - keys.pressed(b) as i32) as f32;
    let input = Vec2::new(
        axis(KeyCode::KeyD, KeyCode::KeyA),
        axis(KeyCode::KeyS, KeyCode::KeyW),
    );
    g.step(
        time.delta_secs().min(0.06),
        input,
        keys.just_pressed(KeyCode::Space),
    );
    *cam.2 = camera_at(&g);
}

fn animate(
    g: Res<Journey>,
    time: Res<Time>,
    mut parts: Query<(&Moving, &mut Transform, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    let wave = if g.flying() {
        0.7
    } else if g.moving {
        g.stride.sin()
    } else {
        0.
    };
    let hero = Transform::from_translation(loc(g.pos, g.altitude() + wave.abs() * 0.065))
        .with_rotation(Quat::from_rotation_y((-g.dir.x).atan2(-g.dir.y)));
    let npc =
        Transform::from_translation(loc(GUIDE, 0.)).with_rotation(Quat::from_rotation_y(-2.65));
    let person = |n| if n { npc } else { hero };
    for (part, mut tr, mut vis) in &mut parts {
        let mut show = true;
        *tr = match *part {
            Moving::Mill => Transform::from_xyz(8.37, 1.20, 3.51)
                .with_rotation(Quat::from_rotation_z(-t * 0.29)),
            Moving::Aura(mut at, i) => {
                if i < 3 {
                    show = !g.active[i];
                    at.y += 0.10 * (2.7 * t + i as f32).sin();
                }
                Transform::from_translation(at)
                    .with_scale(Vec3::splat(0.67 + 0.045 * (t * 3. + at.x).sin()))
            }
            Moving::Gate(i) => {
                show = g.active[i];
                Transform::from_xyz(0., 3., -13.38).with_rotation(
                    Quat::from_rotation_x(1.5707964)
                        * Quat::from_rotation_y(t * (i as f32 + 1.) * 0.75),
                )
            }
            Moving::Person(n) => person(n),
            Moving::Shadow(n) => {
                let v = if n { GUIDE } else { g.pos };
                Transform::from_translation(loc(v, if in_water(v) { 0.214 } else { 0.016 }))
                    .with_scale(p(1.1, 1., 0.73))
            }
            Moving::Marker(i) | Moving::Field(i) => {
                let guide = i == 3;
                let at = if guide { GUIDE } else { SEALS[i] };
                let marker = matches!(part, Moving::Marker(_));
                show = if guide {
                    matches!(g.phase, Story::Meet | Story::Return)
                } else {
                    !g.active[i]
                };
                let height = if marker {
                    (if guide { 2.78 } else { 1.03 }) + 0.1 * (2.7 * t + i as f32).sin()
                } else {
                    0.038
                };
                Transform::from_translation(loc(at, height))
                    .with_rotation(Quat::from_rotation_y(t * 1.4))
                    .with_scale(Vec3::splat(if guide { 0.68 } else { 1. }))
            }
            Moving::Petal(a) => {
                let b = p(
                    a.x + (t + a.z).sin() * 0.82,
                    (a.y - t * 0.64).rem_euclid(6.),
                    a.z + 0.55 * (t + a.x).cos(),
                );
                Transform::from_translation(b).with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    t + a.x,
                    t * 1.6 + a.y,
                    t * 1.1,
                ))
            }
            Moving::Destination | Moving::Pulse => {
                let pulse = matches!(part, Moving::Pulse);
                show = if pulse {
                    g.pulse > 0.
                } else {
                    g.target.is_some()
                };
                let v = if pulse {
                    g.pos
                } else {
                    g.target.unwrap_or(g.pos)
                };
                Transform::from_translation(loc(v, if in_water(v) { 0.23 } else { 0.046 }))
                    .with_scale(Vec3::splat(if pulse { 3.5 - 5. * g.pulse } else { 0.55 }))
            }
            Moving::Water(x, z) => Transform::from_xyz(x, -0.203, z)
                .with_scale(Vec3::splat(0.65 + 0.35 * (t + x).sin())),
        };
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
fn hud(
    g: Res<Journey>,
    mix: Res<sound::Mixer>,
    cam: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut labels: Query<(&Label, &Children, &mut Node, &mut Visibility)>,
    mut text: Query<&mut Text>,
) {
    let count = g.active.iter().filter(|x| **x).count();
    let mut hint = String::new();
    let mut focus = String::new();
    if let Some((v, name)) = g.objective() {
        let d = v - g.pos;
        let side = if d.x.abs() > d.y.abs() {
            if d.x > 0. { "Phải" } else { "Trái" }
        } else if d.y > 0. {
            "Phía sau"
        } else {
            "Phía trước"
        };
        if g.flying() {
            hint = format!("Khinh công   ·   {name}");
        } else if d.length() <= REACH {
            focus = match g.phase {
                Story::Meet => {
                    "Vân Nhi   /   Mạch ngọc đã tắt. Giúp ta đánh thức ba ấn nhé!     [F]  Nhận lời"
                        .into()
                }
                Story::Return => "Vân Nhi   /   Ánh sáng đã trở về!     [F]  Hoàn thành".into(),
                _ => format!("Ấn {name}     [F]  Kích hoạt"),
            };
        } else {
            hint = format!("{name}   /   {side}   ·   {:.0} m", d.length());
        }
    } else {
        focus = "Ba ấn đã sáng   ·   Hoàn thành nhiệm vụ     [R]  Chơi lại".into();
    }
    for (label, children, mut n, mut vis) in &mut labels {
        let Ok(mut txt) = text.get_mut(children[0]) else {
            continue;
        };
        if matches!(label, Label::Focus | Label::Controls) {
            let width = cam
                .0
                .logical_viewport_size()
                .unwrap_or(Vec2::new(1280., 720.))
                .x;
            let cap = if *label == Label::Focus { 680. } else { 720. };
            n.left = Val::Px((width - (width * 0.96).min(cap)) * 0.5);
        }
        let value = match *label {
            Label::Sound => format!(
                "M   Nhạc {}%    − / +     N   Hiệu ứng {}",
                if mix.music { mix.level * 10 } else { 0 },
                if mix.effects { "bật" } else { "tắt" }
            ),
            Label::Title => continue,
            Label::Quest => match g.phase {
                Story::Meet => "Gặp Vân Nhi".into(),
                Story::Seek => format!("Đánh thức ba ấn    {count} / 3"),
                Story::Return => "Trở về gặp Vân Nhi".into(),
                Story::End => "Lạc Vân hồi sinh".into(),
            },
            Label::Name => {
                if let Ok(xy) = cam.0.world_to_viewport(cam.1, loc(GUIDE, 2.24)) {
                    n.left = Val::Px(xy.x - 37.);
                    n.top = Val::Px(xy.y - 14.);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
                continue;
            }
            Label::Controls => {
                let status = if g.cooldown > 0. {
                    format!("{:.1} s", g.cooldown)
                } else {
                    "Khinh công".into()
                };
                format!(
                    "WASD / Chuột   Di chuyển   SPACE   {status}   F   Tương tác   Q   Kiếm khí"
                )
            }
            Label::Hint => hint.clone(),
            Label::Focus => focus.clone(),
        };
        *vis = if value.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        if txt.0 != value {
            txt.0 = value;
        }
    }
}

fn capture(
    mut cmd: Commands,
    mut frame: Local<u32>,
    mut exit: EventWriter<AppExit>,
    mut g: ResMut<Journey>,
    assets: Res<AssetServer>,
    world: Res<blender_assets::BlenderWorld>,
    children: Query<&Children>,
    characters: Res<characters::CharacterScenes>,
    rigs: Query<&characters::CharacterRig>,
    playback: Query<&characters::CharacterPlayback>,
    mut mesh_visibility: Query<&mut Visibility, With<Mesh3d>>,
    mut skill: ResMut<vfx::SkillState>,
    mut asset_wait: Local<Option<std::time::Instant>>,
) {
    // Capture only after the Blender GLB and its dependencies have loaded.
    if *frame == 0
        && (!blender_assets::ready(&assets, &world, &children)
            || !characters::ready(&assets, &characters, &rigs, &children, &playback))
    {
        assert!(
            !characters::failed(&assets, &characters),
            "Blender character failed to load"
        );
        for (scene, _) in &world.scenes {
            assert!(
                !matches!(
                    assets.get_load_state(scene.id()),
                    Some(bevy::asset::LoadState::Failed(_))
                ),
                "Blender GLB failed to load"
            );
        }
        assert!(
            asset_wait
                .get_or_insert_with(std::time::Instant::now)
                .elapsed()
                .as_secs()
                < 60,
            "Blender GLB scene did not instantiate"
        );
        return;
    }
    *frame += 1;
    // Mask entire imported mesh hierarchies for differential screenshot tests.
    let mut mask = |scenes: &[(Handle<Scene>, Entity)], hidden: bool| {
        for (_, root) in scenes {
            for entity in children.iter_descendants(*root) {
                if let Ok(mut visibility) = mesh_visibility.get_mut(entity) {
                    *visibility = if hidden {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                }
            }
        }
    };
    match *frame {
        21 => {
            // Exercise the walk animation and moving camera during the visibility check.
            g.target = Some(Vec2::new(0., 11.5));
        }
        n @ 23..=29 => {
            assert!(
                playback.iter().any(|p| !p.guide && p.current == 1),
                "hero run animation not selected"
            );
            cmd.spawn(Screenshot::primary_window())
                .observe(save_to_disk(format!("check-{n}.png")));
        }
        30 => {
            g.pos = Vec2::new(0., 16.);
            g.target = None;
        }
        33 => {
            assert!(
                playback.iter().any(|p| !p.guide && p.current == 0),
                "hero idle animation not selected"
            );
            cmd.spawn(Screenshot::primary_window())
                .observe(save_to_disk("town.png"));
        }
        35 => mask(&characters.scenes, true),
        38 => {
            cmd.spawn(Screenshot::primary_window())
                .observe(save_to_disk("actors-off.png"));
        }
        40 => {
            mask(&characters.scenes, false);
            mask(&world.scenes, true);
        }
        43 => {
            cmd.spawn(Screenshot::primary_window())
                .observe(save_to_disk("world-off.png"));
        }
        45 => mask(&world.scenes, false),
        49 => {
            g.pos = GUIDE;
            g.interact();
            g.pos = Vec2::new(0., 10.);
            g.zoom = 1.25;
            g.cooldown = COOLDOWN;
        }
        53 => {
            assert!(
                playback.iter().any(|p| !p.guide && p.current == 2),
                "hero flight animation not selected"
            );
            cmd.spawn(Screenshot::primary_window())
                .observe(save_to_disk("bridge.png"));
        }
        59 => {
            skill.trigger(&g);
        }
        63 => {
            cmd.spawn(Screenshot::primary_window())
                .observe(save_to_disk("skill.png"));
        }
        n if n >= 70
            && ["bridge.png", "actors-off.png", "world-off.png", "skill.png"]
                .iter()
                .all(|file| std::path::Path::new(file).exists()) =>
        {
            exit.write(AppExit::Success);
        }
        n if n > 190 => panic!("frame capture timed out"),
        _ => {}
    }
}
