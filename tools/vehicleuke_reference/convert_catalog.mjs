#!/usr/bin/env node
// Generic importer for the VehicleUke multi-car catalog. The Huracán converter is
// intentionally separate: this tool never writes its mesh, atlas, or material table.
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
const args=process.argv.slice(2);
const arg=(name,fallback)=>{const i=args.indexOf(name);return i>=0?args[i+1]:fallback;};
const carId=Number(arg('--car','5'));
const input=arg('--input');
const output=path.resolve(arg('--output','/tmp/vehicleuke-catalog-output'));
const reportPath=arg('--report');
const wheelDetection=!args.includes('--no-wheels');
const manifestPath=arg('--manifest',path.join(ROOT,'tools/vehicleuke_car_catalog.json'));
const manifest=JSON.parse(await fs.readFile(manifestPath,'utf8'));
const car=manifest.cars.find(c=>c.id===carId);
if(!car||car.id===0)throw new Error(`choose a catalog car other than Huracán (1..${manifest.car_count-1}); got ${carId}`);
const rawUrl=url=>url.replace(/^https:\/\/github\.com\/([^/]+)\/([^/]+)\/blob\//,'https://raw.githubusercontent.com/$1/$2/');
const source=input?await fs.readFile(input):Buffer.from(await (await fetch(rawUrl(car.source),{headers:{'User-Agent':'VehicleUke-catalog-converter'}})).arrayBuffer());
const sha=crypto.createHash('sha256').update(source).digest('hex');
if(sha!==car.source_sha256)throw new Error(`source SHA mismatch: ${sha} != ${car.source_sha256}`);
if(source.length!==car.source_bytes)throw new Error(`source size mismatch: ${source.length} != ${car.source_bytes}`);

const io=new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({'draco3d.decoder':await draco3d.createDecoderModule()});
await MeshoptSimplifier.ready;
const doc=await io.readBinary(new Uint8Array(source));
const root=doc.getRoot();
// A parent node with a single mesh child often carries the part name (e.g. wheel rims).
const meshChildren=new Map();
for(const node of root.listNodes()){const mesh=node.getMesh();if(!mesh)continue;const parent=node.getParentNode();if(parent)meshChildren.set(parent,(meshChildren.get(parent)||0)+1);}
const wheelNodeText=node=>{const parent=node.getParentNode();const parentName=(parent&&meshChildren.get(parent)===1)?(parent.getName()||''):'';return `${node.getName()||''} ${parentName}`.toLowerCase();};
const ATLAS=512, TARGET_LENGTH=manifest.target_length||5.16, MAX_WIDTH=2.60, MAX_HEIGHT=1.55;
const V=(x=0,y=0,z=0)=>[x,y,z];
const add=(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]];
const sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]];
const mul=(a,s)=>[a[0]*s,a[1]*s,a[2]*s];
const dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const length=a=>Math.sqrt(dot(a,a));
const normalize=a=>{const l=length(a);return l>1e-12?mul(a,1/l):[0,1,0];};
const transform=(m,p)=>[m[0]*p[0]+m[4]*p[1]+m[8]*p[2]+m[12],m[1]*p[0]+m[5]*p[1]+m[9]*p[2]+m[13],m[2]*p[0]+m[6]*p[1]+m[10]*p[2]+m[14]];
const linear=(m,n)=>normalize([m[0]*n[0]+m[4]*n[1]+m[8]*n[2],m[1]*n[0]+m[5]*n[1]+m[9]*n[2],m[2]*n[0]+m[6]*n[1]+m[10]*n[2]]);
const rotate=(p,a)=>{const s=Math.sin(a),c=Math.cos(a);return [p[0]*c+p[2]*s,p[1],-p[0]*s+p[2]*c];};
const determinant=m=>m[0]*(m[5]*m[10]-m[6]*m[9])-m[4]*(m[1]*m[10]-m[2]*m[9])+m[8]*(m[1]*m[6]-m[2]*m[5]);
const names=n=>{const result=[];for(let p=n;p;p=p.getParentNode())result.push(p.getName()||'');return result.join(' ').toLowerCase();};
const materialName=m=>m?.getName()||'material';
const frontHint=text=>{
  if(/wheel/.test(text))return false;
  if(/headlight|headlamp|frontlight|front_light|signal/.test(text))return true;
  return /(?:^|[^a-z])front(?:[^a-z]|$)/.test(text)&&!/window|glass|interior|generic|detail/.test(text);
};
const rearHint=text=>{
  if(/wheel/.test(text))return false;
  if(/brakelight|brake_light|taillight|tail_light|redlight|red_light|lightglass_red|rearlight|reverse/.test(text))return true;
  return /(?:^|[^a-z])rear(?:[^a-z]|$)/.test(text)&&!/window|glass|interior|generic|detail/.test(text);
};
const wheelHint=text=>{
  text=text.toLowerCase();
  if(/brakelight|brake_light|taillight|tail_light|steering|wheel_?arch|wheelcase/.test(text))return false;
  return /wheel|tyre|tire|brake|caliper|calliper|hubcap|disk|disc|rotor|scene_-_root\.002/.test(text)
    ||/(^|[^a-z])r?rims?([^a-z]|$)/.test(text);
};

