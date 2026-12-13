use bevy::prelude::*;

pub const GUIDE: Vec2 = Vec2::new(-3.1, 13.55);
pub const SEALS: [Vec2; 3] = [Vec2::new(0., 5.), Vec2::new(7., -2.), Vec2::new(-6., -6.)];
pub const NAMES: [&str; 3] = ["Cầu Ngọc", "Bến Đào", "Sân Tháp"];
pub const REACH: f32 = 1.95;
pub const FLIGHT: f32 = 0.8;
pub const COOLDOWN: f32 = 1.7;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Story {
    Meet,
    Seek,
    Return,
    End,
}

#[derive(Resource)]
pub struct Journey {
    pub pos: Vec2,
    pub dir: Vec2,
    pub target: Option<Vec2>,
    pub phase: Story,
    pub active: [bool; 3],
    pub cooldown: f32,
    pub stride: f32,
    pub moving: bool,
    pub pulse: f32,
    pub zoom: f32,
    pub auto_use: bool,
}

impl Default for Journey {
    fn default() -> Self {
        Self {
            pos: Vec2::new(0., 16.),
            dir: Vec2::NEG_Y,
            target: None,
            phase: Story::Meet,
            active: [false; 3],
            cooldown: 0.,
            stride: 0.,
            moving: false,
            pulse: 0.,
            zoom: 1.,
            auto_use: false,
        }
    }
}

pub fn in_water(pos: Vec2) -> bool {
    pos.x.abs() > 2.45 && (3.0..10.0).contains(&pos.y)
}

pub fn ground(pos: Vec2) -> f32 {
    if in_water(pos) { -0.43 } else { 0. }
}

impl Journey {
    pub fn objective(&self) -> Option<(Vec2, &'static str)> {
        match self.phase {
            Story::Meet | Story::Return => Some((GUIDE, "Vân Nhi")),
            Story::End => None,
            Story::Seek => SEALS
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.active[*i])
                .min_by(|(_, a), (_, b)| {
                    a.distance_squared(self.pos)
                        .total_cmp(&b.distance_squared(self.pos))
                })
                .map(|(i, p)| (*p, NAMES[i])),
        }
    }

    pub fn interact(&mut self) {
        let Some((at, _)) = self.objective() else {
            return;
        };
        if self.pos.distance(at) > REACH || self.flying() {
            return;
        }
        self.phase = match self.phase {
            Story::Meet => Story::Seek,
            Story::Seek => {
                for (i, p) in SEALS.iter().enumerate() {
                    if *p == at {
                        self.active[i] = true;
                    }
                }
                if self.active.iter().all(|a| *a) {
                    Story::Return
                } else {
                    Story::Seek
                }
            }
            Story::Return => Story::End,
            Story::End => return,
        };
        self.auto_use = false;
        self.pulse = 0.65;
    }

    pub fn flying(&self) -> bool {
        self.cooldown > COOLDOWN - FLIGHT
    }
    pub fn altitude(&self) -> f32 {
        let t = ((COOLDOWN - self.cooldown) / FLIGHT).clamp(0., 1.);
        4. * 2.5 * t * (1. - t)
    }

    pub fn targets(&self) -> impl Iterator<Item = Vec2> + '_ {
        SEALS
            .into_iter()
            .enumerate()
            .filter(|(i, _)| self.phase == Story::Seek && !self.active[*i])
            .map(|(_, at)| at)
            .chain(matches!(self.phase, Story::Meet | Story::Return).then_some(GUIDE))
    }

    pub fn click(&mut self, to: Vec2) {
        let objective = self.targets().find(|at| at.distance(to) < 1.4);
        self.auto_use = objective.is_some();
        self.target = Some(objective.unwrap_or(to));
    }

    pub fn step(&mut self, dt: f32, input: Vec2, leap: bool) {
        self.cooldown = (self.cooldown - dt).max(0.);
        self.pulse = (self.pulse - dt).max(0.);
        if input != Vec2::ZERO {
            self.target = None;
            self.auto_use = false;
        }
        if leap && self.cooldown == 0. {
            self.cooldown = COOLDOWN;
        }
        let delta = self.target.map_or(input, |at| at - self.pos);
        self.moving = delta.length() > 0.04 || self.flying();
        if delta.length() > 0.04 {
            self.dir = delta.normalize();
        }
        if self.moving {
            let speed = if self.flying() {
                11.
            } else if in_water(self.pos) {
                2.6
            } else {
                5.6
            };
            let mut distance = speed * dt;
            if self.target.is_some() {
                distance = distance.min(delta.length());
            }
            self.pos = (self.pos + self.dir * distance)
                .clamp(Vec2::new(-10.5, -10.), Vec2::new(10.5, 18.));
            self.stride += distance * 2.55;
        }
        if !self.flying() {
            if self.auto_use && self.target.is_some_and(|t| self.pos.distance(t) < 1.4) {
                self.interact();
                self.target = None;
            } else if !self.moving {
                self.target = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn walk(g: &mut Journey, destination: Vec2) {
        g.click(destination);
        for _ in 0..450 {
            g.step(1. / 60., Vec2::ZERO, false);
        }
    }
    #[test]
    fn round_trip_by_mouse() {
        let mut g = Journey::default();
        g.interact();
        assert_eq!(g.phase, Story::Meet);
        walk(&mut g, GUIDE);
        assert_eq!(g.phase, Story::Seek);
        for i in [1, 0, 2] {
            walk(&mut g, SEALS[i]);
            assert!(g.active[i]);
        }
        assert_eq!(g.phase, Story::Return);
        walk(&mut g, GUIDE);
        assert_eq!(g.phase, Story::End);
        assert!(g.objective().is_none());
    }
    #[test]
    fn flight_lands_and_cannot_chain_without_recharge() {
        let mut g = Journey::default();
        g.step(0.01, Vec2::X, true);
        g.step(0.4, Vec2::X, true);
        assert!(g.altitude() > 2.);
        g.step(0.42, Vec2::X, true);
        assert!(!g.flying() && g.cooldown > 0.);
        for _ in 0..120 {
            g.step(0.02, Vec2::X, false);
        }
        assert_eq!(g.cooldown, 0.);
        assert_eq!(g.pos.x, 10.5);
    }
    #[test]
    fn cannot_use_a_seal_twice() {
        let mut g = Journey::default();
        g.pos = GUIDE;
        g.interact();
        g.pos = SEALS[0];
        g.interact();
        g.interact();
        assert_eq!(g.active, [true, false, false]);
        assert_eq!(g.phase, Story::Seek);
    }
}
