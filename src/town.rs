use crate::art::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

const RED: u32 = 0xb94235;
const OX: u32 = 0x733336;
const GOLD: u32 = 0xffc259;
const TEAL: u32 = 0x285265;
const LIGHT: u32 = 0x63fff1;
const STONE: u32 = 0xbda69b;

fn lantern(m: &mut Art, top: Vec3) {
    m.bar(top, top - Vec3::Y * 0.29, 0.017, 0.017, OX);
    let c = top - Vec3::Y * 0.52;
    m.crown(c, p(0.21, 0.32, 0.21), 0xff7025);
    m.bar(
        c - Vec3::Y * 0.14,
        c + Vec3::Y * 0.14,
        0.207,
        0.207,
        0xffcf55,
    );
    for d in [-0.29, 0.29] {
        m.block(c + Vec3::Y * d, p(0.21, 0.075, 0.21), GOLD);
    }
    m.bar(c - Vec3::Y * 0.31, c - Vec3::Y * 0.52, 0.02, 0.04, RED);
}
fn lamp(m: &mut Art, pos: Vec3, side: f32) {
    m.block(pos + p(0., 1.44, 0.), p(0.145, 2.88, 0.145), RED);
    m.block(pos + p(0., 0.23, 0.), p(0.32, 0.46, 0.32), STONE);
    for h in [0.55, 2.81] {
        m.block(pos + Vec3::Y * h, p(0.22, 0.12, 0.22), GOLD);
    }
    let end = pos + p(side * 0.54, 2.57, 0.);
    m.block(pos + p(side * 0.22, 2.57, 0.), p(0.92, 0.13, 0.125), OX);
    m.bar(pos + p(0., 2.2, 0.), end, 0.048, 0.048, RED);
    lantern(m, end);
}
fn house(m: &mut Art, at: Vec3, w: f32, h: f32) {
    let d = w * 0.69;
    m.block(at + p(0., h * 0.5, 0.), p(w, h, d), 0xffd198);
    m.block(at + p(0., 0.16, 0.), p(w + 0.5, 0.32, d + 0.5), STONE);
    for i in -2..=2 {
        let x = i as f32 * w * 0.24;
        let center = at + p(x, h * 0.49, d * 0.5);
        m.block(center, p(0.145, h, 0.16), OX);
        if i < 2 {
            let a = center + p(w * 0.12, 0., 0.015);
            m.block(a, p(w * 0.16, h * 0.52, 0.08), OX);
            m.block(a + p(0., 0., 0.05), p(w * 0.135, h * 0.43, 0.02), 0xffb75b);
            for j in -1..=1 {
                m.block(
                    a + p(j as f32 * w * 0.04, 0., 0.07),
                    p(0.042, h * 0.47, 0.048),
                    OX,
                );
                m.block(
                    a + p(0., j as f32 * h * 0.13, 0.07),
                    p(w * 0.15, 0.04, 0.05),
                    OX,
                );
            }
        }
    }
    for s in [-1., 1.] {
        for i in -1..=1 {
            let a = at + p(s * w * 0.5, h * 0.5, d * 0.32 * i as f32);
            m.block(a, p(0.17, h, 0.15), RED);
            m.block(a + p(0., 0., 0.45), p(0.04, h * 0.45, 0.64), OX);
            m.block(a + p(s * 0.04, 0., 0.45), p(0.04, h * 0.36, 0.52), 0xffb966);
        }
        lantern(m, at + p(s * w * 0.43, h + 0.06, d * 0.5 + 0.4));
    }
    m.block(at + p(0., h - 0.15, 0.), p(w + 0.44, 0.3, d + 0.44), RED);
    m.block(at + p(0., h, 0.), p(w + 0.72, 0.10, d + 0.72), GOLD);
    // Swept eaves. Each corner rises above the middle of its roof edge.
    for (u, v, x, z) in [
        (Vec3::X, Vec3::Z, w, d),
        (-Vec3::X, -Vec3::Z, w, d),
        (Vec3::Z, Vec3::X, d, w),
        (-Vec3::Z, -Vec3::X, d, w),
    ] {
        let eave = |t: f32, l: f32| {
            at + v * ((z * 0.5 + 0.85) * (1. - l))
                + u * t * ((x * 0.5 + 0.85) * (1. - l) + (x - z).max(0.) * 0.5 * l)
                + Vec3::Y * (h + 0.12 + 0.53 * t.powi(4) * (1. - l) + 1.78 * l * l)
        };
        for i in 0..16 {
            let a = i as f32 / 8. - 1.;
            let b = a + 0.125;
            let edge = eave(a, 0.);
            let next = eave(b, 0.);
            m.bar(
                edge,
                next,
                0.063,
                0.063,
                if i == 0 || i == 15 { GOLD } else { 0x183746 },
            );
            for j in 0..4 {
                let l = j as f32 / 4.;
                let q = l + 0.25;
                let a0 = eave(a, l);
                let a1 = eave(a, q);
                m.quad(
                    a0,
                    a1,
                    eave(b, q),
                    eave(b, l),
                    TEAL,
                    0.87 + 0.29 * l + 0.17 * v.z - 0.13 * v.x,
                );
                let off = u * 0.045;
                m.quad(
                    a0,
                    a1,
                    a1 + off + Vec3::Y * 0.045,
                    a0 + off + Vec3::Y * 0.045,
                    0x66909a,
                    1.,
                );
            }
        }
        let tip = eave(1., 0.);
        m.bar(
            tip,
            tip + (u + v) * 0.17 + Vec3::Y * 0.36,
            0.105,
            0.033,
            GOLD,
        );
    }
    m.block(
        at + p(0., h + 1.91, 0.),
        p(w - d + 0.22, 0.14, 0.2),
        0x152e42,
    );
}
fn blossom(m: &mut Art, r: &mut Seed, base: Vec3, t: f32) {
    let mut bloom = Seed(base.x.to_bits() ^ base.z.to_bits());
    let shade = if base.z > 10. { 0x628049 } else { 0xbe9280 };
    if base.z > 10. || base.z < 0. {
        m.disc(base + p(0.45, 0.009, 0.), 1.28 * t, shade);
    }
    let fork = base + p(0.18, 1.65, 0.) * t;
    m.bar(base, fork, 0.23 * t, 0.14 * t, 0x503541);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let arm = p(a.cos(), 0.52 + r.rand() * 0.75, a.sin());
        let mid = fork + arm * t;
        let end = mid + (arm + Vec3::Y * 0.45) * t * 0.76;
        m.bar(fork, mid, 0.13 * t, 0.085 * t, 0x603743);
        m.bar(mid, end, 0.088 * t, 0.04 * t, 0x7c4849);
        for j in 0..6 {
            let bud = end + p(r.spread(0.87), r.spread(0.5), r.spread(0.9)) * t;
            m.crown(
                bud,
                p(0.73, 0.53, 0.73) * t,
                [0xdc5674, 0xf97895, 0xffa4af, 0xffbec3, 0xff95ac, 0xffcede][j],
            );
            // Small clusters are placed on the outside of each branch.
            for _ in 0..12 {
                let a = bloom.rand() * TAU;
                let b = bloom.spread(1.17);
                let n = p(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
                let center = bud + p(0.729, 0.535, 0.729) * n * t;
                let u = p(-a.sin(), 0., a.cos());
                let v = n.cross(u);
                let radial = |angle: f32| u * angle.sin() + v * angle.cos();
                let radius = (0.047 + 0.11 * bloom.rand()) * t;
                let col = [0xffcfcd, 0xff9bb5, 0xffdee0, 0xf56994][(bloom.rand() * 4.) as usize];
                for k in 0..5 {
                    let angle = k as f32 * TAU / 5.;
                    let lo = center + radial(angle - 0.60) * radius * 0.41;
                    let hi = center + radial(angle + 0.60) * radius * 0.41;
                    let top = center + n * 0.026;
                    m.quad(center, lo, top + radial(angle) * radius, hi, col, 1.08);
                }
            }
        }
    }
}
fn rail(m: &mut Art, a: Vec3, b: Vec3) {
    for h in [0.22, 0.64] {
        m.block(
            (a + b) * 0.5 + Vec3::Y * h,
            (a - b).abs() + p(0.105, 0.105, 0.105),
            RED,
        );
    }
    for v in [a, b] {
        m.block(v + Vec3::Y * 0.43, p(0.19, 0.86, 0.19), RED);
        m.block(v + Vec3::Y * 0.86, p(0.235, 0.13, 0.235), GOLD);
        m.block(v + Vec3::Y * 0.1, p(0.28, 0.2, 0.28), STONE);
    }
}
fn path(m: &mut Art, r: &mut Seed, start: i32, end: i32, width: i32, bridge: bool) {
    for z in start..end {
        for i in -width..width {
            let x = (i as f32 + 0.5) * 1.2;
            let color = if bridge {
                [0xb8a69e, 0xd6c3b6, 0xc6b4ae, 0xc6b6ae]
            } else {
                [0xe4bc92, 0xe6c19f, 0xdeb498, 0xf2cda4]
            };
            let at = p(x, 0.005, z as f32 + 0.5);
            let a = p(0.596, 0., 0.494);
            m.quad(
                at - a,
                at + p(a.x, 0., -a.z),
                at + a,
                at + p(-a.x, 0., a.z),
                color[(r.rand() * 4.) as usize],
                1.,
            );
        }
    }
}
pub fn town() -> Art {
    let m = &mut Art::default();
    let r = &mut Seed(3099);
    m.quad(
        p(-125., -30., -86.),
        p(125., -30., -86.),
        p(125., 95., -86.),
        p(-125., 95., -86.),
        0x9bd6f1,
        1.,
    );
    for i in 0..31 {
        let x = r.spread(56.);
        let z = -34. - r.rand() * 28.;
        let h = (r.rand() * 14. + 6.) * if (x + 20.).abs() < 9. { 0.46 } else { 1. };
        m.bar(
            p(x, -2., z),
            p(x, h, z),
            6.6,
            1.9,
            [0x559b9b, 0x497c8d, 0x569188][i % 3],
        );
        m.crown(p(x, h, z), p(2.4, 1.7, 2.4), 0x83ae7a);
        if i % 4 == 2 {
            m.block(p(x, h / 2., z + 4.), p(0.45, h, 0.6), LIGHT);
        }
    }
    for (z, l) in [(-15., 36.), (24., 28.)] {
        m.block(p(0., -0.7, z), p(130., 1.36, l), 0x92af64);
    }
    m.block(p(0., -0.22, -5.5), p(22., 0.38, 17.), 0xbba08a);
    m.block(p(0., -0.22, 16.), p(8., 0.38, 12.), 0xbba08a);
    path(m, r, 10, 22, 3, false);
    path(m, r, -14, 3, 9, false);
    m.block(p(0., -0.56, 6.5), p(140., 0.64, 7.), 0x209d9c);
    for _ in 0..490 {
        let v = p(r.spread(23.), -0.222, 6.5 + r.spread(3.45));
        m.block(
            v,
            p(0.1 + r.rand() * 1., 0.007, 0.025 + r.rand() * 0.045),
            if r.rand() > 0.5 { 0x67d6bb } else { 0x228794 },
        );
        if v.x.abs() > 3. && r.rand() < 0.095 {
            m.disc(v + Vec3::Y * 0.016, 0.13 + r.rand() * 0.24, 0x85be56);
            if r.rand() > 0.5 {
                m.crown(v + Vec3::Y * 0.11, p(0.13, 0.12, 0.13), 0xffabc6);
            }
        }
    }
    m.block(p(0., -0.36, 6.5), p(4.9, 0.72, 7.), STONE);
    path(m, r, 3, 10, 2, true);
    for s in [-1., 1.] {
        let mut blades = Seed(702);
        for _ in 0..640 {
            let base = p(
                s * (3.61 + blades.rand() * 4.4),
                -0.025,
                10.22 + blades.rand() * 8.,
            );
            for i in 0..3 {
                let x = Vec3::X * (0.019 + blades.rand() * 0.022);
                let tip = base
                    + p(
                        blades.spread(0.19),
                        0.076 + blades.rand() * 0.19,
                        blades.spread(0.12),
                    );
                m.quad(
                    base - x,
                    base + x,
                    tip,
                    tip,
                    [0x396b56, 0x80ad49, 0xf3d364][i],
                    1.,
                );
            }
        }
        for z in [-7., -2., 1., 11., 15.] {
            let a = p(11.01 * s, 3.43, z);
            m.block(a, p(0.045, 2.24, 0.68), RED);
            m.block(a + p(-s * 0.04, 0., 0.), p(0.027, 2.23, 0.053), GOLD);
            m.block(a + p(0., -1.12, 0.), p(0.12, 0.085, 0.79), GOLD);
            m.crown(a + p(-s * 0.055, -0.21, 0.), p(0.045, 0.29, 0.19), LIGHT);
        }
        for i in 0..4 {
            let z = 3. + 1.75 * i as f32;
            rail(m, p(s * 2.34, 0., z), p(s * 2.34, 0., z + 1.75));
        }
        for z in [3., 10.] {
            lamp(m, p(2.5 * s, 0., z), -s);
        }
        for i in 0..3 {
            let x = 2.46 + 2. * i as f32;
            rail(m, p(x * s, 0., 10.1), p((x + 2.) * s, 0., 10.1));
            m.block(p((x + 1.) * s, -0.25, 2.95), p(1.97, 0.49, 0.3), STONE);
        }
        for z in [-9., -4., 1.] {
            lamp(m, p(3.9 * s, 0., z), -s);
        }
        for (x, z, t) in [
            (6.45, 13., 1.04),
            (10.6, 1.1, 1.12),
            (8.9, -8., 0.95),
            (6., -11.9, 1.34),
            (18., 0., 1.34),
        ] {
            blossom(m, r, p(x * s, 0., z), t);
        }
        for z in [-10., -3., 1.3, 12.] {
            let a = p(14.1 * s, 0., z);
            house(m, a, 5.9, 3.25);
            if z < 1. {
                house(m, a + Vec3::Y * 4., 5.1, 2.32);
            }
        }
        house(m, p(s * 8., 0., -16.), 7.3, 3.4);
        for _ in 0..84 {
            let at = p(s * (4.05 + r.rand() * 6.7), 0., 10.45 + r.rand() * 9.);
            let k = 0.15 + r.rand() * 0.5;
            m.crown(
                at,
                p(k, k * 0.72, k),
                [0x699247, 0x92bd4f, 0xbac951, 0x689664][(r.rand() * 4.) as usize],
            );
            if r.rand() < 0.29 {
                m.crown(at + Vec3::Y * k * 0.68, Vec3::splat(0.115), 0xff94ac);
            }
        }
    }
    for i in 0..6 {
        let s = i as f32;
        m.block(
            p(0., 0.1 + s * 0.2, -10.6 - s * 0.6),
            p(7., 0.2, 0.61),
            STONE,
        );
    }
    m.block(p(0., 0.52, -17.9), p(14., 1.25, 8.), STONE);
    for (y, w, h) in [(1.1, 12., 4.), (6., 9., 3.), (10., 6., 2.4)] {
        house(m, p(0., y, -18.), w, h);
    }
    m.block(p(0., 3., -13.75), p(3.1, 3.9, 0.5), 0x192f3a);
    for i in 0..48 {
        let point = |j: i32| {
            let a = j as f32 * TAU / 48.;
            p(a.cos() * 1.32, 3. + a.sin() * 1.32, -13.45)
        };
        m.bar(point(i), point(i + 1), 0.051, 0.051, LIGHT);
    }
    for s in [-1., 1.] {
        let banner = p(s * 2.28, 3.46, -13.54);
        m.block(banner, p(0.71, 3.23, 0.09), RED);
        m.block(banner, p(0.055, 3.23, 0.115), GOLD);
        m.block(banner + p(0., -1.59, 0.), p(0.78, 0.105, 0.13), GOLD);
        m.bar(
            banner + p(0., 0.35, 0.09),
            banner + p(0., 0., 0.09),
            0.01,
            0.21,
            LIGHT,
        );
        m.bar(
            banner + p(0., -0.35, 0.09),
            banner + p(0., 0., 0.09),
            0.01,
            0.21,
            LIGHT,
        );
        for z in [-7., -2., 0.] {
            let base = p(10.96 * s, 0., z);
            m.block(base + p(0., 0.65, 0.), p(0.48, 1.3, 0.48), OX);
            m.block(base + p(0., 1.24, 0.), p(0.52, 0.09, 0.52), GOLD);
        }
        for i in 0..8 {
            let x = s * (2.68 + i as f32 * 1.33);
            let v = p(x, -0.175, 2.77);
            m.crown(v, p(0.77, 0.34, 0.35), 0x777e76);
            m.crown(v + p(0., 0.215, 0.084), p(0.59, 0.22, 0.32), 0x7da354);
        }
    }
    m.bar(p(0., 14., -18.), p(0., 15.8, -18.), 0.22, 0.016, GOLD);
    for _ in 0..260 {
        let s = if r.rand() > 0.5 { 1. } else { -1. };
        let at = p(
            s * (1.5 + r.rand() * 8.),
            0.024,
            if r.rand() > 0.5 {
                10.1 + r.rand() * 8.
            } else {
                2.75 - r.rand() * 13.
            },
        );
        let t = p(0.042, 0., r.spread(0.05));
        let v = p(-t.z, 0., t.x);
        m.quad(at - t, at - v, at + t, at + v, 0xff8eab, 1.);
    }
    std::mem::take(m)
}

pub fn mill() -> Art {
    let mut m = Art::default();
    let point = |a: f32, r: f32, z: f32| p(a.cos() * r, a.sin() * r, z);
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let b = a + TAU / 24.;
        for z in [-0.24, 0.24] {
            m.bar(point(a, 1.47, z), point(b, 1.47, z), 0.115, 0.115, 0x783d2d);
            m.bar(point(a, 0.61, z), point(b, 0.61, z), 0.058, 0.058, 0x4fdcda);
            if i % 2 == 0 {
                m.bar(point(a, 0.12, z), point(a, 1.52, z), 0.096, 0.076, 0xae6439);
                m.crown(point(a, 1.47, z + 0.1), Vec3::splat(0.075), GOLD);
            }
        }
        m.quad(
            point(a, 1.39, -0.3),
            point(a, 1.68, -0.3),
            point(a, 1.68, 0.3),
            point(a, 1.39, 0.3),
            0xb66e3c,
            1.,
        );
    }
    m.bar(p(0., 0., -0.45), p(0., 0., 0.45), 0.32, 0.32, 0x74362b);
    m.bar(p(0., 0., 0.45), p(0., 0., 0.58), 0.225, 0.15, GOLD);
    m
}
