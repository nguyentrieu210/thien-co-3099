from pathlib import Path
from PIL import Image

def actor(frame):
    with Image.open(frame) as f:
        im = f.convert("RGB")
    assert im.size == (1280,720)
    colors = im.crop((200, 190, 1080, 540)).getcolors(1000000)
    assert len(colors) > 50 and max(n for n,_ in colors) < 240000
    # The camera follows the player. Check both the teal tunic and dark hair,
    # away from the quest UI, water, roof and guide.
    box = im.crop((606,320,674,492))
    tunic=sum(1 for r,g,b in box.getdata() if b>g and g>r*1.8 and b>65 and b<170)
    hair=sum(1 for r,g,b in box.crop((12,0,56,60)).getdata() if max(r,g,b)<85)
    print(frame, len(colors), "colors",tunic,"tunic",hair,"hair")
    assert tunic>600 and hair>450, "player missing from "+str(frame)
    return tunic

values = [actor(Path('check-%s.png' % i)) for i in range(23,30)]+[actor('town.png')]
assert min(values)>max(values)*0.76,"Unstable character visibility"
assert Path("bridge.png").stat().st_size>60000
