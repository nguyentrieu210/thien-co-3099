//! Embedded Blender skins and animation state machine. Movement stays in Journey.
use crate::{
    Moving,
    journey::{GUIDE, Journey, Story},
};
use bevy::{asset::embedded_asset, gltf::GltfAssetLabel, prelude::*, scene::SceneInstanceReady};
use std::time::Duration;

const HERO: &str = "embedded://thien_co_3099/generated/thien_co_hero.glb";
const GUIDE_MODEL: &str = "embedded://thien_co_3099/generated/van_nhi.glb";

#[derive(Component)]
pub(crate) struct CharacterRig {
    guide: bool,
    graph: Handle<AnimationGraph>,
    clips: Vec<AnimationNodeIndex>,
    handles: Vec<Handle<AnimationClip>>,
}

#[derive(Component)]
pub struct CharacterPlayback {
    pub guide: bool,
    pub current: usize,
    clips: Vec<AnimationNodeIndex>,
}

#[derive(Resource)]
pub struct CharacterScenes {
    pub scenes: Vec<(Handle<Scene>, Entity)>,
}

pub fn install(app: &mut App) {
    embedded_asset!(app, "generated/thien_co_hero.glb");
    embedded_asset!(app, "generated/van_nhi.glb");
    app.add_systems(Startup, spawn_characters);
}

fn spawn_characters(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut scenes = Vec::new();
    for (guide, path, count) in [(false, HERO, 3), (true, GUIDE_MODEL, 2)] {
        let handles: Vec<Handle<AnimationClip>> = (0..count)
            .map(|i| assets.load(GltfAssetLabel::Animation(i).from_asset(path)))
            .collect();
        let (graph, clips) = AnimationGraph::from_clips(handles.iter().cloned());
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(path));
        let root = commands
            .spawn((
                Name::new(if guide {
                    "Van Nhi / Blender skinned NPC"
                } else {
                    "Hero / Blender skinned player"
                }),
                SceneRoot(scene.clone()),
                Transform::from_xyz(
                    if guide { GUIDE.x } else { 0. },
                    0.,
                    if guide { GUIDE.y } else { 16. },
                ),
                Visibility::default(),
                Moving::Person(guide),
                CharacterRig {
                    guide,
                    graph: graphs.add(graph),
                    clips,
                    handles,
                },
            ))
            .observe(attach_animation)
            .id();
        scenes.push((scene, root));
    }
    commands.insert_resource(CharacterScenes { scenes });
}

fn attach_animation(
    trigger: Trigger<SceneInstanceReady>,
    mut commands: Commands,
    rigs: Query<&CharacterRig>,
    children: Query<&Children>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let Ok(rig) = rigs.get(trigger.target()) else {
        return;
    };
    for entity in children.iter_descendants(trigger.target()) {
        if let Ok(mut player) = players.get_mut(entity) {
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, rig.clips[0], Duration::ZERO)
                .repeat();
            commands.entity(entity).insert((
                AnimationGraphHandle(rig.graph.clone()),
                transitions,
                CharacterPlayback {
                    guide: rig.guide,
                    current: 0,
                    clips: rig.clips.clone(),
                },
            ));
        }
    }
}

fn state(guide: bool, g: &Journey) -> usize {
    if guide {
        // The NPC reacts when the player approaches for a conversation.
        usize::from(g.pos.distance(GUIDE) <= 2.0 && matches!(g.phase, Story::Meet | Story::Return))
    } else if g.flying() {
        2
    } else if g.moving {
        1
    } else {
        0
    }
}

pub fn play(
    g: Res<Journey>,
    mut players: Query<(
        &mut AnimationPlayer,
        &mut AnimationTransitions,
        &mut CharacterPlayback,
    )>,
) {
    for (mut player, mut transitions, mut playback) in &mut players {
        let next = state(playback.guide, &g);
        if playback.current == next {
            continue;
        }
        let clip = playback.clips[next];
        let active = transitions.play(&mut player, clip, Duration::from_millis(110));
        if next != 2 || playback.guide {
            active.repeat();
        } else {
            // The 0.8-second in-place clip matches the existing flight duration.
            active.set_speed(1.0);
        }
        playback.current = next;
    }
}

pub fn ready(
    assets: &AssetServer,
    scenes: &CharacterScenes,
    rigs: &Query<&CharacterRig>,
    children: &Query<&Children>,
    playback: &Query<&CharacterPlayback>,
) -> bool {
    let skins = scenes.scenes.iter().all(|(scene, root)| {
        assets.is_loaded_with_dependencies(scene.id())
            && children.get(*root).is_ok_and(|nodes| !nodes.is_empty())
            && rigs.get(*root).is_ok_and(|r| {
                r.handles
                    .iter()
                    .all(|h| assets.is_loaded_with_dependencies(h.id()))
            })
    });
    skins && playback.iter().any(|p| !p.guide) && playback.iter().any(|p| p.guide)
}

pub fn failed(assets: &AssetServer, scenes: &CharacterScenes) -> bool {
    scenes.scenes.iter().any(|(scene, _)| {
        matches!(
            assets.get_load_state(scene.id()),
            Some(bevy::asset::LoadState::Failed(_))
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hero_chooses_flight_over_run() {
        let mut g = Journey::default();
        assert_eq!(state(false, &g), 0);
        g.moving = true;
        assert_eq!(state(false, &g), 1);
        g.cooldown = crate::journey::COOLDOWN;
        assert_eq!(state(false, &g), 2);
    }
    #[test]
    fn guide_greets_nearby_player_in_dialogue_phases() {
        let mut g = Journey::default();
        assert_eq!(state(true, &g), 0);
        g.pos = GUIDE;
        assert_eq!(state(true, &g), 1);
        g.interact();
        assert_eq!(state(true, &g), 0);
    }
}
