"""Add original, deterministic UV textures to existing editable Blender assets.
No downloaded material or image source is required. Run explicitly, then export."""
import argparse
from pathlib import Path
import sys
import bpy
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
SPECS = {
    "lac_van_world": {
        "granite": ("stone", 4096, .75),
        "paving_warm": ("stone", 2048, .70),
        "tile": ("tile", 2048, .48),
        "wood": ("wood", 2048, .65),
    },
    "thien_co_hero": {"teal": ("cloth", 2048, .31), "leather": ("leather", 2048, .28)},
    "van_nhi": {"coral": ("cloth", 2048, .31), "leather": ("leather", 2048, .28)},
}

def pattern(kind, size):
    x = np.arange(size, dtype=np.float32)[None, :] / size
    y = np.arange(size, dtype=np.float32)[:, None] / size
    tau = np.float32(2*np.pi)
    # Periodic detail at several scales; quantization limits large PNG size.
    broad = np.sin(tau*(3*x + 5*y)) * np.cos(tau*(7*x-2*y))
    fine = np.sin(tau*(59*x + 71*y)) * np.sin(tau*(83*x-47*y))
    if kind == "stone":
        veins = np.exp(-np.abs(np.sin(tau*(4*x+3*y+.14*broad))) * 14)
        f = .92 + .11*broad + .07*fine + .14*veins
    elif kind == "tile":
        ribs = .5+.5*np.cos(tau*(16*x+.08*broad))
        f = .87+.18*ribs+.07*broad+.04*fine
    elif kind == "wood":
        grain = np.sin(tau*(26*x + .2*np.sin(tau*(2*y+3*x)) + .1*broad))
        f = .93+.13*grain+.09*broad+.025*fine
    elif kind == "cloth":
        weave = np.cos(tau*256*x)*np.cos(tau*256*y)
        f = .91+.07*weave+.065*broad+.035*fine
    else:
        pores = np.sin(tau*(89*x+43*y))*np.cos(tau*(37*x-97*y))
        f = .94+.07*pores+.08*broad
    return np.clip(np.round(f*48)/48,.65,1.25)

def add_texture(mat, kind, size):
    mat.use_nodes = True
    nodes = mat.node_tree.nodes
    bsdf = next(n for n in nodes if n.type=="BSDF_PRINCIPLED")
    key = "TC_"+mat.name+"_"+kind+"_"+str(size)
    # Idempotent when artists run it a second time.
    existing = nodes.get("TC_ProceduralTexture")
    if existing and existing.image and existing.image.size[0] == size:
        return
    if "TC_base_color" not in mat:
        mat["TC_base_color"] = list(bsdf.inputs["Base Color"].default_value)
    color=np.asarray(mat["TC_base_color"][:3], dtype=np.float32)
    f=pattern(kind,size)
    linear=np.clip(f[:,:,None]*color[None,None,:],0,1)
    srgb=np.where(linear<=.0031308,12.92*linear,1.055*np.power(linear,1/2.4)-.055)
    pixels=np.ones((size,size,4),dtype=np.float32)
    pixels[:,:,:3]=np.round(srgb*255)/255
    image=bpy.data.images.new(key,width=size,height=size,alpha=False,float_buffer=False)
    image.colorspace_settings.name="sRGB"
    image.pixels.foreach_set(pixels.ravel())
    image.update()
    image.file_format="PNG"
    image.pack()
    node=existing or nodes.new("ShaderNodeTexImage")
    node.name="TC_ProceduralTexture";node.label="Original procedural "+kind+" "+str(size)
    node.image=image;node.extension="REPEAT"
    node.location=(-320,260)
    mat.node_tree.links.new(node.outputs["Color"],bsdf.inputs["Base Color"])
    print("TEXTURE_OK",mat.name,size,size,kind)

def add_uvs(obj, spec):
    mesh=obj.data
    uv=mesh.uv_layers.get("TC_SurfaceUV") or mesh.uv_layers.new(name="TC_SurfaceUV")
    mesh.uv_layers.active=uv
    uv.active_render=True
    # Planar mapping by dominant normal, with world-scale repeats.
    for face in mesh.polygons:
        mat=mesh.materials[face.material_index] if len(mesh.materials)>face.material_index else None
        scale=spec[mat.name][2] if mat and mat.name in spec else 1.
        n=face.normal
        axis=max(range(3),key=lambda i:abs(n[i]))
        axes=((1,2),(0,2),(0,1))[axis]
        for li in face.loop_indices:
            p=mesh.vertices[mesh.loops[li].vertex_index].co
            uv.data[li].uv=(p[axes[0]]/scale,p[axes[1]]/scale)

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--asset",choices=tuple(SPECS),required=True)
    a=p.parse_args(sys.argv[sys.argv.index("--")+1:])
    src=ROOT/"art/source"/(a.asset+".blend")
    bpy.ops.wm.open_mainfile(filepath=str(src),load_ui=False)
    spec=SPECS[a.asset]
    for name,(kind,size,_) in spec.items():
        mat=bpy.data.materials.get(name)
        if mat is None:raise RuntimeError("missing material "+name)
        add_texture(mat,kind,size)
    for obj in bpy.data.objects:
        if obj.type=="MESH":
            add_uvs(obj,spec)
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(src))
    print("TEXTURE_SOURCE_SAVED",a.asset)
if __name__=="__main__":main()
