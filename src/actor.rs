use crate::art::*;
use bevy::prelude::*;

const INK: u32 = 0x20182b;
const BROWN: u32 = 0x523039;
const BRASS: u32 = 0xffbd55;
const IVORY: u32 = 0xffe7c2;
const RED: u32 = 0xd32e32;
const JADE: u32 = 0x166276;
const SKIN: u32 = 0xffc79c;

pub fn body(guide: bool) -> Art {
    let mut m = Art::default();
    let robe = if guide { 0xe25742 } else { JADE };
    // Facing local -Z; the visitor turns towards the bridge.
    for (a, b, w, v, c) in [
        (0.27, 0.36, 0.395, 0.386, BRASS),
        (0.36, 0.94, 0.39, 0.195, robe),
        (0.94, 1.29, 0.19, 0.259, robe),
        (1.29, 1.36, 0.259, 0.125, robe),
        (0.91, 0.99, 0.222, 0.212, BROWN),
        (0.99, 1.02, 0.212, 0.224, BRASS),
        (1.32, 1.53, 0.105, 0.105, SKIN),
    ] {
        m.bar(Vec3::Y * a, Vec3::Y * b, w, v, c);
    }
    for s in [-1., 1.] {
        m.bar(
            p(0., 0.98, s * 0.21),
            p(0., 0.275, s * 0.389),
            0.019,
            0.033,
            BRASS,
        );
        m.bar(
            p(0., 1.10, -0.225),
            p(0.146 * s, 1.32, -0.114),
            0.02,
            0.045,
            IVORY,
        );
        m.bar(
            p(s * 0.13, 1.75, -0.095),
            p(s * 0.193, 1.38, -0.105),
            0.076,
            0.017,
            INK,
        );
    }
    m.crown(p(0., 1.605, 0.), p(0.206, 0.244, 0.198), SKIN);
    m.crown(p(0., 1.708, 0.04), p(0.231, 0.21, 0.23), INK);
    m.crown(p(0., 1.55, 0.105), p(0.203, 0.202, 0.143), INK);
    for s in [-1., 1.] {
        m.crown(p(s * 0.084, 1.588, -0.174), p(0.025, 0.034, 0.018), INK);
        m.bar(
            p(s * 0.04, 1.644, -0.178),
            p(s * 0.128, 1.654, -0.146),
            0.011,
            0.013,
            BROWN,
        );
        m.crown(p(0.176 * s, 1.493, -0.122), p(0.022, 0.059, 0.019), BRASS);
    }
    m.crown(p(0., 1.48, -0.16), p(0.039, 0.012, 0.012), RED);
    if guide {
        m.bar(p(0., 1.6, 0.13), p(0., 0.7, 0.34), 0.18, 0.108, INK);
        for s in [-1., 1.] {
            m.crown(p(0.18 * s, 1.812, 0.01), Vec3::splat(0.114), INK);
            m.crown(p(0.221 * s, 1.81, -0.086), Vec3::splat(0.07), 0xff9085);
            m.crown(p(0.222 * s, 1.806, -0.141), Vec3::splat(0.032), BRASS);
        }
        m.bar(p(0., 0.25, 0.), p(0., 0.05, 0.), 0.38, 0.466, IVORY);
    } else {
        m.crown(p(0., 1.89, 0.167), Vec3::splat(0.119), RED);
        m.bar(p(0., 1.905, 0.18), p(0.086, 1.80, 0.45), 0.09, 0.133, INK);
        m.bar(
            p(0.086, 1.8, 0.45),
            p(0.157, 1.457, 0.582),
            0.128,
            0.019,
            INK,
        );
        m.bar(p(0., 1.268, 0.), p(0., 1.399, 0.), 0.255, 0.177, RED);
        m.crown(p(0.19, 1.32, 0.16), Vec3::splat(0.113), RED);
    }
    m
}
pub fn ribbon() -> Art {
    let mut m = Art::default();
    let curve = |x: f32| p(x * 0.89, 0.066 * (x * 7.).sin() - 0.143 * x, 0.82 * x);
    for i in 0..10 {
        let a = i as f32 * 0.1;
        let b = a + 0.1;
        m.quad(
            curve(a),
            curve(b),
            curve(b) - Vec3::Y * 0.17,
            curve(a) - Vec3::Y * 0.17,
            if i == 8 { BRASS } else { RED },
            1. + a * 0.26,
        );
    }
    m
}
pub fn limb(arm: bool) -> Art {
    let mut m = Art::default();
    if arm {
        m.crown(Vec3::ZERO, p(0.121, 0.121, 0.121), IVORY);
        m.bar(Vec3::ZERO, p(0., -0.36, 0.01), 0.105, 0.152, IVORY);
        m.bar(p(0., -0.35, 0.), p(0., -0.52, -0.074), 0.093, 0.07, BROWN);
        m.bar(
            p(0., -0.49, -0.063),
            p(0., -0.53, -0.075),
            0.081,
            0.078,
            BRASS,
        );
        m.crown(p(0., -0.586, -0.086), p(0.065, 0.091, 0.06), SKIN);
    } else {
        m.bar(Vec3::ZERO, p(0., -0.42, 0.), 0.114, 0.102, INK);
        m.bar(p(0., -0.38, 0.), p(0., -0.443, 0.), 0.115, 0.107, BRASS);
        m.bar(p(0., -0.43, 0.), p(0., -0.753, 0.), 0.109, 0.081, BROWN);
        m.crown(p(0., -0.75, -0.048), p(0.103, 0.082, 0.17), INK);
    }
    m
}
pub fn jewel(c: u32) -> Art {
    let mut m = Art::default();
    m.bar(p(0., -0.41, 0.), Vec3::ZERO, 0., 0.27, c);
    m.bar(Vec3::ZERO, p(0., 0.36, 0.), 0.27, 0., c);
    m
}