// Some Sketchfab exports contain a handful of vertices hundreds of times farther away
// than the car. Build a conservative robust filter only for axes with such outliers.
function robustFilter(){
  let count=0;
  for(const node of root.listNodes()){const mesh=node.getMesh();if(!mesh)continue;for(const primitive of mesh.listPrimitives()){const position=primitive.getAttribute('POSITION'),indices=primitive.getIndices();if(!position)continue;const values=position.getArray(),ids=indices?indices.getArray():Array.from({length:values.length/3},(_,i)=>i);for(const id of ids)if(id>=0&&id*3+2<values.length)count++;}}
  if(!count)return {lo:[-Infinity,-Infinity,-Infinity],hi:[Infinity,Infinity,Infinity]};
  const samples=new Float32Array(count*3);let at=0;
  for(const node of root.listNodes()){const mesh=node.getMesh();if(!mesh)continue;const matrix=node.getWorldMatrix();for(const primitive of mesh.listPrimitives()){const position=primitive.getAttribute('POSITION'),indices=primitive.getIndices();if(!position)continue;const values=position.getArray(),ids=indices?indices.getArray():Array.from({length:values.length/3},(_,i)=>i);for(const id of ids){if(id<0||id*3+2>=values.length)continue;const p=transform(matrix,values.slice(id*3,id*3+3));samples[at++]=p[0];samples[at++]=p[1];samples[at++]=p[2];}}}
  const lo=[Infinity,Infinity,Infinity],hi=[Infinity,Infinity,Infinity];
  for(let axis=0;axis<3;axis++){
    const values=new Float32Array(count);for(let i=0;i<count;i++)values[i]=samples[i*3+axis];values.sort();
    const fullMin=values[0],fullMax=values[count-1],q=(p)=>values[Math.floor(p*(count-1))],robustMin=q(.001),robustMax=q(.999),robustRange=robustMax-robustMin,fullRange=fullMax-fullMin;
    if(robustRange>1e-8&&fullRange>robustRange*1.8){lo[axis]=robustMin-robustRange*.1;hi[axis]=robustMax+robustRange*.1;}else{lo[axis]=-Infinity;hi[axis]=Infinity;}
  }
  return {lo,hi};
}
const filter=robustFilter();
const outside=p=>p[0]<filter.lo[0]||p[0]>filter.hi[0]||p[1]<filter.lo[1]||p[1]>filter.hi[1]||p[2]<filter.lo[2]||p[2]>filter.hi[2];

