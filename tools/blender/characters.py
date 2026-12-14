"""Editable original stylized characters: weighted skin, rig and baked clips.
All modeling and animation data are generated in Blender; no downloaded character assets.
The modeling coordinates match Bevy (X right, Y up, -Z forward)."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import sys
import bpy
from mathutils import Vector, Quaternion
sys.path.insert(0,str(Path(__file__).parent))
import world as geom
from pipeline import material

ROOT=Path(__file__).resolve().parents[2]
TAU=math.tau
def bvec(p): return Vector((p[0],-p[2],p[1]))
BONES={}
weighted=[]
def bone(name,head,tail,parent=None):
    BONES[name]=(head,tail,parent)
def skeleton():
    bone("root",(0,0,0),(0,.18,0))
    bone("pelvis",(0,.86,0),(0,1.04,0),"root")
    bone("spine",(0,1.04,0),(0,1.22,0),"pelvis")
    bone("chest",(0,1.22,0),(0,1.43,0),"spine")
    bone("neck",(0,1.43,0),(0,1.53,0),"chest")
    bone("head",(0,1.53,0),(0,1.90,0),"neck")
    for s,side in ((-1,"L"),(1,"R")):
        shoulder=(s*.235,1.38,0); elbow=(s*.327,1.07,-.015); wrist=(s*.364,.80,-.04)
        bone("upper_arm."+side,shoulder,elbow,"chest")
        bone("forearm."+side,elbow,wrist,"upper_arm."+side)
        bone("hand."+side,wrist,(s*.375,.67,-.05),"forearm."+side)
        hip=(s*.12,.88,0); knee=(s*.12,.49,0); ankle=(s*.12,.115,.015)
        bone("thigh."+side,hip,knee,"pelvis")
        bone("shin."+side,knee,ankle,"thigh."+side)
        bone("foot."+side,ankle,(s*.12,.075,-.18),"shin."+side)
        bone("coat."+side,(s*.13,.94,0),(s*.19,.35,0),"pelvis")
    bone("coat.back",(0,.94,.16),(0,.30,.23),"pelvis")
    bone("hair.01",(0,1.83,.13),(0,1.54,.29),"head")
    bone("hair.02",(0,1.54,.29),(0,1.18,.34),"hair.01")
    bone("ribbon",(0,1.39,.17),(.05,.99,.40),"chest")
def sphere(b,m,p,s,n=20,rings=12): geom.sphere(b,m,p,s,n,rings)
def tube(b,m,a,c,r0,r1=None,n=12): geom.tube(b,m,a,c,r0,r1,n)
def box(b,m,p,size): geom.box(b,m,p,size)
def torus(b,m,p,r,minor,n=24,k=8): geom.torus(b,m,p,r,minor,n,k)
def loft(m,rings,n=24):
    """Rings (center, x-radius, z-radius, weights) along height, with tailored draping."""
    verts=[]; weights=[]; faces=[]
    for center,rx,rz,w in rings:
        for i in range(n):
            a=i*TAU/n
            x,y,z=center
            # Shallow cloth folds rather than a perfectly cylindrical surface.
            d=1+.025*math.cos(a*8)
            verts.append((x+rx*math.cos(a)*d,y,z+rz*math.sin(a)*d))
            weights.append(w)
    for j in range(len(rings)-1):
        for i in range(n):
            a=j*n+i; c=j*n+(i+1)%n
            faces.append((a,c,c+n,a+n))
    faces += [tuple(reversed(range(n))),tuple(range((len(rings)-1)*n,len(rings)*n))]
    weighted.append((m,verts,faces,weights))
def w(b):return {b:1.}
def blend(a,b,t):return {a:1-t,b:t}
def line(b,m,pts,r=.011,n=8):
    for a,c in zip(pts,pts[1:]):tube(b,m,a,c,r,n=n)

def character(guide):
    base="coral" if guide else "teal"
    dark="wine" if guide else "indigo"
    trim="gold"
    # Boots and trousers: continuous rings with weighted knees and ankles.
    for s,side in ((-1,"L"),(1,"R")):
        x=s*.12; thigh="thigh."+side; shin="shin."+side; foot="foot."+side
        loft("trouser",[
            ((x,.38,0),.076,.073,w(shin)),((x,.49,0),.095,.092,blend(thigh,shin,.5)),
            ((x,.57,0),.098,.098,w(thigh)),((x,.78,0),.111,.114,w(thigh)),((x,.88,0),.107,.105,blend(thigh,"pelvis",.3))])
        loft("leather",[
            ((x,.105,.015),.078,.077,blend(shin,foot,.5)),((x,.20,.005),.082,.08,w(shin)),
            ((x,.37,0),.091,.086,w(shin)),((x,.41,0),.095,.09,w(shin))])
        tube(shin,trim,(x,.385,0),(x,.416,0),.094,.095)
        sphere(foot,"leather",(x,.079,-.052),(.099,.079,.183),20,10)
        sphere(foot,"sole",(x,.027,-.055),(.102,.025,.187),20,8)
        line(foot,trim,[(x-.06,.08,-.17),(x,.10,-.205),(x+.06,.08,-.17)],.008)
    # Layered torso and long split robe.
    loft(base,[
        ((0,.78,0),.183,.133,w("pelvis")),((0,.91,0),.185,.13,w("pelvis")),
        ((0,1.05,0),.163,.122,blend("pelvis","spine",.5)),
        ((0,1.19,0),.202,.145,blend("spine","chest",.3)),
        ((0,1.36,0),.239,.141,w("chest")),((0,1.43,0),.14,.105,w("chest"))])
    for s,side in ((-1,"L"),(1,"R")):
        b="coat."+side
        # An overlapping front panel plus longer side panels, weighted at the belt.
        verts=[]; weights=[]; faces=[]
        for j in range(10):
            t=j/9; yy=.94-(.62 if not guide else .80)*t
            for i in range(13):
                u=i/12; a=(-math.pi*.46+u*math.pi*.94) if s>0 else (math.pi*.54+u*math.pi*.94)
                rx=.185+(.12 if guide else .14)*t
                rz=.145+.075*t
                d=1+.055*math.cos(u*TAU*3)
                verts.append((rx*math.cos(a)*d,yy+.045*t*math.cos(u*TAU),rz*math.sin(a)*d))
                weights.append(blend("pelvis",b,min(1,t*2.2)))
        for j in range(9):
            for i in range(12):
                a=j*13+i; faces.append((a,a+1,a+14,a+13));faces.append((a+13,a+14,a+1,a))
        weighted.append((base,verts,faces,weights))
        # Hem and embroidered border, independently following the garment bone.
        y=.94-(.62 if not guide else .80)
        pts=[((.185+(.12 if guide else .14))*math.cos(a),y+.045*math.cos(i/12*TAU),.22*math.sin(a))
             for i in range(13) for a in [(-math.pi*.46+i/12*math.pi*.94) if s>0 else (math.pi*.54+i/12*math.pi*.94)]]
        line(b,trim,pts,.009)
        for j in range(3):
            yy=y+.13+j*.105;xx=s*(.23-.012*j)
            sphere(b,"jade",(xx,yy,.15),(.022,.035,.013),10,6)
    # Back flap, belt, crossed collars and shoulder accents.
    loft(dark,[((0,.38,.13),.22,.13,w("coat.back")),((0,.66,.10),.19,.10,w("coat.back")),((0,.94,.02),.185,.143,w("pelvis"))])
    loft("leather",[((0,.91,0),.195,.143,w("pelvis")),((0,1.005,0),.192,.14,w("pelvis"))])
    for yy in (.914,1.002):
        loft(trim,[((0,yy-.009,0),.197,.146,w("pelvis")),((0,yy+.009,0),.197,.146,w("pelvis"))])
    sphere("pelvis",trim,(0,.958,-.149),(.066,.057,.022),18,10)
    sphere("pelvis","jade",(0,.958,-.171),(.037,.038,.013),16,8)
    sphere("pelvis",trim,(0,.958,.148),(.059,.050,.018),18,10)
    sphere("pelvis","jade",(0,.958,.164),(.032,.033,.010),16,8)
    for s in (-1,1):
        line("chest","ivory",[(s*.112,1.425,-.096),(s*.105,1.33,-.139),(0,1.17,-.156)],.024)
        line("chest",trim,[(s*.134,1.43,-.097),(s*.125,1.335,-.148),(0,1.145,-.157)],.010)
        line("chest",trim,[(s*.11,1.38,.135),(s*.13,1.30,.145),(s*.075,1.22,.15)],.009)
        for k in range(3):
            yy=1.20+k*.052
            sphere("chest","jade",(s*.055,yy,.151),(.017,.026,.011),10,6)
    torus("chest",trim,(0,1.29,.153),.067,.008)
    sphere("chest","jade",(0,1.29,.157),(.032,.042,.012),16,8)
    # Arms, full sleeves, bracers and hands. The elbow ring has mixed weights.
    for s,side in ((-1,"L"),(1,"R")):
        upper="upper_arm."+side; lower="forearm."+side; hand="hand."+side
        sphere(upper,base,(s*.237,1.365,0),(.114,.115,.105),20,12)
        loft(base,[
            ((s*.337,1.015,-.022),.114,.107,w(lower)),
            ((s*.327,1.07,-.015),.122,.114,blend(upper,lower,.5)),
            ((s*.294,1.18,0),.102,.098,w(upper)),
            ((s*.235,1.38,0),.102,.094,w(upper))])
        loft("ivory",[
            ((s*.365,.805,-.04),.076,.071,w(lower)),
            ((s*.35,.92,-.028),.093,.084,w(lower)),
            ((s*.337,1.035,-.022),.111,.105,w(lower))])
        loft("leather",[
            ((s*.365,.803,-.04),.081,.075,w(lower)),
            ((s*.35,.94,-.028),.09,.083,w(lower))])
        for yy,xx in ((.811,.365),(.935,.35)):
            tube(lower,trim,(s*xx,yy-.009,-.035),(s*xx,yy+.009,-.035),.083,.084)
        sphere(hand,"skin",(s*.375,.745,-.05),(.059,.085,.051),18,10)
        sphere(hand,"skin",(s*.338,.757,-.087),(.026,.047,.029),14,8)
    # Sculpted head: tapered jaw, cheeks, brows, lips, ears and hair silhouette.
    tube("neck","skin",(0,1.38,0),(0,1.55,0),.079,.082,20)
    loft("skin",[
        ((0,1.49,-.015),.062,.076,w("head")),((0,1.525,-.01),.108,.104,w("head")),
        ((0,1.60,0),.152,.139,w("head")),((0,1.70,0),.163,.148,w("head")),
        ((0,1.79,.01),.147,.14,w("head")),((0,1.86,.015),.087,.089,w("head")),
        ((0,1.885,.02),.024,.03,w("head"))],32)
    for s in (-1,1):
        sphere("head","skin",(s*.157,1.635,.01),(.034,.063,.03),16,10)
        sphere("head","skin_shade",(s*.165,1.635,-.004),(.015,.035,.01),12,8)
        sphere("head","eye_white",(s*.065,1.674,-.136),(.045,.017,.017),20,10)
        sphere("head","iris",(s*.065,1.674,-.151),(.016,.016,.008),14,10)
        sphere("head","hair",(s*.065,1.674,-.157),(.008,.011,.005),12,8)
        sphere("head","eye_white",(s*.070,1.680,-.160),(.004,.004,.003),8,6)
        line("head","hair",[(s*.025,1.708,-.143),(s*.064,1.717,-.146),(s*.108,1.711,-.133)],.007)
        line("head","hair",[(s*.026,1.683,-.148),(s*.066,1.693,-.151),(s*.109,1.678,-.135)],.006)
        if guide:
            tube("head",trim,(s*.169,1.59,0),(s*.176,1.52,-.003),.008,n=8)
            sphere("head","jade",(s*.176,1.515,-.003),(.019,.025,.017),14,8)
    sphere("head","skin",(0,1.641,-.142),(.026,.041,.037),18,10)
    sphere("head","lip",(0,1.567,-.124),(.039,.011,.012),16,8)
    # Hair cap: the front hairline is high, the sides and back are long.
    verts=[];faces=[];weights=[]
    n=48; rings=13
    for j in range(rings):
        t=j/(rings-1)
        for i in range(n):
            a=i*TAU/n
            front=max(0,-math.sin(a))
            low=1.545+.207*front**4
            y=1.902-(1.902-low)*t
            rad=math.sin(t*math.pi*.5)
            verts.append((.18*rad*math.cos(a),y,.035+.168*rad*math.sin(a)))
            weights.append(w("head"))
    for j in range(rings-1):
        for i in range(n):
            a=j*n+i; c=j*n+(i+1)%n;faces.append((a,c,c+n,a+n))
    weighted.append(("hair",verts,faces,weights))
    for s in (-1,1):
        pts=[(s*.112,1.859,-.035),(s*.152,1.775,-.095),(s*.165,1.66,-.062),(s*.139,1.49,-.048)]
        for j in range(len(pts)-1):
            tube("head","hair",pts[j],pts[j+1],.045*(1-j*.20),.029*(1-j*.24),12)
        line("head","hair_glint",[(s*.095,1.867,-.063),(s*.142,1.78,-.115),(s*.155,1.67,-.09)],.005)
    if guide:
        for s in (-1,1):
            sphere("head","hair",(s*.133,1.86,.025),(.091,.094,.088),20,12)
            sphere("head","coral",(s*.193,1.863,-.025),(.047,.046,.027),16,10)
            sphere("head",trim,(s*.193,1.863,-.050),(.019,.019,.011),12,8)
    else:
        sphere("head","hair",(0,1.92,.112),(.105,.105,.098),20,12)
        tube("head",trim,(-.114,1.924,.105),(.114,1.924,.105),.015,n=10)
        sphere("head","jade",(-.12,1.924,.105),(.025,.025,.025),14,8)
    loft("hair",[
        ((0,1.20,.34),.037,.047,w("hair.02")),
        ((0,1.37,.325),.074,.068,w("hair.02")),
        ((0,1.54,.29),.087,.08,blend("hair.01","hair.02",.5)),
        ((0,1.75,.18),.103,.09,w("hair.01")),
        ((0,1.83,.13),.076,.071,blend("head","hair.01",.6))])
    tube("hair.01",trim,(0,1.774,.168),(0,1.746,.185),.096,.096)
    # Flowing silk ribbon, held to the collar.
    verts=[];faces=[];weights=[]
    for i in range(11):
        t=i/10
        for s in (-1,1):
            verts.append((.07*t+s*(.064-.022*t),1.39-.43*t,.16+.27*t+.032*math.sin(t*6)))
            weights.append(blend("chest","ribbon",min(1,t*3)))
    for i in range(10):
        j=i*2;faces.extend([(j,j+1,j+3,j+2),(j+2,j+3,j+1,j)])
    weighted.append(("coral" if not guide else "ivory",verts,faces,weights))

PALETTE={
"teal":((.018,.132,.20),.06,.65,0),
"indigo":((.014,.052,.086),.08,.69,0),
"coral":((.57,.075,.044),.04,.67,0),
"wine":((.27,.025,.035),.06,.75,0),
"ivory":((.77,.65,.45),.02,.72,0),
"gold":((.65,.31,.052),.62,.34,0),
"jade":((.018,.40,.29),.18,.34,.55),
"leather":((.10,.047,.032),.08,.78,0),
"sole":((.026,.021,.023),.02,.9,0),
"trouser":((.035,.05,.062),.02,.78,0),
"skin":((.68,.39,.25),0,.72,0),
"skin_shade":((.45,.21,.14),0,.75,0),
"lip":((.35,.068,.066),0,.65,0),
"hair":((.018,.012,.024),.02,.68,0),
"hair_glint":((.044,.029,.045),.05,.58,0),
"eye_white":((.88,.84,.72),0,.5,0),
"iris":((.067,.034,.018),0,.38,0),
}
def model(guide):
    bpy.ops.object.select_all(action="SELECT");bpy.ops.object.delete(use_global=False)
    geom.batches.clear(); weighted.clear(); BONES.clear()
    skeleton();character(guide)
    arm=bpy.data.armatures.new("Thiên Cơ skeleton")
    rig=bpy.data.objects.new("VanNhi_Rig" if guide else "Hero_Rig",arm)
    bpy.context.collection.objects.link(rig);bpy.context.view_layer.objects.active=rig;rig.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    for name,(a,b,parent) in BONES.items():
        eb=arm.edit_bones.new(name);eb.head=bvec(a);eb.tail=bvec(b)
        if parent:eb.parent=arm.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    rig.show_in_front=True
    verts=[];faces=[];weights=[];mids=[]
    mats={k:material(k,*v) for k,v in PALETTE.items()};mat_names=list(mats)
    for (b,m),(v,f) in geom.batches.items():
        weighted.append((m,v,f,[w(b)]*len(v)))
    for m,v,f,ws in weighted:
        off=len(verts);verts.extend(tuple(bvec(x)) for x in v);weights.extend(ws)
        faces.extend(tuple(off+i for i in face) for face in f)
        mids.extend([mat_names.index(m)]*len(f))
    mesh=bpy.data.meshes.new("Weighted robe and body")
    mesh.from_pydata(verts,[],faces);mesh.validate(verbose=False);mesh.update()
    for m in mats.values():mesh.materials.append(m)
    for poly,mid in zip(mesh.polygons,mids):
        poly.material_index=mid;poly.use_smooth=True
    obj=bpy.data.objects.new("VanNhi_Skin" if guide else "Hero_Skin",mesh)
    bpy.context.collection.objects.link(obj);obj.parent=rig
    groups={name:obj.vertex_groups.new(name=name) for name in BONES}
    for i,ws in enumerate(weights):
        for b,val in ws.items():
            if val>1e-6:groups[b].add([i],val,"REPLACE")
    mod=obj.modifiers.new("Weighted skeleton","ARMATURE");mod.object=rig
    bpy.ops.object.select_all(action="DESELECT");obj.select_set(True);bpy.context.view_layer.objects.active=obj
    bpy.ops.object.mode_set(mode="EDIT");bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.normals_make_consistent(inside=False);bpy.ops.object.mode_set(mode="OBJECT")
    bpy.ops.object.select_all(action="DESELECT");rig.select_set(True);bpy.context.view_layer.objects.active=rig
    return rig

def rotate(pb, pitch=0, yaw=0, roll=0):
    # Pose rotations about rest-space world axes, converted to bone local axes.
    basis=pb.bone.matrix_local.to_quaternion()
    q=Quaternion((0,0,1),yaw) @ Quaternion((0,1,0),roll) @ Quaternion((1,0,0),pitch)
    pb.rotation_mode="QUATERNION"
    pb.rotation_quaternion=basis.inverted() @ q @ basis

def pose(rig,clip,t):
    a=TAU*t; wave=math.sin(a); c=math.cos(a)
    for pb in rig.pose.bones:
        rotate(pb)
        pb.location=(0,0,0)
    P=rig.pose.bones
    if clip=="Run":
        rotate(P["spine"],-.13,.045*wave);rotate(P["chest"],-.04,-.07*wave)
        rotate(P["head"],.05,.035*wave)
        for s,side in ((-1,"L"),(1,"R")):
            q=wave*s
            rotate(P["thigh."+side],.69*q)
            rotate(P["shin."+side],-.78*max(0,-q)-.13)
            rotate(P["foot."+side],.23*q)
            rotate(P["upper_arm."+side],-.62*q,0,s*.08)
            rotate(P["forearm."+side],.42+.14*q)
            rotate(P["coat."+side],.22+.30*q,0,s*.08)
        rotate(P["coat.back"],.26+.11*c)
        rotate(P["hair.01"],.25+.12*wave);rotate(P["hair.02"],.20-.13*wave)
        rotate(P["ribbon"],.25+.18*c)
    elif clip=="Qinggong":
        lift=math.sin(math.pi*t)
        rotate(P["spine"],-.16);rotate(P["head"],.07)
        for s,side in ((-1,"L"),(1,"R")):
            rotate(P["upper_arm."+side],-.12,0,-s*(.94+.20*lift))
            rotate(P["forearm."+side],.24)
            rotate(P["thigh."+side],(-.35 if s>0 else .36)*lift)
            rotate(P["shin."+side],-.30-.48*lift)
            rotate(P["foot."+side],.17)
            rotate(P["coat."+side],.38+.17*lift,0,s*.20)
        rotate(P["coat.back"],.46+.12*lift)
        rotate(P["hair.01"],.42);rotate(P["hair.02"],.25+.17*lift)
        rotate(P["ribbon"],.47+.17*lift)
    elif clip=="Greet":
        lift=math.sin(math.pi*t)
        rotate(P["head"],.15*lift,.065*lift)
        rotate(P["upper_arm.R"],-.42*lift,0,.30*lift)
        rotate(P["forearm.R"],-.94*lift)
        rotate(P["hand.R"],.18*wave*lift)
        rotate(P["upper_arm.L"],-.15*lift,0,-.08)
        rotate(P["hair.02"],.035*wave)
    else:
        rotate(P["spine"],.018*wave);rotate(P["chest"],.026*wave)
        rotate(P["head"],.018*c,.025*wave)
        for s,side in ((-1,"L"),(1,"R")):
            rotate(P["upper_arm."+side],.028*wave,0,s*.045)
            rotate(P["forearm."+side],.075+.02*c)
            rotate(P["coat."+side],.025*c,0,s*.015*wave)
        rotate(P["hair.01"],.045*wave);rotate(P["hair.02"],.045*c)
        rotate(P["ribbon"],.055*c,.035*wave)

def clips(rig,guide):
    scene=bpy.context.scene;scene.render.fps=30
    rig.animation_data_create()
    actions=[("Idle",60),("Greet",45)] if guide else [("Idle",60),("Run",24),("Qinggong",24)]
    tracks=[]
    for name,n in actions:
        rig.animation_data.action=None
        for frame in range(0,n+1,2 if n%2==0 else 3):
            pose(rig,name,frame/n)
            for pb in rig.pose.bones:
                pb.keyframe_insert(data_path="rotation_quaternion",frame=frame+1,group=pb.name)
        act=rig.animation_data.action
        act.name=name
        act.use_fake_user=True
        slot=rig.animation_data.action_slot
        rig.animation_data.action=None
        track=rig.animation_data.nla_tracks.new();track.name=name
        strip=track.strips.new(name,1,act)
        if slot:strip.action_slot=slot
        track.mute=True
        tracks.append(track)
    for track in tracks:track.mute=False
    pose(rig,"Idle",0)
    scene.frame_start=1;scene.frame_end=61
    scene.frame_set(1)
    return [a[0] for a in actions]

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--asset",required=True,choices=("thien_co_hero","van_nhi"))
    p.add_argument("--seed",action="store_true")
    a=p.parse_args(sys.argv[sys.argv.index("--")+1:])
    src=ROOT/"art/source"/(a.asset+".blend");dst=ROOT/"src/generated"/(a.asset+".glb")
    if a.seed:
        if src.exists():raise RuntimeError("Refusing to overwrite "+str(src))
        rig=model(a.asset=="van_nhi")
        clips(rig,a.asset=="van_nhi")
        bpy.context.scene.unit_settings.system="METRIC"
        bpy.ops.wm.save_as_mainfile(filepath=str(src))
    else:bpy.ops.wm.open_mainfile(filepath=str(src),load_ui=False)
    bpy.ops.export_scene.gltf(filepath=str(dst),export_format="GLB",export_yup=True,
        export_apply=False,export_cameras=False,export_lights=False,
        export_animations=True,export_animation_mode="NLA_TRACKS",export_force_sampling=True,
        export_skins=True)
    data=dst.read_bytes();glb=json.loads(data[20:20+int.from_bytes(data[12:16],"little")])
    sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
    names=[x["name"] for x in glb.get("animations",[])]
    dst.with_suffix(".json").write_text(json.dumps({"asset":a.asset,"license":"original project artwork",
        "blender":bpy.app.version_string,"source_sha256":sha(src),"glb_sha256":sha(dst),
        "glb_bytes":len(data),"joints":len(glb["skins"][0]["joints"]),"animations":names},indent=2)+"\n",encoding="utf-8")
    print("CHARACTER_EXPORT_OK",a.asset,len(data),"joints",len(glb["skins"][0]["joints"]),"clips",names)

if __name__=="__main__":main()
