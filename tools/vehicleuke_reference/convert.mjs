#!/usr/bin/env node
import {NodeIO} from '@gltf-transform/core';
import {ALL_EXTENSIONS} from '@gltf-transform/extensions';
import draco3d from 'draco3dgltf';
import {MeshoptSimplifier} from 'meshoptimizer';
import sharp from 'sharp';
import fs from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';
import {fileURLToPath} from 'node:url';

const HERE=path.dirname(fileURLToPath(import.meta.url));
const ROOT=path.resolve(HERE,'../..');
const OUTPUT=path.join(ROOT,'native/vehicleuke/assets/vehicleuke/model');
const PREVIEW=path.join(ROOT,'docs/vehicleuke/textures');
const SOURCE='https://api.github.com/repos/supercar3d/supercar_3D_asssets/contents/basic/lamborghini/huracan/huracan.glb';
const SOURCE_SHA='7414ca134f854086f91d829f1b96bdf01d16f6d5b06d8ad0382989b862871f68';
const SCALE=.29, GROUND=2.523, ATLAS=512;
const PIVOTS={wheel_front_left:[4.648,-1.116,-3.24],wheel_front_right:[4.648,-1.116,3.24],wheel_rear_left:[-5.729,-1.116,-3.24],wheel_rear_right:[-5.729,-1.116,3.24]};
const PARTS=['body_shell','hood','rear_deck','front_bumper','rear_bumper','front_grille','rear_grille','front_light_left','front_light_right','rear_light_left','rear_light_right','door_left','door_right','sill_left','sill_right','cabin_frame','mirror_left','mirror_right','windshield','side_glass_left','side_glass_right','rear_glass','underbody','engine','exterior_details','interior_floor','seat_driver','seat_passenger','dashboard','instrument_cluster','cockpit_display','steering_column','steering_wheel','center_console','gear_shifter','handbrake','pedals_driver','pedal_brake','pedal_throttle','pedal_clutch','footrest_passenger','door_interior_left','door_interior_right','roof_interior','wheel_front_left','wheel_front_right','wheel_rear_left','wheel_rear_right','front_plate','rear_plate'];
const PART_IDS=Object.fromEntries(PARTS.map((n,i)=>[n,i]));
const WHEEL_NAMES=new Set(Object.keys(PIVOTS));
const args=process.argv.slice(2);const arg=(name,def)=>{const i=args.indexOf(name);return i>=0?args[i+1]:def;};
const input=arg('--input');const report=arg('--report');const verify=arg('--verify');
const source=input?await fs.readFile(input):Buffer.from(await (await fetch(SOURCE,{headers:{Accept:'application/vnd.github.raw+json','User-Agent':'VehicleUke-reference-converter'}})).arrayBuffer());
const sha=crypto.createHash('sha256').update(source).digest('hex');if(verify&&sha!==verify)throw new Error(`source SHA mismatch: ${sha}`);if(SOURCE_SHA&&sha!==SOURCE_SHA)throw new Error(`source SHA mismatch: ${sha}`);
const io=new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({'draco3d.decoder':await draco3d.createDecoderModule()});await MeshoptSimplifier.ready;
const doc=await io.readBinary(new Uint8Array(source));const root=doc.getRoot();const materials=root.listMaterials();
const materialName=m=>m?.getName()||'material';
const materialIndex=new Map(materials.map((m,i)=>[m,i]));
const sourceNames=materials.map(materialName);
const override={
  'Huracan_EVO_Paint':{color:[213,31,45,255],fallback:0xD51F2D,shine:.36},
  'Gloss_Black':{color:[17,24,32,255],fallback:0x111820,shine:.18},
  'Black_Parts':{color:[27,36,48,255],fallback:0x1B2430},
  'Chrome':{color:[170,184,194,255],fallback:0xAAB8C2,shine:.38},
  'Chrome_0':{color:[170,184,194,255],fallback:0xAAB8C2,shine:.38},
  'Metal':{color:[132,148,161,255],fallback:0x8494A1,shine:.28},
  'Caliper_Color':{color:[220,45,54,255],fallback:0xDC2D36,shine:.16},
  'Glass_Parts':{color:[87,125,145,48],fallback:0x577D91,translucent:true,shine:.25},
  'Red_Glass':{color:[223,38,53,190],fallback:0xDF2635,translucent:true,emissive:true},
  'Orange_Glass':{color:[255,154,53,200],fallback:0xFF9A35,translucent:true,emissive:true},
  '0021_DarkRed_2':{color:[169,26,38,255],fallback:0xA91A26,emissive:true},
  'Rli1Mat':{color:[181,30,42,255],fallback:0xB51E2A,emissive:true},
  'MeshesledsPossiblement1Mat':{color:[243,250,255,255],fallback:0xF3FAFF,emissive:true},
  'Meshesrgb80021_diff':{color:[17,27,35,255],fallback:0x111B23},
  'Meshesrgb80051_diff':{color:[22,30,38,255],fallback:0x161E26},
  'Meshesrgb81_diff':{color:[25,34,43,255],fallback:0x19222B},
  'Meshesrgb201_diff':{color:[35,44,53,255],fallback:0x232C35},
  'Meshesrgb1001_diff':{color:[80,89,98,255],fallback:0x505962},
  'Meshesrgb80011_diff':{color:[28,38,48,255],fallback:0x1C2630},
  'Meshesrgb80031_diff':{color:[27,36,46,255],fallback:0x1B242E},
  'Meshesrgb80041_diff':{color:[25,34,43,255],fallback:0x19222B},
  'material':{color:[221,230,234,255],fallback:0xDDE6EA},
  'Paint20Mat':{color:[48,60,71,255],fallback:0x303C47},
  'Paint22Mat':{color:[48,60,71,255],fallback:0x303C47},
  'Paint23Mat':{color:[48,60,71,0],fallback:0x303C47,translucent:true},
  'Meshesperformantespyderlightdiffuse0211_diff':{emissive:true},
  'Meshesmeshesperformantespyderlightdiffuse0131mtlobj2331_diff':{emissive:true},
};
const baseColor=(m)=>{const c=m.getBaseColorFactor();return c.map((v,i)=>Math.round(v*255));};
const rgb=(c)=>((c[0]<<16)|(c[1]<<8)|c[2])>>>0;
const textureSize=(name)=>{
  if(['Meshestyremichelind1_diff','Meshesintdetails0021_diff','Meshesperformantespyderenginedif1_diff','Ln1_diff'].includes(name))return 128;
  if(/badge|grille|stickers|black0111|leather|suede|caliper|lightdiffuse/.test(name)||name==='Meshesalcnt0011_diff')return 64;
  return 32;
};
const lift=(name)=>/leather|suede|alcnt|carbon|belt|black|grey|grille|ptngrill|under|tyre/.test(name);
const atlas=Buffer.alloc(ATLAS*ATLAS*4,255);const tiles=[];const definitions=[];
for(let index=0;index<materials.length;index++){
  const m=materials[index],name=materialName(m),extra=override[name]||{};let image=m.getBaseColorTexture()?.getImage();let size=8;let rgba;
  if(image&&m.getBaseColorTexture().getSize().every(v=>v>8)&&!extra.color){
    size=textureSize(name);const sourceSize=m.getBaseColorTexture().getSize();const w=sourceSize[0],h=sourceSize[1];const target=sourceSize[0]===sourceSize[1]?[size,size]:[size,Math.max(8,Math.round(size*h/w/8)*8)];
    rgba=await sharp(image).resize(target[0],target[1],{fit:'fill'}).ensureAlpha().raw().toBuffer();
    if(lift(name))for(let i=0;i<rgba.length;i+=4){for(let c=0;c<3;c++)rgba[i+c]=Math.min(255,Math.round(rgba[i+c]*.82+15));}
    size=target[0];tiles.push({index,name,w:target[0],h:target[1],rgba,texture:true});
  }else{
    const color=extra.color||baseColor(m);rgba=Buffer.alloc(8*8*4);for(let i=0;i<rgba.length;i+=4)rgba.set(color,i);tiles.push({index,name,w:8,h:8,rgba,texture:false});
  }
  definitions[index]={index,name,extra,materialMode:m.getAlphaMode()};
}
// MaxRects packing with two-pixel gutters; stable ties follow source material order.
const sorted=[...tiles].sort((a,b)=>Math.max(b.w,b.h)-Math.max(a.w,a.h)||b.w*b.h-a.w*a.h||a.index-b.index);let free=[{x:0,y:0,w:ATLAS,h:ATLAS}];
for(const tile of sorted){const w=tile.w+4,h=tile.h+4;let best=null;for(const f of free){if(f.w<w||f.h<h)continue;const score=[Math.min(f.w-w,f.h-h),Math.max(f.w-w,f.h-h),f.y,f.x];if(!best||score.some((v,i)=>v!==best.score[i]&&score.slice(0,i).every((q,j)=>q===best.score[j])&&v<best.score[i]))best={f,score};}if(!best)throw new Error(`atlas overflow at ${tile.name} ${w}x${h}`);const f=best.f;tile.x=f.x+2;tile.y=f.y+2;const used={x:f.x,y:f.y,w,h};const split=[];for(const r of free){if(used.x>=r.x+r.w||used.x+used.w<=r.x||used.y>=r.y+r.h||used.y+used.h<=r.y){split.push(r);continue;}if(used.x>r.x)split.push({x:r.x,y:r.y,w:used.x-r.x,h:r.h});if(used.x+used.w<r.x+r.w)split.push({x:used.x+used.w,y:r.y,w:r.x+r.w-used.x-used.w,h:r.h});if(used.y>r.y)split.push({x:r.x,y:r.y,w:r.w,h:used.y-r.y});if(used.y+used.h<r.y+r.h)split.push({x:r.x,y:used.y+used.h,w:r.w,h:r.y+r.h-used.y-used.h});}free=split.filter((r,i)=>!split.some((q,j)=>i!==j&&q.x<=r.x&&q.y<=r.y&&q.x+q.w>=r.x+r.w&&q.y+q.h>=r.y+r.h));}
for(const tile of tiles){for(let j=-2;j<tile.h+2;j++)for(let i=-2;i<tile.w+2;i++){const px=Math.max(0,Math.min(tile.w-1,i)),py=Math.max(0,Math.min(tile.h-1,j));const s=(py*tile.w+px)*4,d=((tile.y+j)*ATLAS+tile.x+i)*4;atlas.set(tile.rgba.subarray(s,s+4),d);}}
const tileFor=new Map(tiles.map(t=>[t.index,t]));
// One square PNG per material: standalone models sample the engine's atlas, so
// every material becomes a small block sprite of its own.
const tilePngs=[];
for(const tile of tiles){const side=2**Math.ceil(Math.log2(Math.max(tile.w,tile.h)));const data=Buffer.alloc(side*side*4);for(let j=0;j<side;j++)for(let i=0;i<side;i++){const px=Math.min(tile.w-1,i),py=Math.min(tile.h-1,j),s=(py*tile.w+px)*4;tile.rgba.copy(data,(j*side+i)*4,s,s+4);}tile.side=side;tilePngs.push({index:tile.index,side,data});}
const average=rgba=>{let n=0,r=0,g=0,b=0;for(let i=0;i<rgba.length;i+=4){if(rgba[i+3]<16)continue;r+=rgba[i];g+=rgba[i+1];b+=rgba[i+2];n++;}return n?[r/n,g/n,b/n,255]:[32,40,48,255];};
for(const d of definitions){const t=tileFor.get(d.index);const avg=average(t.rgba);const extra=d.extra;d.fallback=extra.fallback??rgb(avg.map(Math.round));d.emissive=!!extra.emissive;d.translucent=!!extra.translucent||d.materialMode==='BLEND';d.cutout=d.materialMode==='MASK';d.shine=extra.shine??0;d.alpha=extra.color?.[3]??255;d.tile={x:t.x,y:t.y,w:t.w,h:t.h,side:t.side,texture:t.texture};}