// First pass: world bounds and a best-effort front direction. Empty FBX nodes are ignored.
let lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];
let front=null,rear=null,frontCount=0,rearCount=0;
const accumulate=(point,which)=>{if(which===1){front=front?add(front,point):point;frontCount++;}else{rear=rear?add(rear,point):point;rearCount++;}};
for(const node of root.listNodes()){
  const mesh=node.getMesh();if(!mesh)continue;
  const matrix=node.getWorldMatrix();
  for(const primitive of mesh.listPrimitives()){
    const position=primitive.getAttribute('POSITION');if(!position)continue;
    const values=position.getArray(),indices=primitive.getIndices(),ids=indices?indices.getArray():Array.from({length:values.length/3},(_,i)=>i),text=`${names(node)} ${materialName(primitive.getMaterial())}`.toLowerCase();let center=V(),count=0;
    // Bounds must come from indexed triangle vertices, not unused accessor data.
    for(const id of ids){if(id<0||id*3+2>=values.length)continue;const p=transform(matrix,values.slice(id*3,id*3+3));if(outside(p))continue;center=add(center,p);count++;for(let k=0;k<3;k++){lo[k]=Math.min(lo[k],p[k]);hi[k]=Math.max(hi[k],p[k]);}}
    if(count){center=mul(center,1/count);if(frontHint(text))accumulate(center,1);if(rearHint(text))accumulate(center,-1);}
  }
}
if(!Number.isFinite(lo[0])||!Number.isFinite(hi[0]))throw new Error('GLB has no POSITION vertices');
if(front)front=mul(front,1/frontCount);if(rear)rear=mul(rear,1/rearCount);
let angle=0;const middle=[(lo[0]+hi[0])/2,(lo[1]+hi[1])/2,(lo[2]+hi[2])/2];
if(front&&rear){const direction=sub(front,rear);if(length([direction[0],0,direction[2]])>1e-8)angle=-Math.atan2(direction[0],direction[2]);}
else if(front){const direction=sub(front,middle);if(length([direction[0],0,direction[2]])>1e-8)angle=-Math.atan2(direction[0],direction[2]);}
else if(rear){const direction=sub(middle,rear);if(length([direction[0],0,direction[2]])>1e-8)angle=-Math.atan2(direction[0],direction[2]);}
else {const rotatedLengthX=hi[0]-lo[0],rotatedLengthZ=hi[2]-lo[2];if(rotatedLengthX>rotatedLengthZ*1.15)angle=-Math.PI/2;}
// FBX exports often differ by a fraction of a degree between front and rear lamps.
// Snap only near-cardinal results; keep a genuine diagonal orientation when present.
if(Math.abs(angle)<0.15)angle=0;else if(Math.abs(Math.abs(angle)-Math.PI/2)<0.15)angle=Math.sign(angle)*Math.PI/2;else if(Math.abs(Math.abs(angle)-Math.PI)<0.15)angle=Math.sign(angle)*Math.PI;
if(car.rotation_y!==undefined){const degrees=Number(car.rotation_y);if(!Number.isFinite(degrees))throw new Error(`invalid rotation_y for ${car.slug}`);angle=degrees*Math.PI/180;}
let rlo=[Infinity,Infinity,Infinity],rhi=[-Infinity,-Infinity,-Infinity];
for(const node of root.listNodes()){
  const mesh=node.getMesh();if(!mesh)continue;const matrix=node.getWorldMatrix();
  for(const primitive of mesh.listPrimitives()){
    const position=primitive.getAttribute('POSITION'),indices=primitive.getIndices();if(!position)continue;
    const values=position.getArray(),ids=indices?indices.getArray():Array.from({length:values.length/3},(_,i)=>i);
    for(const id of ids){if(id<0||id*3+2>=values.length)continue;const world=transform(matrix,values.slice(id*3,id*3+3));if(outside(world))continue;const p=rotate(world,angle);for(let k=0;k<3;k++){rlo[k]=Math.min(rlo[k],p[k]);rhi[k]=Math.max(rhi[k],p[k]);}}
  }
}
if(!Number.isFinite(rlo[0])){rlo=[...lo];rhi=[...hi];}
const scaleZ=TARGET_LENGTH/(rhi[2]-rlo[2]);
const scaleX=Math.min(scaleZ,MAX_WIDTH/(rhi[0]-rlo[0]));
const scaleY=Math.min(scaleZ,MAX_HEIGHT/(rhi[1]-rlo[1]));
const scales=[scaleX,scaleY,scaleZ],center=[(rlo[0]+rhi[0])/2,rlo[1],(rlo[2]+rhi[2])/2];
const point=p=>{const r=rotate(p,angle);return [(r[0]-center[0])*scales[0],(r[1]-center[1])*scales[1],(r[2]-center[2])*scales[2]];};
const normal=(m,n)=>{const r=rotate(linear(m,n),angle);return normalize([r[0]/scales[0],r[1]/scales[1],r[2]/scales[2]]);};

