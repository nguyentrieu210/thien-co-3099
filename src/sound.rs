use crate::journey::{Journey, Story, in_water};
use bevy::{
    audio::{AudioSinkPlayback, Volume},
    prelude::*,
};

macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../assets/sound/", $name, ".wav")).as_slice()
    };
}
const TRACK: &[u8] = clip!("gio-qua-cau-ngoc");
const CUES: [&[u8]; 7] = [
    clip!("step"),
    clip!("splash"),
    clip!("leap"),
    clip!("land"),
    clip!("meet"),
    clip!("seal"),
    clip!("end"),
];
#[derive(Resource)]
pub struct Cues(Vec<Handle<AudioSource>>);
#[derive(Component)]
pub struct Music;
#[derive(Component)]
pub struct Effect;
#[derive(Resource)]
pub struct Mixer {
    pub music: bool,
    pub effects: bool,
    pub level: u8,
    phase: Story,
    seals: usize,
    airborne: bool,
    step: i32,
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            music: true,
            effects: true,
            level: 6,
            phase: Story::Meet,
            seals: 0,
            airborne: false,
            step: 0,
        }
    }
}
impl Mixer {
    fn gain(&self) -> Volume {
        Volume::Linear(if self.music {
            self.level as f32 * 0.085
        } else {
            0.
        })
    }
    fn event(&mut self, g: &Journey) -> Option<(usize, f32, f32)> {
        let seals = g.active.iter().filter(|s| **s).count();
        let step = (g.stride / std::f32::consts::PI) as i32;
        let sound = if g.phase == Story::End && self.phase != Story::End {
            Some((6, 0.58, 1.))
        } else if seals > self.seals {
            Some((5, 0.46, [0.75, 0.89, 1.][seals - 1]))
        } else if g.phase == Story::Seek && self.phase == Story::Meet {
            Some((4, 0.42, 1.))
        } else if g.flying() && !self.airborne {
            Some((2, 0.56, 1.))
        } else if !g.flying() && self.airborne {
            Some((if in_water(g.pos) { 1 } else { 3 }, 0.34, 0.89))
        } else if g.moving && !g.flying() && step != self.step {
            Some((
                usize::from(in_water(g.pos)),
                0.14,
                0.94 + 0.045 * ((step % 4) as f32),
            ))
        } else {
            None
        };
        self.phase = g.phase;
        self.seals = seals;
        self.airborne = g.flying();
        self.step = step;
        sound.filter(|_| self.effects)
    }
}
pub fn start(mut cmd: Commands, mut clips: ResMut<Assets<AudioSource>>, mix: Res<Mixer>) {
    let mut load = |bytes: &[u8]| {
        clips.add(AudioSource {
            bytes: bytes.into(),
        })
    };
    cmd.spawn((
        AudioPlayer::new(load(TRACK)),
        PlaybackSettings::LOOP.with_volume(mix.gain()),
        Music,
    ));
    cmd.insert_resource(Cues(CUES.iter().map(|b| load(b)).collect()));
}
pub fn play(
    mut cmd: Commands,
    mut mix: ResMut<Mixer>,
    keys: Res<ButtonInput<KeyCode>>,
    g: Res<Journey>,
    cues: Res<Cues>,
    mut music: Query<&mut AudioSink, With<Music>>,
    fx: Query<Entity, With<Effect>>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        mix.music = !mix.music;
        if mix.level == 0 {
            mix.level = 6;
        }
    }
    if keys.just_pressed(KeyCode::KeyN) {
        mix.effects = !mix.effects;
        if !mix.effects {
            for entity in &fx {
                cmd.entity(entity).try_despawn();
            }
        }
    }
    if keys.just_pressed(KeyCode::Minus) {
        mix.level = mix.level.saturating_sub(1);
    }
    if keys.just_pressed(KeyCode::Equal) {
        mix.level = (mix.level + 1).min(10);
        mix.music = true;
    }
    let cue = mix.event(&g);
    // No output device: avoid spawning an unbounded queue of pending sounds.
    let Ok(mut sink) = music.single_mut() else {
        return;
    };
    if sink.volume() != mix.gain() {
        sink.set_volume(mix.gain());
    }
    if let Some((i, vol, pitch)) = cue {
        cmd.spawn((
            Effect,
            AudioPlayer::new(cues.0[i].clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(vol))
                .with_speed(pitch),
        ));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::Decodable;
    #[test]
    fn all_clips_decode_and_have_signal() {
        for b in CUES.into_iter().chain([TRACK]) {
            let track = AudioSource { bytes: b.into() };
            let mut count = 0;
            let mut peak = 0.;
            for s in track.decoder() {
                let v = (s as f32).abs();
                if v > peak {
                    peak = v;
                }
                count += 1;
            }
            assert!(count > 1000 && peak > 0.01, "invalid audio");
            if b.len() == TRACK.len() {
                assert_eq!(count, 60 * 32000 * 2);
            }
        }
    }
    #[test]
    fn flight_does_not_repeat_sound_and_effects_mute_independently() {
        let mut g = Journey::default();
        let mut m = Mixer::default();
        g.step(0.02, Vec2::Y, true);
        assert_eq!(m.event(&g).unwrap().0, 2);
        assert_eq!(m.event(&g), None);
        g.step(0.85, Vec2::Y, false);
        assert_eq!(m.event(&g).unwrap().0, 3);
        m.effects = false;
        g.phase = Story::Seek;
        assert_eq!(m.event(&g), None);
        assert_ne!(m.gain(), Volume::Linear(0.));
    }
}
