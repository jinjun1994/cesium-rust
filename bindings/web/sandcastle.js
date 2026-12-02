import {attachCanvas} from './sdk.js';
const $=id=>document.getElementById(id);
let catalog, recipes, fullRecipes, sceneOverrides, selected, sdk, selectionEpoch=0,recipeEpoch=0,activeBase=window.location.href,worldImageryActive=false;
const DEFAULT_ION_TOKEN='eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJub25jZSI6Im9MOHVVQ3lmN3hiWG41dUciLCJqdGkiOiI4ZmU0MWM1MC0wZWEwLTQwNjAtYmQzMi03MDY2YzkwM2IwMTkiLCJpZCI6MjU5LCJzdWIiOiJDZXNpdW1KUyIsImlzcyI6Imh0dHBzOi8vYXBpLmNlc2l1bS5jb20iLCJhdWQiOiIxLjE0OCBSZWxlYXNlIC0gRGVsZXRlIG9uIEZlYnJ1YXJ5IDEsIDIwMjciLCJpYXQiOjE3OTU1ODMzNTB9.1z-IwZ_e8nhCmU-rTFkN3gGwvBnWnTFHKA9G_6Gxf4o';
const NE2_TEMPLATE=new URL('../../assets/NaturalEarthII/{z}/{x}/{reverseY}.jpg',window.location.href).href;
function resolveAssetUrl(u){if(!u||/^(https?:|data:|blob:)/.test(u))return u;if(u.startsWith('/'))return new URL('../..'+u,window.location.href).href;return new URL(u,window.location.href).href;}
async function ensureWorldImagery(){if(worldImageryActive||!sdk)return;try{await sdk.loadWorldImagery?.(DEFAULT_ION_TOKEN);worldImageryActive=true;}catch{sdk.setImageryTemplate?.(NE2_TEMPLATE,true,2,'Natural Earth II');worldImageryActive=false;}}
const gpuActions=['fullNew80','fullNew81','fullNew82','fullNew83','fullNew76','fullNew77','fullNew78','fullNew79','fullNew72','fullNew73','fullNew74','fullNew75','fullNew68','fullNew69','fullNew70','fullNew71','fullNew64','fullNew65','fullNew66','fullNew67','fullNew60','fullNew61','fullNew62','fullNew63','fullNew56','fullNew57','fullNew58','fullNew59','fullNew52','fullNew53','fullNew54','fullNew55','fullNew48','fullNew49','fullNew50','fullNew51','fullNew40','fullNew41','fullNew42','fullNew43','fullNew44','fullNew45','fullNew46','fullNew47','fullNew36','fullNew37','fullNew38','fullNew39','fullNew34','fullNew35','fullNew28','fullNew29','fullNew30','fullNew31','fullNew32','fullNew33','fullNew22','fullNew23','fullNew24','fullNew25','fullNew26','fullNew27','fullNew16','fullNew17','fullNew18','fullNew19','fullNew20','fullNew21','fullNew12','fullNew13','fullNew14','fullNew15','fullNew1','fullNew2','fullNew3','fullNew4','fullNew5','fullNew6','fullNew7','fullNew8','fullNew9','fullNew10','fullNew11','fullPrimitiveBox','fullPrimitiveCylinder','fullPrimitiveSphere','fullPrimitiveEllipsoid','fullPrimitiveWall','fullPrimitiveEllipse','fullBoxOutline','fullCylinderOutline','fullSphereOutline','fullEllipsoidOutline','fullRectangleOutline','fullWallOutline','fullCzmlBox','fullWall','fullCzmlWall','fullCircles','fullCzmlCircles','fullCzmlPoint','fullEllipsoids','fullCzmlEllipsoids','fullCzmlCylinders','fullBox','fullCylinders','fullPlane','fitEntities','cameraSetView','cameraFlyTo','cameraCancel','cameraTrack','cameraLookAt','cameraStop','shapes','motion','geographic','geographicCzml','materials','materialsCzml','originalWall','imageOutline','imageOutlineCzml','screen','screenCzml','screenMotion','labels','distanceDisplay','distanceScale','distanceAlpha','screenOrigins','labelDistanceCzml','labelBackground','labelOutline','billboardRotation','pixelOffsetDistance','depthTestDistance','screenEffectsCzml','distanceNear','distanceMid','distanceFar','clear','play','pause','applyEntities','upsertEntities','applyCzml','zoomIn','zoomOut','home','focusEntity','hideEntity','showEntity','removeEntity'];
let records={};try{records=JSON.parse(localStorage.getItem('cesium-rs-sandcastle-notes-v1')||'{}');if(!records||Array.isArray(records)||typeof records!=='object')records={};}catch{}
function fail(e){$('error').textContent=e?.message||String(e);}
function guarded(fn){return async()=>{try{$('error').textContent='';await fn();}catch(e){fail(e);}};}
async function json(path){const r=await fetch(path);if(!r.ok)throw Error(`HTTP ${r.status}: ${path}`);return r.json();}
function filter(){if(!catalog)return;const query=$('search').value.toLowerCase(),label=$('label').value;const matches=catalog.cases.filter(c=>(!label||c.labels.includes(label))&&[c.id,c.title,...c.labels,...c.apiMentions].join(' ').toLowerCase().includes(query));$('count').textContent=`${matches.length} / ${catalog.caseCount} 案例`;$('cases').replaceChildren();for(const c of matches){const b=document.createElement('button');b.textContent=c.title;b.dataset.id=c.id;b.setAttribute('aria-current',String(selected?.id===c.id));b.onclick=guarded(()=>select(c));$('cases').append(b);}}
async function select(c){selected=c;const epoch=++selectionEpoch;filter();$('title').textContent=c.title;$('description').textContent=c.description;$('reference').href=c.referenceUrl;const full=fullRecipes?.cases.find(r=>r.id===c.id);$('caseFull').disabled=!sdk||!full;$('coverage').textContent=full?`完整案例：已移植 · GPU ${full.validation.gpu} · 浏览器 ${full.validation.browser}`:recipes?.caseRecipes[c.id]?'功能子集可测试；完整配方尚未验证':'完整配方：尚未验证';$('caseRecipe').disabled=!sdk||!recipes?.caseRecipes[c.id];$('caseGaps').textContent=full?full.requirements.join('；')+'。像素级参考对照未声明通过。':recipes?.caseRecipes[c.id]?.remaining.join('；')||'本地配方尚未关联此案例。';$('apis').textContent=c.apiMentions.join('\n')||'无 Cesium.* 显式引用';$('notes').value=records[c.id]?.notes||'';$('source').textContent='读取参考源码…';const r=await fetch(`../../tests/sandcastle/sources/${encodeURIComponent(c.id)}/main.js`);if(!r.ok)throw Error('参考源码读取失败');const source=await r.text();if(epoch===selectionEpoch)$('source').textContent=source;}
$('search').oninput=filter;$('label').onchange=filter;
$('saveNotes').onclick=guarded(()=>{if(!selected)return;records[selected.id]={notes:$('notes').value,updated:new Date().toISOString(),status:'manual-note-unverified'};localStorage.setItem('cesium-rs-sandcastle-notes-v1',JSON.stringify(records));});
$('export').onclick=guarded(()=>{const data={fullRecipes:fullRecipes?.cases,release:catalog.release,commit:catalog.commit,caseCount:catalog.caseCount,fullRecipePassedCount:fullRecipes?.cases.filter(c=>c.validation.gpu==='passed'&&c.validation.browser==='passed').length||0,records,exported:new Date().toISOString()};const url=URL.createObjectURL(new Blob([JSON.stringify(data,null,2)],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='sandcastle-review.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),0);});
for(const id of gpuActions)$(id).disabled=true;
function refreshEntities(){const previous=$('entitySelect').value;$('entitySelect').replaceChildren();for(const e of sdk?.entities||[]){const o=document.createElement('option');o.value=e.id;o.textContent=`${e.name||e.id}${e.show===false?'（隐藏）':''}`;$('entitySelect').append(o);}if([...$('entitySelect').options].some(o=>o.value===previous))$('entitySelect').value=previous;}
async function runRecipe(id){resetCaseControls();const generation=++recipeEpoch;sdk.cancelEntityLoads?.();const recipe=recipes.recipes.find(r=>r.id===id);if(!recipe)throw Error('配方不存在');const data=await json(recipe.path);if(generation!==recipeEpoch)return;activeBase=new URL(recipe.path,window.location.href).href;if(recipe.resources){const applied=recipe.format==='czml'?await sdk.loadCzmlData(data,{baseUrl:activeBase}):await sdk.loadEntities(data,{baseUrl:activeBase});if(!applied||generation!==recipeEpoch)return;}else if(recipe.format==='czml')sdk.loadCzmlBytes(new TextEncoder().encode(JSON.stringify(data)));else sdk.setEntities(data);$('editor').value=JSON.stringify(data,null,2);sdk.focusLocation(...recipe.view);refreshEntities();clockView();return true;}
let fullCaseCleanup=()=>{},activeVariants=null,offlineActive=false;
function resetCaseControls(){activeVariants=null;$("fullVariantControls").hidden=true;if(offlineActive){sdk.useNaturalEarthImagery?.();offlineActive=false;}fullCaseCleanup();fullCaseCleanup=()=>{};$('htmlOverlay').hidden=true;$('fullGroupControls').hidden=true;$('resolutionControls').hidden=true;$('pick').hidden=false;if(sdk){sdk.clearEntities?.();sdk.clearTileset?.();sdk.setTilesetStyle?.(null);sdk.setEdgeDisplayMode?.(0);sdk.setTilesetSplitDirection?.(0);sdk.setDebugColorizeTiles?.(false);sdk.setMaxSse?.(16);sdk.setPointCloudOptions?.({});sdk.clearDrapeImagery?.();sdk.setSplitPosition?.(0.5);sdk.clearGeoJson?.();sdk.clearTerrain?.();sdk.clearImageryOverlays?.();sdk.setPostProcess?.(null);sdk.setGlobeRender?.(null);sdk.setClippingPlanes?.(null);sdk.setVoxels?.(null);sdk.setClouds?.(null);sdk.setParticleSystems?.(null);sdk.setSceneMode?.('3D');sdk.setOrthographic?.(false);sdk.setCustomShader?.(null);sdk.setSandcastleUi?.(null);sdk.resolutionScale=1;sdk.useBrowserRecommendedResolution=false;}if(window.cesiumSandcastleViewer)sdk.setClock({startTime:0,stopTime:60,currentTime:0,multiplier:1,range:'LOOP_STOP',shouldAnimate:false});}
function applyOverrideCamera(camera,override,entry,geoId=null,zoomFallback=true){
  if(camera){
    if(camera.setView){if(override?.sceneMode==='2D'){const[lon,lat,h]=camera.setView.destinationDegrees||[0,0,20000000];sdk.setView2D?.(lon,lat,h,camera.setView.heading||0);return;}sdk.setView(camera.setView);return;}
    if(camera.rectangleDegrees){const[w,s,e,n]=camera.rectangleDegrees;const lon=(w+e)*0.5,lat=(s+n)*0.5,midLatRad=lat*Math.PI/180,a=6378137.0,b=6356752.314245179,e2=1-(b*b)/(a*a),sinLat=Math.sin(midLatRad),denom=Math.sqrt(1-e2*sinLat*sinLat),N=a/denom,M=(a*(1-e2))/(denom*denom*denom),dLat=Math.abs(n-s)*Math.PI/180*M,dLon=Math.abs(e-w)*Math.PI/180*N*Math.cos(midLatRad),aspect=($('globe').clientWidth||960)/($('globe').clientHeight||540),tanHalfFovX=Math.tan(Math.PI/6),tanHalfFovY=tanHalfFovX/aspect,h=Math.max(dLat/(2*tanHalfFovY),dLon/(2*tanHalfFovX));sdk.setView({destinationDegrees:[lon,lat,h],heading:0,pitch:-Math.PI/2,roll:0});return;}
    if(camera.lookAt){sdk.lookAt(camera.lookAt.targetDegrees,camera.lookAt.offset||{});return;}
    if(camera.lookOffset){if(sdk.entities.length>0&&!override?.tileset)sdk.zoomToEntities();sdk.lookOffset?.(camera.lookOffset);return;}
    if(camera.trackedEntity){sdk.trackEntity(camera.trackedEntity,camera.offset||{});return;}
    if(camera==='zoomToEntities'){if(sdk.entities.length>0)sdk.zoomToEntities();return;}
    if(camera==='default'){sdk.setView({destinationDegrees:[-82.5,35.1626,23212982],heading:0,pitch:-Math.PI/2,roll:0});return;}
  }
  if(override?.entities?.length>0)sdk.zoomToEntities();
  else if(geoId)sdk.focusGeoJson?.(geoId);
  else if(!zoomFallback)return;
  else if(entry.framing==='viewer-default')sdk.setView({destinationDegrees:[-100,40,17500000],heading:0,pitch:-Math.PI/2,roll:0});
  else if(sdk.entities.length>0)sdk.zoomToEntities();
}
async function runFull(id){resetCaseControls();const entry=fullRecipes.cases.find(c=>c.id===id);if(!entry)throw Error('完整案例不存在');const matchedCat=catalog?.cases.find(c=>c.id===id);if(matchedCat&&selected?.id!==id)select(matchedCat);const generation=++recipeEpoch;sdk.cancelEntityLoads?.();
const override=sceneOverrides?.[id]||null;
if(override?.postProcess)sdk.setPostProcess?.(override.postProcess);
if(override?.globe)sdk.setGlobeRender?.(override.globe);
if(override?.clippingPlanes)sdk.setClippingPlanes?.(override.clippingPlanes);
if(override?.imagery){const im=override.imagery;if(im.ionAssetId){try{await sdk.loadIonImagery?.(im.ionAssetId,DEFAULT_ION_TOKEN,im.options);}catch{sdk.setImageryTemplate?.(NE2_TEMPLATE,true,2,'Natural Earth II');}}else{sdk.setImageryTemplate?.(resolveAssetUrl(im.template),im.geographic!==false,im.maxLevel??2,im.credit||'Configured imagery');}worldImageryActive=false;}
else if(id==='offline'||id==='natural-earth-ii'){sdk.setImageryTemplate?.(NE2_TEMPLATE,true,2,'Natural Earth II');worldImageryActive=false;}
else{await ensureWorldImagery();}
if(generation!==recipeEpoch)return;
if(Array.isArray(override?.imageryOverlays)){for(const ov of override.imageryOverlays){if(ov.ionAssetId){try{await sdk.addIonImageryOverlay?.(ov.ionAssetId,DEFAULT_ION_TOKEN,ov);}catch{}}else{sdk.addImageryOverlay?.(resolveAssetUrl(ov.template),ov.geographic!==false,ov.maxLevel??10,ov.credit||'Overlay imagery',ov.nearest??false,ov.splitDirection??0,ov.alpha??1,ov.brightness??1);}}}
if(override?.splitPosition!=null)sdk.setSplitPosition?.(override.splitPosition);
if(override?.terrain){try{await sdk.loadWorldTerrain?.(DEFAULT_ION_TOKEN,typeof override.terrain==='number'?override.terrain:1);sdk.setTerrainOptions?.(typeof override.terrainExaggeration==='number'?override.terrainExaggeration:1,2);}catch{}}
if(override?.sceneMode)sdk.setSceneMode?.(override.sceneMode);
if(override?.orthographic)sdk.setOrthographic?.(override.orthographic);
if(override?.customShader)sdk.setCustomShader?.(override.customShader);
sdk.setSandcastleUi?.(id);
const replacesRecipe=override&&(override.i3s||override.tileset||override.entities||override.geojson||override.czml);
if(replacesRecipe){
  if(override.i3s?.url){await sdk.loadI3S?.(resolveAssetUrl(override.i3s.url),override.i3s);}
  else if(override.tileset){
    if(override.tileset.ionAssetId){try{await sdk.loadIonTileset?.(override.tileset.ionAssetId,DEFAULT_ION_TOKEN);}catch{}}
    else if(override.tileset.iTwinId&&override.tileset.realityDataId&&override.tileset.shareKey){try{await sdk.loadITwinRealityTileset?.(override.tileset.iTwinId,override.tileset.realityDataId,override.tileset.shareKey);}catch{}}
    else if(override.tileset.inline){sdk.loadTilesetJson?.(override.tileset.inline,resolveAssetUrl(override.tileset.baseUrl)||window.location.href);}
    else if(override.tileset.url){await sdk.load?.(resolveAssetUrl(override.tileset.url));}
    if(override.tileset.style)sdk.setTilesetStyle?.(override.tileset.style);
    if(override.tileset.edgeDisplayMode)sdk.setEdgeDisplayMode?.(override.tileset.edgeDisplayMode);
    if(override.tileset.debugColorizeTiles)sdk.setDebugColorizeTiles?.(true);
    if(override.tileset.maximumScreenSpaceError!=null)sdk.setMaxSse?.(override.tileset.maximumScreenSpaceError);
    if(override.tileset.splitDirection!=null)sdk.setTilesetSplitDirection?.(override.tileset.splitDirection);
    if(override.tileset.pointCloudShading||override.tileset.pointCloudOptions)sdk.setPointCloudOptions?.(override.tileset.pointCloudShading||override.tileset.pointCloudOptions);
  }
  if(Array.isArray(override.extraTilesets)){await Promise.all(override.extraTilesets.map(async extra=>{if(extra&&extra.show!==false&&(extra.ionAssetId||extra.url)){try{const opts={clip:extra.clip??false,style:extra.style,splitDirection:extra.splitDirection,classification:Boolean(extra.classification||extra.classificationType==='CESIUM_3D_TILE')};if(extra.url)await sdk.addTilesetUrl?.(resolveAssetUrl(extra.url),opts);else await sdk.addIonTileset?.(extra.ionAssetId,DEFAULT_ION_TOKEN,opts);}catch{}}}));}
  if(override.entities)await sdk.loadEntities(override.entities,{baseUrl:window.location.href});
  let geoId=null;
  if(override.geojson)geoId=await sdk.loadGeoJson?.(resolveAssetUrl(override.geojson.url),override.geojson.style||{});
  if(override.czml)await sdk.loadCzml?.(resolveAssetUrl(override.czml.url));
  if(override.voxels)sdk.setVoxels?.(override.voxels);
  if(override.clouds)sdk.setClouds?.(override.clouds);
  if(override.particles)sdk.setParticleSystems?.(override.particles);
  if(override.clippingPlanes)sdk.setClippingPlanes?.(override.clippingPlanes);
  if(override.clock)sdk.setClock({...override.clock,shouldAnimate:entry.shouldAnimate??false});
  applyOverrideCamera(override.camera,override,entry,geoId,!override.tileset);
  $('editor').value=JSON.stringify(override,null,2);
  refreshEntities();
  $('fullStatus').textContent=`${entry.title}：场景覆盖配置已加载 · GPU ${entry.validation.gpu} · 浏览器 ${entry.validation.browser}`;
  clockView();
  return;
}
const entities=await json(entry.path);if(generation!==recipeEpoch)return;const base=new URL(entry.path,window.location.href).href;activeBase=base;const applied=entry.format==='scene'||entry.format==='variants'?true:entry.format==='groups'?await sdk.loadGroupedEntities(entities):entry.format==='primitives'?await sdk.loadPrimitiveInstances(entities,{baseUrl:base}):entry.format==='czml'?await sdk.loadCzmlData(entities,{baseUrl:base}):await sdk.loadEntities(entities,{baseUrl:base});if(!applied||generation!==recipeEpoch)return;if(entry.format==='variants'){activeVariants=entities;const select=$('fullVariantSelect');select.replaceChildren();for(const [index,v]of entities.variants.entries()){const option=document.createElement('option');option.value=index;option.textContent=v.label;select.append(option);}select.value=entities.initial??0;$('fullVariantControls').hidden=false;await applyFullVariant();}if(entry.format==='scene'){sdk.clearEntities();sdk.useBrowserRecommendedResolution=true;if(entities.type==='offline'&&!override?.imagery){sdk.setImageryTemplate(new URL(entities.template,window.location.href).href,true,2,'Natural Earth II · local offline imagery');offlineActive=true;}else if(entities.type==='html-overlays'){$('htmlOverlay').hidden=false;const scratch={};fullCaseCleanup=sdk.scene.preRender.addEventListener(()=>{const p=sdk.scene.cartesianToCanvasCoordinates(entities.overlay.positionCartesian,scratch);if(p){$('htmlOverlay').style.left=`${p.x}px`;$('htmlOverlay').style.top=`${p.y}px`;}});}else if(entities.type==='resolution-scaling'){$('resolutionControls').hidden=false;sdk.resolutionScale=entities.resolutionScale;sdk.useBrowserRecommendedResolution=entities.useBrowserRecommendedResolution;$('resolutionRecommended').checked=entities.useBrowserRecommendedResolution;$('resolutionText').value=$('resolutionRange').value=entities.resolutionScale;}}if(entry.format==='groups'){$('fullGroupControls').hidden=false;$('pick').hidden=true;}if(override?.clock)sdk.setClock({...override.clock,shouldAnimate:entry.shouldAnimate??false});else if(entry.clock)sdk.setClock({...entry.clock,shouldAnimate:entry.shouldAnimate??false});else sdk.setClock({shouldAnimate:entry.shouldAnimate??false});$('speed').value=sdk.clock.multiplier;applyOverrideCamera(override?.camera,override,entry);if(override?.particles)sdk.setParticleSystems?.(override.particles);$('editor').value=JSON.stringify(entities,null,2);refreshEntities();$('fullStatus').textContent=`${entry.title}：${entry.entityCount} 个原始实例 · ${entry.framing==='viewer-default'?'默认观察视角（可自动取景）':'全集合自动取景'} · GPU ${entry.validation.gpu} · 浏览器 ${entry.validation.browser}`;clockView();}
for(const [button,id] of [['fullBox','box'],['fullCylinders','cylinders-and-cones'],['fullPlane','plane'],['fullEllipsoids','spheres-and-ellipsoids'],['fullCzmlEllipsoids','czml-spheres-and-ellipsoids'],['fullCzmlCylinders','czml-cones-and-cylinders'],['fullCzmlBox','czml-box'],['fullWall','wall'],['fullCzmlWall','czml-wall'],['fullCircles','circles-and-ellipses'],['fullCzmlCircles','czml-circles-and-ellipses'],['fullCzmlPoint','czml-point'],['fullBoxOutline','box-outline-dev'],['fullCylinderOutline','cylinder-outline-dev'],['fullSphereOutline','sphere-outline-dev'],['fullEllipsoidOutline','ellipsoid-outline-dev'],['fullRectangleOutline','rectangle-outline-dev'],['fullWallOutline','wall-outline-dev'],['fullPrimitiveBox','box-dev'],['fullPrimitiveCylinder','cylinder-dev'],['fullPrimitiveSphere','sphere-dev'],['fullPrimitiveEllipsoid','ellipsoid-dev'],['fullPrimitiveWall','wall-dev'],['fullPrimitiveEllipse','ellipse-dev']])$(button).onclick=guarded(()=>runFull(id));
for(const [button,id] of [["fullNew1","ellipse-outline-dev"],["fullNew2","circle-outline-dev"],["fullNew3","rectangle-dev"],["fullNew4","per-instance-color-dev"],["fullNew5","polygon-outline-dev"],["fullNew6","coplanar-polygon-outline-dev"],["fullNew7","simple-polyline-dev"],["fullNew8","material-dev"],["fullNew9","ellipsoid-surface-dev"],["fullNew10","czml-colors"],["fullNew11","czml-point-time-dynamic"]])$(button).onclick=guarded(()=>runFull(id));
for(const [button,id] of [["fullNew12", "circle-dev"], ["fullNew13", "corridor"], ["fullNew14", "corridor-dev"], ["fullNew15", "corridor-outline-dev"]])$(button).onclick=guarded(()=>runFull(id));
for(const [button,id] of [["fullNew16", "czml-corridor"], ["fullNew17", "czml-position-definitions"], ["fullNew18", "show-or-hide-entities"], ["fullNew19", "html-overlays"], ["fullNew20", "resolution-scaling"], ["fullNew21", "hello-world"]])$(button).onclick=guarded(()=>runFull(id));
$('fitEntities').onclick=guarded(()=>sdk.zoomToEntities());$('caseFull').onclick=guarded(()=>runFull(selected.id));
$('geographic').onclick=guarded(()=>runRecipe('geographic'));$('geographicCzml').onclick=guarded(()=>runRecipe('geographic-czml'));
$('materials').onclick=guarded(()=>runRecipe('materials'));$('materialsCzml').onclick=guarded(()=>runRecipe('materials-czml'));$('originalWall').onclick=guarded(()=>runRecipe('sandcastle-wall'));
for(const [button,recipe] of [['labels','labels'],['distanceDisplay','distance-display'],['distanceScale','distance-scale'],['distanceAlpha','distance-alpha'],['screenOrigins','screen-origins'],['labelDistanceCzml','label-distance-czml']])$(button).onclick=guarded(()=>runRecipe(recipe));
for(const [button,recipe]of [['labelBackground','label-background'],['labelOutline','label-outline'],['billboardRotation','billboard-rotation'],['pixelOffsetDistance','pixel-offset-distance'],['depthTestDistance','depth-test-distance'],['screenEffectsCzml','screen-effects-czml']])$(button).onclick=guarded(()=>runRecipe(recipe));
$('screenMotion').onclick=guarded(async()=>{if(await runRecipe('screen-motion'))sdk.setClock({shouldAnimate:true,multiplier:Number($('speed').value)});});
$('screen').onclick=guarded(()=>runRecipe('screen'));$('screenCzml').onclick=guarded(()=>runRecipe('screen-czml'));
const cameraView=lon=>({destinationDegrees:[lon,25.1,96000],heading:0,pitch:-Math.PI/2,roll:0});
$('cameraSetView').onclick=guarded(async()=>{if(await runRecipe('screen')){sdk.setView(cameraView(109.7));cameraViewStatus();}});
$('cameraFlyTo').onclick=guarded(async()=>{if(await runRecipe('screen')){sdk.setView(cameraView(109.3));sdk.flyTo(cameraView(109.7),{duration:5});cameraViewStatus();}});
$('cameraCancel').onclick=guarded(()=>{sdk.cancelFlight();cameraViewStatus();});
$('cameraTrack').onclick=guarded(async()=>{if(await runRecipe('screen-motion')){sdk.trackEntity('point',{heading:0,pitch:-1.2,range:40000});sdk.setClock({shouldAnimate:true,multiplier:Number($('speed').value)});cameraViewStatus();}});
$('cameraLookAt').onclick=guarded(async()=>{if(await runRecipe('screen')){sdk.lookAt([109.7,25.1,16000],{heading:0.6,pitch:-0.8,range:80000});cameraViewStatus();}});
$('cameraStop').onclick=guarded(()=>{sdk.stopTracking();cameraViewStatus();});
function cameraViewStatus(){const c=sdk?.cameraState;if(c)$('cameraStatus').textContent=`相机 ${c.mode} · 飞行 ${c.flightStatus} ${Math.round(c.flightProgress*100)}% · 跟随 ${c.trackedEntity||'无'}`;}
$('imageOutline').onclick=guarded(()=>runRecipe('image-outline'));$('imageOutlineCzml').onclick=guarded(()=>runRecipe('image-outline-czml'));
for(const [button,range]of [['distanceNear',40000],['distanceMid',100000],['distanceFar',220000]])$(button).onclick=guarded(()=>{const id=$('entitySelect').value;if(id&&!sdk.focusEntity(id,range))throw Error('实体当前不可定位');});
$('caseRecipe').onclick=guarded(()=>runRecipe(recipes.caseRecipes[selected.id].recipe));
$('upsertEntities').onclick=guarded(async()=>{recipeEpoch++;sdk.cancelEntityLoads?.();await sdk.loadEntities(JSON.parse($('editor').value),{baseUrl:activeBase,upsert:true});refreshEntities();});
$('focusEntity').onclick=guarded(()=>{if(!sdk.focusEntity($('entitySelect').value,80000))throw Error('实体当前不可定位（隐藏或不在有效时间内）');});
$('hideEntity').onclick=guarded(()=>{sdk.showEntity($('entitySelect').value,false);refreshEntities();});$('showEntity').onclick=guarded(()=>{sdk.showEntity($('entitySelect').value,true);refreshEntities();});$('removeEntity').onclick=guarded(()=>{sdk.removeEntity($('entitySelect').value);refreshEntities();});
function clockView(){if(!sdk)return;cameraViewStatus();const c=sdk.clock;if(!c)return;$('seek').max=c.stopTime-c.startTime;$('seek').value=c.currentTime-c.startTime;$('time').textContent=`${(c.currentTime-c.startTime).toFixed(2)}s`;}
$('shapes').onclick=guarded(async()=>{resetCaseControls();const generation=++recipeEpoch;const value=await json('../../tests/entities/shapes.json');if(generation!==recipeEpoch)return;sdk.setEntities(value);$('editor').value=JSON.stringify(value,null,2);sdk.focusLocation(110,25,180000);refreshEntities();});
$('motion').onclick=guarded(async()=>{resetCaseControls();const generation=++recipeEpoch;const value=await json('../../tests/entities/motion.czml');if(generation!==recipeEpoch)return;sdk.loadCzmlBytes(new TextEncoder().encode(JSON.stringify(value)));$('editor').value=JSON.stringify(value,null,2);sdk.focusLocation(110.2,25.1,120000);sdk.setClock({shouldAnimate:true,multiplier:Number($('speed').value)});clockView();refreshEntities();});
$('clear').onclick=guarded(()=>{resetCaseControls();recipeEpoch++;sdk.clearEntities();refreshEntities();});$('play').onclick=guarded(()=>sdk.setClock({shouldAnimate:true}));$('pause').onclick=guarded(()=>sdk.setClock({shouldAnimate:false}));$('speed').onchange=guarded(()=>{if(sdk)sdk.setClock({multiplier:Number($('speed').value)});});$('seek').oninput=guarded(()=>{if(sdk){sdk.setClock({currentTime:sdk.clock.startTime+Number($('seek').value)});clockView();}});
$('applyEntities').onclick=guarded(async()=>{recipeEpoch++;sdk.cancelEntityLoads?.();const data=JSON.parse($('editor').value);if(data?.variants){activeVariants=data;applyFullVariant();}else if(data?.groups&&data?.entities)await sdk.loadGroupedEntities(data);else if(data?.primitives)await sdk.loadPrimitiveInstances(data);else await sdk.loadEntities(data,{baseUrl:activeBase});refreshEntities();});$('applyCzml').onclick=guarded(async()=>{recipeEpoch++;sdk.cancelEntityLoads?.();await sdk.loadCzmlData(JSON.parse($('editor').value),{baseUrl:activeBase});clockView();refreshEntities();});$('zoomIn').onclick=()=>sdk.zoom(2);$('zoomOut').onclick=()=>sdk.zoom(-2);$('home').onclick=()=>sdk.resetView();$('terrain').onclick=()=>{location.href='index.html#terrainTools';};
async function init(){const requestedId=new URLSearchParams(window.location.search).get('id');try{[catalog,recipes,fullRecipes,sceneOverrides]=await Promise.all([json('../../tests/sandcastle/catalog.json'),json('../../tests/sandcastle/native-recipes.json'),json('../../tests/sandcastle/full-recipes.json'),json('../../tests/e2e/sandcastle-scenes.json').catch(()=>({}))]);$('catalogStatus').textContent=`Cesium ${catalog.release} · ${catalog.caseCount} 个配方 · 完整功能案例通过 ${fullRecipes.cases.filter(c=>c.validation.gpu==='passed'&&c.validation.browser==='passed').length} 个`;
const labels=[...new Set(catalog.cases.flatMap(c=>c.labels))].sort();for(const label of labels){const o=document.createElement('option');o.value=label;o.textContent=label;$('label').append(o);}filter();const initialCase=(requestedId&&catalog.cases.find(c=>c.id===requestedId))||catalog.cases[0];if(initialCase){await select(initialCase);document.querySelector(`#cases button[data-id="${CSS.escape(initialCase.id)}"]`)?.scrollIntoView({block:'center'});}}catch(e){fail(e);}
try{sdk=await attachCanvas($('globe'),{terrain:false,onStatus:text=>{$('status').textContent=text;clockView();},onPick:value=>{$('pick').textContent=JSON.stringify(value?.properties||value,null,2);},onError:fail,onRenderError:fail});window.cesiumSandcastleViewer=sdk;for(const id of gpuActions)$(id).disabled=false;$('caseRecipe').disabled=!recipes?.caseRecipes[selected?.id];$('caseFull').disabled=!fullRecipes?.cases.some(c=>c.id===selected?.id);if(requestedId&&fullRecipes?.cases.some(c=>c.id===requestedId)){await runFull(requestedId);}}catch(e){$('status').textContent='Rust WebGPU 未就绪；案例目录可继续浏览。';fail(e);}}
window.addEventListener('pagehide',()=>{recipeEpoch++;sdk?.destroy();});init();

for(const [button,id]of [['toggleBoxes','folder-2'],['toggleEllipsoids','folder-3'],['toggleSpheres','folder-1']])$(button).onclick=guarded(()=>{const group=sdk.entityGroups.find(g=>g.id===id);if(group)sdk.showEntityGroup(id,!group.show);});
function updateResolution(value=$('resolutionText').value){let scale=Number(value);if(isNaN(scale))scale=1;scale=Math.max(.1,Math.min(2,scale));sdk.useBrowserRecommendedResolution=$('resolutionRecommended').checked;sdk.resolutionScale=scale;$('resolutionText').value=$('resolutionRange').value=scale;}
$('resolutionRecommended').onchange=guarded(()=>updateResolution());$('resolutionText').onchange=guarded(()=>updateResolution());$('resolutionRange').oninput=guarded(()=>updateResolution($('resolutionRange').value));

$('fullNew22').onclick=guarded(()=>runFull('polygon'));
$('fullNew23').onclick=guarded(()=>runFull('polygon-dev'));
$('fullNew24').onclick=guarded(()=>runFull('coplanar-polygon-dev'));
$('fullNew25').onclick=guarded(()=>runFull('czml-polygon'));
$('fullNew26').onclick=guarded(()=>runFull('points'));
$('fullNew27').onclick=guarded(()=>runFull('offline'));
$('fullNew28').onclick=guarded(()=>runFull('polyline'));
$('fullNew29').onclick=guarded(()=>runFull('polyline-dev'));
$('fullNew30').onclick=guarded(()=>runFull('polyline-color-dev'));
$('fullNew31').onclick=guarded(()=>runFull('polyline-material-dev'));
$('fullNew32').onclick=guarded(()=>runFull('polyline-dash'));
$('fullNew33').onclick=guarded(()=>runFull('czml-polyline'));
$('fullNew34').onclick=guarded(()=>runFull('czml-rectangle'));
$('fullNew35').onclick=guarded(()=>runFull('partial-ellipsoids'));
$('fullNew36').onclick=guarded(()=>runFull('polyline-volume'));
$('fullNew37').onclick=guarded(()=>runFull('polyline-volume-dev'));
$('fullNew38').onclick=guarded(()=>runFull('polyline-volume-outline-dev'));
$('fullNew39').onclick=guarded(()=>runFull('czml-polyline-volume'));
$('fullNew40').onclick=guarded(()=>runFull('rectangle'));
$('fullNew41').onclick=guarded(()=>runFull('z-indexing-geometry'));
$('fullNew42').onclick=guarded(()=>runFull('czml-zindex'));
$('fullNew43').onclick=guarded(()=>runFull('volumes-dev'));
$('fullNew44').onclick=guarded(()=>runFull('geometry-offset-attribute-dev'));
$('fullNew45').onclick=guarded(()=>runFull('geometry-offset-attribute-box-cylinder-ellipsoid-dev'));
$('fullNew46').onclick=guarded(()=>runFull('czml-polygon-intervals-availability'));
$('fullNew47').onclick=guarded(()=>runFull('czml-custom-properties'));
$('fullNew48').onclick=guarded(()=>runFull('polylines-dev'));
$('fullNew49').onclick=guarded(()=>runFull('frustum-dev'));
$('fullNew50').onclick=guarded(()=>runFull('parallels-and-meridians'));
$('fullNew51').onclick=guarded(()=>runFull('polygon-texture-coordinates-dev'));
$('fullNew52').onclick=guarded(()=>runFull('czml-billboard-and-label'));
$('fullNew53').onclick=guarded(()=>runFull('geometry-height-reference'));
$('fullNew54').onclick=guarded(()=>runFull('czml-path'));
$('fullNew55').onclick=guarded(()=>runFull('czml-reference-properties'));
$('fullNew56').onclick=guarded(()=>runFull('czml-polygon-interpolating-references'));
$('fullNew57').onclick=guarded(()=>runFull('distance-display-conditions'));
$('fullNew58').onclick=guarded(()=>runFull('callback-property'));
$('fullNew59').onclick=guarded(()=>runFull('map-pins'));
$('fullNew60').onclick=guarded(()=>runFull('billboards'));
$('fullNew61').onclick=guarded(()=>runFull('czml-model'));
$('fullNew62').onclick=guarded(()=>runFull('czml-model-data-url'));
$('fullNew63').onclick=guarded(()=>runFull('callback-position-property'));
$('fullNew64').onclick=guarded(()=>runFull('labels'));
$('fullNew65').onclick=guarded(()=>runFull('3d-models'));
$('fullNew66').onclick=guarded(()=>runFull('czml-model-node-transformations'));
$('fullNew67').onclick=guarded(()=>runFull('czml-model-articulations'));
$('fullNew68').onclick=guarded(()=>runFull('3d-models-coloring'));
$('fullNew69').onclick=guarded(()=>runFull('3d-models-dev'));
$('fullNew70').onclick=guarded(()=>runFull('labels-dev'));
$('fullNew71').onclick=guarded(()=>runFull('billboards-dev'));
$('fullNew72').onclick=guarded(()=>runFull('3d-models-articulations-dev'));
$('fullNew73').onclick=guarded(()=>runFull('3d-models-node-explorer-dev'));
$('fullNew74').onclick=guarded(()=>runFull('headingpitchroll'));
$('fullNew75').onclick=guarded(()=>runFull('entity-tracking'));
$('fullNew76').onclick=guarded(()=>runFull('billboardclamptoground-dev'));
$('fullNew77').onclick=guarded(()=>runFull('clock'));
$('fullNew78').onclick=guarded(()=>runFull('datasource-ordering'));
$('fullNew79').onclick=guarded(()=>runFull('display-conditions-dev'));
$('fullNew80').onclick=guarded(()=>runFull('interpolation'));
$('fullNew81').onclick=guarded(()=>runFull('manually-controlled-animation'));
$('fullNew82').onclick=guarded(()=>runFull('localtofixedframe'));
$('fullNew83').onclick=guarded(()=>runFull('pointprimitives-dev'));
$('fullNew84').onclick=guarded(()=>runFull('cartographic-limit-rectangle'));
$('fullNew85').onclick=guarded(()=>runFull('clamp-entities-to-ground'));
$('fullNew86').onclick=guarded(()=>runFull('billboards-instancing-dev'));
$('fullNew87').onclick=guarded(()=>runFull('geometry-and-appearances'));
$('fullNew88').onclick=guarded(()=>runFull('materials'));
$('fullNew89').onclick=guarded(()=>runFull('bloom'));
$('fullNew90').onclick=guarded(()=>runFull('cesium-widget'));
$('fullNew91').onclick=guarded(()=>runFull('cardboard'));
$('fullNew92').onclick=guarded(()=>runFull('picking'));
$('fullNew93').onclick=guarded(()=>runFull('clamp-model-to-ground'));
$('fullNew94').onclick=guarded(()=>runFull('camera'));
$('fullNew95').onclick=guarded(()=>runFull('time-dependent-path-graphics'));
$('fullNew96').onclick=guarded(()=>runFull('czml'));
$('fullNew97').onclick=guarded(()=>runFull('multi-part-czml'));
$('fullNew98').onclick=guarded(()=>runFull('relative-paths'));
$('fullNew99').onclick=guarded(()=>runFull('time-dynamic-wheels'));
$('fullNew100').onclick=guarded(()=>runFull('clustering'));
$('fullNew101').onclick=guarded(()=>runFull('geojson-simplestyle'));
$('fullNew102').onclick=guarded(()=>runFull('geojson-and-topojson'));
$('fullNew103').onclick=guarded(()=>runFull('kml'));
$('fullNew104').onclick=guarded(()=>runFull('gpx'));
$('fullNew105').onclick=guarded(()=>runFull('kml-tours'));
$('fullNew106').onclick=guarded(()=>runFull('export-kml'));
$('fullNew107').onclick=guarded(()=>runFull('ground-polyline-material-dev'));
$('fullNew108').onclick=guarded(()=>runFull('drawing-on-terrain'));
$('fullNew109').onclick=guarded(()=>runFull('rotatable-2d-map'));
$('fullNew110').onclick=guarded(()=>runFull('polylines-on-terrain-dev'));
$('fullNew111').onclick=guarded(()=>runFull('elevation-band-material'));
$('fullNew112').onclick=guarded(()=>runFull('shadows'));
$('fullNew113').onclick=guarded(()=>runFull('atmosphere'));
$('fullNew114').onclick=guarded(()=>runFull('fog-post-process'));
$('fullNew115').onclick=guarded(()=>runFull('globe-materials'));
$('fullNew116').onclick=guarded(()=>runFull('lighting'));
$('fullNew117').onclick=guarded(()=>runFull('fog'));
$('fullNew118').onclick=guarded(()=>runFull('cloud-parameters'));
$('fullNew119').onclick=guarded(()=>runFull('clouds'));
$('fullNew120').onclick=guarded(()=>runFull('ambient-occlusion'));
$('fullNew121').onclick=guarded(()=>runFull('blue-marble'));
$('fullNew122').onclick=guarded(()=>runFull('camera-controllers'));
$('fullNew123').onclick=guarded(()=>runFull('camera-tutorial'));
$('fullNew124').onclick=guarded(()=>runFull('earth-at-night'));
$('fullNew125').onclick=guarded(()=>runFull('natural-earth-ii'));
$('fullNew126').onclick=guarded(()=>runFull('sentinel-2'));
$('fullNew127').onclick=guarded(()=>runFull('arcgis-mapserver'));
$('fullNew128').onclick=guarded(()=>runFull('bathymetry'));
$('fullNew129').onclick=guarded(()=>runFull('bing-maps-labels-only'));
$('fullNew130').onclick=guarded(()=>runFull('azure-2d-tiles'));
$('fullNew131').onclick=guarded(()=>runFull('imagery-adjustment'));
$('fullNew132').onclick=guarded(()=>runFull('imagery-color-to-alpha'));
$('fullNew133').onclick=guarded(()=>runFull('imagery-cutout'));
$('fullNew134').onclick=guarded(()=>runFull('imagery-layers'));
$('fullNew135').onclick=guarded(()=>runFull('imagery-layers-manipulation'));
$('fullNew136').onclick=guarded(()=>runFull('3d-tiles-1.1-cdb-yemen'));
$('fullNew137').onclick=guarded(()=>runFull('3d-tiles-1.1-photogrammetry'));
$('fullNew138').onclick=guarded(()=>runFull('3d-tiles-1.1-photogrammetry-classification'));
$('fullNew139').onclick=guarded(()=>runFull('3d-tiles-1.1-s2-globe'));
$('fullNew140').onclick=guarded(()=>runFull('3d-tiles-3d-native-vector'));
$('fullNew141').onclick=guarded(()=>runFull('3d-tiles-adjust-height'));
$('fullNew142').onclick=guarded(()=>runFull('3d-tiles-batch-table-hierarchy'));
$('fullNew143').onclick=guarded(()=>runFull('3d-tiles-bim'));
$('fullNew144').onclick=guarded(()=>runFull('3d-tiles-clipping-planes'));
$('fullNew145').onclick=guarded(()=>runFull('3d-tiles-compare'));
$('fullNew146').onclick=guarded(()=>runFull('3d-tiles-edge-visibility'));
$('fullNew147').onclick=guarded(()=>runFull('3d-tiles-feature-picking'));
$('fullNew148').onclick=guarded(()=>runFull('3d-tiles-feature-styling'));
$('fullNew149').onclick=guarded(()=>runFull('3d-tiles-formats'));
$('fullNew150').onclick=guarded(()=>runFull('3d-tiles-gaussian-splats-with-lod'));
$('fullNew151').onclick=guarded(()=>runFull('3d-tiles-gaussian-splatting'));
$('fullNew152').onclick=guarded(()=>runFull('3d-tiles-gaussian-splatting-comparison'));
$('fullNew153').onclick=guarded(()=>runFull('3d-tiles-inspector'));
$('fullNew154').onclick=guarded(()=>runFull('3d-tiles-interactivity'));
$('fullNew155').onclick=guarded(()=>runFull('3d-tiles-interior'));
$('fullNew156').onclick=guarded(()=>runFull('3d-tiles-nga-gpm-visualization'));
$('fullNew157').onclick=guarded(()=>runFull('3d-tiles-performance-testing-dev'));
$('fullNew158').onclick=guarded(()=>runFull('3d-tiles-photogrammetry'));
$('fullNew159').onclick=guarded(()=>runFull('3d-tiles-photogrammetry-classification'));
$('fullNew160').onclick=guarded(()=>runFull('3d-tiles-picking-dev'));
$('fullNew161').onclick=guarded(()=>runFull('3d-tiles-point-cloud'));
$('fullNew162').onclick=guarded(()=>runFull('3d-tiles-point-cloud-classification'));
$('fullNew163').onclick=guarded(()=>runFull('3d-tiles-point-cloud-shading'));
$('fullNew164').onclick=guarded(()=>runFull('3d-tiles-point-cloud-styling'));
$('fullNew165').onclick=guarded(()=>runFull('3d-tiles-property-lod-river'));
$('fullNew166').onclick=guarded(()=>runFull('3d-tiles-split-dev'));
$('fullNew167').onclick=guarded(()=>runFull('3d-tiles-terrain-classification'));
$('fullNew168').onclick=guarded(()=>runFull('3d-tiles-vertical-exaggeration'));
$('fullNew169').onclick=guarded(()=>runFull('aec-architectural-design'));
$('fullNew170').onclick=guarded(()=>runFull('aec-clipping'));
$('fullNew171').onclick=guarded(()=>runFull('aec-elements-api-query'));
$('fullNew172').onclick=guarded(()=>runFull('aec-isolate-by-category'));
$('fullNew173').onclick=guarded(()=>runFull('aec-metadata-styling'));
$('fullNew174').onclick=guarded(()=>runFull('aec-snapping'));
$('fullNew175').onclick=guarded(()=>runFull('aec-tileset-metadata-filtering'));
$('fullNew176').onclick=guarded(()=>runFull('aerometrex-san-francisco'));
$('fullNew177').onclick=guarded(()=>runFull('arcgis-tiled-elevation-terrain'));
$('fullNew178').onclick=guarded(()=>runFull('arcticdem'));
$('fullNew179').onclick=guarded(()=>runFull('cesium-inspector'));
$('fullNew180').onclick=guarded(()=>runFull('cesium-osm-buildings'));
$('fullNew181').onclick=guarded(()=>runFull('cesium-world-terrain'));
$('fullNew182').onclick=guarded(()=>runFull('clamp-to-3d-model'));
$('fullNew183').onclick=guarded(()=>runFull('classification'));
$('fullNew184').onclick=guarded(()=>runFull('classification-types'));
$('fullNew185').onclick=guarded(()=>runFull('client-side-snapping-dev'));
$('fullNew186').onclick=guarded(()=>runFull('clipping-performance-dev'));
$('fullNew187').onclick=guarded(()=>runFull('clipping-regions'));
$('fullNew188').onclick=guarded(()=>runFull('constant-lod-dev'));
$('fullNew189').onclick=guarded(()=>runFull('custom-datasource'));
$('fullNew190').onclick=guarded(()=>runFull('custom-geocoder'));
$('fullNew191').onclick=guarded(()=>runFull('custom-per-feature-post-process'));
$('fullNew192').onclick=guarded(()=>runFull('custom-post-process'));
$('fullNew193').onclick=guarded(()=>runFull('custom-primitive-dev'));
$('fullNew194').onclick=guarded(()=>runFull('custom-shaders-3d-tiles'));
$('fullNew195').onclick=guarded(()=>runFull('custom-shaders-models'));
$('fullNew196').onclick=guarded(()=>runFull('custom-shaders-property-textures'));
$('fullNew197').onclick=guarded(()=>runFull('czml-3d-tiles'));
$('fullNew198').onclick=guarded(()=>runFull('depth-of-field'));
$('fullNew199').onclick=guarded(()=>runFull('drape-imagery-on-3d-tiles'));
$('fullNew200').onclick=guarded(()=>runFull('edge-visibility-dev'));
$('fullNew201').onclick=guarded(()=>runFull('fxaa'));
$('fullNew202').onclick=guarded(()=>runFull('geometry-and-appearances-dev'));
$('fullNew203').onclick=guarded(()=>runFull('globe-interior'));
$('fullNew204').onclick=guarded(()=>runFull('globe-materials-3d-tiles-terrain'));
$('fullNew205').onclick=guarded(()=>runFull('globe-materials-water-mask-elevation-map'));
$('fullNew206').onclick=guarded(()=>runFull('globe-translucency'));
$('fullNew207').onclick=guarded(()=>runFull('gltf-pbr-extensions'));
$('fullNew208').onclick=guarded(()=>runFull('gltf-planar-fill-dev'));
$('fullNew209').onclick=guarded(()=>runFull('google-2d-tiles'));
$('fullNew210').onclick=guarded(()=>runFull('google-2d-tiles-with-custom-styles'));
$('fullNew211').onclick=guarded(()=>runFull('google-earth-enterprise'));
$('fullNew212').onclick=guarded(()=>runFull('google-photorealistic-3d-tiles'));
$('fullNew213').onclick=guarded(()=>runFull('google-photorealistic-3d-tiles-with-building-insert'));
$('fullNew214').onclick=guarded(()=>runFull('google-streetview-panorama'));
$('fullNew215').onclick=guarded(()=>runFull('ground-primitive-dev'));
$('fullNew216').onclick=guarded(()=>runFull('ground-primitive-materials-dev'));
$('fullNew217').onclick=guarded(()=>runFull('high-dynamic-range'));
$('fullNew218').onclick=guarded(()=>runFull('hybrid-snapping-dev'));
$('fullNew219').onclick=guarded(()=>runFull('i3s-3d-object-layer'));
$('fullNew220').onclick=guarded(()=>runFull('i3s-building-scene-layer'));
$('fullNew221').onclick=guarded(()=>runFull('i3s-feature-picking'));
$('fullNew222').onclick=guarded(()=>runFull('i3s-integratedmesh-layer'));
$('fullNew223').onclick=guarded(()=>runFull('image-based-lighting'));
$('fullNew224').onclick=guarded(()=>runFull('imagery-assets-available-from-ion'));
$('fullNew225').onclick=guarded(()=>runFull('imagery-layers-split'));
$('fullNew226').onclick=guarded(()=>runFull('imagery-layers-texture-filters'));
$('fullNew227').onclick=guarded(()=>runFull('imodel-mesh-export-service'));
$('fullNew228').onclick=guarded(()=>runFull('ion-snapping-dev'));
$('fullNew229').onclick=guarded(()=>runFull('itwin-feature-service'));
$('fullNew230').onclick=guarded(()=>runFull('itwin-gaussian-splats'));
$('fullNew231').onclick=guarded(()=>runFull('japan-buildings'));
$('fullNew232').onclick=guarded(()=>runFull('khr-mesh-primitive-restart-dev'));
$('fullNew233').onclick=guarded(()=>runFull('lensflare'));
$('fullNew234').onclick=guarded(()=>runFull('many-clipping-planes-dev'));
$('fullNew235').onclick=guarded(()=>runFull('mars'));
$('fullNew236').onclick=guarded(()=>runFull('material-with-custom-glsl'));
$('fullNew237').onclick=guarded(()=>runFull('montreal-point-cloud'));
$('fullNew238').onclick=guarded(()=>runFull('moon'));
$('fullNew239').onclick=guarded(()=>runFull('msaa'));
$('fullNew240').onclick=guarded(()=>runFull('multifrustum-snapping-dev'));
$('fullNew241').onclick=guarded(()=>runFull('multiple-shadows-dev'));
$('fullNew242').onclick=guarded(()=>runFull('multiple-synced-views'));
$('fullNew243').onclick=guarded(()=>runFull('pamap-terrain'));
$('fullNew244').onclick=guarded(()=>runFull('panorama'));
$('fullNew245').onclick=guarded(()=>runFull('particle-system'));
$('fullNew246').onclick=guarded(()=>runFull('particle-system-fireworks'));
$('fullNew247').onclick=guarded(()=>runFull('particle-system-tails'));
$('fullNew248').onclick=guarded(()=>runFull('particle-system-weather'));
$('fullNew249').onclick=guarded(()=>runFull('pbr-lighting-dev'));
$('fullNew250').onclick=guarded(()=>runFull('per-feature-post-processing'));
$('fullNew251').onclick=guarded(()=>runFull('physically-based-materials'));
$('fullNew252').onclick=guarded(()=>runFull('pick-from-ray-dev'));
$('fullNew253').onclick=guarded(()=>runFull('picking-dev'));
$('fullNew254').onclick=guarded(()=>runFull('polylines-on-3d-tiles'));
$('fullNew255').onclick=guarded(()=>runFull('post-processing'));
$('fullNew256').onclick=guarded(()=>runFull('procedural-terrain'));
$('fullNew257').onclick=guarded(()=>runFull('projection'));
$('fullNew258').onclick=guarded(()=>runFull('sample-height-from-3d-tiles'));
$('fullNew259').onclick=guarded(()=>runFull('scene-rendering-performance'));
$('fullNew260').onclick=guarded(()=>runFull('shadows-dev'));
$('fullNew261').onclick=guarded(()=>runFull('shared-context'));
$('fullNew262').onclick=guarded(()=>runFull('splitdirection'));
$('fullNew263').onclick=guarded(()=>runFull('star-burst'));
$('fullNew264').onclick=guarded(()=>runFull('styled-gltf-lines-dev'));
$('fullNew265').onclick=guarded(()=>runFull('styled-gltf-points-dev'));
$('fullNew266').onclick=guarded(()=>runFull('terrain'));
$('fullNew267').onclick=guarded(()=>runFull('terrain-clipping-planes'));
$('fullNew268').onclick=guarded(()=>runFull('terrain-entity-batching-dev'));
$('fullNew269').onclick=guarded(()=>runFull('terrain-exaggeration'));
$('fullNew270').onclick=guarded(()=>runFull('terrain-performance-dev'));
$('fullNew271').onclick=guarded(()=>runFull('terrain-tweaks-dev'));
$('fullNew272').onclick=guarded(()=>runFull('time-dynamic-point-cloud'));
$('fullNew273').onclick=guarded(()=>runFull('timeline'));
$('fullNew274').onclick=guarded(()=>runFull('underground-color'));
$('fullNew275').onclick=guarded(()=>runFull('vector-3d-tiles'));
$('fullNew276').onclick=guarded(()=>runFull('video'));
$('fullNew277').onclick=guarded(()=>runFull('viewerless'));
$('fullNew278').onclick=guarded(()=>runFull('volumecloud'));
$('fullNew279').onclick=guarded(()=>runFull('voxel-picking'));
$('fullNew280').onclick=guarded(()=>runFull('voxels'));
$('fullNew281').onclick=guarded(()=>runFull('voxels-in-3d-tiles'));
$('fullNew282').onclick=guarded(()=>runFull('washington-dc-2017'));
$('fullNew283').onclick=guarded(()=>runFull('web-map-service-wms'));
$('fullNew284').onclick=guarded(()=>runFull('web-map-tile-service-picking'));
$('fullNew285').onclick=guarded(()=>runFull('web-map-tile-service-with-time'));

async function applyFullVariant(){if(!activeVariants)return;const index=Number($('fullVariantSelect').value),v=activeVariants.variants[index];if(!v)throw Error('无效示例');await sdk.loadEntities(v.entities,{baseUrl:activeBase});refreshEntities();}
$('fullVariantSelect').onchange=guarded(applyFullVariant);$('resetFullVariant').onclick=guarded(applyFullVariant);
