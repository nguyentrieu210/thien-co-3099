import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const root = new URL('../../', import.meta.url);
const read = p => readFileSync(new URL(p, root));
const hash = b => createHash('sha256').update(b).digest('hex');
for (const [name, maxBytes, maxTriangles] of [
  ['thien_co_lantern', 2*1024*1024, 20000],
  ['lac_van_world', 64*1024*1024, 550000],
  ['lac_van_mill', 2*1024*1024, 20000],
  ['thien_co_hero', 12*1024*1024, 50000],
  ['van_nhi', 12*1024*1024, 50000],
]) {
  const source = read('art/source/'+name+'.blend');
  const glb = read('src/generated/'+name+'.glb');
  const manifest = JSON.parse(read('src/generated/'+name+'.json'));
  assert.equal(manifest.asset, name);
  assert.equal(hash(source), manifest.source_sha256, name+': Blender source changed; export again');
  assert.equal(hash(glb), manifest.glb_sha256, name+': GLB changed; export again');
  assert.equal(glb.length, manifest.glb_bytes);
  assert(glb.length < maxBytes, name+': asset exceeds byte budget');
  assert.equal(glb.readUInt32LE(0), 0x46546c67, 'Invalid GLB magic');
  assert.equal(glb.readUInt32LE(4), 2);
  assert.equal(glb.readUInt32LE(8), glb.length);
  const jsonLength = glb.readUInt32LE(12);
  assert.equal(glb.readUInt32LE(16), 0x4e4f534a);
  assert(jsonLength > 0 && 20 + jsonLength + 8 <= glb.length);
  const doc = JSON.parse(glb.subarray(20, 20 + jsonLength).toString('utf8'));
  assert(doc.scenes?.[0]?.nodes?.length > 0, 'Missing default scene');
  assert(doc.meshes?.length > 0, 'Missing meshes');
  assert(doc.materials?.some(m => m.pbrMetallicRoughness), 'Missing PBR material');
  assert(doc.materials?.some(m => m.emissiveFactor?.some(v => v > 0)), 'Missing emissive material');
  assert(doc.buffers?.length === 1 && !doc.buffers[0].uri, 'GLB must be self contained');
  assert((doc.images ?? []).every(i => !i.uri), 'External images not allowed');
  const bin = 20 + jsonLength;
  assert.equal(glb.readUInt32LE(bin + 4), 0x004e4942, 'Missing binary chunk');
  assert.equal(bin + 8 + glb.readUInt32LE(bin), glb.length);
  const expectedTextures = {
    lac_van_world: {granite:4096, paving_warm:2048, tile:2048, wood:2048},
    thien_co_hero: {teal:2048, leather:2048},
    van_nhi: {coral:2048, leather:2048}
  }[name] ?? {};
  for (const [material, size] of Object.entries(expectedTextures)) {
    const mi = doc.materials.findIndex(m=>m.name===material);
    assert(mi>=0, 'missing textured material '+material);
    const t = doc.materials[mi].pbrMetallicRoughness.baseColorTexture;
    assert(t, 'missing base color texture '+material);
    const img = doc.images[doc.textures[t.index].source];
    assert.equal(img.mimeType, 'image/png');
    const view = doc.bufferViews[img.bufferView];
    const png = glb.subarray(bin+8+(view.byteOffset??0),bin+8+(view.byteOffset??0)+view.byteLength);
    assert.equal(png.readUInt32BE(0),0x89504e47,'invalid embedded PNG');
    assert.equal(png.readUInt32BE(16),size,'incorrect texture width');
    assert.equal(png.readUInt32BE(20),size,'incorrect texture height');
    assert(doc.meshes.some(m=>m.primitives.some(p=>p.material===mi && p.attributes.TEXCOORD_0!==undefined)), 'missing texture coordinates '+material);
    console.log('TEXTURE_OK '+name+' / '+material+' '+size+'x'+size);
  }
  let triangles = 0;
  for (const mesh of doc.meshes) for (const prim of mesh.primitives) {
    assert(prim.attributes.POSITION !== undefined && prim.attributes.NORMAL !== undefined, 'Missing vertex position/normal');
    assert.equal(prim.mode ?? 4, 4, 'Only triangles supported');
    const count = doc.accessors[prim.indices ?? prim.attributes.POSITION].count;
    assert.equal(count % 3, 0);
    triangles += count/3;
  }
  assert(triangles <= maxTriangles, name+': asset exceeds triangle budget: '+triangles);
  if (name === 'lac_van_world') {
    const nodes = doc.nodes.map(n=>n.name??'');
    for (const group of ['Terrain','Plaza','Jade bridge','Lanterns','Peach grove','Street houses','Banners','Street props','River rocks','Gardens','Imperial tower','Mill support','Distant mountains']) {
      assert(nodes.some(n=>n.includes(group)), 'Missing world group: '+group);
    }
  }
  if (name === 'thien_co_hero' || name === 'van_nhi') {
    const expected = name === 'thien_co_hero' ? ['Idle','Run','Qinggong'] : ['Idle','Greet'];
    assert.deepEqual(doc.animations?.map(a=>a.name), expected, 'Unexpected animation order');
    assert.deepEqual(manifest.animations, expected, 'Animation manifest mismatch');
    assert.equal(doc.skins?.length, 1, 'Expected one skin');
    assert.equal(doc.skins[0].joints.length, manifest.joints);
    assert(doc.skins[0].joints.length >= 24, 'Incomplete character skeleton');
    assert(doc.skins[0].inverseBindMatrices !== undefined, 'Missing inverse bind matrices');
    assert(doc.nodes.some(n=>n.skin===0 && n.mesh!==undefined), 'Missing skinned mesh node');
    const joints = doc.skins[0].joints.map(i=>doc.nodes[i].name);
    for (const j of ['root','pelvis','spine','chest','head','upper_arm.L','upper_arm.R','thigh.L','thigh.R','shin.L','shin.R','hair.01','hair.02','ribbon']) {
      assert(joints.includes(j), 'Missing joint '+j);
    }
    for (const mesh of doc.meshes) for (const prim of mesh.primitives) {
      assert(prim.attributes.JOINTS_0!==undefined && prim.attributes.WEIGHTS_0!==undefined,'Unweighted character geometry');
    }
    for (const anim of doc.animations) {
      const channels=anim.channels.filter(c=>c.target.path==='rotation');
      assert(channels.length>=10,'Animation lacks joint rotation tracks: '+anim.name);
      const duration=Math.max(...anim.samplers.map(s=>doc.accessors[s.input].max?.[0]??0));
      assert(duration>=0.7 && duration<=2.1,'Animation duration invalid: '+anim.name+' '+duration);
    }
    console.log('RIG_OK '+name+': '+manifest.joints+' joints, clips '+expected.join(', '));
  }
  console.log(`GLB_OK ${name}: ${glb.length} bytes, ${doc.meshes.length} meshes, ${doc.materials.length} PBR materials, ${triangles} triangles, Blender ${manifest.blender}`);
}