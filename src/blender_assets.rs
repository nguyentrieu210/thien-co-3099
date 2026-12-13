//! Blender-authored sample prop. Embedded GLB keeps the game portable.
use bevy::{asset::embedded_asset, gltf::GltfAssetLabel, prelude::*};

#[derive(Resource)]
pub struct BlenderLantern {
    pub scene: Handle<Scene>,
    pub root: Entity,
}

pub fn install(app: &mut App) {
    embedded_asset!(app, "generated/thien_co_lantern.glb");
    app.add_systems(Startup, spawn_lantern);
}

fn spawn_lantern(mut commands: Commands, assets: Res<AssetServer>) {
    let scene = assets.load(
        GltfAssetLabel::Scene(0)
            .from_asset("embedded://thien_co_3099/generated/thien_co_lantern.glb"),
    );
    let root = commands
        .spawn((
            Name::new("Thien Co / Blender jade lantern"),
            SceneRoot(scene.clone()),
            Transform::from_xyz(2.85, 0.02, 14.2),
        ))
        .id();
    commands.insert_resource(BlenderLantern { scene, root });
    // Existing unlit/procedural scenery is unaffected.
    commands.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-3.0, 7.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn ready(assets: &AssetServer, lantern: &BlenderLantern, children: &Query<&Children>) -> bool {
    assets.is_loaded_with_dependencies(lantern.scene.id())
        && children
            .get(lantern.root)
            .is_ok_and(|nodes| !nodes.is_empty())
}