// Build one small atlas tile per material. Color-only materials use an 8×8 tile;
// textured materials are reduced so even the 100-material BMW models fit in 512².
const materials=root.listMaterials();
if(materials.length===0)throw new Error('GLB has no materials');
const materialIndex=new Map(materials.map((m,i)=>[m,i]));
const baseColor=m=>{const c=m.getBaseColorFactor();return (c||[1,1,1,1]).map((v,i)=>Math.round(Math.max(0,Math.min(1,v))*(i===3?255:255)));};
const rgb=c=>((c[0]<<16)|(c[1]<<8)|c[2])>>>0;
const average=rgba=>{let n=0,r=0,g=0,b=0;for(let i=0;i<rgba.length;i+=4){if(rgba[i+3]<16)continue;r+=rgba[i];g+=rgba[i+1];b+=rgba[i+2];n++;}return n?[Math.round(r/n),Math.round(g/n),Math.round(b/n),255]:[32,40,48,255];};
const tiles=[],definitions=[];
for(let index=0;index<materials.length;index++){
  const material=materials[index],name=materialName(material),image=material.getBaseColorTexture()?.getImage(),mode=material.getAlphaMode()||'OPAQUE';
  const text=name.toLowerCase(),color=baseColor(material);let rgba,tileWidth=8,tileHeight=8,textured=false;
  if(image){
    const sourceSize=material.getBaseColorTexture().getSize(),w=sourceSize[0]||1,h=sourceSize[1]||1;
    const max=materials.length>60?16:materials.length>24?24:32;
    tileWidth=max;tileHeight=Math.max(8,Math.min(max,Math.round(max*h/w/8)*8));
    rgba=await sharp(image).resize(tileWidth,tileHeight,{fit:'fill'}).ensureAlpha().raw().toBuffer();textured=true;
  }else{
    rgba=Buffer.alloc(8*8*4);for(let i=0;i<rgba.length;i+=4)rgba.set(color,i);
  }
  const translucent=mode==='BLEND'||/glass|window|transparent/.test(text)||color[3]<255;
  const emissive=/light|display|gauge|signal|lamp|tail|reverse/.test(text);
  const cutout=mode==='MASK';
  const shine=/chrome|metal|rim|paint|alloy/.test(text)?.22:0;
  tiles.push({index,name,w:tileWidth,h:tileHeight,rgba,textured,doubleSided:material.getDoubleSided()});definitions.push({index,name,fallback:rgb(average(rgba)),tint:0xffffff,emissive,translucent,cutout,alpha:color[3],shine,textured,mode,doubleSided:material.getDoubleSided()});
}
// Stable MaxRects-style shelf packing with a two-pixel gutter.
const sorted=[...tiles].sort((a,b)=>b.h-a.h||b.w-a.w||a.index-b.index);let free=[{x:0,y:0,w:ATLAS,h:ATLAS}];
for(const tile of sorted){
  const w=tile.w+4,h=tile.h+4;let best=null;
  for(const f of free){if(f.w<w||f.h<h)continue;const score=[Math.min(f.w-w,f.h-h),Math.max(f.w-w,f.h-h),f.y,f.x];if(!best||score.some((v,i)=>v!==best.score[i]&&score.slice(0,i).every((q,j)=>q===best.score[j])&&v<best.score[i]))best={f,score};}
  if(!best)throw new Error(`atlas overflow at ${tile.name} ${w}x${h}`);
  const f=best.f;tile.x=f.x+2;tile.y=f.y+2;const used={x:f.x,y:f.y,w,h},split=[];
  for(const r of free){if(used.x>=r.x+r.w||used.x+used.w<=r.x||used.y>=r.y+r.h||used.y+used.h<=r.y){split.push(r);continue;}if(used.x>r.x)split.push({x:r.x,y:r.y,w:used.x-r.x,h:r.h});if(used.x+used.w<r.x+r.w)split.push({x:used.x+used.w,y:r.y,w:r.x+r.w-used.x-used.w,h:r.h});if(used.y>r.y)split.push({x:r.x,y:r.y,w:r.w,h:used.y-r.y});if(used.y+used.h<r.y+r.h)split.push({x:r.x,y:used.y+used.h,w:r.w,h:r.y+r.h-used.y-used.h});}
  free=split.filter((r,i)=>!split.some((q,j)=>i!==j&&q.x<=r.x&&q.y<=r.y&&q.x+q.w>=r.x+r.w&&q.y+q.h>=r.y+r.h));
}
const atlas=Buffer.alloc(ATLAS*ATLAS*4,255);
for(const tile of tiles){for(let j=-2;j<tile.h+2;j++)for(let i=-2;i<tile.w+2;i++){const px=Math.max(0,Math.min(tile.w-1,i)),py=Math.max(0,Math.min(tile.h-1,j)),s=(py*tile.w+px)*4,d=((tile.y+j)*ATLAS+tile.x+i)*4;atlas.set(tile.rgba.subarray(s,s+4),d);}}
const tileFor=new Map(tiles.map(t=>[t.index,t]));
// One square PNG per material: the engine draws standalone entity models from
// the GUI atlas, so every material becomes a small gui/model sprite of its own.
const tilePngs=[];
for(const tile of tiles){
  const side=2**Math.ceil(Math.log2(Math.max(tile.w,tile.h)));const data=Buffer.alloc(side*side*4);
  for(let j=0;j<side;j++)for(let i=0;i<side;i++){const px=Math.min(tile.w-1,i),py=Math.min(tile.h-1,j),s=(py*tile.w+px)*4;tile.rgba.copy(data,(j*side+i)*4,s,s+4);}
  tile.side=side;definitions[tile.index].tile={x:tile.x,y:tile.y,w:tile.w,h:tile.h,side};tilePngs.push({index:tile.index,side,data});
}

