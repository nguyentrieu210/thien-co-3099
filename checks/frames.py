"""Runtime screenshot checks independent of the character palette and lighting."""
from pathlib import Path
from PIL import Image, ImageChops

def read(path):
    with Image.open(path) as f:
        im = f.convert("RGB")
    assert im.size == (1280, 720), path
    return im

def diff(a, b, region, threshold=35):
    d = ImageChops.difference(a.crop(region), b.crop(region))
    return sum(max(p)>threshold for p in d.getdata())

town = read("town.png")
for path in [f"check-{i}.png" for i in range(23,30)]+["town.png","bridge.png","skill.png"]:
    im=read(path)
    colors=im.crop((200,190,1080,540)).getcolors(1000000)
    assert len(colors)>50 and max(n for n,_ in colors)<240000, "empty scene: "+path

# Compare the same camera with the imported mesh hierarchies explicitly hidden.
# This rejects a sky/water-only scene even when a procedural actor is visible.
actors_off=read("actors-off.png")
world_off=read("world-off.png")
hero=diff(town, actors_off, (580,285,700,535))
guide=diff(town, actors_off, (280,250,570,535))
world=diff(town, world_off, (100,160,1180,625))
print("Imported mesh coverage: hero",hero,"guide",guide,"world",world)
assert hero>900, "Blender hero did not render"
assert guide>700, "Blender NPC did not render"
assert world>35000, "Blender environment did not render"
assert Path("bridge.png").stat().st_size>60000
assert Path("skill.png").stat().st_size>60000
