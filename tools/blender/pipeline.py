"""Build the original Thiên Cơ lantern and export the editable Blender source."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import sys
import bpy

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "art/source/thien_co_lantern.blend"
GLB = ROOT / "src/generated/thien_co_lantern.glb"
MANIFEST = ROOT / "src/generated/thien_co_lantern.json"

def material(name, color, metallic=0., roughness=.5, emission=0.):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*color, 1.)
    bsdf = m.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (*color, 1.)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if emission:
        bsdf.inputs["Emission Color"].default_value = (*color, 1.)
        bsdf.inputs["Emission Strength"].default_value = emission
    return m

def finish(name, mat, bevel=0.):
    obj = bpy.context.object
    obj.name = name
    obj.data.materials.append(mat)
    if bevel:
        mod = obj.modifiers.new("Soft metal edges", "BEVEL")
        mod.width = bevel
        mod.segments = 2
        mod = obj.modifiers.new("Weighted normals", "WEIGHTED_NORMAL")
    return obj

def cone(name, z, r1, r2, height, mat, vertices=8, bevel=.012):
    bpy.ops.mesh.primitive_cone_add(vertices=vertices, radius1=r1, radius2=r2,
        depth=height, location=(0, 0, z))
    return finish(name, mat, bevel)

def cube(name, loc, scale, mat, angle=0):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc)
    obj = bpy.context.object
    obj.dimensions = scale
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    obj.rotation_euler.z = angle
    return finish(name, mat, .009)

def seed():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    bronze = material("Antique bronze", (.24, .10, .035), .75, .35)
    gold = material("Gilded brass", (.73, .35, .07), .65, .31)
    jade = material("Luminous jade", (.025, .66, .38), .15, .26, 1.)
    black = material("Lacquered indigo", (.018, .048, .079), .28, .44)
    stone = material("Carved blue stone", (.13, .20, .23), .05, .8)
    cone("Octagonal stone base", .10, .35, .31, .20, stone)
    cone("Base brass collar", .22, .29, .22, .10, gold)
    cone("Lacquered pillar", .48, .13, .105, .46, black)
    cone("Pillar ring", .70, .16, .16, .065, bronze)
    cone("Lower lantern bowl", .79, .18, .27, .15, bronze)
    cone("Jade lantern body", 1.045, .19, .19, .42, jade, 8, .018)
    for i in range(8):
        a = i * math.tau / 8
        cube("Bronze cage strut %02d" % i, (.21*math.cos(a), .21*math.sin(a), 1.045),
             (.036, .045, .48), bronze, a)
        cube("Golden lattice %02d" % i, (.227*math.cos(a), .227*math.sin(a), 1.045),
             (.035, .14, .032), gold, a)
    cone("Upper collar", 1.30, .26, .26, .075, gold)
    cone("Pagoda eaves", 1.39, .37, .19, .11, bronze)
    cone("Pagoda roof", 1.51, .28, .07, .19, black)
    cone("Roof crest", 1.65, .07, .025, .09, gold)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=8, radius=.055,
        location=(0, 0, 1.73))
    finish("Jade finial", jade)
    bpy.context.scene.unit_settings.system = "METRIC"
    bpy.context.scene.unit_settings.scale_length = 1.
    SOURCE.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(SOURCE))

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--seed", action="store_true", help="Create source only if it does not exist.")
    args = parser.parse_args(sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else [])
    if args.seed:
        if SOURCE.exists():
            raise RuntimeError(f"Source already exists; refusing to replace artist work: {SOURCE}")
        seed()
    else:
        if not SOURCE.is_file():
            raise FileNotFoundError(f"{SOURCE} (use --seed once)")
        bpy.ops.wm.open_mainfile(filepath=str(SOURCE), load_ui=False)
    GLB.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(GLB), export_format="GLB", export_yup=True,
        export_apply=True, export_cameras=False, export_lights=False)
    MANIFEST.write_text(json.dumps({
        "asset": "thien_co_lantern",
        "license": "original project artwork",
        "blender": bpy.app.version_string,
        "source_sha256": digest(SOURCE),
        "glb_sha256": digest(GLB),
        "glb_bytes": GLB.stat().st_size,
    }, indent=2) + "\n", encoding="utf-8")
    print(f"BLENDER_EXPORT_OK {GLB} ({GLB.stat().st_size} bytes)")

if __name__ == "__main__":
    main()