// Decode triangles repeatedly rather than retaining millions of JavaScript objects.
function* triangles(){
  for(const node of root.listNodes()){
    const mesh=node.getMesh();if(!mesh)continue;const matrix=node.getWorldMatrix(),det=determinant(matrix),nodeText=names(node);
    for(const primitive of mesh.listPrimitives()){
      const position=primitive.getAttribute('POSITION'),indices=primitive.getIndices();if(!position)continue;
      const values=position.getArray(),index=indices?indices.getArray():Array.from({length:values.length/3},(_,i)=>i),normalAttribute=primitive.getAttribute('NORMAL'),uvAttribute=primitive.getAttribute('TEXCOORD_0'),material=primitive.getMaterial(),mi=materialIndex.get(material)??0,name=materialName(material),tile=tileFor.get(mi);
      for(let i=0;i<index.length;i+=3){const ids=[index[i],index[i+1],index[i+2]];if(ids.some(id=>id<0||id*3+2>=values.length))continue;yield {node,matrix,det,nodeText,ownText:wheelNodeText(node),material:name,mi,tile,ids,values,normalAttribute,uvAttribute};}
    }
  }
}
const quant=v=>Math.round(v*10000),norm=v=>Math.round(Math.max(-1,Math.min(1,v))*127),uvq=v=>Math.round(Math.max(0,Math.min(1,v))*65535);
const vertex=(p,n,uv,tile)=>{let u=uv?.[0]??0.5,v=uv?.[1]??0.5;u=((u%1)+1)%1;v=((v%1)+1)%1;if(!tile.textured){u=.5;v=.5;}return {p,n,uv:[(tile.x+.5+u*(tile.w-1))/ATLAS,(tile.y+.5+v*(tile.h-1))/ATLAS]};};

