//! The static town, props and rotating mill are authored in Blender.
use crate::Moving;
use bevy::{asset::embedded_asset, gltf::GltfAssetLabel, prelude::*};

#[derive(Resource)]
pub struct BlenderWorld {
    pub scenes: Vec<(Handle<Scene>, Entity)>,
}

pub fn install(app: &mut App) {
    embedded_asset!(app, "generated/thien_co_lantern.glb");
    embedded_asset!(app, "generated/lac_van_world.glb");
    embedded_asset!(app, "generated/lac_van_mill.glb");
    app.add_systems(Startup, spawn_world);
    // The legacy render path disables GPU uniform building. Imported meshes must
    // use the same non-batched direct drawing path as the procedural geometry.
    app.add_systems(
        PostUpdate,
        prepare_imported_meshes.before(bevy::render::view::VisibilitySystems::CheckVisibility),
    );
}

fn spawn_world(mut commands: Commands, assets: Res<AssetServer>) {
    let mut scenes = Vec::new();
    for (name, path, transform, moving) in [
        (
            "Lac Van / Blender world",
            "embedded://thien_co_3099/generated/lac_van_world.glb",
            Transform::IDENTITY,
            false,
        ),
        (
            "Lac Van / Blender mill",
            "embedded://thien_co_3099/generated/lac_van_mill.glb",
            Transform::from_xyz(8.37, 1.20, 3.51),
            true,
        ),
        (
            "Thien Co / Blender jade lantern",
            "embedded://thien_co_3099/generated/thien_co_lantern.glb",
            Transform::from_xyz(2.85, 0.02, 14.2),
            false,
        ),
    ] {
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(path));
        let mut entity = commands.spawn((
            Name::new(name),
            SceneRoot(scene.clone()),
            transform,
            Visibility::default(),
        ));
        if moving {
            entity.insert(Moving::Mill);
        }
        scenes.push((scene, entity.id()));
    }
    commands.insert_resource(BlenderWorld { scenes });
    // PBR-lit town; existing actors and atmosphere use their original shaders.
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.79, 0.88, 1.0),
        brightness: 450.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.84, 0.66),
            illuminance: 6500.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-3.0, 7.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn ready(assets: &AssetServer, world: &BlenderWorld, children: &Query<&Children>) -> bool {
    world.scenes.iter().all(|(scene, root)| {
        assets.is_loaded_with_dependencies(scene.id())
            && children.get(*root).is_ok_and(|nodes| !nodes.is_empty())
    })
}
fn prepare_imported_meshes(
    mut commands: Commands,
    meshes: Query<Entity, (With<Mesh3d>, Added<Mesh3d>)>,
) {
    for entity in &meshes {
        commands.entity(entity).insert((
            bevy::render::batching::NoAutomaticBatching,
            bevy::render::view::NoFrustumCulling,
        ));
    }
}
