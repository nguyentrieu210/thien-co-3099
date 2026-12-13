//! Runtime-only atmosphere. All solid environment geometry is loaded from Blender GLB.
use crate::art::*;

pub fn atmosphere() -> Art {
    let mut m = Art::default();
    // The landscape shader identifies this backdrop by its depth.
    m.quad(
        p(-125., -30., -86.),
        p(125., -30., -86.),
        p(125., 95., -86.),
        p(-125., 95., -86.),
        0x9bd6f1,
        1.,
    );
    // Runtime animated water stays compatible with the quest and movement coordinates.
    // Top is below the Blender bridge deck (ground = 0).
    m.block(p(0., -0.56, 6.5), p(140., 0.64, 7.), 0x209d9c);
    let mut r = Seed(3099);
    for _ in 0..290 {
        let v = p(r.spread(23.), -0.222, 6.5 + r.spread(3.45));
        if v.x.abs() > 2.48 {
            m.block(
                v,
                p(0.1 + r.rand(), 0.007, 0.025 + r.rand() * 0.045),
                if r.rand() > 0.5 { 0x67d6bb } else { 0x228794 },
            );
            if v.x.abs() > 3. && r.rand() < 0.08 {
                m.disc(v + p(0., 0.016, 0.), 0.13 + r.rand() * 0.24, 0x85be56);
                if r.rand() > 0.5 {
                    m.crown(v + p(0., 0.11, 0.), p(0.13, 0.12, 0.13), 0xffabc6);
                }
            }
        }
    }
    m
}