// Find each wheel pivot from the densest cluster of wheel-like geometry in its quadrant.
const quadrantPoints=[[],[],[],[]];
let candidateCount=0;
if(wheelDetection){for(const t of triangles()){if(!wheelHint(`${t.ownText} ${t.material}`))continue;const matrix=t.matrix;for(const id of t.ids){const world=transform(matrix,t.values.slice(id*3,id*3+3));if(outside(world))continue;const p=point(world);if(p[1]>=1.05||Math.abs(p[0])<0.45||Math.abs(p[2])<0.75)continue;quadrantPoints[(p[0]>=0?1:0)+(p[2]>=0?2:0)].push(p);candidateCount++;}}}
const quadrantCounts=quadrantPoints.map(q=>q.length);
const percentilePoint=(sorted,f)=>{const i=Math.min(sorted.length-1,Math.max(0,Math.round(f*(sorted.length-1))));return sorted[i];};
function wheelCluster(points){
  if(points.length<30)return null;
  const CELL=0.08,grid=new Map();
  for(const p of points){const key=`${Math.floor(p[1]/CELL)},${Math.floor(p[2]/CELL)}`;const list=grid.get(key);if(list)list.push(p);else grid.set(key,[p]);}
  let peak=null;for(const list of grid.values())if(!peak||list.length>peak.length)peak=list;
  let cy=0,cz=0;for(const p of peak){cy+=p[1];cz+=p[2];}cy/=peak.length;cz/=peak.length;
  const near=points.filter(p=>(p[1]-cy)**2+(p[2]-cz)**2<=0.55*0.55);
  if(near.length<30)return null;
  const xs=near.map(p=>p[0]).sort((a,b)=>a-b),ys=near.map(p=>p[1]).sort((a,b)=>a-b),zs=near.map(p=>p[2]).sort((a,b)=>a-b);
  const xr=[percentilePoint(xs,.01),percentilePoint(xs,.99)],yr=[percentilePoint(ys,.01),percentilePoint(ys,.99)],zr=[percentilePoint(zs,.01),percentilePoint(zs,.99)];
  return {center:[(xr[0]+xr[1])/2,(yr[0]+yr[1])/2,(zr[0]+zr[1])/2],radius:Math.max(.2,(yr[1]-yr[0])/2,(zr[1]-zr[0])/2)};
}
let wheelCenters=null,wheelRadii=[0.4,0.4,0.4,0.4];
const wheelClusters=quadrantCounts.every(count=>count>=30)?quadrantPoints.map(wheelCluster):[null,null,null,null];
if(wheelDetection&&wheelClusters.every(Boolean)){
  wheelCenters=wheelClusters.map(c=>c.center);wheelRadii=wheelClusters.map(c=>c.radius);
  const symmetric=(a,b,tolerance)=>Math.abs(a-b)<=tolerance;
  const leftRight=symmetric(wheelCenters[0][0],-wheelCenters[1][0],0.25)&&symmetric(wheelCenters[2][0],-wheelCenters[3][0],0.25);
  const axle=symmetric(wheelCenters[0][2],wheelCenters[1][2],0.25)&&symmetric(wheelCenters[2][2],wheelCenters[3][2],0.25)&&wheelCenters[0][2]<-0.75&&wheelCenters[2][2]>0.75;
  const placement=wheelCenters.every(c=>Math.abs(c[0])>=0.5&&Math.abs(c[0])<=1.25&&c[1]>=0.15&&c[1]<=0.75);
  const radii=wheelRadii.every(r=>r>=0.2&&r<=0.6)&&Math.max(...wheelRadii)/Math.min(...wheelRadii)<1.5;
  if(!leftRight||!axle||!placement||!radii)wheelCenters=null;
}

