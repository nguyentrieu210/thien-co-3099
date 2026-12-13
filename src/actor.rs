//! Runtime quest marker geometry; character models and animation live in Blender GLB.
use crate::art::*;
use bevy::prelude::*;

pub fn jewel(c: u32) -> Art {
    let mut m = Art::default();
    m.bar(p(0., -0.41, 0.), Vec3::ZERO, 0., 0.27, c);
    m.bar(Vec3::ZERO, p(0., 0.36, 0.), 0.27, 0., c);
    m
}
