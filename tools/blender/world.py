"""Original Blender world kit for Lac Van. Coordinates are Bevy X/Y-up/Z.
Mesh batches are editable in Blender by collection and material. No third-party assets."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import random
import sys
from collections import defaultdict
import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).parent))
from pipeline import material

TAU = math.tau
rng = random.Random(3099)
PALETTE = {
    "granite": ((.28,.34,.36),.03,.87,0),
    "stone_light": ((.49,.48,.41),.02,.78,0),
    "stone_dark": ((.19,.24,.26),.02,.9,0),
    "paving_warm": ((.48,.36,.25),.03,.83,0),
    "paving_cool": ((.38,.42,.42),.03,.83,0),
    "grass": ((.19,.28,.105),0,.95,0),
    "grass_light": ((.31,.41,.13),0,.92,0),
    "bamboo": ((.09,.21,.09),0,.86,0),
    "lacquer": ((.40,.045,.025),.18,.45,0),
    "wood": ((.145,.052,.025),.06,.64,0),
    "wood_light": ((.32,.15,.055),.08,.58,0),
    "plaster": ((.70,.51,.31),0,.84,0),
    "tile": ((.035,.115,.145),.18,.44,0),
    "tile_blue": ((.045,.18,.21),.18,.4,0),
    "gold": ((.68,.32,.055),.72,.33,0),
    "bronze": ((.26,.11,.045),.6,.43,0),
    "paper": ((.83,.24,.048),.04,.6,.65),
    "jade": ((.026,.53,.38),.2,.28,1.1),
    "window": ((.64,.28,.065),.06,.6,.18),
    "ink": ((.018,.043,.058),.15,.72,0),
    "trunk": ((.15,.059,.045),0,.89,0),
    "rose": ((.74,.15,.27),0,.8,0),
    "pink": ((.86,.38,.46),0,.76,0),
    "pale": ((.94,.64,.63),0,.78,0),
    "mountain": ((.17,.29,.31),0,.94,0),
    "mountain_far": ((.23,.36,.40),0,.97,0),
    "ceramic": ((.047,.31,.29),.12,.33,0),
}
batches = defaultdict(lambda: [[], []])

def emit(group, mat, verts, faces):
    v,f = batches[group,mat]
    k = len(v)
    v.extend(verts)
    f.extend(tuple(k+i for i in face) for face in faces)

def box(g,m,p,size):
    x,y,z=p; a,b,c=(i*.5 for i in size)
    vs=[(x+i*a,y+j*b,z+k*c) for k in (-1,1) for j in (-1,1) for i in (-1,1)]
    emit(g,m,vs,[(0,2,3,1),(4,5,7,6),(0,1,5,4),(2,6,7,3),(0,4,6,2),(1,3,7,5)])

def tube(g,m,a,b,r0,r1=None,n=8):
    a,b=Vector(a),Vector(b)
    d=(b-a).normalized()
    ref=Vector((0,1,0)) if abs(d.y)<.9 else Vector((0,0,1))
    u=d.cross(ref).normalized(); v=d.cross(u)
    r1=r0 if r1 is None else r1
    verts=[tuple(c+rad*(u*math.cos(i*TAU/n)+v*math.sin(i*TAU/n)))
        for c,rad in ((a,r0),(b,r1)) for i in range(n)]
    faces=[(i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n)]
    faces.extend([tuple(reversed(range(n))),tuple(range(n,n*2))])
    emit(g,m,verts,faces)

def sphere(g,m,p,s,n=10,rings=6):
    x,y,z=p; a,b,c=s
    vs=[(x,y+b,z)]
    for j in range(1,rings):
        phi=math.pi*j/rings
        for i in range(n):
            t=i*TAU/n
            vs.append((x+a*math.sin(phi)*math.cos(t),y+b*math.cos(phi),z+c*math.sin(phi)*math.sin(t)))
    bottom=len(vs); vs.append((x,y-b,z))
    fs=[]
    for i in range(n):
        j=(i+1)%n
        fs.append((0,1+j,1+i))
        for k in range(rings-2):
            h=1+k*n; q=h+n
            fs.append((h+i,h+j,q+j,q+i))
        h=1+(rings-2)*n
        fs.append((h+i,h+j,bottom))
    emit(g,m,vs,fs)

def torus(g,m,center,r,minor,n=48,k=8):
    x,y,z=center
    vs=[(x+(r+minor*math.cos(j*TAU/k))*math.cos(i*TAU/n),
         y+(r+minor*math.cos(j*TAU/k))*math.sin(i*TAU/n),z+minor*math.sin(j*TAU/k))
        for i in range(n) for j in range(k)]
    fs=[(i*k+j,((i+1)%n)*k+j,((i+1)%n)*k+(j+1)%k,i*k+(j+1)%k)
        for i in range(n) for j in range(k)]
    emit(g,m,vs,fs)

def lantern(g,x,y,z):
    tube(g,"gold",(x,y+.42,z),(x,y+.16,z),.026,n=8)
    sphere(g,"paper",(x,y,z),(.20,.28,.20),12,8)
    for k in range(8):
        a=k*TAU/8
        tube(g,"bronze",(x+.135*math.cos(a),y-.17,z+.135*math.sin(a)),
             (x+.135*math.cos(a),y+.17,z+.135*math.sin(a)),.015,n=5)
    for h in (-.25,.25):
        tube(g,"gold",(x,y+h-.035,z),(x,y+h+.035,z),.14,n=12)
    tube(g,"lacquer",(x,y-.30,z),(x,y-.50,z),.025,.045,6)

def lamp(g,x,z,side):
    tube(g,"granite",(x,0,z),(x,.45,z),.20,.15,8)
    tube(g,"lacquer",(x,.35,z),(x,2.8,z),.07,n=8)
    for y in (.6,2.55,2.78):
        tube(g,"gold",(x,y-.04,z),(x,y+.04,z),.105,n=8)
    box(g,"wood",(x+side*.24,2.65,z),(.91,.14,.14))
    tube(g,"wood_light",(x,2.26,z),(x+side*.48,2.60,z),.045)
    lantern(g,x+side*.5,2.12,z)

def roof(g,x,y,z,w,d,rise):
    # Four swept roof panels, upturned eaves and individual raised tile ribs.
    for ux,uz,vx,vz,l,s in ((1,0,0,1,w,d),(-1,0,0,-1,w,d),(0,1,-1,0,d,w),(0,-1,1,0,d,w)):
        def q(t,f):
            a=t*((l*.5+.64)*(1-f)+max(l-s,0)*.5*f)
            b=(s*.5+.64)*(1-f)
            return (x+ux*a+vx*b,y+.10+.34*t**4*(1-f)+rise*f**1.65,z+uz*a+vz*b)
        n=max(14,int(l*5))
        for i in range(n):
            a=-1+2*i/n; b=-1+2*(i+1)/n
            for j in range(8):
                f=j/8; h=(j+1)/8
                verts=[q(a,f),q(b,f),q(b,h),q(a,h)]
                if (Vector(verts[1])-Vector(verts[0])).cross(Vector(verts[2])-Vector(verts[0])).y<0:
                    verts.reverse()
                emit(g,"tile_blue" if i%5==0 else "tile",verts,[(0,1,2,3)])
            for j in range(6):
                v0=Vector(q(a,j/6))+Vector((0,.035,0))
                v1=Vector(q(a,(j+1)/6))+Vector((0,.035,0))
                tube(g,"tile_blue",v0,v1,.029,n=5)
            tube(g,"gold" if i in (0,n-1) else "bronze",q(a,0),q(b,0),.058,n=6)
        for t in (-1,1):
            tip=Vector(q(t,0))
            tube(g,"gold",tip,tip+Vector((ux*t*.15+vx*.15,.30,uz*t*.15+vz*.15)),.075,.025,8)
    box(g,"bronze",(x,y+rise+.12,z),(max(w-d+.36,.35),.16,.20))

def house(g,x,y,z,w,h,sign=1):
    d=w*.69
    box(g,"granite",(x,y+.15,z),(w+.48,.3,d+.48))
    box(g,"plaster",(x,y+h*.5+.15,z),(w,h-.1,d))
    for i in range(5):
        px=x+(i-2)*w*.24
        box(g,"lacquer",(px,y+h*.5,z+d*.5+.075),(.15,h,.17))
        if i<4:
            a=px+w*.12; yy=y+h*.55; zz=z+d*.5+.14
            box(g,"wood",(a,yy,zz),(w*.18,h*.57,.11))
            box(g,"window",(a,yy,zz+.07),(w*.145,h*.46,.04))
            for j in (-1,0,1):
                box(g,"wood",(a+j*w*.044,yy,zz+.105),(.045,h*.49,.045))
                box(g,"wood",(a,yy+j*h*.14,zz+.105),(w*.15,.045,.045))
    for s in (-1,1):
        for i in (-1,0,1):
            box(g,"lacquer",(x+s*w*.5,y+h*.5,z+i*d*.32),(.17,h,.16))
        lantern(g,x+s*w*.43,y+h-.49,z+d*.5+.42)
    box(g,"lacquer",(x,y+h-.10,z),(w+.40,.25,d+.4))
    box(g,"gold",(x,y+h+.045,z),(w+.65,.095,d+.65))
    roof(g,x,y+h,z,w,d,min(1.65,w*.25))

def rail(g,a,b):
    a,b=Vector(a),Vector(b)
    for h in (.24,.67):
        tube(g,"lacquer",a+Vector((0,h,0)),b+Vector((0,h,0)),.058,n=4)
    for v in (a,b):
        x,y,z=v
        box(g,"stone_dark",(x,y+.12,z),(.28,.24,.28))
        box(g,"lacquer",(x,y+.49,z),(.17,.74,.17))
        sphere(g,"gold",(x,y+.91,z),(.14,.10,.14),8,4)

def tree(g,x,z,t):
    root=Vector((x,0,z)); fork=root+Vector((.17,1.55,0))*t
    tube(g,"trunk",root,fork,.23*t,.13*t,10)
    for i in range(7):
        a=i*TAU/7+rng.uniform(-.2,.2)
        mid=fork+Vector((math.cos(a),rng.uniform(.45,.9),math.sin(a)))*t
        end=mid+Vector((math.cos(a)*.65,.63,math.sin(a)*.65))*t
        tube(g,"trunk",fork,mid,.12*t,.07*t)
        tube(g,"trunk",mid,end,.075*t,.025*t)
        for j in range(6):
            p=end+Vector((rng.uniform(-.63,.63),rng.uniform(-.25,.55),rng.uniform(-.63,.63)))*t
            s=rng.uniform(.38,.66)*t
            sphere(g,("rose","pink","pale")[j%3],p,(s,s*.72,s),9,5)
            for _ in range(3):
                pp=p+Vector((rng.uniform(-.7,.7),rng.uniform(.1,.65),rng.uniform(-.7,.7)))*s
                sphere(g,"pale",pp,(.10*t,.075*t,.10*t),6,4)

def pot(g,x,z,s=1):
    tube(g,"ceramic",(x,.04,z),(x,.22*s,z),.15*s,.26*s,12)
    tube(g,"ceramic",(x,.22*s,z),(x,.58*s,z),.26*s,.19*s,12)
    tube(g,"gold",(x,.55*s,z),(x,.62*s,z),.215*s,n=12)
    tube(g,"stone_dark",(x,.622*s,z),(x,.628*s,z),.16*s,n=12)
    for k in range(5):
        a=k*TAU/5
        tip=(x+math.cos(a)*.22*s,1.0*s,z+math.sin(a)*.22*s)
        tube(g,"bamboo",(x,.62*s,z),tip,.014*s,.004*s,5)
        sphere(g,"pink",tip,(.115*s,.08*s,.115*s),8,5)

def world():
    # Preserve the original walkable ground, river opening and seal positions.
    for z,l in ((-15,36),(24,28)):
        box("01 Terrain","grass",(0,-.70,z),(130,1.36,l))
    for z,l,w in ((-5.5,17,22),(16,12,8)):
        box("02 Plaza","granite",(0,-.22,z),(w,.38,l))
    box("03 Jade bridge","granite",(0,-.36,6.5),(4.9,.72,7))
    for start,end,width,bridge in ((10,22,3,False),(-14,3,9,False),(3,10,2,True)):
        g="03 Jade bridge" if bridge else "02 Plaza"
        for z in range(start,end):
            for i in range(-width,width):
                x=(i+.5)*1.2
                box(g,rng.choice(("paving_warm","stone_light","paving_cool") if not bridge else ("paving_cool","stone_light")),
                    (x,-.035,z+.5),(1.18,.085,.98))
    for s in (-1,1):
        for i in range(4):
            z=3+1.75*i
            rail("03 Jade bridge",(s*2.34,0,z),(s*2.34,0,z+1.75))
        for i in range(3):
            x=2.46+2*i
            rail("03 Jade bridge",(x*s,0,10.1),((x+2)*s,0,10.1))
        for z in (3,10):
            lamp("04 Lanterns",s*2.5,z,-s)
        for z in (-9,-4,1):
            lamp("04 Lanterns",s*3.9,z,-s)
        for x,z,t in ((6.45,13,1.04),(10.6,1.1,1.12),(8.9,-8,.95),(6,-11.9,1.34),(18,0,1.34)):
            tree("05 Peach grove",x*s,z,t)
        for z in (-10,-3,1.3,12):
            house("06 Street houses",14.1*s,0,z,5.9,3.25)
            if z<1: house("06 Street houses",14.1*s,4.0,z,5.1,2.32)
        house("06 Street houses",8*s,0,-16,7.3,3.4)
        for z in (-7,-2,1,11,15):
            x=11.01*s
            box("07 Banners","lacquer",(x,3.43,z),(.055,2.24,.68))
            box("07 Banners","gold",(x,2.30,z),(.12,.09,.79))
            box("07 Banners","jade",(x-.045*s,3.4,z),(.035,.42,.22))
        for z in (11.4,17.1,-3.5,-8.5):
            pot("08 Street props",s*(4.6 if z>0 else 9.2),z,.88)
        for j in range(8):
            x=s*(2.68+j*1.33)
            sphere("09 River rocks","stone_dark",(x,-.15,2.77),(.76,.32,.35),9,5)
            sphere("09 River rocks","grass",(x,.05,2.84),(.56,.16,.31),8,4)
        for _ in range(210):
            x=s*rng.uniform(3.85,10.6); z=rng.uniform(10.35,19.0)
            for j in range(3):
                h=rng.uniform(.12,.33); dx=rng.uniform(-.16,.16); dz=rng.uniform(-.12,.12)
                emit("10 Gardens",rng.choice(("grass_light","grass","bamboo")),
                     [(x-.025,0,z),(x+.025,0,z),(x+dx,h,z+dz)],[(0,1,2),(2,1,0)])
        for _ in range(24):
            x=s*rng.uniform(4.2,10.7); z=rng.uniform(10.55,19)
            r=rng.uniform(.13,.38)
            sphere("10 Gardens","grass_light",(x,r*.32,z),(r,r*.64,r),8,4)
    for i in range(6):
        box("11 Imperial tower","granite",(0,.1+i*.2,-10.6-i*.6),(7,.2,.61))
    box("11 Imperial tower","stone_dark",(0,.52,-17.9),(14,1.25,8))
    for y,w,h in ((1.1,12,4),(6,9,3),(10,6,2.4)):
        house("11 Imperial tower",0,y,-18,w,h)
    tube("11 Imperial tower","gold",(0,13.9,-18),(0,15.8,-18),.22,.018,12)
    box("11 Imperial tower","ink",(0,3,-13.75),(3.1,3.9,.5))
    torus("11 Imperial tower","jade",(0,3,-13.45),1.32,.052)
    for s in (-1,1):
        box("07 Banners","lacquer",(s*2.28,3.46,-13.54),(.71,3.23,.09))
        box("07 Banners","gold",(s*2.28,1.87,-13.54),(.78,.105,.13))
    # The wheel center and rotating seal rings are maintained by the game.
    box("12 Mill support","stone_dark",(8.37,.30,3.11),(1.0,.6,.9))
    box("12 Mill support","wood",(8.37,.88,3.05),(.26,1.5,.22))
    for i in range(30):
        x=rng.uniform(-58,58); z=rng.uniform(-65,-35); h=rng.uniform(7,19)
        tube("13 Distant mountains","mountain_far" if i%2 else "mountain",
             (x,-2,z),(x+rng.uniform(-1.6,1.6),h,z),rng.uniform(3.9,7),rng.uniform(.3,1.5),9)
        sphere("13 Distant mountains","grass",(x,h-.3,z),(1.8,1.15,1.7),9,5)

def mill():
    g="01 Rotating waterwheel"
    for z in (-.24,.24):
        torus(g,"wood",(0,0,z),1.47,.085)
        torus(g,"bronze",(0,0,z),.61,.05)
        for i in range(12):
            a=i*TAU/12
            tube(g,"wood_light",(math.cos(a)*.14,math.sin(a)*.14,z),
                 (math.cos(a)*1.44,math.sin(a)*1.44,z),.065,n=6)
    for i in range(24):
        a=i*TAU/24; b=a+.15
        verts=[(math.cos(t)*r,math.sin(t)*r,z) for z in (-.30,.30) for r in (1.39,1.68) for t in (a,b)]
        emit(g,"wood_light",verts,[(0,2,3,1),(4,5,7,6),(0,1,5,4),(2,6,7,3),(0,4,6,2),(1,3,7,5)])
    tube(g,"bronze",(0,0,-.46),(0,0,.58),.15,n=12)
    torus(g,"jade",(0,0,.57),.18,.03,24,6)

def seed(kind, source):
    bpy.ops.object.select_all(action="SELECT"); bpy.ops.object.delete(use_global=False)
    batches.clear()
    (world if kind=="lac_van_world" else mill)()
    mats={k:material(k,*v) for k,v in PALETTE.items()}
    groups={}
    for (g,m),(verts,faces) in sorted(batches.items()):
        if g not in groups:
            c=bpy.data.collections.new(g)
            bpy.context.scene.collection.children.link(c)
            groups[g]=c
        mesh=bpy.data.meshes.new(g+" / "+m)
        mesh.from_pydata([(x,-z,y) for x,y,z in verts],[],faces)
        mesh.validate(verbose=False); mesh.update()
        mesh.materials.append(mats[m])
        obj=bpy.data.objects.new(g+" / "+m,mesh)
        groups[g].objects.link(obj)
    # Recalculate face normals for closed geometry; preserve intentional double-sided grass.
    bpy.ops.object.select_all(action="SELECT")
    if bpy.context.selected_objects:
        bpy.context.view_layer.objects.active=bpy.context.selected_objects[0]
        bpy.ops.object.mode_set(mode="EDIT"); bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.normals_make_consistent(inside=False); bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.scene.unit_settings.system="METRIC"
    source.parent.mkdir(parents=True,exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(source))

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--asset",choices=("lac_van_world","lac_van_mill"),required=True)
    p.add_argument("--seed",action="store_true")
    a=p.parse_args(sys.argv[sys.argv.index("--")+1:])
    src=ROOT/"art/source"/(a.asset+".blend")
    dst=ROOT/"src/generated"/(a.asset+".glb")
    if a.seed:
        if src.exists(): raise RuntimeError("Refusing to replace editable source "+str(src))
        seed(a.asset,src)
    else: bpy.ops.wm.open_mainfile(filepath=str(src),load_ui=False)
    dst.parent.mkdir(parents=True,exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=str(dst),export_format="GLB",export_yup=True,
        export_apply=True,export_cameras=False,export_lights=False)
    sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    dst.with_suffix(".json").write_text(json.dumps({
        "asset":a.asset,"license":"original project artwork","blender":bpy.app.version_string,
        "source_sha256":sha(src),"glb_sha256":sha(dst),"glb_bytes":dst.stat().st_size
    },indent=2)+"\n",encoding="utf-8")
    print("WORLD_EXPORT_OK",a.asset,dst.stat().st_size)

if __name__=="__main__": main()
