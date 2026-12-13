use bevy::{
    prelude::*,
    render::{mesh::PrimitiveTopology, render_asset::RenderAssetUsages},
};
use std::f32::consts::TAU;

#[derive(Default)]
pub struct Art {
    points: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
}
pub fn hue(c: u32) -> Color {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}
pub fn p(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
fn radial(a: f32) -> Vec3 {
    p(a.cos(), 0., a.sin())
}
impl Art {
    pub fn glow(color: u32) -> Self {
        let mut mesh = Self::default();
        for i in 0..32 {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            let b = a + std::f32::consts::TAU / 32.;
            mesh.tri(
                Vec3::ZERO,
                p(a.cos(), a.sin(), 0.),
                p(b.cos(), b.sin(), 0.),
                color,
                1.,
            );
            let count = mesh.colors.len();
            for j in 1..=2 {
                mesh.colors[count - j][3] = 0.;
            }
            mesh.colors[count - 3][3] = 0.65;
        }
        mesh
    }
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: u32, shade: f32) {
        let mut color = hue(col).to_linear().to_f32_array();
        for value in &mut color[..3] {
            *value *= shade;
        }
        self.points
            .extend([a.to_array(), b.to_array(), c.to_array()]);
        self.colors.extend([color; 3]);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: u32, shade: f32) {
        self.tri(a, b, c, col, shade);
        self.tri(c, d, a, col, shade);
    }
    pub fn block(&mut self, at: Vec3, size: Vec3, c: u32) {
        let h = size * 0.5;
        let x = Vec3::X * h.x;
        let y = Vec3::Y * h.y;
        let z = Vec3::Z * h.z;
        for (n, u, v, l) in [
            (x, z, y, 0.64),
            (-x, z, y, 0.98),
            (y, x, z, 1.18),
            (-y, x, z, 0.41),
            (z, x, y, 0.84),
            (-z, x, y, 0.5),
        ] {
            let f = at + n;
            self.quad(f - u - v, f + u - v, f + u + v, f - u + v, c, l);
        }
    }
    pub fn bar(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: u32) {
        let up = (b - a).normalize_or_zero();
        let x = up
            .cross(if up.y.abs() > 0.9 { Vec3::Z } else { Vec3::Y })
            .normalize_or_zero();
        let z = x.cross(up);
        let rim = |i: usize| {
            let angle = i as f32 * TAU / 8.;
            x * angle.cos() + z * angle.sin()
        };
        for i in 0..8 {
            let u = rim(i);
            let v = rim(i + 1);
            let light = 0.81 + (u + v).dot(p(-0.16, 0.17, 0.08));
            self.quad(a + r * u, b + s * u, b + s * v, a + r * v, c, light);
            self.tri(a, a + r * u, a + r * v, c, 0.5);
            self.tri(b, b + s * u, b + s * v, c, 1.12);
        }
    }
    pub fn crown(&mut self, at: Vec3, size: Vec3, c: u32) {
        let point = |i: i32, j: i32| {
            let a = TAU * (i as f32 + 0.42 * j as f32) / 7.;
            let b = (j as f32 - 2.) * TAU / 8.;
            at + size * (radial(a) * b.cos() + Vec3::Y * b.sin())
        };
        for j in 0..4 {
            for i in 0..7 {
                let l = 0.45 + 0.21 * j as f32 - 0.18 * (TAU * i as f32 / 7.).cos();
                self.tri(point(i, j), point(i + 1, j), point(i + 1, j + 1), c, l);
                self.tri(
                    point(i, j),
                    point(i, j + 1),
                    point(i + 1, j + 1),
                    c,
                    l + 0.06,
                );
            }
        }
    }
    pub fn ring(&mut self, at: Vec3, r: f32, w: f32, c: u32) {
        for i in 0..48 {
            let a = radial(i as f32 * TAU / 48.);
            let b = radial((i + 1) as f32 * TAU / 48.);
            self.quad(
                at + a * r,
                at + a * (r - w),
                at + b * (r - w),
                at + b * r,
                c,
                1.,
            );
        }
    }
    pub fn disc(&mut self, at: Vec3, r: f32, c: u32) {
        self.ring(at, r, r, c);
    }
    pub fn mesh(self) -> Mesh {
        let len = self.points.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; len])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}
pub struct Seed(pub u32);
impl Seed {
    pub fn rand(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
    pub fn spread(&mut self, k: f32) -> f32 {
        (self.rand() * 2. - 1.) * k
    }
}
