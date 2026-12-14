# Blender world pipeline — Thiên Cơ 3099 / Lạc Vân 0.5.1

Five editable original Blender files in `art/source/`:
- `lac_van_world.blend`: terrain, plaza/paving, jade bridge, lanterns, peach grove, street houses, banners, props, river rocks, gardens, imperial tower, mill support and distant mountains. Collections and material batches are named for editing.
- `lac_van_mill.blend`: rotating waterwheel; game controls its transform.
- `thien_co_lantern.blend`: separate jade lantern.
- `thien_co_hero.blend`: player, weighted 24-joint skeleton, layered robe, accessories, Idle / Run / Qinggong.
- `van_nhi.blend`: quest NPC, weighted 24-joint skeleton, layered robe, accessories, Idle / Greet.

Edit and save any .blend, then from the repository root run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/blender/build.ps1
```

Use `-Blender "C:\path\to\blender.exe"` or `BLENDER_EXE` if necessary. Exported GLB is embedded in the game EXE. Players do not need Blender. Local Rust toolchain: use `cargo +stable check --locked`, not the older machine default.

Linux:
```sh
blender --background --factory-startup --disable-autoexec --python-exit-code 1 --python tools/blender/pipeline.py
for asset in lac_van_world lac_van_mill; do
  blender --background --factory-startup --disable-autoexec --python-exit-code 1 --python tools/blender/world.py -- --asset "$asset"
done
for asset in thien_co_hero van_nhi; do
  blender --background --factory-startup --disable-autoexec --python-exit-code 1 --python tools/blender/characters.py -- --asset "$asset"
done
node tools/blender/verify.mjs
```

Source-generation scripts only create missing originals with --seed and refuse to overwrite existing artist work. Re-export without --seed after editing. Each GLB has a source and output SHA-256 manifest. CI checks binary structure, geometry, PBR/emissive materials, named world groups and budgets (64 MiB / 550k triangles for the environment, 2 MiB / 20k triangles per prop, 12 MiB / 50k triangles per character). Character validation additionally verifies skin weights, joint names, animation channels, clip order and duration. Normal game builds use checked-in GLBs; CI does not require Blender.

## Scope and compatibility

The static town now uses Blender GLB instead of the old Rust town geometry; the runtime retains sky, shader-driven water and lightweight ripple/particle effects. Both characters now use original weighted Blender skins and NLA animation clips, embedded in the EXE. The Bevy animation graph blends in-place clips while Journey remains authoritative for position, heading, flight and quest state. The NPC greets an approaching player in relevant dialogue phases. Quest logic, controls, seal rings and existing collision limitations are unchanged. These are stylized procedural models, not hand-sculpted or motion-captured assets; no baked textures or path tracing in this version. Original world coordinates preserve the bridge crossing and quest markers. Material batches reduce draw calls compared with one mesh per object. Ambient and directional PBR lighting is enabled; shadow maps remain off for compatibility with the existing DX12/Vulkan capture paths.

GitHub Actions waits until all five embedded scenes instantiate and both animation players are initialized before capturing frames. The existing moving-player and audio checks remain active. Passing these checks is not a real-GPU performance benchmark or visual art approval.

Windows compatibility mode is selected for non-discrete adapters unless `--high` is explicitly requested. It caps loaded base-color textures at 1024 pixels per dimension, reduces particles, and disables the high-mode post-processing/shadows. Original GLBs and high-mode assets are unchanged. CI validates DX12 compatibility and both Vulkan profiles; high-mode DX12 requires a separate hardware validation.
