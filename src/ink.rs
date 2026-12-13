use bevy::{
    asset::{load_internal_asset, weak_handle},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::{
        mesh::MeshVertexBufferLayoutRef,
        render_resource::{
            AsBindGroup, RenderPipelineDescriptor, ShaderRef, SpecializedMeshPipelineError,
        },
    },
};

const INK: Handle<Shader> = weak_handle!("91cf0b26-dbd8-42ca-89bb-55edf7a39e18");

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Landscape {
    #[uniform(0)]
    pub sun: Vec4,
}
impl Material for Landscape {
    fn fragment_shader() -> ShaderRef {
        INK.into()
    }
    fn specialize(
        _: &MaterialPipeline<Self>,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}
pub fn install(app: &mut App) {
    load_internal_asset!(app, INK, "ink.wgsl", Shader::from_wgsl);
    app.add_plugins(MaterialPlugin::<Landscape>::default());
}