const groups=new Map();let sourceTriangles=0,outputTriangles=0;const outLo=[Infinity,Infinity,Infinity],outHi=[-Infinity,-Infinity,-Infinity];
function wheelFor(c,text){if(!wheelCenters||!wheelHint(text))return 0;let best=-1,distance=Infinity;for(let i=0;i<4;i++){const w=wheelCenters[i];if(Math.abs(c[0]-w[0])>0.45)continue;const d=Math.hypot(c[1]-w[1],c[2]-w[2]);if(d<=wheelRadii[i]*1.35+0.05&&d<distance){distance=d;best=i;}}return best+1;}
for(const t of triangles()){
  const raw=t.ids.map(id=>t.values.slice(id*3,id*3+3)),world=raw.map(p=>transform(t.matrix,p));if(world.some(outside))continue;const normalized=world.map(point),centroid=normalized.reduce((a,p)=>add(a,p),V()).map(v=>v/3),group=wheelFor(centroid,`${t.ownText} ${t.material}`);sourceTriangles++;
  if(t.det<0)[raw[1],raw[2]]=[raw[2],raw[1]];if(t.det<0)[normalized[1],normalized[2]]=[normalized[2],normalized[1]];if(t.det<0)[t.ids[1],t.ids[2]]=[t.ids[2],t.ids[1]];
  const key=`${group}:${t.mi}`;if(!groups.has(key))groups.set(key,{group,material:t.mi,vertices:[],positions:[],attributes:[],indices:[],vertexMap:new Map()});const g=groups.get(key);
  const corners=[0,1,2].map(corner=>{const originalId=t.ids[corner],p=normalized[corner],n=t.normalAttribute?normal(t.matrix,t.normalAttribute.getElement(originalId,[])||[0,1,0]):[0,1,0],uv=t.uvAttribute?t.uvAttribute.getElement(originalId,[]):[.5,.5],v=vertex(p,n,uv,t.tile),packed=[...v.p.map(quant),...v.n.map(norm),...v.uv.map(uvq)],key=packed.join(',');let index=g.vertexMap.get(key);if(index===undefined){index=g.vertices.length;g.vertexMap.set(key,index);g.vertices.push(packed);g.positions.push(...v.p);g.attributes.push(...v.n,...v.uv);for(let k=0;k<3;k++){outLo[k]=Math.min(outLo[k],p[k]);outHi[k]=Math.max(outHi[k],p[k]);}}return index;});
  g.indices.push(...corners);outputTriangles++;
}
// Wheel pivots come from the wheel geometry itself: the tire's bounding-box centre.
// Off-centre chunks (calipers, brake lines) stay on the body so they do not orbit the axle.
const bbox=positions=>{const lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];for(let i=0;i<positions.length;i+=3)for(let k=0;k<3;k++){lo[k]=Math.min(lo[k],positions[i+k]);hi[k]=Math.max(hi[k],positions[i+k]);}return {lo,hi};};
const groupBBox=group=>{let lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];for(const g of groups.values()){if(g.group!==group)continue;const b=bbox(g.positions);for(let k=0;k<3;k++){lo[k]=Math.min(lo[k],b.lo[k]);hi[k]=Math.max(hi[k],b.hi[k]);}}return {lo,hi};};
if(wheelCenters){
  for(let i=1;i<=4;i++){const {lo,hi}=groupBBox(i);wheelCenters[i-1]=lo.map((l,k)=>(l+hi[k])/2);wheelRadii[i-1]=Math.max((hi[1]-lo[1])/2,(hi[2]-lo[2])/2);}
  let bodyIndex=0;
  for(const [key,g] of [...groups]){
    if(g.group===0)continue;
    const b=bbox(g.positions),mid=b.lo.map((l,k)=>(l+b.hi[k])/2),c=wheelCenters[g.group-1],radius=wheelRadii[g.group-1];
    if(Math.hypot(mid[1]-c[1],mid[2]-c[2])>radius*0.2){groups.delete(key);g.group=0;groups.set(`body:${g.material}:${bodyIndex++}`,g);}
  }
  for(let i=1;i<=4;i++){const {lo,hi}=groupBBox(i);wheelCenters[i-1]=lo.map((l,k)=>(l+hi[k])/2);wheelRadii[i-1]=Math.max((hi[1]-lo[1])/2,(hi[2]-lo[2])/2);}
}
// Every triangle becomes one quad submission per frame, so every car has a hard
// triangle budget. The body shares BODY_TARGET triangles; each wheel keeps WHEEL_TARGET.
const BODY_TARGET=18000,WHEEL_TARGET=2000;
let bodyTotal=0;const wheelTotals={};
for(const g of groups.values()){const n=g.indices.length/3;if(g.group===0)bodyTotal+=n;else wheelTotals[g.group]=(wheelTotals[g.group]||0)+n;}
// Simplify dense groups while retaining positions, normals, and atlas UVs as attributes.
for(const g of groups.values()){
  const original=g.indices.length/3;
  const budget=g.group===0?BODY_TARGET*original/bodyTotal:WHEEL_TARGET*original/wheelTotals[g.group];
  const target=Math.max(3,Math.floor(budget));
  if(target>=original)continue;
  const result=MeshoptSimplifier.simplifyWithAttributes(new Uint32Array(g.indices),new Float32Array(g.positions),3,new Float32Array(g.attributes),5,[.3,.3,.3,1,1],null,target*3,.05,['Permissive']);
  if(result[0].length<3)continue;
  const used=new Map(),vertices=[],mapped=[];for(const old of result[0]){if(!used.has(old)){used.set(old,vertices.length);vertices.push(g.vertices[old]);}mapped.push(used.get(old));}
  g.vertices=vertices;g.indices=mapped;g.positions=[];g.attributes=[];g.vertexMap.clear();
}
// Re-centre each wheel on the final simplified geometry stored in the mesh.
if(wheelCenters){
  for(let i=1;i<=4;i++){
    const lo=[Infinity,Infinity,Infinity],hi=[-Infinity,-Infinity,-Infinity];
    for(const g of groups.values()){if(g.group!==i)continue;for(const v of g.vertices)for(let k=0;k<3;k++){const q=v[k]/10000;lo[k]=Math.min(lo[k],q);hi[k]=Math.max(hi[k],q);}}
    wheelCenters[i-1]=lo.map((l,k)=>(l+hi[k])/2);wheelRadii[i-1]=Math.max((hi[1]-lo[1])/2,(hi[2]-lo[2])/2);
  }
}
const chunks=[...groups.values()].filter(g=>g.indices.length>=3).sort((a,b)=>a.group-b.group||a.material-b.material);
const groupSet=new Set(chunks.map(g=>g.group));const wheelRecords=[];
if(wheelCenters){for(let i=0;i<4;i++){const group=i+1;if(!groupSet.has(group))continue;wheelRecords.push({group,center:wheelCenters[i],radius:wheelRadii[i]});}}
const header=Buffer.alloc(9+wheelRecords.length*17);header.write('VUCA',0);header.writeUInt16LE(2,4);header.writeUInt16LE(materials.length,6);header.writeUInt8(wheelRecords.length,8);let headerAt=9;for(const wheel of wheelRecords){header.writeUInt8(wheel.group,headerAt);header.writeFloatLE(wheel.center[0],headerAt+1);header.writeFloatLE(wheel.center[1],headerAt+5);header.writeFloatLE(wheel.center[2],headerAt+9);header.writeFloatLE(wheel.radius,headerAt+13);headerAt+=17;}const buffers=[header];
for(const d of definitions){const record=Buffer.alloc(48);const name=Buffer.from(d.name).subarray(0,31);name.copy(record,0);record.writeUInt32LE(d.fallback,32);record.writeUInt32LE(d.tint,36);record.writeUInt8((d.emissive?1:0)|(d.translucent?2:0)|(d.cutout?4:0),40);record.writeUInt8(Math.max(0,Math.min(255,d.alpha)),41);record.writeUInt8(Math.round(d.shine*255),42);buffers.push(record);}
for(const g of chunks){const h=Buffer.alloc(15);h.writeUInt8(g.group,0);h.writeUInt16LE(g.material,1);h.writeUInt32LE(g.vertices.length,3);h.writeUInt32LE(g.indices.length/3,7);buffers.push(h);for(const v of g.vertices){const b=Buffer.alloc(13);for(let i=0;i<3;i++)b.writeInt16LE(v[i],i*2);for(let i=0;i<3;i++)b.writeInt8(v[i+3],6+i);b.writeUInt16LE(v[6],9);b.writeUInt16LE(v[7],11);buffers.push(b);}const indices=Buffer.alloc(g.indices.length*4);for(let i=0;i<g.indices.length;i++)indices.writeUInt32LE(g.indices[i],i*4);buffers.push(indices);}
await fs.mkdir(output,{recursive:true});const mesh=Buffer.concat(buffers),atlasPath=path.join(output,`${car.slug}.rgba`),meshPath=path.join(output,`${car.slug}.mesh`);await fs.writeFile(meshPath,mesh);await fs.writeFile(atlasPath,atlas);await sharp(atlas,{raw:{width:ATLAS,height:ATLAS,channels:4}}).png({compressionLevel:9}).toFile(path.join(output,`${car.slug}.png`));
for(const t of tilePngs)await sharp(t.data,{raw:{width:t.side,height:t.side,channels:4}}).png({compressionLevel:9}).toFile(path.join(output,`${car.slug}-m${t.index}.png`));
const actualTriangles=chunks.reduce((n,g)=>n+g.indices.length/3,0);
const report={format:1,car,sha,sourceTriangles,outputTriangles:actualTriangles,chunks:chunks.length,atlas:{size:ATLAS,path:atlasPath},angle,rotationY:car.rotation_y??null,scales,bounds:{lo:outLo,hi:outHi},wheelCenters,wheelRadii,wheelRecords,candidateCount,quadrantCounts,materials:definitions,chunksDetail:chunks.map(g=>({group:g.group,material:g.material,vertices:g.vertices.length,triangles:g.indices.length/3}))};
const destination=reportPath?path.resolve(reportPath):path.join(output,`${car.slug}.json`);await fs.writeFile(destination,JSON.stringify(report,null,2)+'\n');console.log(JSON.stringify({car:car.slug,sourceTriangles,outputTriangles:actualTriangles,chunks:chunks.length,meshBytes:mesh.length,atlasBytes:atlas.length,wheels:wheelCenters?4:0,angle,scales,bounds:report.bounds,report:destination},null,2));