const groups=new Map();let sourceTriangles=0;
const wheelFor=(node,raw)=>{if(/^Object_(183|185|255|257|259|261)/.test(node)){const front=node==='Object_183'||node==='Object_185'||node==='Object_259001'||node==='Object_261';const left=raw[2]<0;return `wheel_${front?'front':'rear'}_${left?'left':'right'}`;}return null;};
// Brake calipers belong to the body, not to the spinning wheel.
const STATIC_WHEEL_MATERIALS=new Set(['Meshescaliper0011_diff','Caliper_Color','Meshescaliper0031_diff','Rli1Mat','Meshesmeshescaliper0021mtlobj1_diff','Meshesmeshescaliper1mtlobj0021_diff']);
const side=(raw)=>raw[2]<0?'left':'right';
// The top of the rim/stitching reaches raw y=.79; the old .48 cutoff split it from the hub.
const isSteering=(raw)=>raw[0]>=.95&&raw[0]<=1.75&&raw[1]>=-.48&&raw[1]<=.85&&raw[2]>=-2.25&&raw[2]<=-.65;
const isSteeringColumn=(raw)=>raw[0]>=1.45&&raw[0]<=2.10&&raw[1]>=-.45&&raw[1]<=.45&&raw[2]>=-1.90&&raw[2]<=-.90;
const isSteeringPaddle=(raw)=>raw[0]>=1.40&&raw[0]<=1.80&&raw[1]>=-.05&&raw[1]<=.70&&raw[2]>=-2.20&&raw[2]<=-.65;
const isPedal=(raw)=>raw[0]>=3.0&&raw[0]<=4.25&&raw[1]>=-1.96&&raw[1]<=-.55&&raw[2]>=-2.2&&raw[2]<=-.5;
function classify(node,name,raw){
  const [x,y,z]=raw;const w=wheelFor(node,raw);if(w)return STATIC_WHEEL_MATERIALS.has(name)?'underbody':w;
  if(name==='Glass_Parts'){
    if(y<.8&&(x>6||x<-6))return x>0?`front_light_${side(raw)}`:`rear_light_${side(raw)}`;
    if(Math.abs(z)>2.7)return `side_glass_${side(raw)}`;
    if(x>2.3)return 'windshield';if(x<-1.4)return 'rear_glass';return 'windshield';
  }
  if(node==='Object_239')return 'rear_glass';
  if(node==='Object_59')return 'rear_deck';
  if(node==='Object_65')return 'rear_bumper';if(node==='Object_71')return 'front_bumper';
  if(['Object_23','Object_25','Object_33','Object_35','Object_305','Object_301','Object_27'].includes(node))return `rear_light_${side(raw)}`;
  if(node==='Object_127'||node==='Object_131')return 'rear_grille';
  if(node==='Object_135')return 'exterior_details';
  if(node==='Object_223')return 'front_bumper';if(node==='Object_227')return 'rear_bumper';if(node==='Object_299')return 'hood';if(node==='Object_291')return 'rear_deck';
  if(['Object_289001','Object_287001'].includes(node))return `mirror_${side(raw)}`;
  if(['Object_289','Object_287','Object_287002'].includes(node)){if(Math.abs(z)>3.75&&y>.25)return `mirror_${side(raw)}`;return `door_${side(raw)}`;}
  if(node==='Object_229009')return 'cabin_frame';
  if(['Object_229001','Object_229002','Object_229004','Object_229013'].includes(node))return `sill_${side(raw)}`;
  if(node.startsWith('Object_229')){if(x>3.5&&Math.abs(z)<2.5&&y>-.5)return 'hood';if(x<-4&&Math.abs(z)<2.5&&y>-.5)return 'rear_deck';if(Math.abs(z)>3.2&&y<-1.3)return `sill_${side(raw)}`;if(Math.abs(z)>3&&x>-2.5&&x<3)return `door_${side(raw)}`;return 'body_shell';}
  if(node==='Object_245'){
    // Alcantara is the outer rim itself, not the fixed column. The rear paddle/column
    // pieces are separate and remain stationary behind the rotating wheel.
    if(name==='Meshesalcnt0011_diff')return 'steering_wheel';
    if(['Metal','Meshesleatherdark21_diff','Meshesleatherdarkdif1_diff','Meshesrgb80011_diff'].includes(name))return 'steering_wheel';
    if(name==='Meshesintdetails0021_diff'&&isSteering(raw))return 'steering_wheel';
    if(name==='MeshesstitchingCust1_diff'&&isSteering(raw))return 'steering_wheel';
    if(name==='Black_Parts'&&isSteeringColumn(raw))return 'steering_column';
    if(name==='Meshesperformantespydergrille40011_diff'&&isSteeringPaddle(raw))return 'steering_column';
    if(name==='Black_Parts'&&isPedal(raw)){if(z<-1.7)return 'pedal_clutch';if(z<-1.05)return 'pedal_brake';return 'pedal_throttle';}
    if(name==='Meshesblack0111_diff'){if(Math.abs(z)<.5)return 'cockpit_display';return 'instrument_cluster';}
    if(name==='Meshesgrey0021_diff')return 'center_console';
    if(name==='Meshesleatherdark20011_diff'||name==='Meshesleatherwht1_diff'||name==='MeshesstitchingCust1_diff'){
      if(x<1.4&&Math.abs(z)<2.6&&y>-.9)return z<0?'seat_driver':'seat_passenger';
      if(x<1.4&&Math.abs(z)<2.6)return z<0?'seat_driver':'seat_passenger';
    }
    if(name==='Meshesleatherdarkdif0011_diff')return 'door_interior_left';if(name==='Meshesleatherdarkdif0031_diff')return 'door_interior_right';
    if(name==='Meshesalcntcust11_diff')return z<0?'interior_floor':'footrest_passenger';
    if(name==='Meshesalcnt0021_diff'){if(y<-.8&&x<4.5&&Math.abs(z)<2.7)return 'interior_floor';if(y>1.2)return 'roof_interior';if(x>2.5&&y>-.5)return 'dashboard';return 'interior_floor';}
    if(name==='Meshesalcnt1_diff'||name==='Meshesalcnt0041_diff')return z<0?'door_interior_left':'door_interior_right';
    if(name==='Meshesalcnt0031_diff')return 'engine';
    if(name==='Meshesbelt2dif1_diff')return z<0?'seat_driver':'seat_passenger';
    if(name==='Meshescarbontranslucidecar1_diff')return 'dashboard';
    if(name==='Meshesperformantespyderenginedif1_diff')return 'engine';
    if(name==='Meshesrgb80041_diff'||name==='Meshesrgb201_diff')return 'front_bumper';
    if(name==='Meshesrgb80051_diff'||name==='Meshescarundersideal1_diff')return x>-1.5&&x<4.5&&Math.abs(z)<2.6&&y<-.8?'interior_floor':'underbody';
    if(name==='Meshesperformantespydergrille40011_diff'||name==='Meshesperformantespydergrille41_diff'||name==='Meshesperformantespydergrille40021_diff'||name.startsWith('Meshesptngrill')){if(x>4)return 'front_grille';if(x<-4)return 'rear_grille';if(Math.abs(z)>2.5)return z<0?'door_interior_left':'door_interior_right';return 'interior_floor';}
    if(name==='Meshesperformantespyderlightdiffuse0211_diff'||name==='Meshesmeshesperformantespyderlightdiffuse0131mtlobj2331_diff')return x>0?`front_light_${side(raw)}`:`rear_light_${side(raw)}`;
    if(name==='Meshesblack0211_diff')return 'rear_grille';
    if(name==='Meshesperformantespyderbadgediff0041_diff')return 'front_plate';
    if(name==='Meshesperformantespyderbadgediff1_diff')return 'rear_plate';
    if(name==='Ln1_diff'||name.startsWith('Meshesperformantespyderbadgediff'))return 'exterior_details';
    if(name==='Huracan_EVO_Paint'){if(x>3.5&&Math.abs(z)<2.5&&y>-.5)return 'hood';if(x<-4&&Math.abs(z)<2.5&&y>-.5)return 'rear_deck';if(Math.abs(z)>3.2&&y<-1.3)return `sill_${side(raw)}`;return 'body_shell';}
    if(name==='Meshesintdetails0021_diff'){if(x>3.5&&y>.3)return 'dashboard';if(Math.abs(z)>2.5)return z<0?'door_interior_left':'door_interior_right';if(y>1.3)return 'roof_interior';return 'center_console';}
    if(name==='Meshessuedeblack1_diff'||name==='Meshesrgb80031_diff'||name==='Meshesleatherdarkdif0021_diff'||name==='Black_Parts'||name==='Gloss_Black'){
      if(x>4.5||x<-3.5){if(y<-1.2)return 'underbody';return x>0?'front_bumper':'rear_bumper';}
      if(y>1.25&&x<1.5)return 'roof_interior';
      if(x>2.5&&y>-.5&&Math.abs(z)<2.7)return 'dashboard';
      if(Math.abs(z)>2.6&&x>-2&&x<3.5)return z<0?'door_interior_left':'door_interior_right';
      if(x<-.4&&Math.abs(z)<2.6&&y>-.8)return z<0?'seat_driver':'seat_passenger';
      if(y<-.8&&Math.abs(z)<2.6&&x<4.5)return 'interior_floor';
      if(Math.abs(z)<.6&&x>1&&x<3)return 'center_console';
      return 'dashboard';
    }
    if(name==='Meshesgrey1_diff')return 'engine';
    return 'exterior_details';
  }
  return 'exterior_details';
}
const quant=(v)=>Math.round(v*10000);const norm=(v)=>Math.round(Math.max(-1,Math.min(1,v))*127);const uvq=(v)=>Math.round(Math.max(0,Math.min(1,v))*65535);
const key=(v)=>v.join(',');
function vertex(p,n,uv,tile){
  const pos=[-p[2]*SCALE,(p[1]+GROUND)*SCALE,p[0]*SCALE];const normal=[-n[2],n[1],n[0]];let u=uv?.[0]??.5,v=uv?.[1]??.5;u=((u%1)+1)%1;v=((v%1)+1)%1;if(!tile.texture){u=.5;v=.5;}
  return {pos,normal,uv:[(tile.x+.5+u*(tile.w-1))/ATLAS,(tile.y+.5+v*(tile.h-1))/ATLAS]};
}
function push(group,raw,normal,uv,tile){const v=vertex(raw,normal,uv,tile);const packed=[...v.pos.map(quant),...v.normal.map(norm),...v.uv.map(uvq)];const k=key(packed);let index=group.vertexMap.get(k);if(index===undefined){index=group.vertices.length;group.vertexMap.set(k,index);group.vertices.push(packed);group.positions.push(...v.pos);group.attributes.push(...v.normal,...v.uv);}return index;}
for(const node of root.listNodes()){
  const mesh=node.getMesh();if(!mesh)continue;
  for(const primitive of mesh.listPrimitives()){
    const pos=primitive.getAttribute('POSITION'),normal=primitive.getAttribute('NORMAL'),uv=primitive.getAttribute('TEXCOORD_0'),indices=primitive.getIndices();if(!pos||!indices)continue;
    const material=primitive.getMaterial(),mi=materialIndex.get(material),name=materialName(material),tile=tileFor.get(mi);const index=indices.getArray();
    for(let i=0;i<index.length;i+=3){const ids=[index[i],index[i+1],index[i+2]];const raw=ids.map(j=>pos.getElement(j,[]));const centroid=[0,1,2].map(k=>(raw[0][k]+raw[1][k]+raw[2][k])/3);let part=classify(node.getName(),name,centroid);if(!PART_IDS.hasOwnProperty(part))throw new Error(`unknown part ${part}`);if(name==='Paint23Mat')continue;sourceTriangles++;
      const gkey=`${part}:${mi}`;if(!groups.has(gkey))groups.set(gkey,{part,material:mi,vertices:[],positions:[],attributes:[],indices:[],vertexMap:new Map()});const group=groups.get(gkey);
      const ids2=ids.map((id,j)=>push(group,raw[j],normal?.getElement(id,[])||[0,1,0],uv?.getElement(id,[]),tile));group.indices.push(...ids2);
    }
  }
}
// Every triangle becomes one quad submission per frame, so every car has a hard
// triangle budget. The body shares BODY_TARGET triangles; each wheel keeps WHEEL_TARGET.
const BODY_TARGET=18000,WHEEL_TARGET=2000;
const isWheelPart=part=>part.startsWith('wheel');
// The animated controls stay exact so the hands and feet keep their contacts.
const keepExact=part=>part==='steering_wheel'||part.startsWith('pedal');
const wheelTotals=new Map();let bodyTotal=0;
for(const group of groups.values()){if(group.indices.length<3)continue;const n=group.indices.length/3;if(isWheelPart(group.part))wheelTotals.set(group.part,(wheelTotals.get(group.part)||0)+n);else if(!keepExact(group.part))bodyTotal+=n;}
const chunks=[];const summary={};
for(const group of groups.values()){
  if(group.indices.length<3)continue;let indices=new Uint32Array(group.indices);const original=indices.length/3;const wheel=isWheelPart(group.part);const budget=wheel?WHEEL_TARGET*original/wheelTotals.get(group.part):BODY_TARGET*original/bodyTotal;const target=Math.max(3,Math.floor(budget));if(!keepExact(group.part)&&target<original){const error=wheel?.03:.05;const result=MeshoptSimplifier.simplifyWithAttributes(indices,new Float32Array(group.positions),3,new Float32Array(group.attributes),5,[.3,.3,.3,1,1],null,target*3,error,['Permissive']);if(result[0].length>=3)indices=result[0];}
  const used=new Map();const vertices=[];const mapped=[];for(const old of indices){if(!used.has(old)){used.set(old,vertices.length);vertices.push(group.vertices[old]);}mapped.push(used.get(old));}
  if(vertices.length>65535)throw new Error('chunk vertex overflow');const bounds=[Infinity,Infinity,Infinity,-Infinity,-Infinity,-Infinity];for(const v of vertices)for(let k=0;k<3;k++){bounds[k]=Math.min(bounds[k],v[k]/10000);bounds[k+3]=Math.max(bounds[k+3],v[k]/10000);}
  chunks.push({part:PART_IDS[group.part],material:group.material,vertices,indices:mapped});summary[group.part]??={triangles:0,materials:[],bounds:[Infinity,Infinity,Infinity,-Infinity,-Infinity,-Infinity]};summary[group.part].triangles+=mapped.length/3;summary[group.part].materials.push([sourceNames[group.material],mapped.length/3]);for(let k=0;k<3;k++){summary[group.part].bounds[k]=Math.min(summary[group.part].bounds[k],bounds[k]);summary[group.part].bounds[k+3]=Math.max(summary[group.part].bounds[k+3],bounds[k+3]);}
}
chunks.sort((a,b)=>a.part-b.part||a.material-b.material);
const buffers=[];const header=Buffer.alloc(8);header.write('VUHC',0);header.writeUInt16LE(1,4);header.writeUInt16LE(chunks.length,6);buffers.push(header);
for(const chunk of chunks){const h=Buffer.alloc(6);h.writeUInt8(chunk.part,0);h.writeUInt8(chunk.material,1);h.writeUInt16LE(chunk.vertices.length,2);h.writeUInt16LE(chunk.indices.length/3,4);buffers.push(h);for(const v of chunk.vertices){const b=Buffer.alloc(13);for(let i=0;i<3;i++)b.writeInt16LE(v[i],i*2);for(let i=0;i<3;i++)b.writeInt8(v[i+3],6+i);b.writeUInt16LE(v[6],9);b.writeUInt16LE(v[7],11);buffers.push(b);}const idx=Buffer.alloc(chunk.indices.length*2);for(let i=0;i<chunk.indices.length;i++)idx.writeUInt16LE(chunk.indices[i],i*2);buffers.push(idx);}
await fs.mkdir(OUTPUT,{recursive:true});await fs.mkdir(PREVIEW,{recursive:true});await fs.writeFile(path.join(OUTPUT,'huracan.mesh'),Buffer.concat(buffers));await fs.writeFile(path.join(OUTPUT,'huracan.rgba'),atlas);
const ASSETS=path.join(ROOT,'native/vehicleuke/assets/vehicleuke');
const SPRITES=path.join(ASSETS,'textures/gui/model');
const MODELS=path.join(ASSETS,'models/car/huracan');
await fs.mkdir(SPRITES,{recursive:true});await fs.mkdir(MODELS,{recursive:true});
for(const t of tilePngs)await sharp(t.data,{raw:{width:t.side,height:t.side,channels:4}}).png({compressionLevel:9}).toFile(path.join(SPRITES,`huracan-m${t.index}.png`));
const textures={};for(const d of definitions)textures[`m${d.index}`]=`vehicleuke:gui/model/huracan-m${d.index}`;
for(const piece of ['body','wheel0','wheel1','wheel2','wheel3','steer','brake','throttle']){
  for(const [suffix,renderType] of [['','minecraft:cutout'],['-glass','minecraft:translucent'],['-glow','minecraft:cutout'],['-glowglass','minecraft:translucent']]){
    await fs.writeFile(path.join(MODELS,`${piece}${suffix}.json`),JSON.stringify({loader:'vehicleuke:mesh',render_type:renderType,textures},null,1)+'\n');
  }
}await sharp(atlas,{raw:{width:ATLAS,height:ATLAS,channels:4}}).png({compressionLevel:9}).toFile(path.join(PREVIEW,'huracan.png'));
const rust=definitions.map(d=>`    ReferenceMaterial { name: "ref_${String(d.index).padStart(2,'0')}", fallback: 0x${d.fallback.toString(16).toUpperCase().padStart(6,'0')}, emissive: ${d.emissive}, translucent: ${d.translucent}, cutout: ${d.cutout}, alpha: ${(d.alpha/255).toFixed(3)}, shine: ${d.shine.toFixed(2)}, tile: [${d.tile.x}, ${d.tile.y}, ${d.tile.side}] }, // ${d.name}`).join('\n');
await fs.writeFile(path.join(ROOT,'native/vehicleuke/src/model/reference_materials.rs'),`// Generated by tools/vehicleuke_reference/convert.mjs; source material names are kept for attribution.\nuse super::ReferenceMaterial;\npub const MATERIALS: &[ReferenceMaterial] = &[\n${rust}\n];\n`);
const total=chunks.reduce((n,c)=>n+c.indices.length/3,0);console.log(`Huracán EVO: ${sourceTriangles} source triangles → ${total} triangles, ${chunks.length} chunks, ${tiles.length} materials, atlas ${ATLAS}×${ATLAS}, SHA-256 ${sha}`);console.log(Object.entries(summary).map(([n,s])=>`${n}: ${s.triangles} [${s.bounds.map(v=>v.toFixed(3)).join(', ')}]`).join('\n'));
if(report)await fs.writeFile(report,JSON.stringify({sha,sourceTriangles,total,parts:summary,materials:definitions},null,2));
