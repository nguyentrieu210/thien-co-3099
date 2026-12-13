# Blender asset pipeline — Thiên Cơ 3099

Original editable jade lantern, generated in Blender by Python, exported as GLB and embedded in the Bevy executable. The game does not need Blender installed to play.

## Windows / local

Install Blender from https://www.blender.org/download/ (tested version is recorded in the asset manifest). Open `art/source/thien_co_lantern.blend` in Blender and edit/save the model. Re-export from the repo root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/blender/build.ps1
```

Use `-Blender "C:\path\to\blender.exe"` or `BLENDER_EXE` if needed. To recreate a missing seed source only, use `-Seed`; it deliberately refuses to overwrite an existing .blend.

On Linux, use `blender --background --factory-startup --disable-autoexec --python-exit-code 1 --python tools/blender/pipeline.py` then `node tools/blender/verify.mjs`.

The generated GLB and manifest are checked in so normal builds do not need Blender. The manifest binds the source and export SHA-256 hashes; CI rejects stale or malformed exports. Keep GLBs self-contained, with PBR material, local textures and Y-up conversion; budget 2 MiB per sample prop. Future props, character rigs and animations should get separate manifests, explicit provenance/licensing and performance budgets.

## Game integration

The lantern is near the bridge approach at world (2.85, 0.02, 14.2). Existing player, NPC, quest and procedural terrain remain unchanged. Bevy loads Scene0 from the embedded GLB. The existing capture smoke test additionally waits for the GLB and dependencies. No external downloads at game runtime.

This is a first integration asset, not a replacement of the current character meshes or a complete art pipeline for every asset category.
