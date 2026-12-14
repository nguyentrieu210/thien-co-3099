//! Memory-aware profiles. Keep the original GLB textures and the High profile intact.
use bevy::{
    prelude::*,
    render::{
        render_resource::{TextureDimension, TextureFormat},
        renderer::RenderAdapterInfo,
    },
};
use std::collections::HashSet;
use wgpu_types::DeviceType;

#[derive(Resource, Debug, Clone, Copy)]
pub struct GraphicsProfile {
    pub simple: bool,
}

fn choose_simple(
    windows: bool,
    device: DeviceType,
    simple: bool,
    high: bool,
    vulkan_name: bool,
) -> bool {
    simple || (!high && (vulkan_name || (windows && !matches!(device, DeviceType::DiscreteGpu))))
}

pub fn configure(mut commands: Commands, adapter: Res<RenderAdapterInfo>) {
    let args: Vec<_> = std::env::args().collect();
    let vulkan_name = cfg!(windows)
        && std::env::current_exe()
            .ok()
            .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
            .is_some_and(|s| s.contains("vulkan"));
    let simple = choose_simple(
        cfg!(windows),
        adapter.device_type,
        args.iter().any(|a| a == "--simple"),
        args.iter().any(|a| a == "--high"),
        vulkan_name,
    );
    commands.insert_resource(GraphicsProfile { simple });
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(
        std::env::current_exe()
            .unwrap_or_default()
            .with_file_name("Lac-Van.log"),
    ) {
        let _ = writeln!(
            f,
            "adapter={:?}; device={:?}; backend={:?}; profile={}",
            adapter.name,
            adapter.device_type,
            adapter.backend,
            if simple { "compatibility" } else { "high" }
        );
    }
}

// The Blender images are base-color RGBA PNG textures. Downsample only those
// oversized material textures in compatibility mode, never font or render targets.
fn shrink_rgba(image: &mut Image, cap: u32) -> bool {
    let d = &image.texture_descriptor;
    let (w, h) = (d.size.width, d.size.height);
    if w <= cap && h <= cap {
        return false;
    }
    if d.dimension != TextureDimension::D2
        || d.size.depth_or_array_layers != 1
        || d.mip_level_count != 1
        || !matches!(
            d.format,
            TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
        )
    {
        return false;
    }
    let Some(old) = image.data.as_ref() else {
        return false;
    };
    if old.len() != w as usize * h as usize * 4 {
        return false;
    }
    let factor = w.max(h).div_ceil(cap);
    let nw = (w / factor).max(1);
    let nh = (h / factor).max(1);
    let mut out = vec![0u8; nw as usize * nh as usize * 4];
    for y in 0..nh {
        for x in 0..nw {
            let mut sum = [0u32; 4];
            let mut count = 0u32;
            for sy in y * h / nh..(y + 1) * h / nh {
                for sx in x * w / nw..(x + 1) * w / nw {
                    let i = ((sy * w + sx) * 4) as usize;
                    for k in 0..4 {
                        sum[k] += old[i + k] as u32;
                    }
                    count += 1;
                }
            }
            let i = ((y * nw + x) * 4) as usize;
            for k in 0..4 {
                out[i + k] = (sum[k] / count) as u8;
            }
        }
    }
    image.texture_descriptor.size.width = nw;
    image.texture_descriptor.size.height = nh;
    image.data = Some(out);
    true
}

pub fn budget_textures(
    profile: Res<GraphicsProfile>,
    materials: Res<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    if !profile.simple {
        return;
    }
    let ids: HashSet<_> = materials
        .iter()
        .filter_map(|(_, m)| m.base_color_texture.as_ref().map(|h| h.id()))
        .collect();
    for id in ids {
        if !images
            .get(id)
            .is_some_and(|im| im.width().max(im.height()) > 1024 && im.data.is_some())
        {
            continue;
        }
        if let Some(im) = images.get_mut(id) {
            shrink_rgba(im, 1024);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_software_and_integrated_adapters_use_compatibility() {
        assert!(choose_simple(true, DeviceType::Cpu, false, false, false));
        assert!(choose_simple(
            true,
            DeviceType::IntegratedGpu,
            false,
            false,
            false
        ));
        assert!(!choose_simple(
            true,
            DeviceType::DiscreteGpu,
            false,
            false,
            false
        ));
        assert!(!choose_simple(
            true,
            DeviceType::IntegratedGpu,
            false,
            true,
            false
        ));
        assert!(choose_simple(
            true,
            DeviceType::DiscreteGpu,
            true,
            true,
            false
        ));
        assert!(!choose_simple(false, DeviceType::Cpu, false, false, false));
    }
    #[test]
    fn texture_budget_preserves_rgba_and_averages_pixels() {
        let mut im = Image::new(
            bevy::render::render_resource::Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            vec![
                0, 0, 0, 255, 100, 100, 100, 255, 200, 200, 200, 255, 100, 100, 100, 255,
            ],
            TextureFormat::Rgba8UnormSrgb,
            bevy::render::render_asset::RenderAssetUsages::default(),
        );
        assert!(shrink_rgba(&mut im, 1));
        assert_eq!((im.width(), im.height()), (1, 1));
        assert_eq!(im.data.as_deref(), Some(&[100, 100, 100, 255][..]));
    }
}
